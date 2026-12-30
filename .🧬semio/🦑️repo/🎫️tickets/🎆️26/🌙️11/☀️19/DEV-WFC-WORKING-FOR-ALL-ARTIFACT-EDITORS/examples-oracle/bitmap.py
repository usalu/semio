"""Overlapping-pattern extraction of the bitmap artifact, after the engine's `extract_2d` (standard library only)."""

import problems


def transforms(window, n):
    flip = lambda w: tuple(tuple(reversed(row)) for row in w)
    turn = lambda w: tuple(tuple(w[n - 1 - x][y] for x in range(n)) for y in range(n))
    diagonal = lambda w: tuple(zip(*w))
    order = (lambda w: w, flip, turn, diagonal, lambda w: turn(turn(w)), lambda w: tuple(reversed(w)), lambda w: turn(turn(turn(w))), lambda w: flip(turn(turn(turn(diagonal(flip(diagonal(w))))))))
    return order


def extract(rows, n, periodic, symmetry):
    height, width = len(rows), len(rows[0])
    frequency = {}
    order = transforms(None, n)[:symmetry]
    for y in range(height if periodic else height - n + 1):
        for x in range(width if periodic else width - n + 1):
            base = tuple(tuple(rows[(y + j) % height][(x + i) % width] for i in range(n)) for j in range(n))
            for transform in order:
                window = transform(base)
                frequency[window] = frequency.get(window, 0) + 1
    patterns = sorted(frequency, key=lambda w: [c for row in w for c in row])
    return patterns, [float(frequency[p]) for p in patterns]


def problem(rows, out_width, out_height, n, symmetry, periodic_input, periodic_output, ground=None):
    assert symmetry <= 2, "the replica covers identity and mirror only"
    patterns, weights = extract(rows, n, periodic_input, symmetry)
    allowed = []
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        table = []
        for a in patterns:
            mask = 0
            for j, b in enumerate(patterns):
                if all(a[y][x] == b[y - dy][x - dx] for y in range(n) for x in range(n) if 0 <= x - dx < n and 0 <= y - dy < n):
                    mask |= 1 << j
            table.append(mask)
        allowed.append(table)
    domains = None
    if ground is not None:
        full = (1 << len(patterns)) - 1
        anchored = sum(1 << i for i, p in enumerate(patterns) if p[0][0] == ground)
        domains = [full] * (out_width * (out_height - 1)) + [anchored] * out_width
    arcs = problems.grid_arcs(out_width, out_height, periodic_output, periodic_output)
    return dict(weights=weights, allowed=allowed, arcs=arcs, domains=domains), patterns
