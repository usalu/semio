"""📈️ Interleave the same public diagnostics door against its two dependency readers."""

import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

front, worker, output = sys.argv[1:]
generated = Path(output)
measured = {"retained": [], "native": []}
prior = None
for sample in range(7):
    order = ("native", "retained") if sample % 2 else ("retained", "native")
    for mode in order:
        env = dict(os.environ, SEMIO_REPO_PROFILE="1")
        env.pop("SEMIO_DOCTOR_DEPENDENCY_READER", None)
        if mode == "native":
            env["SEMIO_DOCTOR_DEPENDENCY_READER"] = worker
        start = time.perf_counter()
        observed = subprocess.run([front, "doctor", "--only=dependencies", "--facts", "--lang=en"], env=env, capture_output=True, check=True)
        elapsed = (time.perf_counter() - start) * 1000
        profile = observed.stderr.decode()
        assert ("tool.doctor.dependencies.native" in profile) == (mode == "native"), profile
        document = json.loads(observed.stdout)
        assert document["probes"][0]["status"] == "ok", document
        current = document["dependencies"]
        if prior is not None:
            assert current == prior, (mode, sample, current, prior)
        prior = current
        measured[mode].append((round(elapsed, 2), document["probes"][0]["durationMs"]))
        (generated / f"dependency-doctor-{sample}-{mode}.stderr").write_text(profile)
for mode, samples in measured.items():
    print(mode, json.dumps(samples), "median", statistics.median(x[0] for x in samples), "probe", statistics.median(x[1] for x in samples))
