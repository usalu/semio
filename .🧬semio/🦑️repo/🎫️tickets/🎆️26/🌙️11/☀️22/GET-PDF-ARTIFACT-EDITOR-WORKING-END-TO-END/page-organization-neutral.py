"""📚️ Portable page-identity fixture and two-reader order oracle."""
import pathlib
import sys

import pymupdf
import pypdf

MARKERS = ["Page identity ALPHA", "Page identity BRAVO", "Page identity CHARLIE", "Page identity DELTA"]
SIZES = [(400, 500), (440, 520), (480, 540), (520, 560)]
STAGES = {"source": [0, 1, 2, 3], "moved": [1, 0, 2, 3], "removed": [1, 0, 3], "extracted": [0]}


def fixture(folder):
    folder.mkdir(parents=True, exist_ok=True)
    doc = pymupdf.open()
    for marker, (width, height) in zip(MARKERS, SIZES):
        page = doc.new_page(width=width, height=height)
        page.insert_text((40, 70), marker, fontsize=18)
    doc.save(folder / "page-organization.pdf")
    doc.close()
    check(folder / "page-organization.pdf", "source")


def check(path, stage):
    order = STAGES[stage]
    mu, py = pymupdf.open(path), pypdf.PdfReader(path)
    assert len(mu) == len(py.pages) == len(order), "page count differs"
    for index, identity in enumerate(order):
        expected = MARKERS[identity]
        for text in (mu[index].get_text(), py.pages[index].extract_text()):
            assert all((marker in text) == (marker == expected) for marker in MARKERS), (index, expected, text)
        rect, box = mu[index].mediabox, py.pages[index].mediabox
        assert (round(rect.width, 3), round(rect.height, 3)) == SIZES[identity]
        assert (round(float(box.width), 3), round(float(box.height), 3)) == SIZES[identity]
    print("both PDF readers agree on " + stage + " exact page identities, order and geometry")


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "fixture":
        fixture(pathlib.Path(sys.argv[2]))
    elif len(sys.argv) == 4 and sys.argv[1] == "check":
        check(pathlib.Path(sys.argv[2]), sys.argv[3])
    else:
        raise SystemExit("usage: page-organization-neutral.py fixture <dir> | check <pdf> source|moved|removed|extracted")
