"""🧾️ Neutral page identity fixture and independent two-reader order check."""
import json
import re
import sys
from pathlib import Path
import pymupdf
import pypdf

COUNT = 156
PATTERN = re.compile(r"NEUTRAL-PAGE-([0-9]{3})")

def order(stage):
    if stage in ("source", "rotated"):
        return list(range(1, COUNT + 1))
    if stage == "moved":
        return [2, 1, *range(3, COUNT + 1)]
    raise ValueError("unknown stage")

def check(filename, stage):
    expected = order(stage)
    native = pymupdf.open(filename)
    independent = pypdf.PdfReader(filename, strict=True)
    assert len(native) == len(independent.pages) == len(expected)
    for index, identity in enumerate(expected):
        mu = PATTERN.findall(native[index].get_text())
        py = PATTERN.findall(independent.pages[index].extract_text() or "")
        assert mu == py == [f"{identity:03}"], (index, mu, py, identity)
        expected_rotation = 90 if stage == "rotated" else 0
        assert native[index].rotation == independent.pages[index].rotation == expected_rotation, index
        assert tuple(round(value, 3) for value in (native[index].mediabox.width, native[index].mediabox.height)) == (240.0, 320.0)
    native.close()
    return {"stage": stage, "pages": len(expected), "first": expected[:3], "readers": ["pymupdf", "pypdf"]}

def fixture(filename):
    doc = pymupdf.open()
    for page in range(1, COUNT + 1):
        doc.new_page(width=240, height=320).insert_text((30, 60), f"NEUTRAL-PAGE-{page:03}", fontsize=14)
    doc.save(filename)
    doc.close()
    return check(filename, "source")

def reference(source, destination, stage):
    reader = pypdf.PdfReader(source, strict=True)
    writer = pypdf.PdfWriter()
    for page in order(stage):
        copy = writer.add_page(reader.pages[page - 1])
        if stage == "rotated":
            copy.rotate(90)
    with open(destination, "wb") as stream:
        writer.write(stream)
    return check(destination, stage)

if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "fixture":
        result = fixture(Path(sys.argv[2]))
    elif len(sys.argv) == 4 and sys.argv[1] == "check":
        result = check(Path(sys.argv[2]), sys.argv[3])
    elif len(sys.argv) in (4, 5) and sys.argv[1] == "reference":
        result = reference(Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4] if len(sys.argv) == 5 else "moved")
    else:
        raise SystemExit("fixture <pdf> | check <pdf> source|moved|rotated | reference <source> <output> [moved|rotated]")
    print(json.dumps(result))
