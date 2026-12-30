import json
import pathlib
import sys

import pymupdf
from pypdf import PdfReader

here = pathlib.Path(__file__).parent
vectors = json.loads((here / "paced-export-vectors.json").read_text())
target = pathlib.Path(sys.argv[1])
target.parent.mkdir(parents=True, exist_ok=True)
rgb = {"red": b"\xff\0\0", "blue": b"\0\0\xff", "green": b"\0\xff\0"}

def label(pixels):
    return next(name for name, value in rgb.items() if value == pixels[:3])

with pymupdf.open() as document:
    refs = {}
    for text, images in zip(vectors["texts"], vectors["images"], strict=True):
        page = document.new_page(width=240, height=240)
        if text:
            page.insert_text((30, 30), text, fontsize=11, fontname="helv")
        for slot, name in enumerate(images):
            left = 20 + slot * 40
            rect = pymupdf.Rect(left, 50, left + 20, 70)
            if name in refs:
                page.insert_image(rect, xref=refs[name])
            else:
                pixel = pymupdf.Pixmap(pymupdf.csRGB, 1, 1, rgb[name], False)
                refs[name] = page.insert_image(rect, pixmap=pixel)
    document.save(target)

pdf = PdfReader(target)
pypdf_text = [page.extract_text().rstrip("\n") for page in pdf.pages]
pypdf_images = []
for page in pdf.pages:
    placed = []
    content = page.get_contents()
    operators = content.operations if content is not None else []
    for operands, opcode in operators:
        if opcode == b"Do":
            resource = page["/Resources"]["/XObject"][operands[0]]
            placed.append(label(resource.get_data()))
    pypdf_images.append(placed)
with pymupdf.open(target) as document:
    mupdf_text = [page.get_text().rstrip("\n") for page in document]
    mupdf_images = [[label(pymupdf.Pixmap(document, image["xref"]).samples)
                     for image in page.get_image_info(xrefs=True)] for page in document]

assert pypdf_text == mupdf_text == vectors["texts"]
assert pypdf_images == mupdf_images == vectors["images"], (pypdf_images, mupdf_images, vectors["images"])
for case in vectors["cases"]:
    chosen = case["pages"]
    text = "\f".join(pypdf_text[index] + "\n" for index in chosen)
    filename = f"page-{chosen[0] + 1}.txt" if len(chosen) == 1 else "document.txt"
    images = []
    seen = set()
    for page in chosen:
        for image in mupdf_images[page]:
            if image not in seen:
                images.append([page, image])
                seen.add(image)
    assert (text, filename, images) == (case["text"], case["ext"], case["images"])
    print(chosen, filename, len(text), images)
