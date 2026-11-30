"""✏️ Redraws the futuristic cat in 2D where its 3D body was reshaped to stay above the ground in every pose (rump cut back under the tail, slimmer tail, fore limbs shaved on the palmar side, fore paws with chamfered soles); patches the shapes in place and keeps every other line of the rendition."""
import json, math, re
S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🐕️animals/domestic-cat/🎭️styles/futuristic/🔣️.json"

def local(o, u, points):
    n = math.hypot(*u)
    u = (u[0] / n, u[1] / n)
    v = (-u[1], u[0])
    return [[round((x - o[0]) * u[0] + (y - o[1]) * u[1], 4) + 0, round((x - o[0]) * v[0] + (y - o[1]) * v[1], 4) + 0] for x, y in points]

rump = local((0, 0), (0.9487, 0.3162), [[-0.047, -0.02], [-0.047, 0.005], [-0.021, 0.031], [0.05, 0.031], [0.05, -0.094], [0.032, -0.094]])
paw = local((0.2303, -0.2211), (0.9799, -0.1994), [[0.222, -0.2342], [0.258, -0.2342], [0.262, -0.231], [0.262, -0.223], [0.249, -0.209], [0.219, -0.209], [0.219, -0.232]])
forearm = [[0.0002, 0.0174], [0, -0.0116], [0.0863, -0.009], [0.0864, 0.015]]
metacarpus = [[-0.0019, 0.0145], [-0.0016, -0.0095], [0.0361, -0.0083], [0.0358, 0.0133]]
TAIL = [(0.006, 0.06, 0.0145, 0.012), (0.005, 0.06, 0.011, 0.0105), (0.005, 0.058, 0.0105, 0.0105), (0.005, 0.053, 0.0105, 0.01), (0.013, 0.058, 0.01, 0.007)]
tail = {f"tail-{i + 1}": [[u0, 0], [u0, r0], [u1, r1], [u1, 0]] for i, (u0, u1, r0, r1) in enumerate(TAIL)}
REDRAWN = {
    "elevation": {"rump": rump, "forearm-ff": forearm, "forearm-fn": forearm, "metacarpus-ff": metacarpus, "metacarpus-fn": metacarpus, "paw-ff": paw, "paw-fn": paw, **tail},
    "front": dict(tail),
    "plan": dict(tail),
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
            assert len(shape["points"]) >= 3
            shape["points"] = REDRAWN[view][shape["id"]]
            lines[i] = line[: len(line) - len(line.lstrip())] + json.dumps(shape, ensure_ascii=False, separators=(",", ":")) + ("," if line.rstrip().endswith(",") else "")
            done += 1
assert done == 22, done
text = "\n".join(lines)
json.loads(text)
open(S, "w", encoding="utf8").write(text)
print("redrawn", done)
