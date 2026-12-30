"""🏭️ Fixtures and third-party checks of the production sweep.

Usage: `python -I production-oracle.py fixtures <dir>` or `... text <pdf> <page> <expected>` or `... intact <original> <saved>`.
@see ./sweep-production.ts
"""
import os
import pathlib
import sys

import pymupdf
import pypdf


def fixtures(folder):
    folder = pathlib.Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    many = folder / "many-500.pdf"
    if not many.exists():
        with pymupdf.open() as doc:
            for number in range(1, 501):
                page = doc.new_page(width=612, height=792)
                for line in range(40):
                    page.insert_text((72, 72 + line * 16), f"Page {number} line {line} " + "lorem ipsum dolor sit amet " * 2, fontsize=9)
            doc.save(many, deflate=True)
    heavy = folder / "heavy-100mb.pdf"
    if not heavy.exists():
        with pymupdf.open() as doc:
            for number in range(1, 26):
                page = doc.new_page(width=612, height=792)
                pixels = pymupdf.Pixmap(pymupdf.csRGB, 1200, 1167, os.urandom(1200 * 1167 * 3), False)
                page.insert_image(pymupdf.Rect(72, 120, 540, 720), pixmap=pixels)
                page.insert_text((72, 72), f"Heavy page {number}", fontsize=14)
            doc.save(heavy)
    for path, pages in ((many, 500), (heavy, 25)):
        assert len(pypdf.PdfReader(path).pages) == pages, path
        print(path, path.stat().st_size)


def text(path, page, expected):
    with pymupdf.open(path) as doc:
        first = doc[int(page) - 1].get_text()
    second = pypdf.PdfReader(path).pages[int(page) - 1].extract_text()
    assert expected in first, ("pymupdf", first[:300])
    assert expected in second, ("pypdf", second[:300])
    print("both readers extract", expected)


def intact(original, saved):
    before, after = pathlib.Path(original).read_bytes(), pathlib.Path(saved).read_bytes()
    assert after.startswith(before), "the original bytes are not a prefix"
    left, right = pypdf.PdfReader(original), pypdf.PdfReader(saved)
    assert len(left.pages) == len(right.pages), (len(left.pages), len(right.pages))
    for index in (1, len(left.pages) // 2, len(left.pages) - 1):
        assert left.pages[index].extract_text() == right.pages[index].extract_text(), index
    print("prefix and untouched pages intact", len(after) - len(before))


{"fixtures": fixtures, "text": text, "intact": intact}[sys.argv[1]](*sys.argv[2:])
