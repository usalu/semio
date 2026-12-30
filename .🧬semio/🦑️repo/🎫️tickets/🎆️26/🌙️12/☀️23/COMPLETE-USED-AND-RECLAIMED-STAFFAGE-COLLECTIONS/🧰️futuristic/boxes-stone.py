"""📦 Prints one line per realistic body solid of a scale with its bone-local box (u, v, w): `python3.12 boxes-stone.py <folder>/<slug> <scale>`."""
import json, sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
asset = json.loads((K.parents[6] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog" / sys.argv[1] / "🔣️.json").read_text(encoding="utf-8"))["asset"]
for b in asset["volumes"][sys.argv[2]]["body"]:
    kind, note = b["kind"], ""
    if kind == "extrude":
        p, a, z = b["profile"], b.get("plane", "xy"), (b["from"], b["to"])
        first, second = [q[0] for q in p], [q[1] for q in p]
        box = {"xy": (first, second, z), "zx": (second, z, first), "yz": (z, first, second)}[a]
        note = f"{a} n={len(p)}" + (f" taper {b['taperTo']}" if "taperTo" in b else "") + (" holes" if "holes" in b else "")
    elif kind == "box":
        t, s = b.get("transform", {}).get("translation", [0, 0, 0]), b["size"]
        box = [(t[i] - s[i] / 2, t[i] + s[i] / 2) for i in range(3)]
    elif kind == "revolve":
        o, ax, p = b.get("origin", [0, 0, 0]), b["axis"], b["profile"]
        r, l0, l1 = max(q[1] for q in p), min(q[0] for q in p), max(q[0] for q in p)
        box = [(o[i] + l0, o[i] + l1) if ax[i] else (o[i] - r, o[i] + r) for i in range(3)]
        note = f"axis {ax} r {r}"
    else:
        box, note = [(0, 0)] * 3, json.dumps(b)[:160]
    extra = " ".join(f"{k}={json.dumps(b[k])[:70]}" for k in ("repeat", "transform") if k in b and not (k == "transform" and kind == "box" and list(b[k]) == ["translation"]))
    print(f"{b['id']:<22}{b['bone']:<8}{b['material']:<20}{kind[:3]} " + " ".join(f"{min(c):.3f}..{max(c):.3f}" for c in box) + f" {note} {extra}")
