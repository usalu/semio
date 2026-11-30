"""🔎 Inspect the rig and the realistic 1:50 geometry of the approval assets (aquarell modelling aid)."""
import json, sys, collections
S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/"
ASSETS = ["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"]
which = sys.argv[1:] or ASSETS
for a in ASSETS:
    if not any(w in a for w in which): continue
    d = json.load(open(S + a + "/🔣️.json"))
    asset = d["asset"]
    print("=====", a, list(asset.keys()))
    print("dimensions", json.dumps(asset.get("dimensions"), ensure_ascii=False))
    print("presentation", json.dumps(asset.get("presentation"), ensure_ascii=False)[:400])
    rig = asset["rig"]
    print("rig keys", [k for k in rig if k != "bones"], {k: rig[k] for k in rig if k not in ("bones", "anchors")})
    for b in rig["bones"]:
        print("  bone", b["id"], "<-", b["parent"], {k: b[k] for k in ("x", "y", "z", "angleDeg", "abductionDeg", "twistDeg", "lengthM") if k in b}, b["joint"].get("type"))
    print("anchors", json.dumps(rig.get("anchors"), ensure_ascii=False)[:600])
    rep = asset["representations"]["50"]
    print("rep keys", list(rep.keys()), rep.get("status"), rep.get("validRange"), "pens", rep.get("pens"), "sections", rep.get("sections"))
    print("hatches", json.dumps(rep.get("hatches"), ensure_ascii=False)[:500])
    for v in ("elevation", "front", "plan"):
        shapes = rep["geometry"][v]
        kinds = collections.Counter(s["kind"] for s in shapes)
        solids = collections.Counter((s.get("solid") or {}).get("kind", "-") for s in shapes)
        bones = collections.Counter(s["bone"] for s in shapes)
        print(" ", v, len(shapes), dict(kinds), dict(solids))
        print("    bones", dict(bones))
    print("poses", [(p["id"], list(p.get("bones", {}).keys())[:6]) for p in asset.get("poses", [])][:12])
    print("clips", [c["id"] for c in asset.get("clips", [])])
