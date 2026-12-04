import re
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageChops

pdfinfo, pdfimages, pdftoppm = (Path(arg) for arg in sys.argv[1:4])
first, final, manifest, output = (Path(arg) for arg in sys.argv[4:])
output.mkdir(parents=True, exist_ok=True)
expected = [5, 5, 5, 5, 5, 6, 6]

def poppler(binary, pdf, *args):
    return subprocess.run(
        [binary, *args, pdf.name],
        cwd=pdf.parent,
        check=True,
        text=True,
        capture_output=True,
        encoding="utf-8",
        errors="replace",
    ).stdout

def render(pdf, variant):
    prefix = output / variant
    subprocess.run(
        [pdftoppm, "-r", "85", "-png", pdf.name, str(prefix.relative_to(pdf.parent))],
        cwd=pdf.parent,
        check=True,
        capture_output=True,
    )
    return sorted(output.glob(variant + "-*.png"))

panel_id, page, x, y, width, height = manifest.read_text(encoding="utf-8").strip().split(";")
panel_page = int(page)
assert panel_id == "panel-1" and panel_page == 3
for pdf, count in [(first, 0), (final, 1)]:
    metadata = poppler(pdfinfo, pdf)
    assert re.search(r"^Pages:\s+12$", metadata, re.MULTILINE), metadata
    inventory = poppler(pdfimages, pdf, "-list")
    rows = [line.split() for line in inventory.splitlines()[2:] if line.strip()]
    panel = [row for row in rows if row[2:5] == ["image", "435", "680"]]
    photo = [int(row[0]) for row in rows if row[2:5] == ["image", "160", "90"]]
    assert len(panel) == count and all(int(row[0]) == panel_page for row in panel), inventory
    assert photo == expected, inventory

originals, finished = render(first, "before"), render(final, "after")
assert len(originals) == len(finished) == 12
for number, (old, new) in enumerate(zip(originals, finished), start=1):
    with Image.open(old) as previous, Image.open(new) as current:
        bounds = ImageChops.difference(previous.convert("RGB"), current.convert("RGB")).getbbox()
        if number != panel_page:
            assert bounds is None, (number, bounds)
            continue
        assert bounds is not None, "The panel page did not change"
        scale = 85 / 72
        left = round(float(x) * scale)
        top = round((841.89 - float(y) - float(height)) * scale)
        right = left + round(float(width) * scale)
        bottom = top + round(float(height) * scale)
        assert bounds[0] >= left - 3 and bounds[1] >= top - 3, (bounds, left, top)
        assert bounds[2] <= right + 3 and bounds[3] <= bottom + 3, (bounds, right, bottom)
        print(f"Changed only panel page {number}, within pixels {bounds}; other 11 pages are pixel-identical.")
