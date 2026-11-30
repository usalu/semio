"""🧰️ Rasterises SVG files to PNG with MuPDF (the locked `documents` oracle environment): usage 🧰️rasterize-approval.py <pixels-per-mm> <list.json> where the list holds absolute svg paths; every `x.svg` becomes `x.png` beside it."""
import json
import sys

import pymupdf

PT_PER_MM = 72 / 25.4
zoom = float(sys.argv[1]) / PT_PER_MM
for path in json.load(open(sys.argv[2], encoding="utf8")):
    pymupdf.open(path)[0].get_pixmap(matrix=pymupdf.Matrix(zoom, zoom), alpha=False).save(path[:-4] + ".png")
