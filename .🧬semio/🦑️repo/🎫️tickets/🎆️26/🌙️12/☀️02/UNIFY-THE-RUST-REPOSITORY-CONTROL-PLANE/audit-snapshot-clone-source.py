"""🎯 Audit the live Rust snapshot clone inventory owner in the three pinned target configurations."""
from pathlib import Path
from hashlib import sha256
import json
import os
import subprocess
import sys

root,ticket,generated,tool,bun=map(Path,sys.argv[1:6])
platform,target,arch=sys.argv[6:9]
out=generated/"siv"
env={**os.environ,"CARGO_HOME":str(generated/"cargo-home"),"CARGO_TARGET_DIR":str(out/"audit-target"),
     "RUSTC":str(tool/"rustc"),"RUSTC_WRAPPER":"","RUSTC_WORKSPACE_WRAPPER":""}
lock=sha256((root/"Cargo.lock").read_bytes()).hexdigest()
graph=out/(platform+"-graph.json")
cfg=out/(platform+"-cfg.json")
def capture(args):
    return subprocess.run(args,cwd=root,env=env,stdout=subprocess.PIPE,timeout=60,check=True).stdout
units=capture([tool/"cargo","-Z","unstable-options","build","--unit-graph","--locked","--offline",
               "--release","--target",target,"-p","semio-framework-repo-source-inventory"])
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
env["SEMIO_NATIVE_SOURCE_AUDIT_PACKAGES"]="semio-framework-repo-source-inventory"
env["SEMIO_NATIVE_SOURCE_AUDIT_INVENTORY"]="semio-framework-repo-source-inventory"
audit=capture([bun,ticket/"audit-native-source-envelope.mjs",graph,root,platform,arch,"--project-ui",cfg])
(out/(platform+"-audit.json")).write_bytes(audit)
data=json.loads(audit)
rows=[row for row in data if row["name"]=="semio_framework_repo_source_inventory"]
assert len(rows)==1 and not rows[0]["excess"] and not rows[0]["missingGenerated"],rows
assert any("🪟️copy/🦀️.rs" in file["path"] or "clone" in file["path"] for file in rows[0]["inventory"]),rows
assert sha256((root/"Cargo.lock").read_bytes()).hexdigest()==lock
print(json.dumps({"platform":platform,"observed":rows[0]["observed"],"limits":rows[0]["limits"],"lock":lock}))
