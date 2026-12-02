"""🦴️ Prints the grounded rest joints of a study dump (`c-study.ts`) with millimetre precision, and the posed joints of the default pose.

Usage: python3 c-rest.py <slug> [scale]
"""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
d = json.load(open(os.path.join(HERE, "../🗑️generated/manga/c", f"study-{sys.argv[1]}.json")))
s = d["scales"][sys.argv[2] if len(sys.argv) > 2 else "50"]
f = lambda v: "(" + ",".join(f"{x:.3f}".rstrip("0").rstrip(".") for x in (v if isinstance(v, list) else [v["x"], v["y"], v["z"]])) + ")"
ax = lambda v: {(1, 0, 0): "+x", (-1, 0, 0): "-x", (0, 1, 0): "+y", (0, -1, 0): "-y", (0, 0, 1): "+z", (0, 0, -1): "-z"}.get(tuple(round(x) if abs(abs(x) - 1) < 1e-3 or abs(x) < 1e-3 else 9 for x in (v if isinstance(v, list) else [v["x"], v["y"], v["z"]])), f(v))
for b in d["bones"]:
    r, p = s["restFrames"][b["id"]], s["posedFrames"][b["id"]]
    print(f'{b["id"]:<20} L{b["lengthM"]:.3f} o{f(r["o"])} u{ax(r["u"])} v{ax(r["v"])} | pose o{f(p["o"])} u{f(p["u"])}')
