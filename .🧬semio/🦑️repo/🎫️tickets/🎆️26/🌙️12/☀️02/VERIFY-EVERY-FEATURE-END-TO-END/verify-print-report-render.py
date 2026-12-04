from pathlib import Path
import subprocess
import sys

from PIL import Image, ImageOps

poppler = Path(sys.argv[1])
pdf = Path(sys.argv[2])
output = Path(sys.argv[3])
output.mkdir(parents=True, exist_ok=True)

def poppler_run(program, *args):
    executable = Path(sys.argv[4]) if program == "pdfimages" else poppler / (program + ".exe")
    return subprocess.run(
        [executable, *args],
        cwd=pdf.parent,
        check=True,
        text=True,
        capture_output=True,
        encoding="utf-8",
        errors="replace",
    ).stdout

metadata = poppler_run("pdfinfo", pdf.name)
print(metadata)
if not any(line.startswith("Pages:") and line.split()[-1] == "12" for line in metadata.splitlines()):
    raise SystemExit("Expected twelve pages")
inventory = poppler_run("pdfimages", "-list", pdf.name)
print(inventory)
images = [line.split() for line in inventory.splitlines()[2:] if line.strip()]
placements = [int(row[0]) for row in images if row[2] == "image"]
if placements != [5, 5, 5, 5, 5, 6, 6]:
    raise SystemExit("Photo placements differ")
poppler_run("pdftoppm", "-r", "85", "-png", pdf.name, output.name + "/page")
pages = sorted(output.glob("page-*.png"))
if len(pages) != 12:
    raise SystemExit("Rendered page count differs")
sheet = Image.new("RGB", (880, 945), "white")
for index, path in enumerate(pages):
    with Image.open(path) as page:
        tile = ImageOps.contain(page, (205, 295))
        sheet.paste(tile, (index % 4 * 220 + 7, index // 4 * 315 + 10))
sheet.save(output / "pages.png")
