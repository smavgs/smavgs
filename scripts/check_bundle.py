"""Run the published commands from a relocated archive with no Python on PATH."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile


def digest(file):
    with file.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def files(folder):
    return {file.relative_to(folder): digest(file) for file in folder.rglob("*") if file.is_file()}


def check(archive, stage, original_tests=None):
    expected, filename = Path(str(archive) + ".sha256").read_text().split()
    assert archive.name == filename and digest(archive) == expected
    with tarfile.open(archive) as package:
        package.extractall(stage, filter="data")
    kit = stage / "My portable Smavg"
    (stage / archive.name.removesuffix(".tar.gz")).rename(kit)
    home = stage / "clean home"
    home.mkdir()
    env = {"PATH": str(stage / "empty-path"), "HOME": str(home), "LANG": "C", "LC_ALL": "C"}
    def run(command, *args, data=None):
        return subprocess.check_output([kit / command, *map(str, args)], cwd=home, env=env, text=True, input=data)
    def native(*args):
        return json.loads(run("smavgs", *args))
    assert "smavgs 0.2.0" == run("smavgs", "--version").strip()
    assert "work" in run("smavg", "--help")
    assert run("smavg", "--help") == run("smavgs", "classic", "--help")
    credits = run("smavgs", "credits")
    assert "superii.site" in credits and "Created by Avi" in credits and "https://x.com/XTeamPal" in credits
    for name in ("LICENSE", "NOTICE", "CODE_OF_CONDUCT.md", "CONTRIBUTING.md", "SECURITY.md"):
        assert (kit / name).is_file()
    sample = kit / "examples/smavg-history"
    inputs = files(sample)
    assert len(inputs) == 4 and sum(p.stat().st_size for p in sample.iterdir()) == 32341
    assert "4 regular files restored byte for byte" in run("smavgs", "try")
    tiny = home / "tiny notes"
    tiny.mkdir()
    (tiny / "note.txt").write_bytes(b"my note\n")
    assert "larger" in run("smavgs", "try", tiny)
    for writer, reader in (("smavgs", "smavg"), ("smavg", "smavgs")):
        packed, restored = home / (writer + ".smavg"), home / (reader + "-restored")
        run(writer, "pack", sample, "--out", packed)
        run(reader, "verify", packed)
        run(reader, "restore", packed, *(["--out"] if reader == "smavgs" else []), restored)
        assert files(restored) == inputs
    index, copy = home / "index.json", home / "exact.md"
    native("index", sample, "--out", index)
    hit = native("search", index, "01-", "--limit", 1)[0]
    native("expand", index, hit["path"], "--root", sample, "--out", copy)
    assert hit["sha256"] == digest(copy) == digest(sample / hit["path"])
    contract = home / "contract.json"
    native("expose", kit / "examples/energy.py", "--root", kit / "examples", "--only", "Energy.bill_for", "--out", contract)
    assert native("call", contract, "Energy.bill_for", "--root", kit / "examples", "--args", '{"kwh":250}') == {"kwh":250.0, "total":60.0}
    for command, args, tool in (("smavgs", ["mcp", "--root", str(sample)], "smavgs_brief"),
                                ("smavg-mcp", [], "smavg_workflows")):
        messages = [{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"bundle-check","version":"1"}}},
                    {"jsonrpc":"2.0","method":"notifications/initialized"},
                    {"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}},
                    {"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":tool,"arguments":{}}}]
        wire = "".join(json.dumps(message) + "\n" for message in messages)
        replies = {row["id"]:row["result"] for row in map(json.loads, run(command, *args, data=wire).splitlines())}
        assert "serverInfo" in replies[1] and tool in [t["name"] for t in replies[2]["tools"]]
        assert not replies[3].get("isError") and replies[3]["content"]
    starter = kit / ("First check.command" if "apple" in archive.name else "first-check.sh")
    assert "4 regular files restored byte for byte" in subprocess.check_output(
        [starter], cwd=home, env={**env, "PATH":os.defpath}, stdin=subprocess.DEVNULL, text=True)
    if original_tests:
        subprocess.run([kit / "libexec/python/bin/python3", "-I", "-B", "-m", "unittest", "discover",
                        "-s", original_tests.resolve()], cwd=home, env={**env, "PATH":os.defpath}, check=True)
    print("SHA-256 verified. Both CLIs and both MCP servers ran from a moved package with no system Python on PATH.")
    print("Both archive directions restored all 4 real files. Exact expansion and the bundled typed receiver passed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--original-tests", type=Path, help="run the pinned original Smavg test suite with the bundled interpreter")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        check(args.archive.resolve(), Path(tmp), args.original_tests)
