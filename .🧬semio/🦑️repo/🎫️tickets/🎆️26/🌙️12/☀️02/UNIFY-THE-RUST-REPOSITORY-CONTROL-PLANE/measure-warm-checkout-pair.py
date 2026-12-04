"""⏱️ Compare the registered and paired roster readers on one held checkout."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time

repo, workspace, scratch, dependencies, home, cut, revised = map(Path, sys.argv[1:8])
ticket = Path(__file__).resolve().parent
runtime = os.environ.get("SEMIO_RUNTIME_CACHE")
assert runtime and cut.parent == workspace / ".cache/s"
expected = json.loads((cut / ".snapshot.json").read_text())
order = sys.argv[8:] or ["registered", "paired"]
for label in order:
    source = {"registered": cut, "paired": revised}[label]
    started = time.monotonic()
    print(json.dumps({"variant": label, "source": str(source), "load": os.getloadavg()}), flush=True)
    argv = [repo, "--repo", workspace, "--lang=en", "tools", "exec", "--light", "python", "--",
            ticket / "verify-checkout-reuse.py", repo, workspace, scratch, dependencies,
            "existing", workspace, workspace / ".cache", cut]
    env = dict(os.environ, SEMIO_QUALIFICATION_SOURCE_CUT=str(source),
               SEMIO_QUALIFICATION_HOME=str(home), SEMIO_REPO_PROFILE="1")
    result = subprocess.run(argv, env=env, capture_output=True, text=True, timeout=600)
    sys.stdout.write(result.stdout)
    sys.stderr.write(result.stderr)
    result.check_returncode()
    record = next(json.loads(line) for line in result.stdout.splitlines() if line.startswith('{"label":"registered-warm"'))
    assert record["digest"] == expected["digest"]
    assert record["files"] == expected["files"]
    assert not record["attempts"] and record["reused"]
    print(json.dumps({"variant": label, "wallMilliseconds": round((time.monotonic()-started)*1000), **record}), flush=True)
