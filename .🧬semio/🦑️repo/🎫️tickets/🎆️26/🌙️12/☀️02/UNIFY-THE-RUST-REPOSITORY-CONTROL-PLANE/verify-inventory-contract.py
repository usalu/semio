"""Compile the production tool registry reader with its maintained neutral mutation suite."""
from pathlib import Path
import subprocess
t=Path(__file__).resolve().parent
g=t/"🗑️generated"
deps=g/"optimized/release/deps"
src=next(Path.cwd().glob("🧰️framework/🔨️modules/*process/*tools/*registry/🦀️.rs"))
target=g/"registry-contract"
args=["rustc","--edition=2021","--test",src,"--crate-name","registry_contract","-L","dependency="+str(deps),"-o",target]
for name in ["semio_framework_schema_validator","serde_json"]:
    lib=max(deps.glob("lib"+name+"-*.rlib"),key=lambda path:path.stat().st_mtime_ns)
    args+=["--extern",name+"="+str(lib)]
subprocess.run(args,check=True)
subprocess.run([target],check=True)
