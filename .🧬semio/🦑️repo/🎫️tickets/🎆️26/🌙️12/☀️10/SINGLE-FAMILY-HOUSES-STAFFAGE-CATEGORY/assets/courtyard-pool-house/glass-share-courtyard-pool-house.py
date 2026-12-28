"""🪟 Prints the glass share of the cantilever front per scale from the solids of the author script: the glazing seen between the cheeks of the loggia over the front face from the soffit underside to the parapet top (ruling 11 asks at least 60 %)."""
import importlib.util
import os

spec = importlib.util.spec_from_file_location("author", os.path.join(os.path.dirname(os.path.abspath(__file__)), "author-courtyard-pool-house.py"))
author = importlib.util.module_from_spec(spec)
spec.loader.exec_module(author)


for lod in (50, 100, 200, 500):
    panes = [author.bounds_of(p) for p in author.build(lod) if p["id"] in ("glass-loggia-fixed", "glass-loggia-sliding")]
    z0, z1, y0, y1 = max(author.ZE + author.CHEEK - author.ZO, min(b[4] for b in panes)), min(author.ZT - author.CHEEK - author.ZO, max(b[5] for b in panes)), panes[0][2], panes[0][3]
    glass, face = (z1 - z0) * (y1 - y0), (author.ZT - author.ZE) * (author.PAR - author.SLAB_B)
    print(f"1:{lod} glass seen {z1 - z0:.2f} x {y1 - y0:.2f} m = {glass:.2f} m2, face {face:.2f} m2, share {100 * glass / face:.1f} %")
