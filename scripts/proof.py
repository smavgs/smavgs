"""Reproduce the release proof. Every byte count comes from an actual artifact."""
import argparse
import hashlib
import io
import json
import lzma
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import sys
import tarfile
import tempfile
import time
import zipfile

from fetch_demo import fetch, MANIFEST

REPO = Path(__file__).resolve().parents[1]


def compact(obj):
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode()


def estimate(text):
    count, word = 0, False
    for char in text:
        next_word = char.isalnum() or char == "_"
        count += int((next_word and not word) or (not next_word and not char.isspace()))
        word = next_word
    return count


def proof(binary, root, tmp):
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

    meta = json.loads(MANIFEST.read_text())
    paths = [e["path"] for e in meta["files"]]
    data = {}
    for item in meta["files"]:
        value = (root / item["path"]).read_bytes()
        assert hashlib.sha256(value).hexdigest() == item["sha256"]
        data[item["path"]] = value
    if sorted(paths) != sorted(p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file()):
        raise ValueError("corpus must contain exactly the pinned inputs")
    archive = tmp / "rules.smavg"
    stats = cli("pack", root, "-o", archive)
    restored = tmp / "restored"
    cli("restore", archive, "-o", restored)
    assert all((restored / p).read_bytes() == value for p, value in data.items())
    zip_path = tmp / "rules.zip"
    with zipfile.ZipFile(zip_path, "x", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for path in sorted(paths):
            z.writestr(path, data[path])
    tar_path = tmp / "rules.tar.xz"
    with tarfile.open(tar_path, "w:xz", format=tarfile.USTAR_FORMAT, preset=6) as t:
        for path in sorted(paths):
            f = tarfile.TarInfo(path)
            f.size = len(data[path])
            f.mode = 0o644
            t.addfile(f, io.BytesIO(data[path]))
    weak = tmp / "weak"
    weak.mkdir()
    (weak / "tiny.txt").write_bytes(b"one short note\n")
    small = cli("pack", weak, "-o", tmp / "tiny.smavg")

    brief = cli("brief", root, "--budget", "160")
    index = tmp / "index.json"
    cli("index", root, "-o", index)
    picked = paths[0]
    hit = cli("search", index, picked, "--limit", "1")[0]
    cli("expand", index, picked, "--root", root, "-o", tmp / "expanded")
    assert (tmp / "expanded").read_bytes() == data[picked]
    one = estimate(data[picked].decode())
    text_cost = estimate(brief["text"])
    assert text_cost == brief["estimated_brief_tokens"]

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
    disc_tokens = [estimate(compact(x).decode()) for x in (full, narrow, catalog, schema)]
    clock = []
    for _ in range(25):
        start = time.perf_counter_ns()
        command("--version")
        clock.append((time.perf_counter_ns()-start)/1e6)
    combined = {}
    for scenario, file_cost in (("all_seven_variants", brief["estimated_raw_text_tokens"]),("ordinary_one_host",one)):
        combined[scenario] = {"eager":file_cost + disc_tokens[0],
                              "context_only":text_cost+one+disc_tokens[0],
                              "compact_discovery_only":file_cost+sum(disc_tokens[1:]),
                              "both":text_cost+one+sum(disc_tokens[1:])}
    old = {}
    legacy = REPO / "compat/smavg/src"
    if (legacy / "smavg/container.py").is_file():
        sys.path.insert(0,str(legacy))
        from smavg.container import pack_container, verify_container, restore_container
        prior = tmp / "original.smavg"
        previous = pack_container(root,prior)
        assert verify_container(prior)[0]
        legacy_out = tmp / "old-restore"
        restore_container(prior, legacy_out)
        assert all((legacy_out / p).read_bytes() == b for p, b in data.items())
        old = {"bytes":prior.stat().st_size, "history_families":len(previous["families"]), "files_restored_equal":len(paths),
               "commit":"45936f7a40bdf55fa76e9806367e1ca63ca31f90"}
    return {"original_smavg":old,"corpus_commit":meta["commit"], "binary_bytes":binary.stat().st_size, "platform":platform.system()+" "+platform.release()+" "+platform.machine(),
            "storage":{"files":len(paths),"source_bytes":sum(map(len,data.values())),"smavg_bytes":stats["archive_bytes"],
                       "sha256":stats["sha256"],"zip_deflate_9_bytes":zip_path.stat().st_size,"tar_xz_6_bytes":tar_path.stat().st_size,
                       "files_restored_equal":len(paths)},
            "weak_case":{"source_bytes":small["logical_bytes"],"archive_bytes":small["archive_bytes"]},
            "context":{"all_files_est_tokens":brief["estimated_raw_text_tokens"],"brief_est_tokens":text_cost,"one_host_exact_file_est_tokens":one,
                       "file_expanded":picked,"expanded_sha256":hit["sha256"]},
            "discovery":{"workload":"Python standard math facade","callable_methods":len(names),"unit":"minified UTF-8 result bytes",
                         "full_list":costs[0],"compact_list":costs[1],"compact_catalog":costs[2],"selected_schema":costs[3],
                         "compact_total":sum(costs[1:]),"reduction_percent":round(100*(1-sum(costs[1:])/costs[0]),2)},
            "combined_est_tokens":combined, "zstd_contract":cli("measure",contract),
            "cli_version_startup_ms":{"samples":len(clock),"median":round(statistics.median(clock),3),"p95":round(sorted(clock)[23],3)}}


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bin", default="smavgs")
    p.add_argument("--corpus",type=Path)
    p.add_argument("--out",type=Path)
    args = p.parse_args()
    binary = Path(shutil.which(args.bin) or args.bin).resolve(strict=True)
    with tempfile.TemporaryDirectory() as work:
        tmp = Path(work)
        report = proof(binary, args.corpus.resolve() if args.corpus else fetch(tmp / "corpus"), tmp)
    output = json.dumps(report, indent=2, ensure_ascii=False) + "\n"
    if args.out:
        with args.out.open("x",encoding="utf-8") as f:
            f.write(output)
    print(output, end="")
