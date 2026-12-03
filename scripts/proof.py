"""Reproduce the Smavgs README storage and tool-result measurements."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import io
import json
from importlib.metadata import version
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import urllib.request
import zipfile

import tiktoken

SMAVGS = "634cabac3b47465f5ecd7884c59d48675ae1bdfd"
SUPER_II = "928265f3c86856b2f4e9c39ea352e14cf8ac6a90"
REPO = Path(__file__).resolve().parents[1]
MANIFEST = json.loads((REPO / "examples/super-ii-history.json").read_text())
HISTORY = [row["commit"] for row in MANIFEST["revisions"]]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def savings(before, after):
    return {"before_divided_by_after": round(before / after, 4),
            "percent_saved": round(100 * (1 - after / before), 4)}


def snapshot(commit):
    url = f"https://raw.githubusercontent.com/smavgs/super-ii/{commit}/README.md"
    with urllib.request.urlopen(url, timeout=30) as stream:
        return stream.read()


def git_files(checkout, folder):
    def git(*args):
        return subprocess.check_output(["git", "-C", str(checkout), *args])
    paths = git("ls-tree", "-r", "--name-only", SMAVGS, folder).decode().splitlines()
    return {name[len(folder)+1:]: git("show", SMAVGS + ":" + name) for name in paths}


def read_folder(root):
    return {p.relative_to(root).as_posix(): p.read_bytes()
            for p in sorted(root.rglob("*")) if p.is_file()}


def materialize(root, files):
    root.mkdir()
    for name, data in files.items():
        p = root / name
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(data)
        p.chmod(0o644)


def archive_test(binary, classic, stage, label, files):
    source = stage / label
    materialize(source, files)
    archive = stage / (label + ".smavg")
    restored = stage / (label + "-restored")
    def run(*args):
        return json.loads(subprocess.check_output([binary, *map(str, args)]))
    run("pack", source, "--out", archive)
    report = run("verify", archive)
    run("restore", archive, "--out", restored)
    if not report["verified"] or read_folder(restored) != files:
        raise RuntimeError(f"Archive verification or restored paths and bytes differ for {label}")

    original_read = stage / (label + "-original-read")
    subprocess.run([classic, "restore", archive, original_read], check=True, stdout=subprocess.DEVNULL)
    classic_archive = stage / (label + "-original.smavg")
    subprocess.run([classic, "pack", source, "--out", classic_archive], check=True, stdout=subprocess.DEVNULL)
    classic_read = stage / (label + "-rust-read-original")
    run("restore", classic_archive, "--out", classic_read)
    if read_folder(original_read) != files or read_folder(classic_read) != files:
        raise RuntimeError(f"Smavg and Smavgs disagree on {label}")
    zip_data, xz_data = io.BytesIO(), io.BytesIO()
    with zipfile.ZipFile(zip_data, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for name, data in sorted(files.items()):
            z.writestr(name, data)
    with tarfile.open(fileobj=xz_data, mode="w:xz", format=tarfile.USTAR_FORMAT, preset=6) as t:
        for name, data in sorted(files.items()):
            entry = tarfile.TarInfo(name)
            entry.size, entry.mode = len(data), 0o644
            t.addfile(entry, io.BytesIO(data))
    raw = sum(map(len, files.values()))
    size = archive.stat().st_size
    return {"files_verified": len(files), "logical_bytes": raw, "smavgs_bytes": size,
            "archive_sha256": sha(archive.read_bytes()), "classic_archive_bytes": classic_archive.stat().st_size,
            "cross_restores_verified": 2, "zip_deflate9_bytes": len(zip_data.getvalue()),
            "tar_xz6_bytes": len(xz_data.getvalue()), **savings(raw, size)}


def tool_result_test(binary, source):
    files = read_folder(source)
    def rpc(i, method, params):
        return {"jsonrpc":"2.0", "id":i, "method":method, "params":params}
    def call(i, name, args):
        return rpc(i, "tools/call", {"name":name, "arguments":args})
    messages = [
        rpc(0, "initialize", {"protocolVersion":"2025-11-25", "capabilities":{},
                             "clientInfo":{"name":"smavgs-readme-proof", "version":"1"}}),
        {"jsonrpc":"2.0", "method":"notifications/initialized"},
        call(1, "smavgs_brief", {"budget":140}),
        call(2, "smavgs_search", {"query":"contract.rs", "limit":1}),
    ]
    for i, (name, data) in enumerate(files.items(), 3):
        messages.append(call(i, "smavgs_expand", {"path":name, "sha256":sha(data)}))
    raw = subprocess.check_output([binary, "mcp", "--root", str(source)],
                                  input="".join(json.dumps(m)+"\n" for m in messages), text=True)
    replies = {r["id"]: r["result"] for r in map(json.loads, raw.splitlines())}
    def text(i):
        row = replies[i]
        if row["isError"]:
            raise RuntimeError(row)
        return row["content"][0]["text"]
    hit = json.loads(text(2))["files"][0]
    if hit["path"] != "contract.rs" or hit["sha256"] != sha(files["contract.rs"]):
        raise RuntimeError("Search returned another file")
    encoding = tiktoken.get_encoding("cl100k_base")
    def tokens(body):
        return len(encoding.encode_ordinary(body))
    exact = {}
    for i, (name, data) in enumerate(files.items(), 3):
        body = text(i)
        record = json.loads(body)
        if record["encoding"] != "utf-8" or record["content"].encode() != data or record["sha256"] != sha(data):
            raise RuntimeError(f"Exact expansion failed for {name}")
        exact[name] = tokens(body)
    if b"fn verified_source(" not in files["contract.rs"]:
        raise RuntimeError("The selected function is absent")
    eager, brief, search, target = sum(exact.values()), tokens(text(1)), tokens(text(2)), exact["contract.rs"]
    guided = brief + search + target
    return {"encoding":"cl100k_base", "tiktoken_version":version("tiktoken"), "files":len(files),
            "all_expansions":eager, "brief":brief, "search":search, "target_expansion":target,
            "guided_total":guided, "target_sha256":hit["sha256"], **savings(eager, guided)}


def compact(obj):
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode()


def module_test(binary, tmp):
    def command(*args):
        return subprocess.check_output([str(binary), *map(str, args)])
    def cli(*args):
        return json.loads(command(*args))
    def rpc(mode, method, params):
        request = {"jsonrpc": "2.0", "id": 1, "method": method, "params": params}
        init = {"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"smavgs-proof","version":"1"}}}
        ready = {"jsonrpc":"2.0","method":"notifications/initialized"}
        result = subprocess.run([str(binary), "mcp", "--root", str(REPO / "examples"), "--module", str(contract), "--discovery", mode],
                                input=b"\n".join(map(compact,(init,ready,request))) + b"\n", stdout=subprocess.PIPE, check=True)
        handshake, reply = map(json.loads, result.stdout.splitlines())
        assert handshake["result"]["protocolVersion"] == "2025-11-25"
        answer = reply["result"]
        if answer.get("isError"):
            raise ValueError(answer)
        return answer

    contract = tmp / "math.json"
    source = REPO / "examples/math_tools.py"
    import ast
    names = [n.name for n in ast.parse(source.read_bytes()).body if isinstance(n, ast.FunctionDef)]
    cli("expose", source, "--root", REPO / "examples", "--only", ",".join(names), "-o", contract)
    full = rpc("full", "tools/list", {})
    narrow = rpc("compact", "tools/list", {})
    catalog = rpc("compact", "tools/call", {"name":"smavgs_catalog", "arguments":{}})
    schema = rpc("compact", "tools/call", {"name":"smavgs_describe", "arguments":{"method":"sqrt"}})
    result = rpc("compact", "tools/call", {"name":"smavgs_call", "arguments":{"method":"sqrt","arguments":{"value":81}}})
    assert json.loads(result["content"][0]["text"]) == 9.0
    # Count full response results, including the compact bootstrap tools and the selected schema.
    costs = [len(compact(x)) for x in (full, narrow, catalog, schema)]
    return {"methods":len(names), "full_list_bytes":costs[0], "compact_list_bytes":costs[1],
            "catalog_bytes":costs[2], "one_schema_bytes":costs[3], "compact_total_bytes":sum(costs[1:]),
            "call_result":9.0, "contract_body":cli("measure", contract), **savings(costs[0], sum(costs[1:]))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", "--binary", dest="binary", default="smavgs", help="combined v0.2.0 executable")
    parser.add_argument("--fetch", action="store_true", help="fetch the same pinned history directly from upstream")
    parser.add_argument("--checkout", type=Path, default=Path.cwd(), help="Smavgs clone containing v0.1.0")
    args = parser.parse_args()
    binary = str(Path(shutil.which(args.binary) or args.binary).resolve(strict=True))
    release = subprocess.check_output([binary, "--version"], text=True).strip()
    if release != "smavgs 0.2.0":
        parser.error("this comparison uses the combined Smavgs v0.2.0 download")
    classic = str(Path(binary).with_name("smavg"))
    names = [f"{i:02d}-{commit[:12]}.md" for i, commit in enumerate(HISTORY, 1)]
    if args.fetch:
        with ThreadPoolExecutor(max_workers=4) as pool:
            versions = list(pool.map(snapshot, HISTORY))
    else:
        versions = [(REPO / "examples/super-ii-history" / name).read_bytes() for name in names]
    for row, data in zip(MANIFEST["revisions"], versions):
        if sha(data) != row["sha256"] or len(data) != row["bytes"]:
            raise RuntimeError("Super ii source differs from the pinned input")
    guides = git_files(args.checkout, "docs")
    corpora = {"history": dict(zip(names, versions)), "src": git_files(args.checkout, "src"),
               "docs": {name: guides[name] for name in ("AGENTS.md", "FORMAT.md", "MODULES.md")}}
    with tempfile.TemporaryDirectory(prefix="smavgs-proof-") as tmp:
        stage = Path(tmp)
        storage = {k:archive_test(binary, classic, stage, k, fs) for k, fs in corpora.items()}
        context = tool_result_test(binary, stage/"src")
        module = module_test(binary, stage)
        tiny = REPO / "compat/smavg/src/smavg/__init__.py"
        weak = archive_test(binary, classic, stage, "small", {"__init__.py": tiny.read_bytes()})
    print(json.dumps({"smavgs_version":release, "source_corpus_commit":SMAVGS, "super_ii_history_anchor":SUPER_II,
                      "readme_inputs":[{"commit":c, "bytes":len(b), "sha256":sha(b)} for c,b in zip(HISTORY,versions)],
                      "storage":storage,"tool_result_tokens":context,"discovery":module,"small_file":weak}, indent=2))


if __name__ == "__main__":
    main()
