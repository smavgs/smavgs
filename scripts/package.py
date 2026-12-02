"""Make a redistributable release tarball with upstream license texts."""
import argparse
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile

REPO=Path(__file__).resolve().parents[1]


def build(binary,target,out,metadata):
    crates=json.loads(metadata)["packages"]
    members={"smavgs":binary.read_bytes()}
    for name in ("README.md","LICENSE","NOTICE"):
        members[name]=(REPO/name).read_bytes()
    for p in sorted((REPO/"licenses").glob("*.txt")):
        members["licenses/"+p.name]=p.read_bytes()
    inventory=[]
    for c in sorted(crates,key=lambda p:(p["name"],p["version"])):
        if c["name"]=="smavgs":continue
        base=Path(c["manifest_path"]).parent
        relative=f'licenses/crates/{c["name"]}-{c["version"]}'
        names=[]
        for p in sorted(base.rglob("*")):
            if not p.is_file() or p.is_symlink():
                continue
            if p.name.lower().split(".")[0].startswith(("license","licence","copying","copyright","notice")):
                name=p.relative_to(base).as_posix()
                raw=p.read_bytes()
                if len(raw)>1500000:continue
                members[relative+"/"+name]=raw
                names.append(name)
        inventory.append({"crate":c["name"],"version":c["version"],"license":c["license"],"upstream":c["repository"],"texts":names})
    members["licenses/crates.json"]=(json.dumps(inventory,indent=2)+"\n").encode()
    root=f"smavgs-0.1.0-{target}"
    out.mkdir(parents=True,exist_ok=True)
    dest=out/(root+".tar.gz")
    with dest.open("xb") as file,gzip.GzipFile(fileobj=file,mode="wb",filename="",mtime=0) as gz,tarfile.open(fileobj=gz,mode="w|",format=tarfile.PAX_FORMAT) as tar:
        for name,b in sorted(members.items()):
            f=tarfile.TarInfo(root+"/"+name)
            f.mode=0o755 if name=="smavgs" else 0o644
            f.size=len(b)
            tar.addfile(f,io.BytesIO(b))
    digest=hashlib.sha256(dest.read_bytes()).hexdigest()
    with (out/(dest.name+".sha256")).open("x") as f:
        f.write(digest+"  "+dest.name+"\n")
    print(dest.name,dest.stat().st_size,digest)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bin",type=Path,required=True)
    p.add_argument("--target",required=True)
    p.add_argument("--out",type=Path,required=True)
    p.add_argument("--metadata",type=Path,help="Output of cargo metadata --locked --format-version 1")
    args=p.parse_args()
    data=args.metadata.read_text() if args.metadata else subprocess.check_output(["cargo","metadata","--locked","--format-version","1"],cwd=REPO,text=True)
    build(args.bin,args.target,args.out,data)
