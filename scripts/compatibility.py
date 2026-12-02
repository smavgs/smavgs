"""Verify both directions against the public Smavg checkout pinned by the submodule."""
import argparse
import hashlib
from pathlib import Path
import random
import shutil
import subprocess
import sys
import tempfile
from unittest.mock import patch

REPO=Path(__file__).resolve().parents[1]


def check(binary, tmp, legacy):
    sys.path.insert(0,str(legacy/"src"))
    from smavg import container, history_pack
    source=tmp/"source"
    source.mkdir()
    group=source/"reports"
    group.mkdir()
    rng=random.Random(42)
    common=b"".join(("%016x\n"%rng.getrandbits(64)).encode() for _ in range(700))
    for i in range(15):
        (group/f"report_v{i}.txt").write_bytes(common+("revision %d\r\n"%i).encode())
    (source/"binary").write_bytes(b"\x00\xff\x80")
    def tree(root):
        return {p.relative_to(root).as_posix():hashlib.sha256(p.read_bytes()).hexdigest() for p in root.rglob("*") if p.is_file()}
    data=tree(source)
    archive=tmp/"rust.smavg"
    subprocess.run([str(binary),"pack",str(source),"--out",str(archive)],check=True,stdout=subprocess.DEVNULL)
    ok,errors=container.verify_container(archive)
    assert ok,errors
    out=tmp/"python-read-rust"
    container.restore_container(archive,out)
    assert tree(out)==data
    print("Original Python verified and restored every Rust-encoded member.")
    for v,encoder in [(2,history_pack._encode_legacy_grouped_paths),(3,history_pack._encode_grouped_paths),(4,history_pack._encode_v4_grouped_paths)]:
        def select(source_dir,grouped,min_group_size,checkpoint_interval):
            kw={"source_dir":source_dir,"grouped":grouped,"min_group_size":min_group_size}
            if v!=2:kw["checkpoint_interval"]=checkpoint_interval
            return encoder(**kw)
        path=tmp/f"python-v{v}.smavg"
        with patch.object(history_pack,"_encode_best_grouped_paths",select):
            report=container.pack_container(source,path)
        assert any(f["codec"].startswith(f"history_pack_v{v}_") for f in report["families"]),report["families"]
        restore=tmp/f"rust-read-v{v}"
        subprocess.run([str(binary),"restore",str(path),"--out",str(restore)],check=True,stdout=subprocess.DEVNULL)
        assert tree(restore)==data
        print(f"Rust restored all {len(data)} Python v{v} source files byte for byte.")


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bin",default="smavgs")
    p.add_argument("--legacy",type=Path,default=REPO/"compat/smavg")
    args=p.parse_args()
    if not (args.legacy/"src/smavg/container.py").is_file():p.error("initialize the reference with git submodule update --init compat/smavg")
    binary=Path(shutil.which(args.bin) or args.bin).resolve(strict=True)
    with tempfile.TemporaryDirectory() as t:check(binary,Path(t),args.legacy.resolve())
