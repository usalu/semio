"""Interleave public launches for the same suite across a real checkout policy change."""
from pathlib import Path
from statistics import median
import subprocess
import sys
import time
import json

root = Path(sys.argv[1]).resolve()
binaries = [Path(p).resolve() for p in sys.argv[2:]]
fixture = "🌎️hub/🧪️testing/🎛️run/🚪️acceptance/🧪️live.ts"
samples = {str(p):[] for p in binaries}
expected = None
for i in range(7):
    for binary in (binaries if i%2==0 else reversed(binaries)):
        start = time.perf_counter_ns()
        run = subprocess.run([binary, "--repo", root, "test-file", "--lang=en", "--dry-run", "--json", fixture],
                             cwd=root, capture_output=True, timeout=40)
        ms = (time.perf_counter_ns()-start)/1e6
        if run.returncode:
            raise RuntimeError((run.returncode,run.stderr[-1200:]))
        if expected is None: expected=run.stdout
        assert run.stdout==expected
        samples[str(binary)].append(ms)
print(json.dumps({key:{"milliseconds":rows, "median":median(rows)} for key,rows in samples.items()}))
