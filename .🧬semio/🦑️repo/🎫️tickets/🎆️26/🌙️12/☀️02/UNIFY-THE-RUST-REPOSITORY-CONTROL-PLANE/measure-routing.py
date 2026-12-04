"""⏱️ Measure end-to-end cold process dispatch over repeated pairs."""
import json, os, statistics, subprocess, sys, time
from pathlib import Path
bins = [Path(p).resolve() for p in sys.argv[1:]]
env = dict(os.environ, SEMIO_LANGUAGE="en")
for args in (["ticket", "--help"], ["--help"], ["run", "--help"]):
    samples = [[] for _ in bins]
    for i in range(15):
        for j in (range(len(bins)) if i % 2 == 0 else reversed(range(len(bins)))):
            start = time.perf_counter_ns()
            subprocess.run([bins[j], *args], env=env, check=True, stdout=subprocess.DEVNULL)
            samples[j].append((time.perf_counter_ns() - start) / 1e6)
    print(json.dumps({"args":args,"medianMs":[round(statistics.median(s),3) for s in samples]}))
