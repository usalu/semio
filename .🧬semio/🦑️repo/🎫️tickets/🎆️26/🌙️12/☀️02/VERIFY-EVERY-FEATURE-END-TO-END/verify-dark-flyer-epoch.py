import hashlib, json, re, shutil, subprocess
from pathlib import Path
from PIL import Image, ImageChops

root = Path(__file__).parent / "🗑️generated"
old = root / "flyer-dark-current" / "output" / "flyer-dark.pdf"
new = root / "flyer-dark-epoch" / "output" / "flyer-dark.pdf"
def run(name, pdf, *args):
    return subprocess.run([shutil.which(name), *args, pdf.name], cwd=pdf.parent, check=True, capture_output=True, text=True, encoding="utf-8", errors="replace").stdout
for pdf in (old, new):
    info = run("pdfinfo", pdf)
    assert re.search(r"^Pages:\s+2$", info, re.M), info
    assert "841.89 x 595.28 pts" in info, info
    text = subprocess.run([shutil.which("pdftotext"), pdf.name, "-"], cwd=pdf.parent, check=True, capture_output=True, text=True, encoding="utf-8", errors="replace").stdout
    for value in ("Semio Flyer", "Kit-of-Parts Design", "Design", "Build"):
        assert value in text, value
    images = [row for row in (line.split() for line in run("pdfimages", pdf, "-list").splitlines()[2:] if line.strip()) if row[2:5] == ["image", "396", "642"]]
    assert len(images) == 1 and images[0][0] == "2", images
    subprocess.run([shutil.which("pdftoppm"), "-r", "85", "-png", pdf.name, "epoch-oracle"], cwd=pdf.parent, check=True, capture_output=True)
bounds = []
for page in (1, 2):
    with Image.open(old.parent / f"epoch-oracle-{page}.png") as a, Image.open(new.parent / f"epoch-oracle-{page}.png") as b:
        bounds.append(ImageChops.difference(a.convert("RGB"), b.convert("RGB")).getbbox())
print(json.dumps({"newSha256": hashlib.sha256(new.read_bytes()).hexdigest(), "oldSha256": hashlib.sha256(old.read_bytes()).hexdigest(), "pageDifferenceBounds": bounds, "bytes": new.stat().st_size}))

