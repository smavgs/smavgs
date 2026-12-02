"""Fetch and SHA-256-verify the pinned public Graftcode files into a new folder."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import tempfile
import urllib.request
from urllib.parse import quote

MANIFEST = Path(__file__).resolve().parents[1] / "examples/graftcode/corpus.json"


def fetch(destination):
    meta = json.loads(MANIFEST.read_text(encoding="utf-8"))
    destination = Path(destination)
    destination.mkdir(parents=True, exist_ok=False)
    for entry in meta["files"]:
        path = entry["path"]
        if Path(path).is_absolute() or ".." in Path(path).parts:
            raise ValueError("invalid corpus path")
        url = "https://raw.githubusercontent.com/{}/{}/{}".format(meta["repo"], meta["commit"], quote(path))
        with urllib.request.urlopen(url, timeout=30) as response:
            data = response.read(entry["bytes"] + 1)
        if len(data) != entry["bytes"] or sha256(data).hexdigest() != entry["sha256"]:
            raise ValueError("upstream digest mismatch: " + path)
        target = destination / path
        target.parent.mkdir(parents=True, exist_ok=True)
        with target.open("xb") as output:
            output.write(data)
    return destination


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    print(fetch(args.destination))
