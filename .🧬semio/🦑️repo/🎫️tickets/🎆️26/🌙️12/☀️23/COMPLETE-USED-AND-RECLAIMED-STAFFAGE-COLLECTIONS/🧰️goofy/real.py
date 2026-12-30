"""🔎 Lists the realistic body solids of one asset at one scale, one short line each, to see what the asset keeps there: `python3 real.py <slug> <scale>`."""
import json
import pathlib
import sys

S = pathlib.Path(__file__).resolve().parents[8] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components"
asset = json.loads((S / sys.argv[1] / "🔣️.json").read_text())
asset = asset.get("asset", asset)
volume = asset["volumes"][sys.argv[2]]
print(sys.argv[1], sys.argv[2], {key: (len(value) if isinstance(value, list) else value) for key, value in volume.items() if key != "decisions"})
for solid in volume["body"]:
    rest = {key: value for key, value in solid.items() if key not in ("id", "bone", "material", "role", "paint", "tone", "title")}
    print(solid.get("id"), "|", solid.get("bone"), "|", solid.get("material"), "|", json.dumps(rest)[:230])
