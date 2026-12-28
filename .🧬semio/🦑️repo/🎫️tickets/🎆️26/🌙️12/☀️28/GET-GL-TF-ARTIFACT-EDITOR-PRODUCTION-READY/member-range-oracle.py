import json
from pathlib import Path
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/📦️package/🎞️range-read/🧪️tests/cases.json")
f=json.loads(p.read_text()); data=(f["seed"]*f["repeat"]).encode(); assert len(data)==f["length"]
for case in f["cases"]:
    start,end=case["start"],case["end"]
    if case.get("error"):
        assert end>len(data);continue
    assert data[start:end].decode()==case["expected"]
    spans=[]; at=start
    while at<end:
        width=min(end-at,case["maxSpan"],4096-(at%4096));spans.append(width);at+=width
    assert spans==case["spans"]
partial=f["partial"]; start=partial["start"]; n=partial["maxSpan"]; consumed=partial["consume"]
assert data[start:start+n].decode()==partial["first"]
assert data[start+consumed:start+consumed+n].decode()==partial["replay"]
cancel=f["cancel"]; assert 0<=cancel["start"]<cancel["end"]<=len(data)
assert data[cancel["start"]:cancel["start"]+len(cancel["reopenPrefix"])].decode()==cancel["reopenPrefix"]
print("Python bytes verified",len(f["cases"]),"extent cases plus partial replay and cancellation")
