"""🛌️ The quilt baffles of `sleeping-person` that lie beside their body, as skinned lofts: baffles.py <cluster folder> [share] reads the clusters above `share` (default 0.6) of the limit, takes every baffle shape a cluster names (inside it or within 3 mm at 1:50), and writes its loft into `shapes` of `people/sleeping-person.json` (scale → view → shapes, replaced by id). The body of a baffle is a mound over a triangle (a polyhedron); the earlier drawing was the prism of that triangle up to the highest point of the mound, up to 15 mm above the body where the mound is low. As `🧰️matrix/MH-5/quilt.py` did for the flat baffles, the polyhedron is cut at nine stations, the first and the last on its two ends (an inset would leave a slit of a cell between neighbours in the plan), and every cut becomes the superellipse of its box, with the skin weights of the body: stations along u for a baffle named in the side elevation (the cuts then give the true height at each station of that view), along w for one named in the front. A baffle named in both views gets the loft of each view; the plan takes the one of the side elevation. It only adds; a baffle already in the recipe keeps its entry unless a new view names it."""
import glob, json, os, re, sys
folder = sys.argv[1]; share = float(sys.argv[2]) if len(sys.argv) > 2 else 0.6
name = "sleeping-person"; here = os.path.dirname(os.path.abspath(__file__))
trial = os.path.join(folder, f"{name}.json")
a = json.load(open(trial if os.path.exists(trial) else glob.glob(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/{name}/🔣️.json")[0]))["asset"]
path = os.path.join(here, "people", f"{name}.json")
recipe = json.load(open(path)) if os.path.exists(path) else {}
named = recipe.setdefault("baffles", {})
scale = view = None
for file in sorted(glob.glob(os.path.join(folder, f"{name}-*-*.txt")) + glob.glob(os.path.join(folder, f"guard-{name}.txt"))):
    lines = open(file).read().splitlines()
    for i, line in enumerate(lines):
        m = re.match(r"^(?:== |\S+ )1:(\d+) (elevation|front|plan): largest distance", line)
        if m: scale, view = m.group(1), m.group(2); continue
        m = re.match(r"^#\d+ \d+ cells, worst ([\d.]+) mm", line)
        if not (m and scale) or float(m.group(1)) < share * 15 * int(scale) / 50 or view == "plan": continue
        for part in lines[i + 1].split(": ", 1)[1].split("; "):
            pm = re.match(r"(baffle-[\d-]+)@\S+ .*?(\d+)mm$", part)
            if pm and (" in " in part or int(pm.group(2)) <= 3 * int(scale) / 50):
                views = named.setdefault(scale, {}).setdefault(pm.group(1), [])
                if view not in views: views.append(view)
def loft(scale, sid, axis, like):
    d = next(x for x in a["volumes"][scale]["body"] if x["id"] == sid); V, F = d["vertices"], d["triangles"]
    k = 0 if axis == "u" else 2; o = 2 - k; n = 8
    lo, hi = min(p[k] for p in V), max(p[k] for p in V); sections = []
    for s in range(n + 1):
        t = lo if s == 0 else hi if s == n else lo + (hi - lo) * s / n; cut = []
        for f in F:
            for x, y in zip(f, f[1:] + f[:1]):
                p, q = V[x], V[y]
                if (p[k] - t) * (q[k] - t) <= 0 and p[k] != q[k]:
                    r = (t - p[k]) / (q[k] - p[k]); cut.append((p[1] + r * (q[1] - p[1]), p[o] + r * (q[o] - p[o])))
        v0, v1 = min(c[0] for c in cut), max(c[0] for c in cut); w0, w1 = min(c[1] for c in cut), max(c[1] for c in cut)
        at = [t, (v0 + v1) / 2, (w0 + w1) / 2] if k == 0 else [(w0 + w1) / 2, (v0 + v1) / 2, t]
        rv, rw = max((v1 - v0) / 2, 5e-4), max((w1 - w0) / 2, 5e-4)
        sections.append({"at": [round(x, 5) for x in at], "rx": round(rv if k == 0 else rw, 5), "ry": round(rw if k == 0 else rv, 5), "exponent": 6, "rotation": [0.5, 0.5, 0.5, 0.5] if k == 0 else [0, 0, 0, 1]})
    return {"id": sid, "kind": "loft", "bone": like["bone"], **{q: like[q] for q in ("role", "z", "filled", "tone", "region", "material", "penMm") if q in like}, "sections": sections, "weights": d["weights"]}
shapes = {}
for scale, baffles in named.items():
    g = a["representations"][scale]["geometry"]
    for sid, views in sorted(baffles.items()):
        for v in ("elevation", "front", "plan"):
            axis = ("u" if "elevation" in views else "w") if v != "front" else ("w" if "front" in views else "u")
            like = next(x for x in g[v] if x["id"] == sid)
            shapes.setdefault(scale, {}).setdefault(v, []).append(loft(scale, sid, axis, like))
recipe["shapes"] = shapes
open(path, "w").write(json.dumps(recipe, ensure_ascii=False) + "\n")
print({scale: len(b) for scale, b in named.items()}, "baffles named")
