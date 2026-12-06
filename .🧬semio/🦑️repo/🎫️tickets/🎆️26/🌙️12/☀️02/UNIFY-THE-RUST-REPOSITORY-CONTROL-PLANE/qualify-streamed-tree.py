"""🌲 Verify a frozen CLI against the public inventory and a short-lived pipe reader."""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
source = generated / "entry/debug/repo"
baseline = generated / "cs/inventory-6e3d0c8e1625/repo"
corpus = generated / "tr-siblings"

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def check_reader(binary):
    command = [binary, "--repo", corpus, "--lang=en", "--json", "tree", "monorepo", "--only-file"]
    with subprocess.Popen(command, cwd=corpus, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
        prefix = child.stdout.read(4096)
        child.stdout.close()
        status = child.wait(timeout=60)
        diagnostic = child.stderr.read()
    assert len(prefix) == 4096 and prefix.startswith(b"{"), prefix[:40]
    assert status == 0 and not diagnostic, (status, diagnostic)
    return {"bytesRead": len(prefix), "exit": status}

assert "Finished `dev` profile" in (generated / "tree-json-public.log").read_text()[-4000:]
sha = digest(source)
assert sha != digest(baseline)
frozen = generated / "cs" / ("stream-" + sha[:12]) / "repo"
frozen.parent.mkdir(exist_ok=True)
if not frozen.exists():
    shutil.copy2(source, frozen)
assert digest(frozen) == sha
actor = {"binary": str(frozen), "sha256": sha}
(routes / "streamed-tree-actor.json").write_text(json.dumps(actor, indent=2))
print(frozen, flush=True)
actor["closedPipe"] = check_reader(frozen)
subprocess.run([sys.executable, ticket / "benchmark-borrowed-inventory.py", baseline, frozen, "streamed-tree-benchmark"], check=True)
benchmark = json.loads((routes / "streamed-tree-benchmark.json").read_bytes())
actor.update(benchmark)
(routes / "streamed-tree-public.json").write_text(json.dumps(actor, indent=2))
print(json.dumps({"closedPipe": actor["closedPipe"], "medians": actor["medians"]}))
