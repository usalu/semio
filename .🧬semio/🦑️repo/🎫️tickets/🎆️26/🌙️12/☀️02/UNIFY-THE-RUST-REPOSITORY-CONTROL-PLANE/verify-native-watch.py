"""👁️ Compares native watch admission to the retained public launcher running the selected source."""
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

native, retained = (Path(arg).resolve() for arg in sys.argv[1:3])
root = next(parent for parent in Path(__file__).resolve().parents if (parent / "Cargo.toml").is_file())
module = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/👁️watch"
usage = json.loads((module / "🧬️schema/🔣️.json").read_bytes())["definitions"]["Usage"]["const"]
corpus = json.loads((module / "🧪️tests/🔣️.json").read_bytes())["watchGrammar"]
environment = dict(os.environ, SEMIO_REPO_PROFILE="1", SEMIO_OFFLOAD="never")
for key in ("SEMIO_WORKSPACE_ROOT", "REPO_ROOT"):
    environment.pop(key, None)
results = {"native": [], "retained": []}

for language in ("en", "de"):
    for row in corpus:
        if row["valid"]:
            continue
        for route, binary in (("native", native), ("retained", retained)):
            argv = [str(binary), "--repo", str(root), f"--lang={language}", *row["args"]]
            started = time.monotonic()
            result = subprocess.run(argv, cwd=root.parent, env=environment, capture_output=True, timeout=10)
            results[route].append((time.monotonic() - started) * 1000)
            stderr = result.stderr.decode()
            assert result.returncode == 2 and result.stdout == b"", (route, argv, result)
            assert usage[language] in stderr.splitlines(), (route, stderr)
            assert ("watch_request::try_run" in stderr) == (route == "native"), stderr
            assert "door.capacity" not in stderr and "project graph slice" not in stderr, stderr

for route, samples in results.items():
    print(json.dumps({"route": route, "cases": len(samples), "medianMs": statistics.median(samples), "worstMs": max(samples)}))
