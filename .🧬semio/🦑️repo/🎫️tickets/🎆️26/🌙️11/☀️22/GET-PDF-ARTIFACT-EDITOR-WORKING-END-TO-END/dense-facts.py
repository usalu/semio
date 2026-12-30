"""🧾️ Whether a saved dense file still holds what the original held, plus the inserted line (pymupdf).

usage: dense-facts.py <original> <saved>
"""
import sys

import pymupdf


def facts(path):
    doc = pymupdf.open(path)
    page = doc[0]
    text = "".join(page.get_text().split())
    return (doc.page_count, len(doc.get_toc()), len(list(page.annots())), len(page.get_drawings()), len(text), "TAILWORD" in text), text


(before, _), (after, text) = (facts(path) for path in sys.argv[1:3])
assert "AFTEREDIT" in text, "the edit is missing"
assert after[:3] == before[:3] and after[3] >= before[3] and after[4] >= before[4] and after[5] == before[5], (before, after)
print("pages, bookmarks, annotations, drawings, characters, last word:", before, after)
