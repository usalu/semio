"""🧾 Tests and freezes the exact native pinned-project CLI once under its managed grant."""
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
roster=route/"native-pinned-project-materials.json"
expected=roster.read_bytes()
paths=json.loads(expected)
stage_roster=route/"stage-lock-isolated-stream-materials.json"
stage_expected=stage_roster.read_bytes()
stage_paths=json.loads(stage_expected)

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
    assert stage_roster.read_bytes()==stage_expected
    for path,reason in (paths | stage_paths).items():
        found=digest(root/path)
        assert found==reason,(path,found,reason)

lock=digest(root/"Cargo.lock")
verify()
for tag,command in (("records",["test","--locked","-p","semio-framework-repo-graph-snapshot-records","--lib"]),
                    ("reader",["test","--locked","-p","semio-framework-repo-graph-generation-reader","--lib","ingress"]),
                    ("cli",["build","--locked","-p","semio-framework-repo-cli","--bin","repo"])):
    subprocess.run([sys.executable,T/"verify-native.py","pinned-project-"+tag,*command],check=True)
verify()
assert digest(root/"Cargo.lock")==lock
built=G/"entry/debug/repo"
sha=digest(built)
frozen=G/"cs"/("pinned-project-"+sha[:12])/"repo"
frozen.parent.mkdir(parents=True,exist_ok=True)
if not frozen.exists():
    shutil.copy2(built,frozen)
assert digest(frozen)==sha
report={"binary":str(frozen),"sha256":sha,"lockSha256":lock,"rosterSha256":sha256(expected).hexdigest(),"materials":paths,
        "stageRosterSha256":sha256(stage_expected).hexdigest(),"stageMaterials":stage_paths}
(route/"native-pinned-project-subject.json").write_text(json.dumps(report,ensure_ascii=False,indent=2)+"\n")
print(json.dumps(report,ensure_ascii=False),flush=True)
subprocess.run([sys.executable,T/"verify-native.py","stage-live-stderr","test","--locked","-p","semio-framework-repo-cli","--lib",
    "diagnostics_arrive_before_the_child_finishes_and_respect_capture_bounds"],check=True)
