"""🎯 Audit the live Rust pinned project owners in the three pinned target configurations."""
from pathlib import Path
from hashlib import sha256
import json
import os
import subprocess
import sys

root,ticket,generated,tool,bun=map(Path,sys.argv[1:6])
platform,target,arch=sys.argv[6:9]
cli_output=Path(sys.argv[9]) if len(sys.argv)>9 else None
out=generated/os.environ.get("SEMIO_QUALIFICATION_RUST_REPORT","ppa-cli" if cli_output else "ppa")
out.mkdir(exist_ok=True)
env={**os.environ,"CARGO_HOME":str(generated/"cargo-home"),"CARGO_TARGET_DIR":str(out/"audit-target"),
     "RUSTC":str(tool/"rustc"),"RUSTC_WRAPPER":"","RUSTC_WORKSPACE_WRAPPER":""}
lock=sha256((root/"Cargo.lock").read_bytes()).hexdigest()
graph=out/(platform+"-graph.json")
cfg=out/(platform+"-cfg.json")
def capture(args):
    return subprocess.run(args,cwd=root,env=env,stdout=subprocess.PIPE,timeout=60,check=True).stdout
package="semio-framework-repo-cli" if cli_output else "semio-framework-repo-library-build-graph"
units=capture([tool/"cargo","-Z","unstable-options","build","--unit-graph","--locked","--offline",
               "--release","--target",target,"-p",package])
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
if cli_output:
    owners=(*owners,package,"semio-framework-repo-build-query-catalogues","semio-framework-repo-build-catalogue")
    if requested:=os.environ.get("SEMIO_QUALIFICATION_RUST_OWNERS"):
        owners=(*requested.split(","),package)
    generated_map=out/"generated-map.json"
    generated_map.write_text(json.dumps({package:str(cli_output)}))
env["SEMIO_NATIVE_SOURCE_AUDIT_PACKAGES"]=",".join(owners)
env["SEMIO_NATIVE_SOURCE_AUDIT_INVENTORY"]=",".join(owners)
audit=capture([bun,ticket/"audit-native-source-envelope.mjs",graph,root,platform,arch,"--project-ui",cfg,*([generated_map] if cli_output else [])])
(out/(platform+"-audit.json")).write_bytes(audit)
data=json.loads(audit)
rows=[row for row in data if ((row["packageName"] in owners and row["kind"] in {"binary","library"}) if cli_output
      else row["name"] in {name.replace("-","_") for name in owners})]
expected={(name,"library") for name in owners}
if cli_output: expected.add((package,"binary"))
assert {(row["packageName"],row["kind"]) for row in rows}==expected and all(not row["excess"] and not row["missingGenerated"] for row in rows),[{key:row.get(key) for key in ("name","kind","observed","limits","excess","missingGenerated")} for row in rows]
assert sha256((root/"Cargo.lock").read_bytes()).hexdigest()==lock
print(json.dumps({"platform":platform,"packages":{(row["name"]+":"+row["kind"] if cli_output else row["name"]):{"observed":row["observed"],"limits":row["limits"]} for row in rows},"lock":lock}))
