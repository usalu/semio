"""🦴 Prints the rest frames (origin, u, v, w, length, parent) and the ruler of an asset from its frames file (aquarell worker e): python3 🔎️frames-e.py <slug>"""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
data = json.load(open(os.path.join(HERE, "../🗑️generated/aquarell/frames", sys.argv[1] + ".json"), encoding="utf-8"))
f = lambda v: "(" + ",".join(f"{c:.3f}" for c in v) + ")"
print("default", data["defaultPose"], "materials", data["materials"])
for scale, ruler in data["ruler"].items():
    print(scale, ruler["validRange"], {k: [round(c, 3) for c in v] for k, v in (ruler["views"] or {}).items()}, "rest", json.dumps(ruler["rest"]))
for id, bone in data["bones"].items():
    if any(k in id for k in ("thumb", "index", "middle-", "ring", "little")) and len(sys.argv) < 3: continue
    fr = bone["frame"]
    print(f"{id:22s} <- {str(bone['parent']):18s} L {bone['lengthM']:.3f} o {f(fr['o'])} u {f(fr['u'])} v {f(fr['v'])} w {f(fr['w'])}")
