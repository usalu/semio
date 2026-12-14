"""🦶️ Copies the six ceiling-foot rectangles of the 1:50 plan of the sectional garage door into its 1:100 and 1:200 plans, after `brace-right`, as a text insertion that leaves every other byte of the asset untouched."""
import json, sys
from pathlib import Path

path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
before = json.loads(text)
plans = {scale: before["asset"]["representations"][scale]["geometry"]["plan"] for scale in ("50", "100", "200")}
feet = [shape for shape in plans["50"] if "foot" in shape["id"]]
assert [f["id"] for f in feet] == ["ceiling-foot-left-a", "ceiling-foot-left-b", "brace-foot-left", "ceiling-foot-right-a", "ceiling-foot-right-b", "brace-foot-right"], feet
lines = text.split("\n")
anchors = [i for i, line in enumerate(lines) if line.strip() == '"id": "brace-right",']
assert len(anchors) == 3, anchors
indent = lines[anchors[0] - 1][: len(lines[anchors[0] - 1]) - len(lines[anchors[0] - 1].lstrip())]
for scale, anchor in reversed(list(zip(("50", "100", "200"), anchors))):
    if scale == "50" or any("foot" in shape["id"] for shape in plans[scale]):
        continue
    end = next(i for i in range(anchor, len(lines)) if lines[i].rstrip(",") == indent + "}")
    assert lines[end].endswith(","), lines[end]
    block = []
    for foot in feet:
        block += [indent + line for line in json.dumps(foot, ensure_ascii=False, indent=2).split("\n")]
        block[-1] += ","
    lines[end + 1 : end + 1] = block
after = json.loads("\n".join(lines))
for scale in ("100", "200"):
    plan = before["asset"]["representations"][scale]["geometry"]["plan"]
    at = next(i for i, shape in enumerate(plan) if shape["id"] == "brace-right") + 1
    if not any("foot" in shape["id"] for shape in plan):
        plan[at:at] = feet
assert after == before, "only the six feet per plan may differ"
path.write_text("\n".join(lines), encoding="utf-8")
print("plans:", {scale: len(after["asset"]["representations"][scale]["geometry"]["plan"]) for scale in ("50", "100", "200")})
