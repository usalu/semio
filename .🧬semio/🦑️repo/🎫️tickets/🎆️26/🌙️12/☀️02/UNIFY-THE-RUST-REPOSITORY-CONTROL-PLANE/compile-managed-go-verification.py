"""🐹 Link the real tool report module with the current exact Cargo dependency frame."""
from pathlib import Path
import json
import subprocess
import sys

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
dependencies=generated/"entry/debug/deps"
fingerprints=dependencies.parent/".fingerprint"
workspace=Path.cwd()
modules=next(workspace.glob("🧰*/🛍*/🦑*/🔨*"))
source=modules/"📚️library/🏗️build/🧰️tool-setup/📋️report/🦀️.rs"
metadata=sorted(fingerprints.glob("semio-framework-repo-tool-report-*/lib-semio_framework_repo_tool_report.json"),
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
launcher=generated/"managed-go-report-main.rs"
launcher.write_text("#[path="+json.dumps(str(source),ensure_ascii=False)+"]\nmod report;\n"
                    "fn main(){std::process::exit(report::try_run(&std::env::args_os().skip(1).collect::<Vec<_>>()).unwrap_or(2));}\n")
subprocess.run([sys.argv[1],"--edition=2021",str(launcher),"-C","debuginfo=0","-L","dependency="+str(dependencies),
                *options,"-o",str(generated/"managed-go-report")],check=True)
