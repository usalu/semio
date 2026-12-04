"""⏱️ Time a real public TODO edit with a large unrelated directory tree."""
import json
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time

original, candidate, artifacts = map(Path, sys.argv[1:])
with tempfile.TemporaryDirectory(dir=artifacts, prefix="tt-") as directory:
    root = Path(directory)
    (root/".todos.md").write_text("- TODO First: sample\n", encoding="utf-8")
    for group in range(32):
        parent = root / str(group)
        parent.mkdir()
        for child in range(40):
            (parent / str(child)).mkdir()
    times = {"previous": [], "candidate": []}
    choices = (("previous",original), ("candidate",candidate))
    for sample in range(7):
        for label, binary in choices[::1 if sample % 2 == 0 else -1]:
            started = time.monotonic()
            result = subprocess.run([binary, "--repo",root,"--json","todo","change","FIRST","--description","sample"],
                                    capture_output=True, text=True, timeout=30, check=True)
            elapsed = (time.monotonic()-started)*1000
            assert json.loads(result.stdout)["todoChange"]["id"] == "FIRST"
            if sample:
                times[label].append(round(elapsed,2))
    print(json.dumps({label: {"elapsedMs":rows,"medianMs":statistics.median(rows)} for label,rows in times.items()}))
