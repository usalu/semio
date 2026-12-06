"""🏗️ Link the real fleet test receipt actor using its exact Cargo dependency owners."""
from pathlib import Path
import json
import subprocess
import sys

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
dependencies=generated/"entry/debug/deps"
fingerprints=dependencies.parent/".fingerprint"
compiler,source,output=map(Path,sys.argv[1:4])
metadata=sorted(fingerprints.glob("semio-framework-repo-test-file-plan-*/lib-semio_framework_repo_test_file_plan.json"),
                key=lambda path:path.stat().st_mtime,reverse=True)[0]
known={}
for marker in fingerprints.glob("*/lib-*"):
    if not marker.suffix and marker.is_file():
        known[(marker.name.removeprefix("lib-"),marker.read_text())]=marker.parent.name.rsplit("-",1)[-1]
options=[]
for _,name,_,fingerprint in json.loads(metadata.read_bytes())["deps"]:
    code=known[(name,fingerprint.to_bytes(8,"little").hex())]
    path=dependencies/f"lib{name}-{code}.rlib"
    assert path.is_file(),path
    options.extend(("--extern",f"{name}={path}"))
launcher=output.with_suffix(".rs")
launcher.write_text("#[path="+json.dumps(str(source),ensure_ascii=False)+"]\nmod placement;\n"
                    "fn main(){std::process::exit(placement::try_run(&std::env::args_os().skip(1).collect::<Vec<_>>()).unwrap_or(2));}\n")
args=[str(compiler),"--edition=2021",str(launcher),"-C","debuginfo=0","-L","dependency="+str(dependencies),*options]
subprocess.run(args+["-o",str(output)],check=True)
if len(sys.argv)>4 and sys.argv[4]=="test":
    test=output.with_name(output.name+"-test")
    subprocess.run(args+["--test","-o",str(test)],check=True)
    subprocess.run([test,"--nocapture"],check=True)
