#!/usr/bin/env python3
"""⏱️ Measures warm wall time of the native sealed-graph queries: python3 graph-read-latency-measure.py <repo-binary> [runs]."""
import statistics, subprocess, sys, time

binary = sys.argv[1]
runs = int(sys.argv[2]) if len(sys.argv) > 2 else 7
project = "@semio-tech/repo-cli-command-framework-rs"
rows = [
    ("show projects", ["show", "projects"]),
    ("show targets", ["show", "targets"]),
    ("show project", ["show", "project", project, "--graph-policy=current"]),
    ("inputs", ["inputs", f"{project}:build", "--graph-policy=current"]),
]
for title, args in rows:
    samples = []
    code = size = 0
    note = ""
    for index in range(runs + 1):
        started = time.perf_counter()
        done = subprocess.run([binary, *args], capture_output=True, timeout=120)
        elapsed = (time.perf_counter() - started) * 1000
        if index:
            samples.append(elapsed)
        code, size = done.returncode, len(done.stdout)
        note = done.stderr.decode(errors="replace").splitlines()[:1]
    print(f"{title:14} rc={code} bytes={size:8} min={min(samples):7.0f} median={statistics.median(samples):7.0f} max={max(samples):7.0f} ms  {note}")
