"""🧲️ Drawn lofts that copy the sections of a body solid but not its `transform`, so the drawing sits beside its solid by that transform: moved.py [id…] lists, per person, scale and view, every loft shape whose sections equal those of a moved or turned loft solid on the same bone, with the translation in mm; the cure is the `loft` op, which moves and turns the sections."""
import glob, json, os, sys
C = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
people = sys.argv[1:] or open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "people.txt")).read().split()
total = 0
for a in people:
    asset = json.load(open(glob.glob(f"{C}/*/{a}/🔣️.json")[0]))["asset"]
    for scale, volume in asset["volumes"].items():
        moved = [b for b in volume["body"] if b["kind"] == "loft" and b.get("transform")]
        found = {}
        for view, shapes in asset["representations"][scale]["geometry"].items():
            for s in shapes:
                if s["kind"] != "loft": continue
                for b in moved:
                    if b["bone"] == s["bone"] and b["sections"] == s["sections"]: found.setdefault((s["id"], b["id"], json.dumps(b["transform"])), []).append(view)
        for (shape, solid, transform), views in found.items():
            total += 1
            t = json.loads(transform)
            print(f"{a} 1:{scale} {shape} <- {solid}: {'/'.join(views)}; moved {[round(x * 1000, 1) for x in t.get('translation', [0, 0, 0])]} mm{' and turned' if t.get('rotation') else ''}{' and scaled' if t.get('scale') else ''}")
print(f"{total} drawn lofts beside their solid")
