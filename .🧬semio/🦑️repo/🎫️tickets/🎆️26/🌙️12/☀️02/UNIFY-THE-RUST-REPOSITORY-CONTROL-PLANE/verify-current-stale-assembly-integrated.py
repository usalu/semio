"""🧾 Tests and freezes the exact native current-stale-assembly CLI once under its managed grant."""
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
roster=route/"native-current-stale-assembly-materials.json"
expected=roster.read_bytes()
paths=json.loads(expected)
disk_roster=route/"native-apfs-space-materials.json"
disk_expected=disk_roster.read_bytes()
disk_paths=json.loads(disk_expected)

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
    assert disk_roster.read_bytes()==disk_expected
    for path,reason in (paths | disk_paths).items():
        found=digest(root/path)
        assert found==reason,(path,found,reason)

lock=digest(root/"Cargo.lock")
verify()
for tag,command in (("reader",["test","--locked","-p","semio-framework-repo-graph-generation-reader","--lib","current_assembly"]),
                    ("cli",["build","--locked","-p","semio-framework-repo-cli","--bin","repo"])):
    subprocess.run([sys.executable,T/"verify-native.py","current-stale-assembly-"+tag,*command],check=True)
verify()
assert digest(root/"Cargo.lock")==lock
built=G/"entry/debug/repo"
sha=digest(built)
frozen=G/"cs"/("current-stale-assembly-"+sha[:12])/"repo"
frozen.parent.mkdir(parents=True,exist_ok=True)
if not frozen.exists():
    shutil.copy2(built,frozen)
assert digest(frozen)==sha
report={"binary":str(frozen),"sha256":sha,"lockSha256":lock,"rosterSha256":sha256(expected).hexdigest(),"materials":paths,
        "apfsRosterSha256":sha256(disk_expected).hexdigest(),"apfsMaterials":disk_paths}
(route/"native-current-stale-assembly-subject.json").write_text(json.dumps(report,ensure_ascii=False,indent=2)+"\n")
print(json.dumps(report,ensure_ascii=False))
