"""Measure paired end-to-end CLI latency on a warm checkout."""
from pathlib import Path
import json
import statistics
import subprocess
import sys
import time

candidate, baseline = sys.argv[1:3]
fixture = next(Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests").glob("mixed-native.json"))
args = ["test-file", "--lang=en", "--affected", "--dry-run", "--json", "--", *json.loads(fixture.read_text())["inputs"]]
samples = {candidate: [], baseline: []}
expected = None
for iteration in range(8):
    for binary in ((candidate, baseline) if iteration % 2 else (baseline, candidate)):
        start = time.monotonic_ns()
        run = subprocess.run([binary, *args], capture_output=True, check=True, timeout=60)
        elapsed = (time.monotonic_ns() - start) / 1e6
        if expected is None:
            expected = (run.stdout, run.stderr)
        assert expected == (run.stdout, run.stderr)
        if iteration:
            samples[binary].append(elapsed)
for binary, values in samples.items():
    print(Path(binary).parent.name, "median_ms", round(statistics.median(values), 2), "samples", [round(v, 2) for v in values])
