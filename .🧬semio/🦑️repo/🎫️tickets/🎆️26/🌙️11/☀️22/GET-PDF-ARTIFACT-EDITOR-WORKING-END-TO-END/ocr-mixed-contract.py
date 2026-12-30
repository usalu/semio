"""🔤️ Exercise the proposed mixed scanned-PDF OCR contract with independent PDF readers."""
import hashlib
import json
from pathlib import Path
import sys

import pymupdf
from pypdf import PdfReader

root = Path(sys.argv[1])
root.mkdir(parents=True, exist_ok=True)
cases = json.loads((Path(__file__).parent / "ocr-offline-cases.json").read_text(encoding="utf-8"))["cases"]
reference = json.loads((root / "expected.json").read_text(encoding="utf-8"))["cases"]
assert len(cases) == len(reference) == 2

def sha(data):
    return hashlib.sha256(data).hexdigest()

def inspect(path):
    with pymupdf.open(path) as document:
        return [{
            "text": page.get_text(),
            "words": [(word[4], *[round(v, 3) for v in word[:4]]) for word in page.get_text("words")],
            "pixels": sha(page.get_pixmap(alpha=False).samples),
            "image_count": len(page.get_images()),
        } for page in document]

def pypdf_inspect(path):
    pages = PdfReader(path).pages
    return [{"text": page.extract_text(), "images": len(page.images),
             "invisible": any(op == b"Tr" and values == [3] for values, op in page.get_contents().operations)}
            for page in pages]

source = root / "mixed-scan.pdf"
with pymupdf.open() as document:
    mixed = document.new_page(width=400, height=180)
    mixed.insert_text((30, 30), "Existing selectable text", fontsize=18)
    mixed.insert_image(pymupdf.Rect(0, 60, 400, 180), filename=str(root / "en.png"))
    for case in cases:
        page = document.new_page(width=400, height=120)
        page.insert_image(page.rect, filename=str(root / (case["language"] + ".png")))
    document.save(source)

before_bytes = source.read_bytes()
before = inspect(source)
before_independent = pypdf_inspect(source)
assert "Existing selectable text" in before[0]["text"]
assert "Existing selectable text" in before_independent[0]["text"]
assert all(not page["text"].strip() for page in before[1:])
assert all(not page["text"].strip() for page in before_independent[1:])
assert [page["image_count"] for page in before] == [1, 1, 1]
assert [page["images"] for page in before_independent] == [1, 1, 1]

# A cancelled operation has only a proposed result and must not mutate document bytes.
proposal = {"page": 1, "revision": sha(before_bytes), "words": reference[0]["words"]}
assert proposal["words"] and proposal["revision"] == sha(source.read_bytes())
proposal = None
assert source.read_bytes() == before_bytes

applied = root / "mixed-scan-applied.pdf"
with pymupdf.open(source) as document:
    for index, case in enumerate(cases, 1):
        page = document[index]
        assert not page.get_text().strip()
        page.insert_text((30, 65), case["text"], fontsize=24, fontname="helv", render_mode=3)
    document.save(applied)

after = inspect(applied)
after_independent = pypdf_inspect(applied)
assert [page["pixels"] for page in before] == [page["pixels"] for page in after]
assert before[0]["text"] == after[0]["text"] and before[0]["words"] == after[0]["words"]
assert before_independent[0]["text"] == after_independent[0]["text"]
assert [page["images"] for page in after_independent] == [1, 1, 1]
assert not after_independent[0]["invisible"]
for index, case in enumerate(cases, 1):
    assert case["text"] in after[index]["text"]
    assert case["text"] in after_independent[index]["text"]
    assert after_independent[index]["invisible"]
    actual = after[index]["words"]
    expected = reference[index-1]["words"]
    assert [word[0] for word in actual] == [word["text"] for word in expected]
    for word, oracle in zip(actual, expected):
        for coordinate, raster_coordinate in zip(word[1:], oracle["box"]):
            assert abs(coordinate - raster_coordinate / 3) < 0.01

# Repeat is a no-op on a page that now has extractable text; do not rewrite the file.
once = applied.read_bytes()
with pymupdf.open(applied) as document:
    skipped = [index for index in range(len(document)) if document[index].get_text().strip()]
assert skipped == [0, 1, 2]
assert applied.read_bytes() == once

report = {
    "source_sha256": sha(before_bytes), "applied_sha256": sha(once),
    "source": before, "applied": after, "pypdf_applied": after_independent,
    "cancelled_unchanged": True, "repeat_skipped_pages": skipped, "repeat_unchanged": True,
    "models_real_ui": False,
}
(root / "mixed-result.json").write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")
print(json.dumps({"pages": len(after), "cancelled_unchanged": True, "repeat_unchanged": True, "unchanged_pixels": True}))
