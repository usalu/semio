"""🔗 Test and freeze one shared dashboard and CLI integration."""
from hashlib import file_digest
import json
from pathlib import Path
import shutil
import subprocess
import sys

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
root=next(parent for parent in ticket.parents if (parent/"Cargo.toml").is_file())
routes=generated/"routes"
base=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal")
elapsed=[base/p for p in ("📊️fleet/🦀️.rs","📊️fleet/🧬️pending-worker.tsv","🪟️windows/🦀️.rs","📡️sessions/🦀️.rs","🌐️labels/🦀️.rs","🧪️tests/🔬️unit/📊️fleet/🦀️.rs")]
def digest(path):
 with (root/path).open("rb") as stream:return file_digest(stream,"sha256").hexdigest()
expected=json.loads((routes/"mcp-owned-resource-materials.json").read_bytes())
expected.update({row["path"]:row["sha256"] for row in json.loads((routes/"native-fleet-any-ranking-materials.json").read_bytes())})
expected.update(json.loads((routes/"mcp-shared-queue-materials.json").read_bytes()))
expected.update(json.loads((routes/"mcp-string-encoding-materials.json").read_bytes()))
expected.update(json.loads((routes/"mcp-owned-resource-materials.json").read_bytes()))
expected.update({row["path"]:row["sha256"] for row in json.loads((routes/"managed-go-verification-materials.json").read_bytes())})
elapsed_materials={str(path):digest(path) for path in elapsed}
(routes/"dashboard-worker-intent-materials.json").write_text(json.dumps(elapsed_materials,ensure_ascii=False,indent=2)+"\n")
expected.update(elapsed_materials)
def recheck():
 for name,want in expected.items():
  if digest(name)!=want:raise ValueError("Changed integrated source: "+name)
recheck()
steps=[
 ("dashboard-worker-intent-leaf",["test","--locked","-p","semio-framework-repo-dashboard-terminal","--lib","discovery_respects_the_original_selection"]),
 ("dashboard-worker-intent-view",["test","--locked","-p","semio-framework-repo-dashboard-terminal-laws","--lib","pending_worker_test_preserves_selection_and_cancellation"]),
 ("dashboard-worker-intent-mcp",["test","--locked","-p","semio-framework-repo-mcp","--lib"]),
 ("dashboard-worker-intent-cli",["build","--locked","-p","semio-framework-repo-cli","--bin","repo"]),
 ("dashboard-worker-intent-dashboard",["build","--locked","-p","semio-framework-repo-dashboard","--bin","semio"]),
]
for label,args in steps:
 print("starting",label,flush=True)
 subprocess.run([sys.executable,ticket/"verify-native.py",label,*args],check=True)
recheck()
subjects={}
for name in ("repo","semio"):
 source=generated/"entry/debug"/name
 with source.open("rb") as stream:digest=file_digest(stream,"sha256").hexdigest()
 target=generated/"cs"/("dashboard-worker-intent-"+digest[:12])/name
 target.parent.mkdir(parents=True,exist_ok=True)
 if not target.exists():
  with source.open("rb") as incoming, target.open("xb") as outgoing:shutil.copyfileobj(incoming,outgoing)
  shutil.copymode(source,target)
 with target.open("rb") as stream:assert file_digest(stream,"sha256").hexdigest()==digest
 subjects[name]={"path":str(target),"sha256":digest}
(generated/"routes/dashboard-worker-intent-integrated-subjects.json").write_text(json.dumps(subjects,indent=2)+"\n")
print(json.dumps(subjects),flush=True)
