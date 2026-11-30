"""🔎️ Prints rig, materials, dimensions and realistic body solids of the approval assets."""
import json, sys, glob
S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
what = sys.argv[1]
names = sys.argv[2:] or ["standing-adult", "apple-tree", "domestic-cat", "cafe-chair", "city-car", "street-lamp"]
for n in names:
    p = glob.glob(f"{S}/*/{n}/🔣️.json")[0]
    a = json.load(open(p))["asset"]
    print("=====", n, a["dimensions"], a["presentation"])
    if what == "rig":
        print("materials", [m["id"] for m in a["materials"]])
        print("rig", a["rig"]["kind"], a["rig"]["root"])
        for b in a["rig"]["bones"]:
            print("  ", b["id"], "<", b["parent"], {k: b[k] for k in b if k in ("x", "y", "z", "angleDeg", "lengthM")}, b["joint"]["type"])
        print("poses", [q["id"] for q in a["poses"]])
        print("clips", [q["id"] for q in a["clips"]])
        dp = [q for q in a["poses"] if q["id"] == a["presentation"]["defaultPose"]][0]
        print("default", dp.get("bones"), dp.get("root"))
    if what == "body":
        for s in a["volumes"]["50"]["body"]:
            d = {k: v for k, v in s.items() if k not in ("material", "role", "tone")}
            print("  ", json.dumps(d, ensure_ascii=False)[:420])
    if what == "2d":
        r = json.load(open(glob.glob(f"{S}/*/{n}/🎭️styles/futuristic/🔣️.json")[0]))["rendition"]
        print(list(r))
        for view, shapes in r["representations"]["50"]["geometry"].items():
            print(" --", view, len(shapes))
            for s in shapes:
                print("  ", json.dumps(s, ensure_ascii=False)[:520])
