"""📦 Submit a single registered release after verifying selected inputs and qualification receipts."""
from pathlib import Path
import hashlib
import json
import subprocess
import sys

ticket=Path(__file__).resolve().parent
routes=ticket/"🗑️generated/routes"
root=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
roster=Path(sys.argv[1])
def digest(path):
    with path.open("rb") as stream:return hashlib.file_digest(stream,"sha256").hexdigest()
key=digest(roster)[:12]
assert roster.name=="release-indexed-snapshot-"+key+".json"
for path,sha in json.loads(roster.read_bytes()).items(): assert digest(root/path)==sha,path
for name,count in [("snapshot-final-tsc.receipt.json",5),("native-fleet-test-receipt-tsc.receipt.json",4),("native-fleet-cargo-source-mode-tsc.receipt.json",3)]:
    receipt=json.loads((routes/name).read_bytes())
    assert receipt["inputsStable"] and receipt["exitCode"]==0 and receipt["rootCount"]==count
clone=json.loads((routes/"directory-clone-released.json").read_bytes())
clone_path=Path(clone["path"])
if clone_path.exists():
    assert digest(clone_path)==clone["sha256"]
else:
    retirement=json.loads((routes/"retired-debug-tree-subjects.json").read_bytes())
    assert clone_path.parent.parent==routes.parent/"cs" and clone_path.name=="repo" and not clone_path.is_symlink()
    assert sum(name==clone_path.parent.name and size>0 and sha==clone["sha256"]
               for name,size,sha in retirement["files"])==1
row=json.loads((routes/"fleet-receipt-integrated-subject.json").read_bytes())
assert digest(Path(row["binary"]))==row["sha256"]
row=json.loads((routes/"dashboard-project-index-integrated-subjects.json").read_bytes())["semio"]
assert digest(Path(row["path"]))==row["sha256"]
with (routes/("indexed-snapshot-"+key+".log")).open("xb") as out:
    sys.exit(subprocess.call(["repo","--lang=en","run","repo-mcp:build:release"],cwd=root,stdout=out,stderr=subprocess.STDOUT))
