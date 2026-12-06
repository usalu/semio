"""🌳 Freeze the complete renderer and compare its public output across three formats."""
from pathlib import Path
import hashlib
import json
import re
import shutil
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
corpus = generated / "tr-siblings"
source = generated / "entry/debug/repo"

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

assert "Finished `dev` profile" in (generated / "tree-text-public.log").read_text()[-4000:]
sha = digest(source)
candidate = generated / "cs" / ("render-" + sha[:12]) / "repo"
candidate.parent.mkdir(exist_ok=True)
if not candidate.exists():
    shutil.copy2(source, candidate)
assert digest(candidate) == sha
prior = generated / "cs/stream-df8a4c15012a/repo"
assert sha != digest(prior)
proof = json.loads(subprocess.check_output([sys.executable, ticket / "verify-tree-stream-text.py", prior, candidate]))
proof["corpus"] = []
for option in ("--text", "--md", "--json"):
    samples = []
    for binary in (prior, candidate):
        command = ["/usr/bin/time", "-l", binary, "--repo", corpus, "--lang=en", option, "tree", "monorepo", "--only-file"]
        run = subprocess.run(command, cwd=corpus, capture_output=True, check=True, timeout=90)
        samples.append({"bytes": len(run.stdout), "sha256": hashlib.sha256(run.stdout).hexdigest(),
                        "peakBytes": int(re.search(rb"(\d+)\s+maximum resident set size", run.stderr)[1])})
    assert samples[0]["sha256"] == samples[1]["sha256"]
    proof["corpus"].append({"format":option, "prior":samples[0], "candidate":samples[1]})
(routes / "all-tree-renderers.json").write_text(json.dumps(proof, indent=2))
print(candidate, proof["corpus"], flush=True)
