import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time

before, after, scratch = sys.argv[1:]
now = int(time.time() * 1000)
results = {"before": [], "after": []}
with tempfile.TemporaryDirectory(prefix="fleet-journal-", dir=scratch) as root:
    for index in range(16):
        origin = f"g1-m{index:02}"
        directory = Path(root) / "v1" / "origins" / origin / "segments"
        directory.mkdir(parents=True)
        for segment in range(2):
            line = dict(version=1, hlc=f"{now}-000000-{origin}", operation="put",
                        sha256="d" * 64, bytes=1000, executable=False, base=None)
            body = [json.dumps({**line, "path": f"src/nested/project/module-{item}.ts"})
                    for item in range(3200)]
            body.append(json.dumps({**line, "path": f"ticket/{origin}/{segment}.LOG"}))
            (directory / f"{segment:012}.jsonl").write_text("\n".join(body) + "\n")
    for run in range(8):
        for label, runner in ([("before", before), ("after", after)] if run % 2 == 0
                              else [("after", after), ("before", before)]):
            started = time.monotonic()
            output = subprocess.check_output([runner, "--read-fleet", "backlog", root, str(now)], timeout=15)
            elapsed = (time.monotonic() - started) * 1000
            frames = [json.loads(row) for row in output.splitlines()]
            assert frames[-1] == {"type": "complete", "complete": True}
            origins = {row["origin"]: row["events"] for row in frames[:-1]}
            assert len(origins) == 16 and all(
                rows == [{"path": f"ticket/{origin}/{segment}.LOG", "at": now, "bytes": 1000} for segment in range(2)]
                for origin, rows in origins.items())
            results[label].append(round(elapsed, 2))
print(json.dumps({label: {"samples": values, "medianMs": statistics.median(values)}
                  for label, values in results.items()}))
