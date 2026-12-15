"""🕳️ Raster of the body of one scale in one view (plan x z, elevation x y, front z y): prints the enclosed see-through holes (cells no solid covers that the outside cannot reach) and the solids around them: plan.py <slug> <scale> [cell m] [plan|elevation|front]."""
import math
import sys
from collections import Counter

import geo


AXES = {"plan": (0, 2), "elevation": (0, 1), "front": (2, 1)}


def shadow(frame, s, view="plan"):
    """🌑 A point test of the shadow of a solid in a view, with its box there."""
    h, k = AXES[view]
    if s["kind"] == "ellipsoid":
        c, ax = geo.ellipsoid_world(frame, s)
        a0, a1 = [ax[j][h] for j in range(3)], [ax[j][k] for j in range(3)]
        m00, m11, m01 = sum(v * v for v in a0), sum(v * v for v in a1), sum(a0[j] * a1[j] for j in range(3))
        det = m00 * m11 - m01 * m01
        return (c[h] - math.sqrt(m00), c[h] + math.sqrt(m00), c[k] - math.sqrt(m11), c[k] + math.sqrt(m11)), lambda x, z: (m11 * (x - c[h]) ** 2 - 2 * m01 * (x - c[h]) * (z - c[k]) + m00 * (z - c[k]) ** 2) / det <= 1
    if s["kind"] == "capsule":
        p, q = geo.to_world(frame, s["p0"]), geo.to_world(frame, s["p1"])
        p, q = (p[h], 0, p[k]), (q[h], 0, q[k])
        vx, vz = q[0] - p[0], q[2] - p[2]
        length = vx * vx + vz * vz
        r = max(s["r0"], s["r1"])

        def test(x, z):
            t = 0 if length == 0 else max(0, min(1, ((x - p[0]) * vx + (z - p[2]) * vz) / length))
            return math.hypot(x - p[0] - t * vx, z - p[2] - t * vz) <= s["r0"] + (s["r1"] - s["r0"]) * t

        return (min(p[0], q[0]) - r, max(p[0], q[0]) + r, min(p[2], q[2]) - r, max(p[2], q[2]) + r), test
    r = max(p[1] for p in s["profile"])
    if view == "plan":
        return (-r, r, -r, r), lambda x, z: math.hypot(x, z) <= r
    top = max(p[0] for p in s["profile"])
    return (-r, r, 0, top), lambda x, z: abs(x) <= r and 0 <= z <= top


def holes(asset, scale, cell, frames=None, view="plan"):
    """🔎 Enclosed uncovered regions of a view: (cells, centre across, centre up, neighbouring solids)."""
    frames = frames or geo.rest_frames(asset)
    tests = [(s["id"],) + shadow(frames[s["bone"]], s, view) for s in asset["volumes"][scale]["body"]]
    x0, x1 = min(t[1][0] for t in tests) - 2 * cell, max(t[1][1] for t in tests) + 2 * cell
    z0, z1 = min(t[1][2] for t in tests) - 2 * cell, max(t[1][3] for t in tests) + 2 * cell
    nx, nz = int((x1 - x0) / cell) + 1, int((z1 - z0) / cell) + 1
    grid = bytearray(nx * nz)
    for _, (bx0, bx1, bz0, bz1), test in tests:
        for j in range(max(0, int((bz0 - z0) / cell)), min(nz, int((bz1 - z0) / cell) + 2)):
            for i in range(max(0, int((bx0 - x0) / cell)), min(nx, int((bx1 - x0) / cell) + 2)):
                if not grid[j * nx + i] and test(x0 + (i + 0.5) * cell, z0 + (j + 0.5) * cell):
                    grid[j * nx + i] = 1
    stack = [0]
    grid[0] = 2
    while stack:
        k = stack.pop()
        i, j = k % nx, k // nx
        for a, b in ((i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)):
            if 0 <= a < nx and 0 <= b < nz and grid[b * nx + a] == 0:
                grid[b * nx + a] = 2
                stack.append(b * nx + a)
    found = []
    for k in range(nx * nz):
        if grid[k]:
            continue
        cells, stack = [], [k]
        grid[k] = 3
        while stack:
            c = stack.pop()
            cells.append(c)
            i, j = c % nx, c // nx
            for a, b in ((i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)):
                if grid[b * nx + a] == 0:
                    grid[b * nx + a] = 3
                    stack.append(b * nx + a)
        cx, cz = x0 + (sum(c % nx for c in cells) / len(cells) + 0.5) * cell, z0 + (sum(c // nx for c in cells) / len(cells) + 0.5) * cell
        reach = math.sqrt(len(cells)) * cell + 4 * cell
        near = Counter()
        for name, _, test in tests:
            if any(test(cx + reach * math.cos(t / 8 * math.pi) * f, cz + reach * math.sin(t / 8 * math.pi) * f) for t in range(16) for f in (0.5, 0.75, 1)):
                near[name] += 1
        found.append((len(cells), cx, cz, sorted(near)))
    return found


if __name__ == "__main__":
    slug, scale = sys.argv[1:3]
    cell = float(sys.argv[3]) if len(sys.argv) > 3 else 0.02
    view = sys.argv[4] if len(sys.argv) > 4 else "plan"
    for count, cx, cz, near in holes(geo.load(slug)[1], scale, cell, view=view):
        print(f"{slug} 1:{scale} {view} hole {count * cell * cell:.4f} m2 at x {cx:.2f} z {cz:.2f}: {near}")
    print("done")
