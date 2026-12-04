"""⏱️ Compare the complete authenticated graph worker on equivalent synthetic owner manifests."""
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

projection = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🔍️projection")
fixture = json.loads((projection / "🧪️tests/🔣️.json").read_bytes())["sealed"]
worker = json.loads((projection / "📡️worker/🔣️.json").read_bytes())["definitions"]["Worker"]["const"]
document = fixture["document"]
template = next(row for row in document["owners"].values() if row["kind"] == "project")
document["owners"] = {f"project-{i:04}": dict(template, root=f"packages/{i}") for i in range(int(os.environ.get("PROOF_OWNER_COUNT", "1024")))}
encoded = json.dumps(document, separators=(",", ":"), ensure_ascii=False)
request = json.dumps(dict(version=1, operation="sealed-catalogue", subject="projects", document=encoded,
                          identity=document["identity"], generation=document["generation"],
                          sha256=hashlib.sha256(encoded.encode()).hexdigest())).encode()
expected = {"version":1,"catalogue":{"names":sorted(document["owners"]), "unavailable":document["catalogueUnavailable"]}}
environment = dict(os.environ, **{worker["environment"]:"1"})
samples = {binary: [] for binary in sys.argv[1:]}
for repeat in range(int(os.environ.get("PROOF_RUN_COUNT", "7"))):
    for binary in list(samples)[::1 if repeat % 2 == 0 else -1]:
        if Path(binary).parent.name == "graph-sealed-frame-release":
            policy = json.loads((projection / "📡️worker/🔣️.json").read_bytes())["definitions"]["SealedCatalogue"]["const"]
            header = dict(version=1, subject="projects", identity=document["identity"], generation=document["generation"],
                          sha256=hashlib.sha256(encoded.encode()).hexdigest())
            payload, argument = (json.dumps(header)+"\n"+encoded).encode(), policy["argument"]
        else:
            payload, argument = request, worker["argument"]
        started = time.monotonic_ns()
        result = subprocess.run([binary, argument], env=environment, input=payload,
                                capture_output=True, timeout=30, check=True)
        samples[binary].append((time.monotonic_ns() - started) / 1e6)
        assert json.loads(result.stdout) == expected
for binary, elapsed in samples.items():
    print(Path(binary).parent.name, len(encoded.encode()), "manifest bytes", len(elapsed), "runs",
          round(statistics.median(elapsed), 2), "median ms")
