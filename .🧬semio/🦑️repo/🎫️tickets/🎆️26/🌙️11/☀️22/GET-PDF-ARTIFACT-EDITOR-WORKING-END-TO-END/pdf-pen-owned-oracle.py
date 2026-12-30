from ast import literal_eval
from pathlib import Path
import subprocess
import sys

import pymupdf

artifact = Path(__file__).parent / '🗑️generated' / 'pdf-pen-owned' / 'proof'
run = subprocess.run([str(artifact)], capture_output=True, text=True, check=True)
geometry = literal_eval(next(line.split('=', 1)[1] for line in run.stdout.splitlines() if line.startswith('geometry=')))

def contains(polygon, x, y):
    crossed = False
    for (x0, y0), (x1, y1) in zip(polygon, polygon[1:] + polygon[:1]):
        if (y0 > y) != (y1 > y) and x < x0 + (x1 - x0) * (y - y0) / (y1 - y0):
            crossed = not crossed
    return crossed

with pymupdf.open() as document:
    page = document.new_page(width=40, height=32)
    page.draw_line((12, 16), (28, 16), color=(0, 0, 0), width=4, lineCap=2)
    if len(sys.argv) > 1:
        document.save(sys.argv[1])
    pixels = page.get_pixmap(colorspace=pymupdf.csRGB, alpha=False)
    for y in range(32):
        for x in range(40):
            actual = any(contains(polygon, x + 0.5, y + 0.5) for polygon in geometry)
            assert pixels.pixel(x, y) == ((0, 0, 0) if actual else (255, 255, 255)), (x,y,actual,pixels.pixel(x,y))
print('All 1,280 binary pixel centers agree with independent MuPDF square caps.')
