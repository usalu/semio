from argparse import ArgumentParser
from collections import deque
from pathlib import Path


parser = ArgumentParser()
parser.add_argument("log", type=Path)
arguments = parser.parse_args()
markers = {
    "Replay wire extent": "operation output extent at ",
    "Canonical replay bytes": "canonical comparison extent wire-prefix=",
    "Emitted replay bytes": "original operation extent prefix=",
    "Raster preparation details": "raster preparation blocked:",
    "Canonical sealer details": "canonical sealer blocked:",
    "Bake completion stock": "raster bake complete",
    "Fixture delivery stock": "raster fixture dispatch start=",
    "Publication frontier": "batch publication blocked:",
    "Previous event stock": "fixture initiating-event overdraw ",
    "Media ingress": "raster-media step=",
}
tail = deque(maxlen=6)
compiling = deque(maxlen=4)
observations = {name: deque(maxlen=8) for name in markers}
verdicts = []
with arguments.log.open(errors="replace") as log:
    for number, line in enumerate(log, start=1):
        line = line.rstrip()
        tail.append((number, line[:450]))
        if line.startswith("   Compiling"):
            compiling.append((number, line))
        if line.startswith(("    Finished", "     Running unittests", "test result:", "error")) or (
            line.startswith("test ") and "FAILED" in line
        ):
            verdicts.append((number, line[:750]))
        for name, marker in markers.items():
            if marker in line:
                observations[name].append((number, line[:1600]))

for title, rows in (("Latest compile units", compiling), ("Test verdicts", verdicts), *observations.items(), ("Log tail", tail)):
    if rows:
        print(title)
        for number, line in rows:
            print(f"{number} {line}")
