"""🚪 Compare public process startup and a live private reader across two immutable CLI builds."""
import hashlib
import json
import os
from pathlib import Path
import sqlite3
from statistics import median
import subprocess
import sys
import time

root = Path.cwd()
old, new = map(Path, sys.argv[1:3])
fixture = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧫️fixtures/🚪️entrypoint/private-worker-selection.json"
db = sqlite3.connect(":memory:")
for (first, want) in db.execute("SELECT json_extract(value,'$.args[0]'), json_extract(value,'$.probeWorkers') FROM json_each(?)", [fixture.read_text()]):
    actual, = db.execute("""SELECT coalesce(? GLOB '--*' AND ? NOT IN ('--help','--version','--lang','--repo','--json') AND ? NOT GLOB '--lang=*' AND ? NOT GLOB '--repo=*',0)""", [first] * 4).fetchone()
    assert actual == want, first
cases = [
    (["--version"], b""),
    (["doctor", "--build-routes", "--json"], b""),
    (["--lang=de", "doctor", "--build-routes", "--json"], b""),
    (["--read-fleet-arguments-v1"], json.dumps(["run","--on=test","test-file","--","--on=literal.rs"]).encode()),
]
env = {**os.environ, "SEMIO_LANGUAGE": "en"}
env.pop("SEMIO_REPO_PROFILE", None)
for binary in (old, new):
    print(binary.name, hashlib.sha256(binary.read_bytes()).hexdigest())
for args, stdin in cases:
    times = {old: [], new: []}
    expected = None
    for sample in range(12):
        for binary in ((old, new) if sample % 2 == 0 else (new, old)):
            stamp = time.perf_counter_ns()
            result = subprocess.run([binary, *args], input=stdin, capture_output=True, timeout=15, env=env, check=True)
            if sample:
                times[binary].append((time.perf_counter_ns() - stamp) / 1e6)
            if args[0] == "--read-fleet-arguments-v1":
                assert json.loads(result.stdout) == {"version":1,"worker":"test","path":"--on=literal.rs"}
            if expected is None:
                expected = result.stdout
            assert result.stdout == expected and not result.stderr, (binary, args, result.stderr)
    print(" ".join(args), *(round(median(times[binary]),2) for binary in (old, new)), "ms")
