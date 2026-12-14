"""🪟 Prints the glass share of the cantilever front per scale from the solids of the author script: the glazing seen through the opening of `wall-cantilever-tip`, less what the loggia cheeks and cores hide, over the front face from the soffit underside to the parapet top (ruling 11 asks at least 60 %)."""
import importlib.util
import os

spec = importlib.util.spec_from_file_location("author", os.path.join(os.path.dirname(os.path.abspath(__file__)), "author-courtyard-pool-house.py"))
author = importlib.util.module_from_spec(spec)
spec.loader.exec_module(author)


def spans(parts, ids):
    return [author.bounds_of(p) for p in parts if p["id"] in ids]


def covered(intervals, lo, hi):
    total, at = 0.0, lo
    for a, b in sorted((max(a, lo), min(b, hi)) for a, b in intervals):
        if b > at:
            total, at = total + b - max(a, at), b
    return total


for lod in (50, 100, 200, 500):
    parts = author.build(lod)
    tip = next(p for p in parts if p["id"] == "wall-cantilever-tip")
    hole = tip["holes"][0] if tip["holes"] else [pt for pt in tip["pts"][1:5]]
    ys, zs = [p[0] for p in hole], [author.wz(p[1]) for p in hole]
    y0, y1, z0, z1 = min(ys), max(ys), min(zs), max(zs)
    glass = spans(parts, ("glass-loggia-fixed", "glass-loggia-sliding"))
    blockers = [b for b in spans(parts, ("wall-cantilever-court-core", "wall-cantilever-court-cheek", "wall-cantilever-east-core", "wall-cantilever-east-cheek")) if b[1] > max(g[1] for g in glass)]
    width = covered([(g[4], g[5]) for g in glass], z0, z1) - covered([(b[4], b[5]) for b in blockers], z0, z1)
    height = min(y1, min(g[3] for g in glass)) - max(y0, max(g[2] for g in glass))
    face = (author.ZT - author.ZE) * (author.PAR - 0.34)
    print(f"1:{lod} opening {z1 - z0:.2f} x {y1 - y0:.2f} m, glass seen {width:.2f} x {height:.2f} = {width * height:.2f} m2, face {face:.2f} m2, share {100 * width * height / face:.1f} %")
