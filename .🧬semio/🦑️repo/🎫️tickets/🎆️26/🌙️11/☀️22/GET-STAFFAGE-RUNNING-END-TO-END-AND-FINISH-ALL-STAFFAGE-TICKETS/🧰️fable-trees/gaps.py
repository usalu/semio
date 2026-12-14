"""🕳️ Enclosed see-through places of a faceted crown (polyhedron masses) in one view of a scale, with the masses whose outline box reaches each place; stretches of masses can be tried first: gaps.py <asset json> <scale> <plan|elevation|front> [cell m] [id:axis:min|max:metres ...]."""
import json
import math
import sys

import geo
from hidden import world_points

AXES = {"plan": (0, 2), "elevation": (0, 1), "front": (2, 1)}


def stretch(solid, frame, axis, side, by):
    """🎈 A mass stretched along a world axis (0 across, 1 up, 2 depth): its lowest (`min`) or highest (`max`) reach there moves out by `by` metres, the opposite reach stays."""
    assert "transform" not in solid
    world = [geo.to_world(frame, p) for p in solid["vertices"]]
    low, high = min(p[axis] for p in world), max(p[axis] for p in world)
    fixed = high if side == "min" else low
    factor = (high - low + by) / (high - low)
    moved = [tuple(fixed + (p[k] - fixed) * factor if k == axis else p[k] for k in range(3)) for p in world]
    solid["vertices"] = [[round(c, 5) for c in geo.to_local(frame, p)] for p in moved]


def gaps(asset, scale, view, cell):
    """🔎 (area m2, across, up, masses around) of every enclosed uncovered place."""
    h, v = AXES[view]
    frames = geo.rest_frames(asset)
    cover, boxes = set(), {}
    for solid in asset["volumes"][scale]["body"]:
        if solid["kind"] != "polyhedron":
            continue
        pts = [(p[h], p[v]) for p in world_points(frames[solid["bone"]], solid)]
        boxes[solid["id"]] = (min(p[0] for p in pts), max(p[0] for p in pts), min(p[1] for p in pts), max(p[1] for p in pts))
        for a, b, c in solid["triangles"]:
            (ax, ay), (bx, by), (cx, cy) = pts[a], pts[b], pts[c]
            det = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
            if abs(det) < 1e-12:
                continue
            for i in range(int(math.floor(min(ax, bx, cx) / cell)), int(math.floor(max(ax, bx, cx) / cell)) + 1):
                for j in range(int(math.floor(min(ay, by, cy) / cell)), int(math.floor(max(ay, by, cy) / cell)) + 1):
                    if (i, j) in cover:
                        continue
                    x, y = (i + 0.5) * cell, (j + 0.5) * cell
                    l1 = ((by - cy) * (x - cx) + (cx - bx) * (y - cy)) / det
                    l2 = ((cy - ay) * (x - cx) + (ax - cx) * (y - cy)) / det
                    if l1 >= 0 and l2 >= 0 and l1 + l2 <= 1:
                        cover.add((i, j))
    i0, i1 = min(c[0] for c in cover) - 2, max(c[0] for c in cover) + 2
    j0, j1 = min(c[1] for c in cover) - 2, max(c[1] for c in cover) + 2
    seen, stack = {(i0, j0)}, [(i0, j0)]
    while stack:
        i, j = stack.pop()
        for q in ((i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)):
            if i0 <= q[0] <= i1 and j0 <= q[1] <= j1 and q not in cover and q not in seen:
                seen.add(q)
                stack.append(q)
    found = []
    for i in range(i0, i1 + 1):
        for j in range(j0, j1 + 1):
            if (i, j) in cover or (i, j) in seen:
                continue
            cells, stack = [], [(i, j)]
            seen.add((i, j))
            while stack:
                c = stack.pop()
                cells.append(c)
                for q in ((c[0] - 1, c[1]), (c[0] + 1, c[1]), (c[0], c[1] - 1), (c[0], c[1] + 1)):
                    if q not in cover and q not in seen:
                        seen.add(q)
                        stack.append(q)
            x = (sum(c[0] for c in cells) / len(cells) + 0.5) * cell
            y = (sum(c[1] for c in cells) / len(cells) + 0.5) * cell
            reach = math.sqrt(len(cells)) * cell
            near = sorted((max(b[0] - x, x - b[1], b[2] - y, y - b[3], 0), name) for name, b in boxes.items())
            found.append((len(cells) * cell * cell, x, y, [n for d, n in near if d <= reach][:8]))
    return found


if __name__ == "__main__":
    asset = json.load(open(sys.argv[1], encoding="utf-8"))["asset"]
    scale, view = sys.argv[2:4]
    cell = float(sys.argv[4]) if len(sys.argv) > 4 else 0.02
    frames = geo.rest_frames(asset)
    for word in sys.argv[5:]:
        name, axis, side, by = word.split(":")
        solid = next(s for s in asset["volumes"][scale]["body"] if s["id"] == name)
        stretch(solid, frames[solid["bone"]], int(axis), side, float(by))
    for area, x, y, near in gaps(asset, scale, view, cell):
        print(f"1:{scale} {view} gap {area:.4f} m2 at {x:.2f} {y:.2f}: {near}")
    print("done")
