"""🔎 Retro-f study reader: rest frames, boxes per scale and the rest extents of the realistic solids of the asked scales, compactly. Run: python3 retro-f-look.py <slug> [scale …]"""
import json, sys
from pathlib import Path
d = json.loads((Path(__file__).resolve().parent.parent / "🗑️generated" / "retro" / "retro-f" / f"study-{sys.argv[1]}.json").read_text())
f = lambda v: ",".join(f"{x:.3f}" for x in v)
print(d["id"], d["defaultPose"], d["poses"], d["clips"], d["materials"])
for b, r in d["rest"].items():
    if any(k in b for k in ("thumb", "index", "middle-", "ring", "little", "-r")) and b not in ("arm-r",):
        continue
    print(f"{b:16s} o({f(r['o'])}) u({f(r['u'])}) L{r['length']:.3f} <{r['parent']}")
for s, v in d["scales"].items():
    print(s, v["validRange"], "3D", v["bounds3"], "default", {k: x["box"] for k, x in v["default"].items()}, "rest", {k: x["box"] for k, x in v["rest"].items()})
for scale in sys.argv[2:]:
    print("--", scale)
    for s in d["scales"][scale]["solids"]:
        if not any(k in s[2] for k in ("thumb", "index", "middle-", "ring", "little")) and not s[0].endswith("-r"):
            print(s[0], s[1], s[2], s[4], [[round(x, 2) for x in c] for c in s[6]])
