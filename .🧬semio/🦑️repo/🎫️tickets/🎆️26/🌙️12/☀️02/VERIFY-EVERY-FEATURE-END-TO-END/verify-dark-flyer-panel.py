import json, re, shutil, subprocess
from pathlib import Path
from PIL import Image, ImageChops

root = Path(__file__).parent / "🗑️generated" / "flyer-dark-current"
first, second = root / "first" / "flyer-dark.pdf", root / "output" / "flyer-dark.pdf"
panel, page, x, y, width, height = (root / "first" / "flyer-dark.panels").read_text(encoding="utf-8").strip().split(";")
assert panel == "panel-1" and int(page) == 2

def run(tool, pdf, *args):
    return subprocess.run([shutil.which(tool), *args, pdf.name], cwd=pdf.parent, check=True, capture_output=True, text=True, encoding="utf-8", errors="replace").stdout

def render(pdf):
    subprocess.run([shutil.which("pdftoppm"), "-r", "85", "-png", pdf.name, "oracle"], cwd=pdf.parent, check=True, capture_output=True)
    return sorted(pdf.parent.glob("oracle-*.png"))

def panels(pdf):
    return [int(row[0]) for row in (line.split() for line in run("pdfimages", pdf, "-list").splitlines()[2:] if line.strip()) if row[2:5] == ["image", "396", "642"]]

sizes = []
for pdf in (first, second):
    info = run("pdfinfo", pdf)
    assert re.search(r"^Pages:\s+2$", info, re.M), info
    match = re.search(r"^Page size:\s+([\d.]+) x ([\d.]+) pts", info, re.M)
    assert match, info
    sizes.append(tuple(map(float, match.groups())))
assert sizes[0] == sizes[1] and panels(first) == [] and panels(second) == [2]
before, after = render(first), render(second)
assert len(before) == len(after) == 2
scale = 85 / 72
left, top = round(float(x) * scale), round((sizes[0][1] - float(y) - float(height)) * scale)
right, bottom = left + round(float(width) * scale), top + round(float(height) * scale)
bounds = []
for number, (a, b) in enumerate(zip(before, after), 1):
    with Image.open(a) as old, Image.open(b) as new:
        diff = ImageChops.difference(old.convert("RGB"), new.convert("RGB")).getbbox()
        if number == 2:
            assert diff and diff[0] >= left - 3 and diff[1] >= top - 3 and diff[2] <= right + 3 and diff[3] <= bottom + 3, (diff, left, top, right, bottom)
        else:
            assert diff is None, (number, diff)
        bounds.append(diff)
print(json.dumps({"pages": 2, "pageSize": sizes[0], "panelPage": 2, "differenceBounds": bounds}))
