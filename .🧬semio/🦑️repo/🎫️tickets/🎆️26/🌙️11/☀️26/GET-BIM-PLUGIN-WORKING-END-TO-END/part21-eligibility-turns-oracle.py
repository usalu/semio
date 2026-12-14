from pathlib import Path
import json
v=json.loads(Path(__file__).with_name("part21-eligibility-turns.json").read_text())
index=0
pending=None
for call in v["calls"]:
    if call["op"]=="prepare":
        if pending is None: pending=v["bytes"][index] if index<len(v["bytes"]) else "READY"
        assert pending==call["expected"]
    else:
        assert pending not in (None,"READY")
        index+=1
        pending=None
assert index==len(v["bytes"])
assert len(set(v["unsupported"]))==5
print("eligibility candidate denial and acknowledgement vector passes")
