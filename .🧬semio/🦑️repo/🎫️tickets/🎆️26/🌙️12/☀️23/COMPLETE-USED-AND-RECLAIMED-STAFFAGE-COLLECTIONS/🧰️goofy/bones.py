"""🦴️ Lists per goofy rendition and scale the bones that carry a solid in the realistic body of that scale but none in goofy: where a pose moves such a bone, its part is missing there. `python3 bones.py [slug...]`"""
import json, pathlib, sys
K = pathlib.Path(__file__).parent.parent
S = pathlib.Path(__file__).resolve().parents[8] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
bones_of = lambda entry: {solid.get("bone") for solid in (entry or {}).get("body", [])} - {None}
for row in json.loads((K / "assign.json").read_text()):
    base = S / row["folder"] / row["slug"]
    styled = base / "🎭️styles/goofy/🔣️.json"
    if not styled.exists() or (sys.argv[1:] and row["slug"] not in sys.argv[1:]):
        continue
    asset = json.loads((base / "🔣️.json").read_text()); asset = asset.get("asset", asset)
    goofy = json.loads(styled.read_text()); goofy = goofy.get("rendition", goofy)
    real = asset.get("volumes") or asset.get("body") or {}
    real = real.get("scales", real)
    mine = goofy.get("volumes") or {}
    mine = mine.get("scales", mine)
    fine = bones_of(mine.get("50"))
    for scale in ("50", "100", "200", "500"):
        have, want = bones_of(mine.get(scale)), bones_of(real.get(scale))
        lost = sorted((want | fine) - have)
        if lost:
            print(row["slug"], "1:" + scale, f"{len(have)} of {len(want | fine)} bones dressed, bare:", " ".join(lost)[:260], "" if want else "(realistic bones unread)")
