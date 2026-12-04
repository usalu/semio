"""Measure warmed public process latency for a typed usage error with alternating executables."""
from pathlib import Path
import json
import statistics
import subprocess
import sys
import time

root = Path.cwd()
old, new, output = map(Path, sys.argv[1:])
samples = {name: [] for name in ("previous", "candidate")}
signature = None
for iteration in range(7):
    versions = [("previous", old), ("candidate", new)]
    if iteration % 2:
        versions.reverse()
    for name, binary in versions:
        start = time.perf_counter_ns()
        process = subprocess.run([binary, "--lang", "en", "test-file", "--dry-run", "--dry-run", "file.rs"],
                                 cwd=root, capture_output=True, timeout=60)
        samples[name].append((time.perf_counter_ns() - start) / 1e6)
        assert process.returncode == 2, process.stderr[-1000:]
        diagnostic = [line for line in process.stderr.splitlines() if b"Repeated option" in line]
        assert diagnostic and not process.stdout, (diagnostic, process.stdout)
        if signature is None:
            signature = diagnostic
        assert signature == diagnostic
result = {"samplesMs": samples, "warmMedianMs": {name: statistics.median(values[1:]) for name, values in samples.items()}}
output.write_text(json.dumps(result, indent=2))
print(result["warmMedianMs"])
