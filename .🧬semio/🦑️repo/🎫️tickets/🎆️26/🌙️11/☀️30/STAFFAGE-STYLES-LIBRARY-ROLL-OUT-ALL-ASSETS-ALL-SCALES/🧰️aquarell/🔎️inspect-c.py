"""🔎 Inspects rig, materials and the realistic representations and volumes at every scale of human assets (aquarell worker c): python3 🔎️inspect-c.py <slug> [brief|rig|rep <scale>|vol <scale>]"""
import json, sys, collections
S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/"
slug, mode, *rest = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else "brief"), *sys.argv[3:]
asset = json.load(open(S + slug + "/🔣️.json"))["asset"]
if mode == "brief":
    print("keys", list(asset))
    print("title", asset.get("title"), "dimensions", json.dumps(asset.get("dimensions"), ensure_ascii=False))
    print("materials", [m["id"] for m in asset["materials"]])
    print("poses", [p["id"] for p in asset.get("poses", [])], "default", asset.get("defaultPose") or asset.get("presentation"))
    print("clips", [c["id"] for c in asset.get("clips", [])])
    for k, rep in asset["representations"].items():
        g = rep["geometry"]
        print("rep", k, rep.get("status"), rep.get("validRange"), {v: len(g[v]) for v in g}, "bones", sorted({s["bone"] for v in g for s in g[v]}).__len__())
    for k, vol in asset["volumes"].items():
        print("vol", k, list(vol), len(vol["body"]), collections.Counter(s["kind"] for s in vol["body"]))
if mode == "rig":
    rig = asset["rig"]
    print({k: rig[k] for k in rig if k not in ("bones", "anchors")})
    for b in rig["bones"]:
        print(" ", b["id"], "<-", b["parent"], {k: b[k] for k in ("x", "y", "z", "angleDeg", "abductionDeg", "twistDeg", "lengthM") if k in b}, b["joint"].get("type"))
    for p in asset.get("poses", []):
        print("pose", p["id"], json.dumps(p.get("bones", p), ensure_ascii=False)[:700])
if mode == "rep":
    rep = asset["representations"][rest[0]]
    print({k: (v if k != "geometry" else "...") for k, v in rep.items() if k not in ("hatches",)})
    for v, shapes in rep["geometry"].items():
        print("==", v, len(shapes))
        for s in shapes:
            print("  ", s["id"], s["kind"], s["bone"], s.get("role"), s.get("z"), s.get("tone"), s.get("material"), json.dumps({k: s[k] for k in s if k not in ("id", "kind", "bone", "role", "z", "tone", "material", "filled", "region", "regions")}, ensure_ascii=False)[:int(rest[1]) if len(rest) > 1 else 110])
if mode == "vol":
    vol = asset["volumes"][rest[0]]
    print(json.dumps(vol.get("decisions"), ensure_ascii=False)[:1500])
    for s in vol["body"]:
        print("  ", s["id"], s["kind"], s["bone"], s.get("material"), s.get("role"), json.dumps({k: s[k] for k in s if k not in ("id", "kind", "bone", "role", "tone", "material")}, ensure_ascii=False)[:int(rest[1]) if len(rest) > 1 else 160])
