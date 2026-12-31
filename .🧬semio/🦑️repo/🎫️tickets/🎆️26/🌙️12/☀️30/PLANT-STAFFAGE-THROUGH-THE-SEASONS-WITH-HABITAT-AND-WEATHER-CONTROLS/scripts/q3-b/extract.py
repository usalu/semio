"""📋️ extract.py <asset> <pristine asset json>: writes <asset>-authored.json, the ellipsoids and capsules of the asset as its author set them (per scale: id → kind, bone, radii or ends, translation, rotation), the fixed table the rewriter of that asset shapes its tufts and curved axes from."""
import json, sys
asset, src = sys.argv[1], sys.argv[2]
a = json.load(open(src))["asset"]
out = {}
for scale, v in a["volumes"].items():
    rows = {}
    for s in v.get("body", []):
        if s["kind"] == "ellipsoid": rows[s["id"]] = {"kind": "ellipsoid", "bone": s["bone"], "material": s["material"], "radii": s["radii"], "translation": s.get("transform", {}).get("translation", [0, 0, 0]), **({"rotation": s["transform"]["rotation"]} if "rotation" in s.get("transform", {}) else {})}
        if s["kind"] == "capsule": rows[s["id"]] = {"kind": "capsule", "bone": s["bone"], "material": s["material"], "p0": s["p0"], "p1": s["p1"], "r0": s["r0"], "r1": s["r1"]}
    out[scale] = rows
json.dump(out, open(f"{asset}-authored.json", "w"), indent=1)
print({k: len(v) for k, v in out.items()})
