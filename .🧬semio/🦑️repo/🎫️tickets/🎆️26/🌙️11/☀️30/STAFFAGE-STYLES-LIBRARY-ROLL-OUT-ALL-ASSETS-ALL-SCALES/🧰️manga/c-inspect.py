"""🔎️ Prints a study dump of `c-study.ts` in a readable form: bones with rest and posed frames, realistic shapes and solids per scale.

Usage: python3 c-inspect.py <slug> [bones|shapes|solids|boxes] [scale] [view]
"""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
slug = sys.argv[1]
what = sys.argv[2] if len(sys.argv) > 2 else "bones"
scale = sys.argv[3] if len(sys.argv) > 3 else "50"
d = json.load(open(os.path.join(HERE, "../🗑️generated/manga/c", f"study-{slug}.json")))
s = d["scales"][scale]
f3 = lambda v: "(" + ",".join(f"{x:.2f}" for x in (v if isinstance(v, list) else [v["x"], v["y"], v["z"]])) + ")"
if what == "bones":
    print(d["dimensions"], "default", d["defaultPose"], "lift", s["lift"], "materials", d["materials"])
    print("poses", d["poses"], "clips", d["clips"])
    for b in d["bones"]:
        rf, pf = s["restFrames"][b["id"]], s["posedFrames"][b["id"]]
        print(f'{b["id"]:<22} p={str(b["parent"]):<16} L={b["lengthM"]:.3f} rest o{f3(rf["o"])} u{f3(rf["u"])} v{f3(rf["v"])} w{f3(rf["w"])} | pose o{f3(pf["o"])} u{f3(pf["u"])} v{f3(pf["v"])}')
elif what == "shapes":
    for view in ([sys.argv[4]] if len(sys.argv) > 4 else ["elevation", "front", "plan"]):
        print("==", view, s["boxes"][view], "rest", s["restBoxes"][view])
        for e in s["shapes"][view]:
            print(f'  {e["id"]:<34} {e["bone"]:<20} {e["kind"]:<8} {e["role"]:<8} z={e["z"]:<5} t={e["tone"]} {e.get("solid") or ""} {e["box"]}')
elif what == "solids":
    print("bodyRest", s["bodyRest"])
    for e in s["solids"]:
        b = e["box"]
        print(f'  {e["id"]:<34} {e["bone"]:<20} {e["kind"]:<9} {e["role"]:<8} {e["material"]:<16} t={e["tone"]} {[round(x, 3) for x in (b["min"] + b["max"])] if b and "min" in b else b} {"W" if e.get("weights") else ""}')
elif what == "boxes":
    for k in ("50", "100", "200", "500"):
        print(k, d["scales"][k]["validRange"], d["scales"][k]["boxes"], "body", d["scales"][k]["bodyRest"], {v: len(x) for v, x in d["scales"][k]["shapes"].items()}, len(d["scales"][k]["solids"]))
