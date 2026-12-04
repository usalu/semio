"""🧩 Compare the public Rust unit worker with Python graphlib on deep, broad and converging graphs."""
import graphlib
import json
import random
import subprocess
import sys
from pathlib import Path

worker = [sys.argv[1], "--project-build-graph-v1"]
scenario = json.loads(Path(sys.argv[2]).read_text())["depthCase"]
def invoke(rows):
    return subprocess.run(worker, input=json.dumps(dict(version=1, operation="unit-layers", dependencies=rows)), text=True, capture_output=True, timeout=30)

def verify(rows):
    sorter = graphlib.TopologicalSorter(dict(enumerate(rows)))
    sorter.prepare()
    depth = [0] * len(rows)
    level = 0
    while sorter.is_active():
        batch = sorter.get_ready()
        for i in batch:
            depth[i] = level
        sorter.done(*batch)
        level += 1
    result = invoke(rows)
    assert result.returncode == 0, (len(rows), result.returncode, result.stderr)
    assert json.loads(result.stdout) == dict(version=1, layers=depth)
    print(f"{len(rows)} units, {level} layers")

n = scenario["units"]
verify([])
verify([[i + 1] if i + 1 < n else [] for i in range(n)])
verify([[] for _ in range(n)])
rng = random.Random(1837)
verify([rng.sample(range(i), min(i, rng.randrange(8))) for i in range(6000)])
for rows in ([[1]], [[0]], [[1], [0]], [[-1]], [[None]]):
    assert invoke(rows).returncode == 2, rows
