"""🎯 Audit the live Rust pinned catalogue owners in the three pinned target configurations."""
from pathlib import Path
from hashlib import sha256
import json
import os
import subprocess
import sys

root,ticket,generated,tool,bun=map(Path,sys.argv[1:6])
platform,target,arch=sys.argv[6:9]
out=generated/"pca"
env={**os.environ,"CARGO_HOME":str(generated/"cargo-home"),"CARGO_TARGET_DIR":str(out/"audit-target"),
     "RUSTC":str(tool/"rustc"),"RUSTC_WRAPPER":"","RUSTC_WORKSPACE_WRAPPER":""}
lock=sha256((root/"Cargo.lock").read_bytes()).hexdigest()
graph=out/(platform+"-graph.json")
cfg=out/(platform+"-cfg.json")
def capture(args):
    return subprocess.run(args,cwd=root,env=env,stdout=subprocess.PIPE,timeout=60,check=True).stdout
units=capture([tool/"cargo","-Z","unstable-options","build","--unit-graph","--locked","--offline",
               "--release","--target",target,"-p","semio-framework-repo-library-build-graph"])
graph.write_bytes(units)
compiler={}
for index,unit in enumerate(json.loads(units)["units"]):
    if not unit["pkg_id"].startswith("path+file:"): continue
    a=["--edition="+unit["target"]["edition"]]
    for key in ("opt_level","panic","debuginfo","codegen_units","debug_assertions","overflow_checks"):
        value=unit["profile"][key]
        if value is not None:a+=["-C"+key.replace("_","-")+"="+str(value).lower()]
    triple="aarch64-apple-darwin" if unit["platform"] is None or unit["mode"]=="run-custom-build" else target
    compiler[index]=capture([tool/"rustc","--print","cfg","--target",triple,*a]).decode().splitlines()
cfg.write_text(json.dumps(compiler))
assert sha256((root/"Cargo.lock").read_bytes()).hexdigest()==lock
owners=("semio-framework-repo-graph-snapshot-records","semio-framework-repo-graph-generation-reader","semio-framework-repo-library-build-graph")
env["SEMIO_NATIVE_SOURCE_AUDIT_PACKAGES"]=",".join(owners)
env["SEMIO_NATIVE_SOURCE_AUDIT_INVENTORY"]=",".join(owners)
audit=capture([bun,ticket/"audit-native-source-envelope.mjs",graph,root,platform,arch,"--project-ui",cfg])
(out/(platform+"-audit.json")).write_bytes(audit)
data=json.loads(audit)
rows=[row for row in data if row["name"] in {name.replace("-","_") for name in owners}]
assert len(rows)==len(owners) and all(not row["excess"] and not row["missingGenerated"] for row in rows),rows
assert sha256((root/"Cargo.lock").read_bytes()).hexdigest()==lock
print(json.dumps({"platform":platform,"packages":{row["name"]:{"observed":row["observed"],"limits":row["limits"]} for row in rows},"lock":lock}))
