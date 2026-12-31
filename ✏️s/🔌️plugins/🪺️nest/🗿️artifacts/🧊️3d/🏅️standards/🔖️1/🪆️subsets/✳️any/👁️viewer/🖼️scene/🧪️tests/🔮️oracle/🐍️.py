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
    used = {row["containerCopy"] for row in document["placements"] if row["containerId"] == container["id"]}
    empty = next((copy for copy in range(container["quantity"]) if copy not in used), None)
    if empty is not None:
        used.add(empty)
    for copy in sorted(used):
        bins.append({"containerId": container["id"], "copy": copy, "x": cursor})
        cursor += container["shape"]["width"] + fixture["gap"]
if bins != fixture["bins"]:
    failed.append("bins")
preview = fixture["preview"]
used = {row["containerCopy"] for row in preview["placements"] if row["containerId"] == "c"}
empty = next((copy for copy in range(preview["containerQuantity"]) if copy not in used), None)
if empty is not None:
    used.add(empty)
if sorted(used) != preview["containers"]:
    failed.append("preview containers")
key = lambda row: f'{row["partId"]}#{row["copy"]}'
placed = {key(row) for row in preview["placements"]}
all_copies = [f'{part["id"]}#{copy}' for part in document["parts"] for copy in range(part["quantity"])]
if [copy for copy in all_copies if copy not in placed] != preview["staged"]:
    failed.append("preview staging")
rows = sorted(preview["placements"], key=lambda row: (row["containerId"], row["containerCopy"], *(row["pose"][axis] for axis in "zyx")))
ordered = list(dict.fromkeys([key(row) for row in preview["order"] if key(row) in placed] + [key(row) for row in rows]))
if ordered[:preview["loadStep"]] != preview["loaded"]:
    failed.append("preview loading order")
dimensions = lambda shape: [shape[axis] for axis in ("width", "depth", "height")]
part_sizes = {part["id"]: dimensions(part["shape"]) for part in document["parts"]}
container_sizes = {container["id"]: dimensions(container["shape"]) for container in document["containers"]}
faulty = []
for row in rows[:preview["loadStep"]]:
    lower, upper = bounds(part_sizes[row["partId"]], row["pose"])
    if any(a < 0 or b > size for a, b, size in zip(lower, upper, container_sizes[row["containerId"]])):
        faulty.append(key(row))
if faulty != preview["faulty"]:
    failed.append("visible preview faults")
case = json.loads((pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "waiting-kinds.json").read_text(encoding="utf-8"))
taken = {(row["partId"], row["copy"]) for row in case["placed"]}
waiting = [f'copy:{part["id"]}#{copy}' for part in case["parts"] for copy in range(part["quantity"]) if (part["id"], copy) not in taken]
pages = [waiting[i:i + case["pageSize"]] for i in range(0, len(waiting), case["pageSize"])]
if len(pages) != case["pageCount"] or [page[0] for page in pages] != case["pageStarts"] or pages[-1] != case["lastPage"]:
    failed.append("waiting kinds")
print(f"{len(failed)} failed: {failed}")
sys.exit(1 if failed else 0)
