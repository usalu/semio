"""🧾 Build and freeze the exact integrated fleet receipt CLI under its owned grant."""
from pathlib import Path
from hashlib import sha256
import json
import shutil
import subprocess
import sys

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
workspace=Path.cwd()
routes=generated/"routes"
pending=routes/"fleet-receipt-integrated-extra-rosters.json"
rosters=[routes/"native-fleet-test-receipt-materials.json"]
if pending.is_file():
    rosters.extend(Path(name) for name in json.loads(pending.read_bytes()))
observations={}
def digest(path):
    value=sha256()
    with Path(path).open("rb") as file:
        for chunk in iter(lambda:file.read(1<<20),b""):
            value.update(chunk)
    return value.hexdigest()
roster_bytes={path:path.read_bytes() for path in rosters}

def examine():
    for path,initial in roster_bytes.items():
        assert path.read_bytes()==initial, f"Input roster changed: {path.name}"
        source=json.loads(initial)
        expected=source.items() if isinstance(source,dict) else ((entry["path"],entry["sha256"]) for entry in source)
        result={}
        for name,wanted in expected:
            actual=digest(workspace/name)
            assert actual==wanted,(name,actual,wanted)
            result[name]=actual
        observations[str(path)]=result
examine()
lock=digest(workspace/"Cargo.lock")
for args in (["fleet-receipt-integrated-unit","test","--locked","-p","semio-framework-repo-test-file-plan","--lib","fleet_receipt"],
             ["fleet-receipt-integrated-cli","build","--locked","-p","semio-framework-repo-cli","--bin","repo"]):
    subprocess.run([sys.executable,ticket/"verify-native.py",*args],check=True)
examine()
assert digest(workspace/"Cargo.lock")==lock,"Live Cargo.lock changed during the integrated build"
source=generated/"entry/debug/repo"
subject=digest(source)
frozen=generated/"cs"/("fleet-receipt-"+subject[:12])/"repo"
frozen.parent.mkdir(parents=True,exist_ok=True)
if not frozen.exists():shutil.copy2(source,frozen)
assert digest(frozen)==subject
result={"binary":str(frozen),"sha256":subject,"bytes":frozen.stat().st_size,"lockSha256":lock,"rosterSha256":{str(path):sha256(data).hexdigest() for path,data in roster_bytes.items()},"observed":observations}
(routes/"fleet-receipt-integrated-subject.json").write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n")
print(json.dumps(result,ensure_ascii=False))
