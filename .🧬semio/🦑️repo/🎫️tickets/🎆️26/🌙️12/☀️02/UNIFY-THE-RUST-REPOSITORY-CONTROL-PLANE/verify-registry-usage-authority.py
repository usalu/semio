"""📖 Compile and exercise the registry owner using its matched Cargo dependency frame."""
import json
import os
import subprocess
import sys
from pathlib import Path

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
deps=generated/"entry/debug/deps"
marks=deps.parent/".fingerprint"
owner=Path.cwd()/"🧰️framework/🔨️modules/🏃️process/🧰️tools/📖️registry"
crate="semio_framework_tool_registry"
library="--library" in sys.argv
suffix="04a534ff52ca0d21" if library or "--resolve-tests" in sys.argv else "d9b0681db7afcda4"
unit=json.loads((marks/("semio-framework-tool-registry-"+suffix)/("lib-"+crate+".json")).read_bytes())
args=["repo","--lang=en","tools","exec","--light","rustc","--","--edition=2021","--crate-name",crate,"-C","debuginfo=0","-L","dependency="+str(deps)]
if "--native-fallback" in sys.argv:
    compiler=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
    args=[compiler,*args[7:]]
for feature in json.loads(unit["features"]):args+=["--cfg",f'feature="{feature}"']
for _,name,_,fingerprint in unit["deps"]:
    token=fingerprint.to_bytes(8,"little").hex()
    for artifact in deps.glob(f"lib{name}-*.rlib"):
        key=artifact.stem.rsplit("-",1)[-1]
        marker=next(marks.glob(f"*-{key}/lib-{name}"),None)
        if marker and marker.read_text()==token:break
    else:raise ValueError(name)
    args+=["--extern",name+"="+str(artifact)]
output=generated/"registry-usage-proof"
output.mkdir(exist_ok=True)
binary=output/("lib"+crate+".rlib" if library else "resolve-laws" if "--resolve-tests" in sys.argv else "laws")
args+=(["--crate-type=rlib"] if library else ["--test"])+[str(owner/"🦀️.rs"),"-o",str(binary)]
env=dict(os.environ,CARGO_MANIFEST_DIR=str(owner/"📦️packages/🦀️rust"))
subprocess.run(args,check=True,env=env)
if not library:subprocess.run([binary,"--test-threads=1"],check=True,env=env)
