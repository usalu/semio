"""🔎 Compare deployed resolver behavior with the prior frozen CLI."""
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
source = generated / "entry/debug/repo"
digest = hashlib.file_digest(source.open("rb"), "sha256").hexdigest()
subject = generated / "cs" / ("framework-resolver-" + digest[:12]) / "repo"
subject.parent.mkdir(exist_ok=True)
if not subject.exists():
    shutil.copy2(source, subject)
assert hashlib.file_digest(subject.open("rb"), "sha256").hexdigest() == digest
prior = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else generated / "cs/shared-registry-1234defe4a05/repo"

def run(case):
    script, args = case
    with (routes / (script + "-" + digest[:12] + ".log")).open("wb") as output:
        subprocess.run([sys.executable, ticket / (script + ".py"), *args], check=True, stdout=output, stderr=subprocess.STDOUT)
    return script

cases = [("verify-tools-list-lazy-roots", [prior, subject]), ("verify-public-registry-summary", [subject]), ("verify-public-tool-alias", [subject])]
if len(sys.argv) > 1:
    cases.extend([("verify-tools-list-cargo-pin", [subject, prior]), ("verify-live-pin-inventory", [subject, prior]), ("verify-public-inventory-output", [subject, prior])])
plan = json.loads(os.environ.get("SEMIO_HOST_CAPACITY_PLAN", "{}"))
with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, min(3, plan.get("jobs", 1)))) as pool:
    passed = list(pool.map(run, cases))
(routes / ("framework-resolver-public-" + digest[:12] + ".json")).write_text(json.dumps(dict(subject=str(subject), sha256=digest, passed=passed), indent=2))
print(digest, passed)
