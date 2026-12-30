"""🔎️ Neutral long-document Find fixture checked independently by two PDF readers."""
import json
import pathlib
import sys

import pymupdf
import pypdf

TOTAL = 640
POSITIONS = {"AlphaNeedle": [2, 600], "BetaNeedle": [3, 500, 639]}


def verify(path):
    mu, py = pymupdf.open(path), pypdf.PdfReader(path)
    assert len(mu) == len(py.pages) == TOTAL
    results = {}
    for reader, texts in (("mupdf", (page.get_text() for page in mu)), ("pypdf", (page.extract_text() for page in py.pages))):
        found = {word: [] for word in POSITIONS}
        for page, text in enumerate(texts, 1):
            assert ("PageIdentity%04d" % page) in text, (reader, page)
            for word in POSITIONS:
                count = text.count(word)
                assert count <= 1, (reader, page, word)
                if count: found[word].append(page)
        assert found == POSITIONS, (reader, found)
        results[reader] = found
    print(json.dumps({"pages": TOTAL, "queries": POSITIONS, "readers": results}))


def fixture(path):
    path.parent.mkdir(parents=True, exist_ok=True)
    doc = pymupdf.open()
    for page in range(1, TOTAL + 1):
        sheet = doc.new_page(width=400, height=500)
        sheet.insert_text((36, 60), "PageIdentity%04d" % page)
        for word, positions in POSITIONS.items():
            if page in positions: sheet.insert_text((36, 100), word)
    doc.save(path, deflate=True)
    doc.close()
    verify(path)


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "fixture": fixture(pathlib.Path(sys.argv[2]))
    elif len(sys.argv) == 3 and sys.argv[1] == "verify": verify(pathlib.Path(sys.argv[2]))
    else: raise SystemExit("usage: progressive-find-oracle.py fixture|verify <pdf>")
