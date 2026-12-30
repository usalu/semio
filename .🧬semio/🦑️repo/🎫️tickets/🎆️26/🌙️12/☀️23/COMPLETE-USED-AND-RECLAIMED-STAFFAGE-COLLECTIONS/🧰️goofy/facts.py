"""🦴 Prints the bone frames, materials, poses, clips and realistic boxes per scale of the assets named: `python3 facts.py <folder>/<slug> …`."""
import json
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from board import frames_of

for slug in sys.argv[1:]:
    data = frames_of(slug)
    print(slug, sorted(data))
    for key, value in data.items():
        if key == "bones":
            for bone, frame in value.items():
                print("  bone", bone, json.dumps(frame))
        elif key == "real":
            for scale, real in value.items():
                print("  real", scale, json.dumps(real))
        else:
            print(" ", key, json.dumps(value, ensure_ascii=False)[:600])
