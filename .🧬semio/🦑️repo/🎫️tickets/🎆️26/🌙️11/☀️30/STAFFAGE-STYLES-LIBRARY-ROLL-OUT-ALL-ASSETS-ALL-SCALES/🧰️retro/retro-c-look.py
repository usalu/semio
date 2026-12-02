"""🔎 Retro-c study reader: rest frames (origin, u, length), boxes per scale and the rest extents of the realistic solids of one scale, compactly. Run: python3 retro-c-look.py <slug> [scale]"""
import json, sys
from pathlib import Path
d = json.loads((Path(__file__).resolve().parent.parent / "🗑️generated" / "retro" / "retro-c" / f"study-{sys.argv[1]}.json").read_text())
f = lambda v: ",".join(f"{x:.3f}" for x in v)
print(d["id"], d["defaultPose"], d["poses"], d["clips"])
for b, r in d["rest"].items():
    print(f"{b:16s} o({f(r['o'])}) u({f(r['u'])}) L{r['length']:.3f} <{r['parent']}")
for s, v in d["scales"].items():
    print(s, "3D", v["bounds3"], "default", {k: x["box"] for k, x in v["default"].items()})
if len(sys.argv) > 2:
    for s in d["scales"][sys.argv[2]]["solids"]:
        print(s[0], s[1], s[2], s[4], s[6])
