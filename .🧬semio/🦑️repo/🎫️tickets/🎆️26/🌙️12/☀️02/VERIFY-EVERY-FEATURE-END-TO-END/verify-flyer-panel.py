import json
import re
import shutil
import subprocess
from pathlib import Path

from PIL import Image, ImageChops

root = Path(__file__).parent / "🗑️generated" / "native-flyer"
first = root / "output" / "flyer.pdf"
second = root / "second" / "flyer.pdf"
panel_manifest = first.with_suffix(".panels")
panel_id, page, x, y, width, height = panel_manifest.read_text(encoding="utf-8").strip().split(";")
panel_page = int(page)
assert panel_id == "panel-1" and panel_page == 2

def read_tool(tool, pdf, *args):
    executable = shutil.which(tool)
    assert executable, tool
    return subprocess.run(
        [executable, *args, pdf.name],
        cwd=pdf.parent,
        check=True,
        text=True,
        capture_output=True,
        encoding="utf-8",
        errors="replace",
    ).stdout

def render(pdf):
    prefix = "panel-oracle"
    executable = shutil.which("pdftoppm")
    subprocess.run(
        [executable, "-r", "85", "-png", pdf.name, prefix],
        cwd=pdf.parent,
        check=True,
        capture_output=True,
    )
    return sorted(pdf.parent.glob(prefix + "-*.png"))

def panel_images(pdf):
    inventory = read_tool("pdfimages", pdf, "-list")
    rows = (line.split() for line in inventory.splitlines()[2:] if line.strip())
    return [int(row[0]) for row in rows if row[2:5] == ["image", "396", "642"]]

page_size = []
for pdf in (first, second):
    info = read_tool("pdfinfo", pdf)
    assert re.search(r"^Pages:\s+2$", info, re.MULTILINE), info
    size = re.search(r"^Page size:\s+([\d.]+) x ([\d.]+) pts", info, re.MULTILINE)
    assert size, info
    page_size.append(tuple(map(float, size.groups())))
assert page_size[0] == page_size[1]
assert panel_images(first) == []
assert panel_images(second) == [panel_page]
originals, finished = render(first), render(second)
assert len(originals) == len(finished) == 2
difference = []
scale = 85 / 72
left = round(float(x) * scale)
top = round((page_size[0][1] - float(y) - float(height)) * scale)
right = left + round(float(width) * scale)
bottom = top + round(float(height) * scale)
for number, (old, new) in enumerate(zip(originals, finished), start=1):
    with Image.open(old) as previous, Image.open(new) as current:
        bounds = ImageChops.difference(previous.convert("RGB"), current.convert("RGB")).getbbox()
        if number == panel_page:
            assert bounds, "Panel page did not change"
            assert bounds[0] >= left - 3 and bounds[1] >= top - 3, (bounds, left, top)
            assert bounds[2] <= right + 3 and bounds[3] <= bottom + 3, (bounds, right, bottom)
        else:
            assert bounds is None, (number, bounds)
        difference.append(bounds)
print(json.dumps({"pages": 2, "panelPage": panel_page, "differenceBounds": difference}))
