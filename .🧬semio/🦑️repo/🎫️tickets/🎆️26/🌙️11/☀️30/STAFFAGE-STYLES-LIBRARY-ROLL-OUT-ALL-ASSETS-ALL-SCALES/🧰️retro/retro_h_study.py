"""🧭 Light study sheet of a house without the engine: rest frames of the rig and the material ids, read from the realistic file. `python3 retro_h_study.py <slug>...` writes `../🗑️generated/retro/houses/study-<slug>.json` unless a full sheet of `retro-c-study.ts` is there; `--check` compares the frames with existing full sheets."""
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CATALOG = HERE.parents[7] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses"
OUT = HERE.parent / "🗑️generated" / "retro" / "houses"


def frames(asset):
    """🦴 Rest frame of every bone: the offset in the frame of the parent, then abduction about up, angle about across, twist about along."""
    rest = {}
    add = lambda a, b, p, q: tuple(round(p * a[i] + q * b[i], 6) for i in range(3))
    for bone in asset["rig"]["bones"]:
        parent = rest.get(bone.get("parent"))
        if parent is None:
            o, u, v, w = (bone.get("x", 0), bone.get("y", 0), bone.get("z", 0)), (1, 0, 0), (0, 1, 0), (0, 0, 1)
        else:
            o = tuple(round(parent["o"][i] + bone.get("x", 0) * parent["u"][i] + bone.get("y", 0) * parent["v"][i] + bone.get("z", 0) * parent["w"][i], 6) for i in range(3))
            u, v, w = parent["u"], parent["v"], parent["w"]
        b, a, t = (math.radians(bone.get(k, 0)) for k in ("abductionDeg", "angleDeg", "twistDeg"))
        u, w = add(u, w, math.cos(b), math.sin(b)), add(u, w, -math.sin(b), math.cos(b))
        u, v = add(u, v, math.cos(a), math.sin(a)), add(u, v, -math.sin(a), math.cos(a))
        v, w = add(v, w, math.cos(t), -math.sin(t)), add(v, w, math.sin(t), math.cos(t))
        rest[bone["id"]] = {"o": list(o), "u": list(u), "v": list(v), "w": list(w), "length": bone.get("lengthM"), "parent": bone.get("parent")}
    return rest


if __name__ == "__main__":
    check = "--check" in sys.argv
    for slug in [a for a in sys.argv[1:] if not a.startswith("--")]:
        asset = json.loads((CATALOG / slug / "🔣️.json").read_text())["asset"]
        rest = frames(asset)
        path = OUT / f"study-{slug}.json"
        full = json.loads(path.read_text()) if path.exists() else None
        if check:
            worst = max(abs(a - b) for id, f in full["rest"].items() for k in "ouvw" for a, b in zip(f[k], rest[id][k]))
            print(slug, "frames differ by at most", round(worst, 5))
        elif full is not None and "scales" in full:
            print(slug, "keeps its full sheet")
        else:
            OUT.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps({"id": slug, "light": True, "materials": [m["id"] for m in asset["materials"]], "rest": rest}))
            print(slug, "light sheet written")
