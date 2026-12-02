"""📋 Retro-b brief: one compact page of a study file (frames without finger bones, boxes, the realistic parts per scale as names with rest extents). Run: python3 retro-b-brief.py <study.json> [asset.json]"""
import json, sys
d = json.load(open(sys.argv[1]))
skip = ("proximal", "middle-", "distal", "metacarpal", "lace", "phalan")
f = lambda v: ",".join(f"{x:.3f}" for x in v)
print(d["id"], d["defaultPose"], d["dimensions"], "\nmaterials", d["materials"], "\nposes", d["poses"][:10], "clips", d["clips"])
for b, r in d["rest"].items():
    if not any(s in b for s in skip):
        print(f"{b:20s} o({f(r['o'])}) u({f(r['u'])}) v({f(r['v'])}) len {r['length']:.3f} < {r['parent']}")
for s, v in d["scales"].items():
    print(s, v["validRange"], "3D", v["bounds3"], "2D default", {k: x["box"] for k, x in v["default"].items()})
for scale in ("50", "200", "500"):
    print("--", scale)
    for s in d["scales"][scale]["solids"]:
        if not any(k in s[0] for k in skip) and not (scale == "50" and s[0].endswith("-r")):
            print(" ", s[0], s[1], s[2], s[4], s[6], s[7])
