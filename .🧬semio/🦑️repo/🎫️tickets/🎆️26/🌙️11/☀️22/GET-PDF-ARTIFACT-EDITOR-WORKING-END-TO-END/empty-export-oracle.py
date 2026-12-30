import hashlib, json, sys
import fitz
from pypdf import PdfReader

path = sys.argv[1]
reader = PdfReader(path)
with fitz.open(path) as other:
    assert len(reader.pages) == other.page_count == 1
    a = [float(v) for v in reader.pages[0].mediabox]
    b = [float(v) for v in other[0].mediabox]
    assert a == b == [0.0, 0.0, 612.0, 792.0], (a, b)
with open(path, "rb") as stream:
    sha = hashlib.sha256(stream.read()).hexdigest()
print(json.dumps({"sha256": sha, "pages": 1, "mediaBox": a, "readers": ["pypdf", "pymupdf"]}))
