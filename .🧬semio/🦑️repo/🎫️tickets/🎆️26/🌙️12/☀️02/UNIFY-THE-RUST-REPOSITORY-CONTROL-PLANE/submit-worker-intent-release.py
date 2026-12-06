"""📦 Submit a verified registered release inside its owner-issued reservation."""
from hashlib import file_digest
import json
from pathlib import Path
import subprocess
import sys

ticket=Path(__file__).resolve().parent
routes=ticket/"🗑️generated/routes"
root=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
expected=Path(sys.argv[1])
def digest(path):
    with path.open("rb") as stream:return file_digest(stream,"sha256").hexdigest()
for name,sha in json.loads(expected.read_bytes()).items():
    assert digest(root/name)==sha,name
for check,count in (("managed-scope-tsc-final.json",16),("native-fleet-any-ranking-tsc.receipt.json",3)):
    proof=json.loads((routes/check).read_bytes())
    assert proof["exitCode"]==0 and proof["inputsStable"] and proof["rootCount"]==count
for name,row in json.loads((routes/"dashboard-worker-intent-integrated-subjects.json").read_bytes()).items():
    path=Path(row["path"])
    assert name in {"semio","repo"} and path.name==name and digest(path)==row["sha256"]
log=routes/("registered-worker-intent-"+digest(expected)[:12]+".log")
with log.open("xb") as stream:
    sys.exit(subprocess.call(["repo","--lang=en","run","repo-mcp:build:release"],cwd=root,stdout=stream,stderr=subprocess.STDOUT))
