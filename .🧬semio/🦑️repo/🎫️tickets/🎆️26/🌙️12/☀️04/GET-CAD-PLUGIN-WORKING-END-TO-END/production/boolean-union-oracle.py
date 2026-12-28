"""🧮️ Integrates unit cubical cells and classifies their orthogonal boundary independently of OpenCASCADE."""
from itertools import product
from json import loads
from math import dist
from pathlib import Path

fixture = loads(Path(__file__).with_name("boolean-union-fixture.json").read_text(encoding="utf-8"))
cells = {
    cell
    for cube in fixture["operands"]
    for cell in product(*(range(low, low + size) for low, size in zip(cube["min"], cube["size"])))
}
lower = [min(cell[axis] for cell in cells) for axis in range(3)]
upper = [max(cell[axis] for cell in cells) + 1 for axis in range(3)]


def offset(point, axis, distance):
    return tuple(value + (distance if index == axis else 0) for index, value in enumerate(point))


surface = sum(
    offset(cell, axis, side) not in cells
    for cell in cells
    for axis, side in product(range(3), (-1, 1))
)
seam = set()
for axis in range(3):
    axes = [i for i in range(3) if i != axis]
    ranges = [range(low, high + (i != axis)) for i, (low, high) in enumerate(zip(lower, upper))]
    for point in product(*ranges):
        surrounding = [offset(offset(point, axes[0], a), axes[1], b) for a, b in product((-1, 0), repeat=2)]
        if sum(cell in cells for cell in surrounding) == 3:
            seam.add((point, offset(point, axis, 1)))

adjacent = {}
for start, end in seam:
    adjacent.setdefault(start, set()).add(end)
    adjacent.setdefault(end, set()).add(start)
assert all(len(neighbors) == 2 for neighbors in adjacent.values())
unseen = set(adjacent)
components = 0
while unseen:
    pending = {unseen.pop()}
    while pending:
        neighbors = adjacent[pending.pop()] & unseen
        pending.update(neighbors)
        unseen.difference_update(neighbors)
    components += 1

expected = fixture["union"]
assert expected["bounds"] == {"min": lower, "max": upper}
assert expected["volume"] == len(cells)
assert expected["surfaceArea"] == surface
assert seam == {tuple(map(tuple, edge)) for edge in expected["seam"]}
assert expected["concaveSeam"] == {"components": components, "edgeCount": len(seam), "length": sum(dist(a, b) for a, b in seam)}
print(f"analytic union: volume={len(cells)}, area={surface}, seam_components={components}, seam_edges={len(seam)}")
