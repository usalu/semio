"""🔏 Bind the native admitted tools check to one scoped CLI build."""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess
import sys

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
root=next(parent for parent in ticket.parents if (parent/"Cargo.toml").is_file())
chosen=(ticket/"native-admitted-tool-capture-materials.txt").read_text().splitlines()
actor=generated/"entry/debug/repo"

def digest(path):
    value=hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda:stream.read(1024*1024),b""):
            value.update(chunk)
    return value.hexdigest()

def materials():
    return {path:digest(root/path) for path in chosen}

def cargo(label,args):
    command=[sys.executable,ticket/"verify-native.py",label,*args]
    subprocess.run(command,cwd=root,check=True)

before=materials()
cargo("admitted-tool-capture",["build","--locked","-p","semio-framework-repo-cli","--bin","repo"])
sha=digest(actor)
frozen=generated/"cs"/("admitted-tool-capture-"+sha[:12])/"repo"
frozen.parent.mkdir(parents=True,exist_ok=True)
if not frozen.exists() and subprocess.run(["/bin/cp","-p","-c",actor,frozen]).returncode:
    shutil.copy2(actor,frozen)
assert digest(frozen)==sha and before==materials()
receipt={"binary":str(frozen),"sha256":sha,"materials":before}
(generated/"routes/native-admitted-tool-capture-actor.json").write_text(json.dumps(receipt,ensure_ascii=False,indent=2)+"\n")
print(json.dumps({"binary":str(frozen),"sha256":sha}),flush=True)
cargo("admitted-tool-capture-laws",["test","--locked","-p","semio-framework-repo-cli","--lib","tools::exec::tests"])
cargo("admitted-tool-capture-scope",["test","--locked","-p","semio-framework-capacity-run-child","--lib"])
cargo("admitted-tool-capture-projection",["test","--locked","-p","semio-framework-repo-library-build-unit-exec","--lib","tool_capture"])
assert digest(frozen)==sha and before==materials()
