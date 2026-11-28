"""🖼️ Writes `pic-a.png` (6x4 red) and `pic-b.png` (10x5 green) with pymupdf for the PNG picker steps of the content sweep.

usage: uv run --offline --with pymupdf==1.26.7 python -I png-fixture.py <out dir>
"""
import pathlib
import sys

import pymupdf

folder = pathlib.Path(sys.argv[1])
for name, size, colour in [("pic-a.png", (6, 4), (255, 0, 0)), ("pic-b.png", (10, 5), (0, 255, 0))]:
    pixmap = pymupdf.Pixmap(pymupdf.csRGB, pymupdf.IRect(0, 0, *size), False)
    pixmap.set_rect(pixmap.irect, colour)
    pixmap.save(str(folder / name))
print("ok")
