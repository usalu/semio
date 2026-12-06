"""🧾 Tests and freezes the exact native pinned-catalogue CLI once under its managed grant."""
from hashlib import sha256
from pathlib import Path
import json
import shutil
import subprocess
import sys

T=Path(__file__).parent
G=T/"🗑️generated"
root=Path.cwd()
route=G/"routes"
roster=route/"native-pinned-catalogue-materials.json"
expected=roster.read_bytes()
paths=json.loads(expected)

def digest(path):
    """🔒️ Fingerprints an exact release input or immutable subject."""
    h=sha256()
    with path.open("rb") as stream:
        for part in iter(lambda:stream.read(1<<20),b""):
            h.update(part)
    return h.hexdigest()

def verify():
    """📋️ Verifies the immutable input roster against live physical files."""
    assert roster.read_bytes()==expected
    for path,reason in paths.items():
        found=digest(root/path)
        assert found==reason,(path,found,reason)

lock=digest(root/"Cargo.lock")
verify()
for tag,command in (("records",["test","--locked","-p","semio-framework-repo-graph-snapshot-records","--lib"]),
                    ("reader",["test","--locked","-p","semio-framework-repo-graph-generation-reader","--lib","ingress"]),
                    ("cli",["build","--locked","-p","semio-framework-repo-cli","--bin","repo"])):
    subprocess.run([sys.executable,T/"verify-native.py","pinned-catalogue-"+tag,*command],check=True)
verify()
assert digest(root/"Cargo.lock")==lock
built=G/"entry/debug/repo"
sha=digest(built)
frozen=G/"cs"/("pinned-catalogue-"+sha[:12])/"repo"
frozen.parent.mkdir(parents=True,exist_ok=True)
if not frozen.exists():
    shutil.copy2(built,frozen)
assert digest(frozen)==sha
report={"binary":str(frozen),"sha256":sha,"lockSha256":lock,"rosterSha256":sha256(expected).hexdigest(),"materials":paths}
(route/"native-pinned-catalogue-subject.json").write_text(json.dumps(report,ensure_ascii=False,indent=2)+"\n")
print(json.dumps(report,ensure_ascii=False))
