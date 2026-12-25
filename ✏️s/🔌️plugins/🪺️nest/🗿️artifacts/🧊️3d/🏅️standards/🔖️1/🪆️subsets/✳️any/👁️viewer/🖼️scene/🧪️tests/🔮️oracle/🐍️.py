"""🔮️ Independent oracle of the scene fixture: rotation matrices for the posed bounds, then the side-by-side container copies."""

import json
import pathlib
import sys

fixture = json.loads((pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))


def matrix(x, y, z, w):
    return [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]


def bounds(size, pose):
    m = matrix(pose["qx"], pose["qy"], pose["qz"], pose["qw"])
    corners = [[size[i] if c >> i & 1 else 0 for i in range(3)] for c in range(8)]
    points = [[sum(m[r][k] * p[k] for k in range(3)) + pose["xyz"[r]] for r in range(3)] for p in corners]
    return [[f(p[i] for p in points) for i in range(3)] for f in (min, max)]


failed = []
for case in fixture["bounds"]:
    got = bounds(case["size"], case["pose"])
    if any(abs(a - b) > 1e-6 for side, want in zip(got, (case["min"], case["max"])) for a, b in zip(side, want)):
        failed.append(case["id"])
cursor, bins = 0, []
document = fixture["document"]
for container in document["containers"]:
    used = max([row["containerCopy"] + 1 for row in document["placements"] if row["containerId"] == container["id"]], default=0)
    for copy in range(min(used + 1, container["quantity"])):
        bins.append({"containerId": container["id"], "copy": copy, "x": cursor})
        cursor += container["shape"]["width"] + fixture["gap"]
if bins != fixture["bins"]:
    failed.append("bins")
print(f"{len(failed)} failed: {failed}")
sys.exit(1 if failed else 0)
