"""🔖️ Verify deliberate stamp undo through real PDF content streams."""

import json
from pathlib import Path
import sys

import pymupdf
from pypdf import PdfReader


def assert_pages(path, sequence, expected):
    """🔍️ Read text by stable page marker with two PDF implementations."""
    with pymupdf.open(path) as doc:
        by_mupdf = [page.get_text().splitlines() for page in doc]
    by_pypdf = [page.extract_text().splitlines() for page in PdfReader(path, strict=True).pages]
    for read in (by_mupdf, by_pypdf):
        assert len(read) == len(sequence)
        for text, identity in zip(read, sequence):
            assert set(text) == set(expected[identity]), (identity, text, expected[identity])


def write_reference(case, output):
    """📄️ Isolate each stamp stream and recover it independently of later edits."""
    with pymupdf.open() as doc:
        ids = {}
        stamp_streams = {}
        for identity in case["pageIds"]:
            page = doc.new_page(width=240, height=150)
            ids[identity] = page.xref
            page.insert_text((30, 45), f"Sheet {identity}")
            before = set(page.get_contents())
            page.insert_text((30, 85), case["stamp"][identity])
            added, = set(page.get_contents()) - before
            stamp_streams[identity] = added
        by_xref = {xref: identity for identity, xref in ids.items()}
        for position, identity in enumerate(case["reordered"]):
            current = next(index for index, page in enumerate(doc) if page.xref == ids[identity])
            if current > position:
                doc.move_page(current, position)
        for page in doc:
            identity = by_xref[page.xref]
            if identity in case["later"]:
                page.insert_text((30, 115), case["later"][identity])
        snapshots = {page.xref: page.get_contents() for page in doc}
        doc.save(output / "batch-stamped.pdf")
        for page in doc:
            removed = stamp_streams[by_xref[page.xref]]
            remaining = [xref for xref in snapshots[page.xref] if xref != removed]
            doc.xref_set_key(page.xref, "Contents", "[" + " ".join(f"{xref} 0 R" for xref in remaining) + "]")
        doc.save(output / "batch-undo.pdf")
        for page in doc:
            doc.xref_set_key(page.xref, "Contents", "[" + " ".join(f"{xref} 0 R" for xref in snapshots[page.xref]) + "]")
        doc.save(output / "batch-redo.pdf")


if __name__ == "__main__":
    fixture, area = map(Path, sys.argv[1:])
    case = json.loads(fixture.read_text(encoding="utf-8"))
    area.mkdir(parents=True, exist_ok=True)
    write_reference(case, area)
    assert_pages(area / "batch-stamped.pdf", case["reordered"], case["expected"]["apply"])
    assert_pages(area / "batch-undo.pdf", case["reordered"], case["expected"]["undo"])
    assert_pages(area / "batch-redo.pdf", case["reordered"], case["expected"]["apply"])
    print("Three PDF states verified after reorder, independent edit, stamp undo and redo")
