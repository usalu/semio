"""🎛️ Build the dashboard with both indexed lookups, freeze it and qualify its real keyboard routes."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket/"🗑️generated"
routes = generated/"routes"
root = next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream,"sha256").hexdigest()
expected = {}
for material in ("dashboard-worker-intent-materials.json","dashboard-project-index-materials.json"):
    expected.update(json.loads((routes/material).read_bytes()))
family = "dashboard-project-index"
if sys.argv[1:]==["publication"]:
    family = "dashboard-publication"
    expected.update(json.loads((routes/"dashboard-publication-materials.json").read_bytes()))
def check():
    for path,sha in expected.items():
        assert digest(root/path)==sha,path
check()
subprocess.run([sys.executable,ticket/"verify-native.py",family+"-binary","build","--locked","-p","semio-framework-repo-dashboard","--bin","semio"],check=True)
original = generated/"entry/debug/semio"
sha = digest(original)
directory = generated/"cs"/(family+"-"+sha[:12])
directory.mkdir(exist_ok=True)
target = directory/"semio"
with tempfile.NamedTemporaryFile(dir=directory,delete=False) as out:
    staged = Path(out.name)
    try:
        with original.open("rb") as stream: shutil.copyfileobj(stream,out)
        out.flush()
        shutil.copymode(original,staged)
        assert digest(staged)==sha
        check()
        if target.exists(): assert digest(target)==sha
        else: os.link(staged,target)
    finally:
        staged.unlink(missing_ok=True)
manifest = routes/(family+"-integrated-subjects.json")
manifest.write_text(json.dumps({"semio":{"path":str(target),"sha256":sha},"materials":expected},ensure_ascii=False,indent=2))
source = "e8bcdda6eb91c42d1ae8201b68d1cd6bbbb6899ff44ea0644913d5b1e895f669"
candidate = Path((routes/("fleet-release-"+source[:12]+"-macos-qualification.log")).read_text().splitlines()[0])
for language,workload in [("de","fleet"),("en","tools")]:
    subprocess.run([sys.executable,ticket/"verify-dashboard-tracked-command.py",language,candidate,source],env=dict(os.environ,SEMIO_PROOF_DASHBOARD_SUBJECTS=str(manifest),SEMIO_PROOF_DASHBOARD_WORKLOAD=workload),check=True)
print(sha)
