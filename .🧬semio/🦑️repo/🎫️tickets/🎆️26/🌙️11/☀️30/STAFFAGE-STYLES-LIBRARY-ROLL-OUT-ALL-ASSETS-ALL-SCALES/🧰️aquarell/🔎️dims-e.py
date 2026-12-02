"""📏 Prints the measures of the realistic body of one scale, one line per solid (bone, material, extent along the bone, largest half extents), so the sizes of garments and props can be read (aquarell worker e): python3 🔎️dims-e.py <slug> <scale> [filter]"""
import json, sys
S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/"
asset = json.load(open(S + sys.argv[1] + "/🔣️.json"))["asset"]
f = lambda v: "(" + ",".join(f"{c:.3f}" for c in v) + ")"
for s in asset["volumes"][sys.argv[2]]["body"]:
    if len(sys.argv) > 3 and sys.argv[3] not in s["id"] and sys.argv[3] not in s["bone"]: continue
    head = f"{s['id']:24s} {s['bone']:14s} {s.get('material', ''):16s} {s['kind'][:5]:5s}"
    if s["kind"] == "loft":
        q = s["sections"]
        print(head, f"n{len(q)} {f(q[0]['at'])}..{f(q[-1]['at'])} rx {max(c['rx'] for c in q):.3f} ry {max(c['ry'] for c in q):.3f} first {q[0]['rx']:.3f}/{q[0]['ry']:.3f} last {q[-1]['rx']:.3f}/{q[-1]['ry']:.3f}", "rot" if "rotation" in q[0] else "", json.dumps(s.get("transform"))[:90] if s.get("transform") else "", "W" if s.get("weights") else "")
    else:
        print(head, json.dumps({k: v for k, v in s.items() if k not in ("id", "bone", "material", "kind", "role", "tone", "region", "regions")})[:230])
