"""🔎 Retro-b study reader: prints the rest frames and the realistic extents of a study file compactly. Run: python3 retro-b-look.py <study.json> [frames|boxes|solids <scale>|shapes <scale> <view> <default|rest>]"""
import json, sys
d = json.load(open(sys.argv[1]))
what = sys.argv[2] if len(sys.argv) > 2 else "frames"
f = lambda v: "(" + ",".join(f"{x:.3f}" for x in v) + ")"
if what == "frames":
    print(d["id"], d["defaultPose"], d["dimensions"], d["materials"], d["poses"][:8], d["clips"])
    for b, r in d["rest"].items():
        print(f"{b:22s} o{f(r['o'].values() if isinstance(r['o'],dict) else r['o'])} u{f(r['u'].values() if isinstance(r['u'],dict) else r['u'])} v{f(r['v'].values() if isinstance(r['v'],dict) else r['v'])} len {r['length']:.3f} parent {r['parent']}")
elif what == "boxes":
    for s, v in d["scales"].items():
        print(s, v["validRange"], "3D", v["bounds3"])
        for p in ("default", "rest"):
            print("  ", p, {k: x["box"] for k, x in v[p].items()}, {k: len(x["shapes"]) for k, x in v[p].items()})
elif what == "solids":
    for s in d["scales"][sys.argv[3]]["solids"]:
        print(s)
elif what == "shapes":
    for s in d["scales"][sys.argv[3]][sys.argv[5]][sys.argv[4]]["shapes"]:
        print(s)
elif what == "decisions":
    print(json.dumps(d["scales"][sys.argv[3]]["decisions"], ensure_ascii=False, indent=1))
