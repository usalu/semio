"""Independent SQLite traversal and Python arithmetic for bounded artboard cases."""
import json, math, sqlite3
from pathlib import Path

fixture = Path(__file__).with_name("artboard-metered-cases-dec12.json")
data = json.loads(fixture.read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
sql = """
WITH RECURSIVE nodes(node) AS (
  SELECT value FROM json_each(?1, '$.layers')
  UNION ALL
  SELECT child.value FROM nodes JOIN json_each(nodes.node, '$.children') child
  WHERE json_extract(nodes.node, '$.kind') = 'group'
)
SELECT node FROM nodes WHERE json_extract(node, '$.kind') != 'group'
"""

def matrix(t):
    c, s = math.cos(t["rotation"]), math.sin(t["rotation"])
    return (t["scaleX"]*c, t["scaleX"]*s,
            t["shear"]*c-t["scaleY"]*s,
            t["shear"]*s+t["scaleY"]*c, t["x"], t["y"])

def points(layer):
    kind = layer["kind"]
    if kind == "image":
        x, y, w, h = 0, 0, layer["width"], layer["height"]
    elif kind == "shape" and layer["shapeKind"] == "rect":
        r = layer["rect"]
        x, y, w, h = r["x"], r["y"], r["width"], r["height"]
    elif kind == "text":
        text = layer["content"].replace("\r\n", "\n").replace("\r", "\n")
        lines = text.split("\n")
        x, y = layer["x"], layer["y"]
        w = max(max(map(len, lines))*layer["size"]*0.6, 8.0)
        h = max(len(lines)*layer["size"]*1.2, 8.0)
    elif kind == "path":
        segments = layer["segments"]
        if any(s["kind"] not in ("move", "line", "close") for s in segments):
            raise ValueError("oracle supports only linear paths")
        return [s["to"] for s in segments if s["kind"] in ("move", "line")]
    elif kind in ("boolean", "trace"):
        return []
    else:
        raise ValueError(f"uncovered node: {kind}")
    return [(x,y), (x+w,y), (x+w,y+h), (x,y+h)]

def verify(case):
    maximum = [0.0, 0.0]
    for (node,) in db.execute(sql, (json.dumps(case["document"]),)):
        layer = json.loads(node)
        a,b,c,d,tx,ty = matrix(layer["transform"])
        for x,y in points(layer):
            maximum[0] = max(maximum[0], a*x+c*y+tx)
            maximum[1] = max(maximum[1], b*x+d*y+ty)
    result = [1024.0,1024.0] if min(maximum) <= 0 else maximum
    expected = case["expected"]
    if len(expected) != 2 or any(not math.isclose(a,b,rel_tol=1e-12,abs_tol=1e-12) for a,b in zip(result,expected)):
        raise AssertionError(f"{case['name']}: got {result}, expected {expected}")
    print(f"{case['name']}: {result}")

assert set(data) == {"cases"}
assert len({case["name"] for case in data["cases"]}) == len(data["cases"])
for case in data["cases"]:
    verify(case)
print(f"verified {len(data['cases'])} cases")
