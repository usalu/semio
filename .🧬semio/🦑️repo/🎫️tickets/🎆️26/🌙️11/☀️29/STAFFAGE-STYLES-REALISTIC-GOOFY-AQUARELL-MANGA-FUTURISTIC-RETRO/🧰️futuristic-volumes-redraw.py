"""✏️ Redraws the trunk of the futuristic standing adult in front and plan so the 2D figure agrees with its 3D body (the chest no longer swallows the shoulders); patches the shapes in place and keeps every other line of the rendition."""
import json, re
S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/standing-adult/🎭️styles/futuristic/🔣️.json"
both = lambda half: half + [[-x, y] for x, y in reversed(half)]
sides = lambda half: half + [[x, -y] for x, y in reversed(half)]
REDRAWN = {
    "front": {
        "pelvis": both([[0.06, 0.835], [0.14, 0.9], [0.145, 0.995]]),
        "abdomen-0": both([[0.122, 1.003], [0.125, 1.075]]),
        "abdomen-1": both([[0.132, 1.09], [0.135, 1.162]]),
        "chest": both([[0.14, 1.178], [0.155, 1.25], [0.155, 1.41], [0.125, 1.46], [0.07, 1.49]]),
        "chest-seam-l": [[0.125, 1.393], [0.085, 1.33], [0.085, 1.19]],
        "chest-seam-r": [[-0.125, 1.393], [-0.085, 1.33], [-0.085, 1.19]],
    },
    "plan": {
        "pelvis": sides([[0.1, 0.1], [0.06, 0.145], [-0.09, 0.145], [-0.118, 0.11]]),
        "chest": sides([[0.126, 0.1], [0.09, 0.155], [-0.11, 0.155], [-0.154, 0.11]]),
    },
}
lines = open(S, encoding="utf8").read().split("\n")
view, done = None, 0
for i, line in enumerate(lines):
    m = re.match(r'\s*"(elevation|front|plan)": \[$', line)
    if m:
        view = m.group(1)
        continue
    if line.strip().startswith('"volumes"'):
        view = None
    if view in REDRAWN and line.lstrip().startswith('{"id":"'):
        shape = json.loads(line.strip().rstrip(","))
        if shape["id"] in REDRAWN[view]:
            shape["points"] = REDRAWN[view][shape["id"]]
            lines[i] = line[: len(line) - len(line.lstrip())] + json.dumps(shape, ensure_ascii=False, separators=(",", ":")) + ("," if line.rstrip().endswith(",") else "")
            done += 1
assert done == 8, done
text = "\n".join(lines)
json.loads(text)
open(S, "w", encoding="utf8").write(text)
print("redrawn", done)
