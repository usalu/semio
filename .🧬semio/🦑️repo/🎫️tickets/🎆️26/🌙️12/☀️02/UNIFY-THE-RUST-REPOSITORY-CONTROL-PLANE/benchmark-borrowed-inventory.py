"""🌳 Verify the complete public file inventory while measuring its process peak memory."""
from pathlib import Path
import hashlib
import json
import re
import statistics
import subprocess
import time
from sys import argv, platform

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
root = generated / "tr-siblings"
commands = [generated / "cs" / name / "repo" for name in ("dense-tree-ba9ddc0553ff","tree-borrowed-e247f9c32fb8")]
if len(argv) == 4:
    commands = [Path(arg).resolve() for arg in argv[1:3]]
assert len(list((root / "work").glob("sibling-*/*.rs"))) == 10800
assert platform == "darwin", "This host benchmark reads Darwin time -l memory counters"
samples = [[], []]
reference = None

def file_paths(node):
    if node["Kind"] == "file":
        yield node["Data"]["path"]
    for child in node.get("Children") or ():
        yield from file_paths(child)

for repeat in range(5):
    for index in ([0, 1] if repeat % 2 == 0 else [1, 0]):
        started = time.monotonic()
        result = subprocess.run(["/usr/bin/time", "-l", commands[index], "--repo", root, "--lang=en", "--json", "tree","monorepo","--only-file"], cwd=root, capture_output=True, check=True, timeout=90)
        elapsed = time.monotonic() - started
        assert reference is None or result.stdout == reference
        if reference is None:
            reference = result.stdout
            paths = set(file_paths(json.loads(reference)))
            assert len(paths) == 10804 and "work/sibling-179/59.rs" in paths
        peak = int(re.search(rb"(\d+)\s+maximum resident set size", result.stderr)[1])
        samples[index].append({"ms":elapsed*1000,"peakBytes":peak})
report = {"subjects":[hashlib.sha256(p.read_bytes()).hexdigest() for p in commands],
          "outputSha256":hashlib.sha256(reference).hexdigest(),"files":10804,"samples":samples,
          "medians":[{key:statistics.median(s[key] for s in rows) for key in ["ms","peakBytes"]} for rows in samples]}
(generated/"routes"/(argv[3]+".json" if len(argv)==4 else "borrowed-tree-inventory.json")).write_text(json.dumps(report,indent=2))
print(report["medians"])
