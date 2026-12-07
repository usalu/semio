"""🔬 Capture the immutable resident worker on its authenticated physical slice."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
raw = (generated / "routes/resident-inputs-physical-slice.json").read_bytes()
assert hashlib.sha256(raw).hexdigest() == "ffdc6cee4031d418cbbb50f1c24052e689d75fe4b23e8941bab1798254ed937e"
actor = generated / "cs/resident-inputs-single-decode-1342e99fe524/repo"
assert hashlib.sha256(actor.read_bytes()).hexdigest() == "1342e99fe524e03274e0caaaac824aecc876dc9d7ceda8af6147ead9b7e88003"
schema = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🔍️projection/📡️worker/🔣️.json"
worker = json.loads(schema.read_bytes())["definitions"]["Worker"]["const"]
task = json.loads(raw)["graph"]["admission"]["selection"]["tasks"][0]
target = ":".join(task[k] for k in ("project", "target", "configuration") if k in task)
header = json.dumps({"version": 1, "operation": "resident-task-inputs", "target": target, "hash": hashlib.sha256(raw).hexdigest(), "size": len(raw)}, separators=(",", ":")).encode()
request = generated / "resident-single-decode-sample-request.json"
request.write_bytes(header[:-1] + b",\"slice\":" + raw + b"}")
sample = generated / "routes/resident-single-decode-current-sample.txt"
with request.open("rb") as source:
    process = subprocess.Popen([actor, worker["argument"]], stdin=source, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    sampled = subprocess.run(["/usr/bin/sample", str(process.pid), "3", "-file", str(sample)], capture_output=True, text=True, timeout=15)
    output, error = process.communicate(timeout=90)
print(json.dumps({"sampleExit": sampled.returncode, "sampleStderr": sampled.stderr, "workerExit": process.returncode, "workerStderr": error.decode(errors="replace"), "sample": str(sample)}))
if sampled.returncode or process.returncode:
    sys.exit(1)
document = json.loads(output)["document"].encode()
assert hashlib.sha256(document + b"\n").hexdigest() == "c733d52b2d8ebaf473b8a8ea9222023151f3837aea5aa74e20a7eb0987ed3398"
print(json.dumps({"documentBytes": len(document), "sha256WithNewline": hashlib.sha256(document + b"\n").hexdigest()}))
