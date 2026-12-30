"""🧫️ Fixtures of `sweep-reload-large.ts`: one-page PDFs of a wanted size, filled by images of random pixels (nothing a compressor can shrink), each with the red page marker.

usage: reload-large-fixtures.py <dir>
"""
import pathlib
import random
import sys

import pymupdf

SIZES = {"900k": 900_000, "1200k": 1_200_000, "3m": 3_000_000, "8m": 8_000_000}
EDGE = 256

folder = pathlib.Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
generator = random.Random(23)
for name, size in SIZES.items():
    doc = pymupdf.open()
    page = doc.new_page(width=612, height=792)
    page.draw_rect(pymupdf.Rect(40, 40, 120, 120), color=None, fill=(1, 0, 0))
    page.insert_text((72, 200), f"Reload {name}", fontsize=24)
    for index in range(max(1, round(size / (EDGE * EDGE * 3)))):
        pixels = pymupdf.Pixmap(pymupdf.csRGB, EDGE, EDGE, generator.randbytes(EDGE * EDGE * 3), False)
        left, top = 72 + index % 8 * 60, 260 + index // 8 % 8 * 60
        page.insert_image(pymupdf.Rect(left, top, left + 56, top + 56), pixmap=pixels)
    path = folder / f"reload-{name}.pdf"
    doc.save(str(path), deflate=True)
    print(path.name, path.stat().st_size, "bytes")
small = pymupdf.open()
page = small.new_page(width=612, height=792)
page.draw_rect(pymupdf.Rect(40, 40, 120, 120), color=None, fill=(1, 0, 0))
page.insert_text((72, 200), "Reload history", fontsize=24)
small.save(str(folder / "reload-history.pdf"))
