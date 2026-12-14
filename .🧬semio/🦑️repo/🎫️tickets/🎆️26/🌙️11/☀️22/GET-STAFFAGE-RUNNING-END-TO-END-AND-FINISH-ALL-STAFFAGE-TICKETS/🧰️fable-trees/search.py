"""🔬 Proposes the smallest growth of single crown-mass radii that closes the enclosed holes inside the foliage of a scale in elevation and front (greedy, one radius of one mass per step): search.py <slug> <scale> <lowest hole centre m> [smallest hole m2]."""
import copy
import sys

import geo
import plan

CELL = 0.03


def targets(asset, scale, floor, least):
    """🎯 Enclosed holes above the floor per view: (view, area, across, up, neighbours)."""
    frames = geo.rest_frames(asset)
    return [(view, n * CELL * CELL, x, y, near) for view in ("elevation", "front", "plan") for n, x, y, near in plan.holes(asset, scale, CELL, frames, view) if (view == "plan" or y >= floor) and n * CELL * CELL >= least]


def extent(asset, scale):
    """📦 World box of the ellipsoids of a scale."""
    frames = geo.rest_frames(asset)
    boxes = [geo.box(frames[s["bone"]], s) for s in asset["volumes"][scale]["body"] if s["kind"] == "ellipsoid"]
    return [round(min(b[0][k] for b in boxes), 4) for k in range(3)] + [round(max(b[1][k] for b in boxes), 4) for k in range(3)]


def main(slug, scale, floor, least):
    """🏃 Greedy closing; prints every accepted step and what stays open."""
    asset = geo.load(slug)[1]
    box = extent(asset, scale)
    solids = {s["id"]: s for s in asset["volumes"][scale]["body"]}
    grown = {}
    while True:
        open_now = targets(asset, scale, floor, least)
        total = sum(t[1] for t in open_now)
        print("open", [(t[0], round(t[1], 3), round(t[2], 2), round(t[3], 2)) for t in open_now])
        if not open_now:
            break
        best = None
        names = sorted({n for t in open_now for n in t[4] if n in solids and solids[n]["kind"] == "ellipsoid"})
        for name in names:
            for axis in (1, 2):
                for step in (0.1, 0.2, 0.3):
                    if grown.get((name, axis), 0) + step > 0.45:
                        continue
                    solids[name]["radii"][axis] += step
                    area = sum(t[1] for t in targets(asset, scale, floor, least)) if extent(asset, scale) == box else total
                    solids[name]["radii"][axis] -= step
                    gain = (total - area) / step
                    if area < total - 1e-9 and (best is None or gain > best[0]):
                        best = (gain, name, axis, step, area)
        if best is None:
            print("no single growth helps")
            break
        _, name, axis, step, area = best
        solids[name]["radii"][axis] = round(solids[name]["radii"][axis] + step, 4)
        grown[(name, axis)] = round(grown.get((name, axis), 0) + step, 4)
        print(f"grow {name} radii[{axis}] +{step} -> open {area:.3f} m2")
    print("result", {f"{n}[{a}]": v for (n, a), v in grown.items()})


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], float(sys.argv[3]), float(sys.argv[4]) if len(sys.argv) > 4 else 0.004)
