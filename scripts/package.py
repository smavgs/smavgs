"""Build one portable Smavg and Smavgs distribution (Python 3.12+)."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
import urllib.request

REPO = Path(__file__).resolve().parents[1]
RUNTIMES = json.loads((REPO / "scripts/python-runtimes.json").read_text())


def checksum(source):
    with source.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def copy_file(source, dest):
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, dest)
    dest.chmod(0o644)


def include_crates(root, metadata):
    inventory = []
    for crate in sorted(metadata["packages"], key=lambda c: (c["name"], c["version"])):
        if crate["name"] == "smavgs":
            continue
        base = Path(crate["manifest_path"]).parent
        dest = root / "licenses/crates" / (crate["name"] + "-" + crate["version"])
        names = []
        for path in sorted(base.rglob("*")):
            if path.is_symlink() or not path.is_file():
                continue
            if path.name.lower().startswith(("license", "licence", "copying", "copyright", "notice")):
                name = path.relative_to(base)
                copy_file(path, dest / name)
                names.append(str(name))
        inventory.append({"crate": crate["name"], "version": crate["version"], "license": crate["license"],
                          "upstream": crate["repository"], "texts": names})
    (root / "licenses/crates.json").write_text(json.dumps(inventory, indent=2) + "\n")


def include_runtime(root, target, local, stage):
    pin = RUNTIMES[target]
    archive = local or stage / "standalone.tar.gz"
    if local is None:
        with urllib.request.urlopen(pin["url"], timeout=120) as response, archive.open("xb") as out:
            shutil.copyfileobj(response, out)
    if checksum(archive) != pin["sha256"]:
        raise ValueError("The Python distribution differs from the published SHA-256")
    with tarfile.open(archive) as source:
        source.extractall(root / "libexec", filter="data")
    copy_file(REPO / "scripts/python-runtimes.json", root / "licenses/python-runtimes.json")


def include_original(root):
    original = REPO / "compat/smavg"
    pin = subprocess.check_output(["git", "ls-tree", "HEAD", "compat/smavg"], cwd=REPO).split()[2]
    actual = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=original).strip()
    if pin != actual:
        raise ValueError("Initialize the original Smavg with git submodule update --init")
    sites = list((root / "libexec/python/lib").glob("python3.*/site-packages"))
    if len(sites) != 1:
        raise ValueError("Expected one bundled Python site-packages directory")
    files = subprocess.check_output(["git", "ls-tree", "-rz", "--name-only", actual], cwd=original)
    # Read immutable blobs so local edits, caches and generated plugin settings cannot enter a release.
    for item in files.decode().split("\0"):
        if not item:
            continue
        name = Path(item)
        if item.startswith("src/smavg/"):
            dest = sites[0] / name.relative_to("src")
        elif (len(name.parts) == 1 and (name.suffix == ".md" or item in ("LICENSE", "NOTICE"))
              or name.parts[0] in ("assets", "mcp", "plugin", "skills")):
            dest = root / "share/smavg" / name
        else:
            continue
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(subprocess.check_output(["git", "show", actual.decode() + ":" + item], cwd=original))
    subprocess.run(["git", "apply", "--no-index", str(REPO / "compat/portable-profiles.patch")],
                   cwd=sites[0], env={**os.environ, "GIT_CEILING_DIRECTORIES": str(sites[0].parent)}, check=True)
    for command in ("smavg", "smavg-mcp"):
        (root / command).symlink_to("smavgs")


def write_tar(root, dest):
    def normalize(entry):
        entry.uid = entry.gid = entry.mtime = 0
        entry.uname = entry.gname = ""
        return entry
    with dest.open("xb") as file, gzip.GzipFile(fileobj=file, mode="wb", filename="", mtime=0) as gz:
        with tarfile.open(fileobj=gz, mode="w|", format=tarfile.PAX_FORMAT) as tar:
            tar.add(root, arcname=root.name, filter=normalize)


def build(args):
    version = tomllib.loads((REPO / "Cargo.toml").read_text())["package"]["version"]
    metadata = (args.metadata.read_text() if args.metadata else subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1"], cwd=REPO, text=True))
    name = f"smavgs-{version}-{args.target}"
    args.out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=args.out) as tmp:
        stage = Path(tmp)
        root = stage / name
        root.mkdir()
        copy_file(args.bin, root / "smavgs")
        (root / "smavgs").chmod(0o755)
        guide = (REPO / "README.md").read_text()
        guide = guide.replace("https://raw.githubusercontent.com/smavgs/smavgs/main/assets/", "assets/")
        for folder in ("docs", "benchmarks", "examples"):
            guide = guide.replace(f"https://github.com/smavgs/smavgs/blob/main/{folder}/", folder + "/")
        for document in ("LICENSE", "NOTICE", "CODE_OF_CONDUCT.md", "CONTRIBUTING.md", "SECURITY.md"):
            guide = guide.replace("https://github.com/smavgs/smavgs/blob/main/" + document, document)
        guide = guide.replace("https://github.com/smavgs/smavgs/blob/main/runtime/SKILL.md", "share/smavgs/SKILL.md")
        (root / "README.md").write_text(guide)
        for file in ("LICENSE", "NOTICE", "CODE_OF_CONDUCT.md", "CONTRIBUTING.md", "SECURITY.md"):
            copy_file(REPO / file, root / file)
        for directory in ("licenses", "docs", "assets", "examples", "benchmarks"):
            shutil.copytree(REPO / directory, root / directory,
                            ignore=shutil.ignore_patterns("__pycache__", "*.pyc", ".DS_Store"))
        starter = root / ("First check.command" if "apple" in args.target else "first-check.sh")
        copy_file(REPO / "runtime/first-check.sh", starter)
        starter.chmod(0o755)
        copy_file(REPO / "runtime/SKILL.md", root / "share/smavgs/SKILL.md")
        copy_file(REPO / "compat/portable-profiles.patch", root / "compat/portable-profiles.patch")
        include_crates(root, json.loads(metadata))
        include_runtime(root, args.target, args.runtime, stage)
        include_original(root)
        archive = stage / (name + ".tar.gz")
        write_tar(root, archive)
        digest = checksum(archive)
        receipt = stage / (archive.name + ".sha256")
        receipt.write_text(digest + "  " + archive.name + "\n")
        os.replace(archive, args.out / archive.name)
        os.replace(receipt, args.out / receipt.name)
    print(name, digest)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", type=Path, required=True)
    parser.add_argument("--target", choices=RUNTIMES, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--metadata", type=Path, help="Output of cargo metadata --locked --format-version 1")
    parser.add_argument("--runtime", type=Path, help="Use a downloaded archive with the pinned checksum")
    build(parser.parse_args())
