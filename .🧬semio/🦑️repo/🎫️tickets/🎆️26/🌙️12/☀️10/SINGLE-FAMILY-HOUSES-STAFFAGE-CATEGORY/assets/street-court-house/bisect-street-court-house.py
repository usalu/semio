"""🔬 Leak bisection of the thermal envelope: plugs every glazed opening of the named groups with a thick box and writes a variant of the probe document."""
import importlib.util, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sp = importlib.util.spec_from_file_location("a", os.path.join(HERE, "author-street-court-house.py")); a = importlib.util.module_from_spec(sp); sp.loader.exec_module(a)
scale, groups = int(sys.argv[1]), sys.argv[2].split(",")
doc = json.load(open(os.path.join(HERE, "🗑️generated", "probe", "🔣️.json")))
th = doc["asset"]["volumes"][str(scale)]["thermal"]
n = 0
for p in a.build(scale):
    if p.cls in ("glass", "door") and p.region and (any(p.id.startswith(g) for g in groups) != (len(sys.argv) > 3)):
        x, y, z = p.rng("x"), p.rng("y"), p.rng("z")
        g = lambda r: (r[0] - 0.3, r[1] + 0.3) if r[1] - r[0] < 0.3 else (r[0] - 0.05, r[1] + 0.05)
        x, y, z = g(x), g(y), g(z)
        ox, oy = a.ORG["house"]
        th.append({"id": f"plug-{n}", "kind": "box", "bone": "house", "material": "glass", "role": "glazing", "tone": 0.5, "size": [x[1] - x[0], y[1] - y[0], z[1] - z[0]], "transform": {"translation": [(x[0] + x[1]) / 2 - ox, (y[0] + y[1]) / 2 - oy, (z[0] + z[1]) / 2]}, "region": "glazing"})
        n += 1
json.dump(doc, open(os.path.join(HERE, "🗑️generated", "probe", "bisect.json"), "w"), ensure_ascii=False)
print("plugs", n)
