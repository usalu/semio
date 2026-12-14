"""🕳️ Lines that run through the ground: the engine paints all fills and then the outlines, hiding an outline only inside a later fill, so an edge that lies on the seam between two ground cuts stays visible. Reads the two elevations in the cells the proofs wrote (`retro-h-proof.ts --html 1`) and lists every outline piece with a later ground fill on both sides; level pieces of the two elevations are the foot of a wall on the ground and are left out. `python3 retro_h_buried.py [slug...]`."""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
GEN = HERE.parent / "🗑️generated" / "retro"
CATALOG = HERE.parents[7] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses"
SLUGS = ["garden-veranda-house", "twin-cantilever-house", "street-court-house", "slope-cantilever-house", "courtyard-pool-house", "corner-football-house", "hillside-badminton-house", "stacked-box-house"]


def rings(d):
    """🧵 The polylines of a path of straight pieces; None when it holds a curve."""
    if re.search(r"[CQAcqa]", d):
        return None
    return [[tuple(float(n) for n in p.split()) for p in re.findall(r"[-\d.]+ [-\d.]+", part)] for part in re.split(r"M", d) if part.strip()]


def inside(point, ring):
    x, y = point
    hit = False
    for (x0, y0), (x1, y1) in zip(ring, ring[1:] + ring[:1]):
        if (y0 > y) != (y1 > y) and x < x0 + (y - y0) * (x1 - x0) / (y1 - y0):
            hit = not hit
    return hit


for slug in [a for a in sys.argv[1:] if a != "-v"] or SLUGS:
    rendition = json.loads((CATALOG / slug / "🎭️styles/retro/🔣️.json").read_text())["rendition"]
    for scale in (50, 100, 200, 500):
        path = GEN / f"houses-{scale}" / f"{slug}.cells.json"
        if not path.exists():
            continue
        ground = {s["id"] for s in rendition["volumes"][str(scale)]["body"] if s["role"] == "ground"}
        for view, cell in json.loads(path.read_text()).items():
            if view not in ("elevation", "front"):
                continue
            fills = [(m[0], rings(m[1])) for m in re.findall(r'<g id="shape-([^"]*)"[^>]*><path d="([^"]*)"', cell["svg"])]
            order = [f[0] for f in fills]
            found = {}
            for id, d in re.findall(r'<g id="outline-([^"]*)-\d+"[^>]*><path d="([^"]*)"', cell["svg"]):
                later = [r for name, rs in fills[order.index(id) + 1:] if name in ground and rs for r in rs] if id in order else []
                for line in rings(d) or []:
                    for (x0, y0), (x1, y1) in zip(line, line[1:]):
                        length = ((x1 - x0) ** 2 + (y1 - y0) ** 2) ** 0.5
                        if length < 0.4 or abs(y1 - y0) < 1e-6:
                            continue
                        mx, my, nx, ny = (x0 + x1) / 2, (y0 + y1) / 2, (y1 - y0) / length * 0.12, -(x1 - x0) / length * 0.12
                        if all(any(inside(q, r) for r in later) for q in ((mx + nx, my + ny), (mx - nx, my - ny))):
                            found[id] = found.get(id, 0) + length
                            if "-v" in sys.argv:
                                print("   ", id, (x0, y0), (x1, y1))
            if found:
                print(f"{slug} 1:{scale} {view}:", ", ".join(f"{id} {mm:.1f} mm" for id, mm in found.items()))
print("checked")
