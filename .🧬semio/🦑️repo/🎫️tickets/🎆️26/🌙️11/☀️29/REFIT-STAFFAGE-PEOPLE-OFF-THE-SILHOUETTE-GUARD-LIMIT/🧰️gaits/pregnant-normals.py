"""🤰️ The hand edit of the pregnant person's foot contacts, as a trial copy and never a write of the catalog: pregnant-normals.py <catalog file> <out file>. The four foot contacts (`heel-l`, `ball-l`, `heel-r`, `ball-r`) stated `normalDeg` 124.0931, which is 90° plus the rest angle of the toe joint (34.0931°): the normal was written in the frame of the foot, but the schema reads it as the world direction the ground restrains. The ground therefore pushed 34° off the vertical, and whenever heel and ball of one foot carried together (heel-off of `waddle-walk`) their friction could not hold the horizontal part: 7 to 60 N unbalanced. The edit states the vertical, 90, as every other foot contact of the catalog does. Nothing else changes."""
import json, re, sys

source, out = sys.argv[1], sys.argv[2]
text = open(source, encoding="utf8").read()
result, count = re.subn(r'"normalDeg": 124\.0931', '"normalDeg": 90', text)
assert count == 4, count
before, after = json.loads(text)["asset"], json.loads(result)["asset"]
for key in before:
    assert key == "anchors" or before[key] == after[key], key
for a, b in zip(before["anchors"], after["anchors"]):
    assert {**a, "normalDeg": 0} == {**b, "normalDeg": 0}, a["id"]
    assert a == b or a["id"] in ("heel-l", "ball-l", "heel-r", "ball-r"), a["id"]
open(out, "w", encoding="utf8").write(result)
print(f"{count} foot contacts restrain vertically")
