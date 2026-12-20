"""Independent face-neighbour and directed-rule examples for the Grid3D audit."""

from itertools import product

OFFSETS = ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))
INVERSE = {"R": "L", "L": "R", "T": "B", "B": "T", "K": "F", "F": "K"}

def edges(size, periodic, masked):
    for cell in product(*(range(n) for n in size)):
        if cell in masked:
            continue
        for offset in OFFSETS:
            target = []
            for i, delta in enumerate(offset):
                value = cell[i] + delta
                if periodic[i]:
                    value %= size[i]
                elif not 0 <= value < size[i]:
                    break
                target.append(value)
            if len(target) == 3 and tuple(target) not in masked:
                yield cell, tuple(target)

def allowed(rules, direction, a, b):
    matches = [r for r in rules if (r[:3] == (direction, a, b) or r[:3] == (INVERSE[direction], b, a))]
    return any(r[3] for r in matches) and not any(not r[3] for r in matches)

blocks = list(edges((4, 3, 4), (False, False, False), {(3, 2, 3)}))
pipes = list(edges((3, 3, 3), (True, False, False), set()))
assert len(blocks) == 202
assert len(pipes) == 126
assert ((0, 1, 1), (2, 1, 1)) in pipes
assert ((0, 1, 1), (2, 1, 1)) not in blocks
assert all((3, 2, 3) not in edge for edge in blocks)
allow = [("R", "a", "b", True)]
assert allowed(allow, "R", "a", "b") and allowed(allow, "L", "b", "a")
assert not allowed(allow, "L", "a", "b") and not allowed(allow, "T", "a", "b")
for rules in (allow + [("L", "b", "a", False)], [("L", "b", "a", False)] + allow):
    assert not allowed(rules, "R", "a", "b")
print("grid3d-edge-oracle: 202 masked edges, 126 periodic edges; inverse and deny checks pass")
