from pathlib import Path
import json
v=json.loads(Path(__file__).with_name("part21-owned-turns.json").read_text())
phase="preflight";index=0;pending=None
for expected in v["sequence"]:
    if expected=="commit":
        assert pending is not None
        pending=None;index+=1
    elif expected=="start":
        assert phase=="ready";phase="output";index=0
    elif expected in ("ready","done"):
        assert pending is None and index==len(v["source"])
        phase=expected
    else:
        if pending is None: pending=v["source"][index]
        observed="probe" if phase=="preflight" else pending
        assert observed==expected
assert phase=="done" and v["unsupported"]=="row-fallback"
print("owned preflight and output pending-turn fixture passes")
