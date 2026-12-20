"""Independent Grid2D open-face and rule-precedence examples."""

from itertools import product

def edges(width, height, periodic_x, periodic_y, masked):
    for x, y in product(range(width), range(height)):
        if (x, y) in masked:
            continue
        for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            nx, ny = x + dx, y + dy
            if periodic_x:
                nx %= width
            if periodic_y:
                ny %= height
            if 0 <= nx < width and 0 <= ny < height and (nx, ny) not in masked:
                yield (x, y), (nx, ny)

pipes = list(edges(6, 6, False, False, {(5, 5)}))
terrain = list(edges(8, 8, True, False, set()))
assert len(pipes) == 116 and len(terrain) == 240
assert ((0, 0), (7, 0)) in terrain
assert all((5, 5) not in edge for edge in pipes)

def resolve_x(authored):
    resolved = {(a, b, d): allowed for a, b, d, allowed in authored}
    for a, b, _, allowed in authored:
        for direction in ("L", "R", "T", "B"):
            resolved.setdefault((a, b, direction), allowed)
    return resolved

def allowed(rules, a, b, direction):
    inverse = {"L": "R", "R": "L", "T": "B", "B": "T"}
    return rules.get((a, b, direction), False) or rules.get((b, a, inverse[direction]), False)

rules = resolve_x([("a", "b", "R", True), ("a", "b", "B", False)])
assert allowed(rules, "a", "b", "L") and not allowed(rules, "a", "b", "B")
assert allowed(rules, "b", "a", "R")
rules = resolve_x([("a", "b", "R", False), ("a", "b", "T", True)])
assert not allowed(rules, "a", "b", "L") and allowed(rules, "a", "b", "T")
print("grid2d-edge-oracle: 116 masked faces, 240 periodic faces; precedence checks pass")
