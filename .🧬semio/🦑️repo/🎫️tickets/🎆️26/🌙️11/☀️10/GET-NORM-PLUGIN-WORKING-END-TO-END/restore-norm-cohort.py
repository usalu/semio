"""🧊 Materialize the exact Rust crate versions imported by the retained EN 1996 compiler metadata."""
import json
import os
from pathlib import Path
import shutil
import sys

build=Path(sys.argv[1]).resolve()
root=Path(__file__).resolve().parent
out=root/"🗑️generated/frozen"
out.mkdir(exist_ok=True)
cache=Path(os.environ.get("SEMIO_CAS_ROOT",Path.home()/".cache/semio/cas"))/"v1/o"
def blob(sha):return cache/sha[:2]/sha[2:]
anchor=next((build/"semio-s-artifact-norm-en1996-editor").glob("*/out/*.rmeta.semio-deps"))
needed=dict(json.loads(anchor.read_text())["dependencies"])
artifacts={}
for p in build.glob("*/*/out/*.rmeta.semio-deps"):
    base=p.name.removeprefix("lib").removesuffix(".rmeta.semio-deps")
    if needed.get(base)==json.loads(p.read_text())["svh"]:
        artifacts[base]=p
unresolved={base:r for base,r in needed.items() if base not in artifacts and any(build.glob("*/"+base.rsplit("-",1)[-1]+"/out"))}
bycrate={base.rsplit("-",1)[0] for base in unresolved}
matched=set()
for p in build.parents[3].glob("e/*/*/*.json"):
    v=json.loads(p.read_text())
    if v["crate"] not in bycrate:continue
    outputs=v["outputs"]
    deps=next((blob(row["sha256"]) for row in outputs if row["name"].endswith(".rmeta.semio-deps")),None)
    if not deps or not deps.is_file():continue
    svh=json.loads(deps.read_text())["svh"]
    for base in unresolved:
        if base in matched or base.rsplit("-",1)[0]!=v["crate"] or unresolved[base]!=svh:continue
        libs=[row for row in outputs if row['name'].endswith(('.rmeta','.rlib'))]
        if not any(row['name'].endswith('.rlib') for row in libs) or not all(blob(row['sha256']).is_file() for row in libs):continue
        for row in libs:
            dest=out/("lib"+base+Path(row['name']).suffix)
            if not dest.exists():
                origin=blob(row['sha256'])
                try:os.link(origin,dest)
                except OSError:shutil.copyfile(origin,dest)
        matched.add(base)
print("required mismatches",len(unresolved),"restored",len(matched),"remaining",sorted(set(unresolved)-matched),flush=True)
