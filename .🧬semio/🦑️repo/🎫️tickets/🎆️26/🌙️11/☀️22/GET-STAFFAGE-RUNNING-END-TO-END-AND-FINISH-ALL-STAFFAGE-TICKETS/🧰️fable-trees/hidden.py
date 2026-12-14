"""🙈 Plan paint order against the body: per wood shape of a scale the length of its lofts that lies under a crown mass (hidden from above) and how much of that the paint order of the plan still shows, because the covering crown outline is painted before the wood: hidden.py <slug> <scale> [cell m]."""
import math
import sys
from collections import defaultdict

import geo


def world_points(frame, solid):
    """🌍 World corner points of a polyhedron solid."""
    t = solid.get("transform")
    m = geo.quat_matrix(t["rotation"]) if t and "rotation" in t else None
    o = t.get("translation", [0, 0, 0]) if t else [0, 0, 0]
    out = []
    for p in solid["vertices"]:
        q = [sum(m[i][j] * p[j] for j in range(3)) for i in range(3)] if m else p
        out.append(geo.to_world(frame, [q[k] + o[k] for k in range(3)]))
    return out


def main(slug, scale, cell):
    asset = geo.load(slug)[1]
    frames = geo.rest_frames(asset)
    body = asset["volumes"][scale]["body"]
    shapes = asset["representations"][scale]["geometry"]["plan"]
    order = {}
    for s in shapes:
        if s["id"].startswith("crown-"):
            order[("crown", s["bone"], s.get("material"))] = s["z"]
        elif s["id"].startswith("wood-"):
            order[("wood", s["bone"])] = s["z"]
    top = defaultdict(list)
    for solid in body:
        if solid["kind"] != "polyhedron":
            continue
        z = order.get(("crown", solid["bone"], solid.get("material")))
        pts = world_points(frames[solid["bone"]], solid)
        for a, b, c in solid["triangles"]:
            pa, pb, pc = pts[a], pts[b], pts[c]
            x0, x1 = min(pa[0], pb[0], pc[0]), max(pa[0], pb[0], pc[0])
            z0, z1 = min(pa[2], pb[2], pc[2]), max(pa[2], pb[2], pc[2])
            det = (pb[2] - pc[2]) * (pa[0] - pc[0]) + (pc[0] - pb[0]) * (pa[2] - pc[2])
            if abs(det) < 1e-12:
                continue
            for i in range(int(math.floor(x0 / cell)), int(math.floor(x1 / cell)) + 1):
                for j in range(int(math.floor(z0 / cell)), int(math.floor(z1 / cell)) + 1):
                    x, zz = (i + 0.5) * cell, (j + 0.5) * cell
                    l1 = ((pb[2] - pc[2]) * (x - pc[0]) + (pc[0] - pb[0]) * (zz - pc[2])) / det
                    l2 = ((pc[2] - pa[2]) * (x - pc[0]) + (pa[0] - pc[0]) * (zz - pc[2])) / det
                    if l1 < 0 or l2 < 0 or l1 + l2 > 1:
                        continue
                    top[(i, j)].append((l1 * pa[1] + l2 * pb[1] + (1 - l1 - l2) * pc[1], z, solid["id"]))
    rows = []
    for solid in body:
        if solid["kind"] != "loft":
            continue
        z = order.get(("wood", solid["bone"]))
        frame = frames[solid["bone"]]
        total = under = shown = over = 0.0
        for s0, s1 in zip(solid["sections"], solid["sections"][1:]):
            a, b = geo.to_world(frame, s0["at"]), geo.to_world(frame, s1["at"])
            length = math.dist(a, b)
            n = max(1, int(length / cell))
            for k in range(n):
                t = (k + 0.5) / n
                p = [a[d] + (b[d] - a[d]) * t for d in range(3)]
                r = s0["rx"] + (s1["rx"] - s0["rx"]) * t
                total += length / n
                above = [(y, cz) for y, cz, _ in top.get((int(math.floor(p[0] / cell)), int(math.floor(p[2] / cell))), []) if y > p[1] + r]
                if not above and top.get((int(math.floor(p[0] / cell)), int(math.floor(p[2] / cell)))):
                    over += length / n
                if above:
                    under += length / n
                    if z is not None and all(cz is None or cz < z for _, cz in above):
                        shown += length / n
        rows.append((solid["bone"], solid["id"], z, total, under, shown, over))
    by = defaultdict(lambda: [0, 0, 0, None, 0])
    for bone, _, z, total, under, shown, over in rows:
        e = by[bone]
        e[0] += total
        e[1] += under
        e[2] += shown
        e[3] = z
        e[4] += over
    for bone, (total, under, shown, z, over) in sorted(by.items(), key=lambda kv: -kv[1][2]):
        print(f"{slug} 1:{scale} wood of {bone} (paint order {z}): {total:.1f} m, {under:.1f} m under a crown mass, {shown:.1f} m of that painted over the crown")
    print(f"total {sum(v[0] for v in by.values()):.1f} m, under crown {sum(v[1] for v in by.values()):.1f} m, wrongly shown {sum(v[2] for v in by.values()):.1f} m, on top of the crown masses below it {sum(v[4] for v in by.values()):.1f} m")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], float(sys.argv[3]) if len(sys.argv) > 3 else 0.05)
