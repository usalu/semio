from hashlib import sha256
import json
from pathlib import Path
import sys

import fitz
from pypdf import PdfReader


case = json.loads(Path(__file__).with_name("find-replace.cases.json").read_text())
mode, filename = sys.argv[1:]
if mode in ("fixture", "reference-single", "reference-all"):
    expected = case[{"fixture": "original", "reference-single": "single", "reference-all": "all"}[mode]]
    with fitz.open() as pdf:
        for text in expected:
            pdf.new_page(width=200, height=300).insert_text((24, 110), text, fontsize=12)
        pdf.save(filename, no_new_id=True)
else:
    expected = case[mode]
normalize = lambda text: " ".join(text.split())
with fitz.open(filename) as pdf:
    mupdf = [normalize(page.get_text()) for page in pdf]
    sizes = [tuple(page.rect)[2:] for page in pdf]
with open(filename, "rb") as stream:
    reader = PdfReader(stream, strict=True)
    pypdf = [normalize(page.extract_text() or "") for page in reader.pages]
    boxes = [(float(page.mediabox.width), float(page.mediabox.height)) for page in reader.pages]
assert mupdf == pypdf == expected, {"mupdf": mupdf, "pypdf": pypdf, "expected": expected}
assert sizes == boxes == [(200.0, 300.0)] * 3, (sizes, boxes)
print(json.dumps({"sha256": sha256(Path(filename).read_bytes()).hexdigest(), "pages": pypdf, "size": boxes[0]}))
