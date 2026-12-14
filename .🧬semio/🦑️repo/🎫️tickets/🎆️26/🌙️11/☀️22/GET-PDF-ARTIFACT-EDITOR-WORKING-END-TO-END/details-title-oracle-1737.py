"""📄 Verify Details exports with independent PDF readers."""
from pathlib import Path
import sys
import fitz
from pypdf import PdfReader

folder = Path(sys.argv[1])
for name, expected in (("en", "Details Title"), ("de", "Detailtitel")):
    path = folder / f"{name}-details.pdf"
    reader = PdfReader(path, strict=True)
    with fitz.open(path) as document:
        assert reader.metadata.title == expected, (path, reader.metadata.title)
        assert document.metadata["title"] == expected, (path, document.metadata)
        assert len(reader.pages) == len(document) > 0
        print(f"{name}: pypdf strict and MuPDF title={expected!r}, pages={len(document)}, bytes={path.stat().st_size}")
