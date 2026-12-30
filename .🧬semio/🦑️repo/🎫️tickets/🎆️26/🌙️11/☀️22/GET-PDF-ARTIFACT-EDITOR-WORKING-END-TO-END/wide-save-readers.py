"""📚️ Verify all original wide-fixture pages and numbering with independent PDF readers."""
from hashlib import sha256
from io import BytesIO
import json
from pathlib import Path
import sys
import pymupdf
from pypdf import PdfReader

path, mode, count = Path(sys.argv[1]), sys.argv[2], int(sys.argv[3])
if mode not in {"plain", "numbered"} or not 2 <= count <= 200:
    raise ValueError("Invalid wide-fixture mode or page count")
source = path.read_bytes()

def check(pages, extract, reader):
    """🔢️ Require the expected original line and numbering on every page."""
    if len(pages) != count:
        raise ValueError(f"{reader} returned {len(pages)} pages, expected {count}")
    for index, page in enumerate(pages, 1):
        lines = {line.strip() for line in extract(page).splitlines()}
        if f"Sheet {index}" not in lines or (f"{index} / {count}" in lines) != (mode == "numbered"):
            raise ValueError(f"{reader} rejected original text or page numbering at {index}")

with pymupdf.open(stream=source, filetype="pdf") as document:
    check(document, lambda page: page.get_text(), "PyMuPDF")
check(PdfReader(BytesIO(source), strict=True).pages, lambda page: page.extract_text(), "pypdf")
print(json.dumps({"pages": count, "mode": mode, "bytes": len(source), "sha256": sha256(source).hexdigest(),
                  "readers": ["pypdf", "PyMuPDF"]}))
