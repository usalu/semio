"""🧮 Exact four-sample texture raster oracle for the shared mixed-repeat fixture."""
import hashlib
import json
import sys
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).parent
scene = json.loads((HERE / "ifc-mixed-sample-raster-case.json").read_text())
scene["layers"] = [
    {**face, "vertices": [[F(str(v)) for v in vertex] for vertex in face["vertices"]]}
    for face in scene["layers"]
]

def edge(a, b, p):
    return (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])

def owns(a, b):
    return b[1] < a[1] or (b[1] == a[1] and b[0] > a[0])

def byte(value):
    return max(0, min(255, round(value)))

def render(layers):
    width, height, image = scene["width"], scene["height"], scene["image"]
    normalized = []
    for axis, vertices in layers:
        vertices = [[F((value * 256 + F(1, 2)) // 1, 256) if i < 2 else value
                     for i, value in enumerate(vertex)] for vertex in vertices]
        area = edge(vertices[0], vertices[1], vertices[2])
        assert area
        if area < 0:
            vertices[1], vertices[2] = vertices[2], vertices[1]
            area = -area
        normalized.append((axis, vertices, area))
    output = []
    for y in range(height):
        for x in range(width):
            samples = []
            for dy in (F(1, 4), F(3, 4)):
                for dx in (F(1, 4), F(3, 4)):
                    point = (x + dx, y + dy)
                    dst = [F(0), F(0), F(0), F(0)]
                    for axis, (a, b, c), area in normalized:
                        boundaries = ((b, c), (c, a), (a, b))
                        weights = [edge(start, end, point) for start, end in boundaries]
                        if any(w < 0 or (w == 0 and not owns(start, end))
                               for w, (start, end) in zip(weights, boundaries)):
                            continue
                        uv = [sum(w * vertex[channel] for w, vertex in zip(weights, (a, b, c))) / area
                              for channel in (2, 3)]
                        u, v = (n // 1 for n in uv)
                        sx = u % image["width"] if axis == "s" else max(0, min(image["width"] - 1, u))
                        sy = v % image["height"] if axis == "t" else max(0, min(image["height"] - 1, v))
                        i = (sy * image["width"] + sx) * 4
                        src = image["rgba"][i:i + 4]
                        alpha = F(src[3], 255)
                        dst = [src[k] * alpha + dst[k] * (1 - alpha) for k in range(3)] + [
                            alpha + dst[3] * (1 - alpha)]
                    samples.append(dst)
            alpha = sum(sample[3] for sample in samples)
            output.extend([byte(sum(sample[k] for sample in samples) / alpha) if alpha else 0
                           for k in range(3)])
            output.append(byte(alpha * F(255, 4)))
    return output

base = lambda axis: [(axis, face["vertices"]) for face in scene["layers"]]
a = [[F(0), F(0), F(-1, 2), F(-1, 2)],
     [F(65, 8), F(0), F(5, 2), F(-1, 2)],
     [F(0), F(65, 8), F(-1, 2), F(5, 2)]]
b = [[F(0), F(0), F(3, 4), F(3, 4)],
     [F(65, 8), F(0), F(7, 4), F(3, 4)],
     [F(0), F(65, 8), F(3, 4), F(7, 4)]]
variants = {"repeat_s": base("s"), "repeat_t": base("t"),
            "overlap_st": [("s", a), ("t", b)], "overlap_ts": [("t", b), ("s", a)]}
result = {}
for name, layers in variants.items():
    data = render(layers)
    result[name] = {"sha256": hashlib.sha256(bytes(data)).hexdigest(), "rgba": data}
assert result["overlap_st"]["rgba"] != result["overlap_ts"]["rgba"]
assert result["repeat_s"]["rgba"] != result["repeat_t"]["rgba"]
output = json.dumps(result, indent=2) + "\n"
if sys.argv[1:] == ["--write"]:
    (HERE / "ifc-cpu-texture-oracle.expected.json").write_text(output)
elif not sys.argv[1:]:
    assert json.loads((HERE / "ifc-cpu-texture-oracle.expected.json").read_text()) == result
    print(json.dumps({key: value["sha256"] for key, value in result.items()}))
else:
    raise SystemExit("usage: ifc-cpu-texture-oracle.py [--write]")
