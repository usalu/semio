"""🔤️ Verify OCR geometry and the invisible searchable text reference."""

import json
from pathlib import Path
import sys

import pymupdf
from pypdf import PdfReader


def check_geometry(vectors):
    """🧭️ Verify both directions with the MuPDF affine builder."""
    for case in json.loads(vectors.read_text(encoding="utf-8"))["cases"]:
        left, top, right, bottom = case["word"]["bbox"]
        pixels = [(left, top), (right, top), (right, bottom), (left, bottom)]
        expected = [tuple(point) for point in case["pageCorners"]]
        transform = pymupdf.Matrix(*case["pixelsToPage"])
        assert [tuple(pymupdf.Point(point) * transform) for point in pixels] == expected, case["id"]
        assert [tuple(pymupdf.Point(point) * ~transform) for point in expected] == pixels, case["id"]


def check_search_layer(output):
    """🫥️ Build and verify a PDF with the scan and invisible text as separate layers."""
    words = "Rechnung 42"
    with pymupdf.open() as reference:
        page = reference.new_page(width=240, height=120)
        page.insert_text((32, 54), words, fontsize=18)
        raster = page.get_pixmap()
        with pymupdf.open() as scan:
            page = scan.new_page(width=240, height=120)
            page.insert_image(page.rect, pixmap=raster)
            before = page.get_pixmap().samples
            assert not page.get_text().strip()
            page.insert_text((32, 54), words, fontsize=18, render_mode=3)
            scan.save(output)
    with pymupdf.open(output) as reopened:
        assert reopened[0].get_pixmap().samples == before
        assert words in reopened[0].get_text()
    page = PdfReader(output).pages[0]
    assert words in page.extract_text()
    assert any(op == b"Tr" and values == [3] for values, op in page.get_contents().operations)


if __name__ == "__main__":
    check_geometry(Path(sys.argv[1]))
    check_search_layer(Path(sys.argv[2]))
    print("Both affine cases and the invisible searchable scan passed")
