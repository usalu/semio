"""🧪️ Checks the kit's geometry vectors against scipy and numpy: `python3 check.py <vectors.json>` (written by `node vectors.ts`)."""
import json, sys
import numpy as np
from scipy.spatial.transform import Rotation

data = json.load(open(sys.argv[1], encoding="utf8"))
worst = {"facing": 0.0, "exit": 0.0, "turn": 0.0}
for case in data["cases"]:
    frame = case["frame"]
    basis = np.array([frame["u"], frame["v"], frame["w"]])
    x = np.array(case["x"]); x /= np.linalg.norm(x)
    y = np.array(case["y"]); y = y - x * (y @ x); y /= np.linalg.norm(y)
    want = basis @ np.column_stack([x, y, np.cross(x, y)])
    got = Rotation.from_quat(case["quaternion"]).as_matrix()
    worst["facing"] = max(worst["facing"], float(np.abs(want - got).max()))
    mass = case["mass"]
    d = np.array(case["direction"])
    local = (np.array(mass["axes"]) @ d) / np.array(mass["radii"])
    worst["exit"] = max(worst["exit"], abs(1 / np.linalg.norm(local) - case["exit"]))
    turned = Rotation.from_rotvec(np.array(case["axis"]) * case["angle"]).apply(case["x"])
    worst["turn"] = max(worst["turn"], float(np.abs(turned - np.array(case["turned"])).max()))
def fnv(key):
    h = 2166136261
    for c in key.encode("utf-16-le")[::2] if False else [ord(ch) for ch in key]:
        h = ((h ^ c) * 16777619) & 0xFFFFFFFF
    h = ((h ^ (h >> 15)) * 2246822507) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 3266489909) & 0xFFFFFFFF
    return (h ^ (h >> 16)) / 4294967296
worst["rnd"] = max(abs(fnv(entry["key"]) - entry["value"]) for entry in data["rnd"])
limits = {"facing": 2e-4, "exit": 1e-9, "turn": 1e-9, "rnd": 0.0}
for name, value in worst.items():
    print(f"{'ok  ' if value <= limits[name] else 'FAIL'} {name}: worst deviation {value:.2e} (limit {limits[name]:.0e})")
sys.exit(0 if all(worst[n] <= limits[n] for n in limits) else 1)
