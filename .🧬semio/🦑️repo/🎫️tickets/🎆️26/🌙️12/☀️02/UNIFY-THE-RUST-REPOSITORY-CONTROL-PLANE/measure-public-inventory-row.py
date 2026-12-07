"""📋 Measure only public row projection and serialization against an exact CLI inventory."""
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
profile = generated / "entry/debug"
fingerprints = profile / ".fingerprint"
actor = Path(sys.argv[1]).resolve(strict=True)
subject = subprocess.check_output([actor, "--repo", str(Path.cwd()), "--lang=en", "tools", "list", "--json"], timeout=45)
assert len(json.loads(subject))==36
def library(package,crate,witness):
    for stamp in fingerprints.glob(package+"-*/lib-"+crate):
        if stamp.read_text()==witness.to_bytes(8,"little").hex():
            lib=profile/"deps"/("lib"+crate+"-"+stamp.parent.name.rsplit("-",1)[1]+".rlib")
            if lib.exists():return lib
    raise RuntimeError(f"No matching {crate} rlib")
with tempfile.TemporaryDirectory(dir=generated,prefix="row-bytes-") as tmp:
    output=Path(tmp)/"measure"
    fingerprint=max(fingerprints.glob("semio-framework-repo-cli-*/lib-semio_framework_repo_cli.json"),key=lambda p:p.stat().st_mtime)
    require={row[1]:row[3] for row in json.loads(fingerprint.read_text())["deps"]}
    argv=[shutil.which("rustc"),"--edition=2024",ticket/"measure-public-inventory-row.rs","-L","dependency="+str(profile/"deps"),"-o",output]
    for package,crate in [("serde","serde"),("serde_json","serde_json"),("semio-framework-tool-registry","semio_framework_tool_registry")]:
        argv.extend(["--extern",crate+"="+str(library(package,crate,require[crate]))])
    subprocess.run(argv,check=True)
    result=subprocess.check_output([output],input=subject).decode().splitlines()
    old,new=([int(v) for v in row.split()[1:]] for row in result)
    assert new[0]<old[0] and new[1]==old[1]==len(subject),result
    import hashlib
    receipt=dict(commandBinary=hashlib.sha256(actor.read_bytes()).hexdigest(),rows=len(json.loads(subject)),outputBytes=new[1],
        jsonSha256=hashlib.sha256(subject).hexdigest(),allocatedBefore=old[0],allocatedAfter=new[0])
    (generated/"routes/borrowed-json-projection.json").write_text(json.dumps(receipt,indent=2))
    print(receipt)
