"""🧵 Validate the dashed-stroke thresholds and the last paint in a real PDF."""
import hashlib
import json
import pathlib
import sqlite3
import sys

import pymupdf
import pypdf

root = pathlib.Path(__file__).parent
cases = json.loads((root / "raster-dash-cases.json").read_text())
db = sqlite3.connect(":memory:")
for case in cases:
    (count,) = db.execute(
        """WITH RECURSIVE ticks(i) AS (SELECT 0 UNION ALL
        SELECT i+2 FROM ticks WHERE i+2 < :length)
        SELECT count(*) FROM ticks WHERE i < :length""",
        case,
    ).fetchone()
    assert count == case["expected"]

folder = pathlib.Path(sys.argv[1])
folder.mkdir(exist_ok=True)
path = folder / "dash-limit.pdf"
with pymupdf.open() as pdf:
    page = pdf.new_page(width=8200, height=8)
    stream = pdf.get_new_xref()
    pdf.update_object(stream, "<<>>")
    pdf.update_stream(stream, b"q 0 G 1 w [1 1] 0 d 0 4 m 8192.25 4 l S Q")
    pdf.xref_set_key(page.xref, "Contents", f"{stream} 0 R")
    pdf.save(path)

operators = pypdf.PdfReader(path, strict=True).pages[0].get_contents().operations
assert ([pypdf.generic.ArrayObject([1, 1]), 0], b"d") in operators
assert ([8192.25, 4], b"l") in operators
with pymupdf.open(path) as pdf:
    pix = pdf[0].get_pixmap(matrix=pymupdf.Matrix(8, 8), clip=pymupdf.Rect(8189, 0, 8196, 8), alpha=False)
    assert min(pix.pixel((8192 - 8189) * 8 + 1, 4 * 8)) < 110
    assert min(pix.pixel((8191 - 8189) * 8 + 4, 4 * 8)) > 240
    assert min(pix.pixel((8192 - 8189) * 8 + 4, 4 * 8)) > 240
print(json.dumps({"vectors": len(cases), "visibleDashes": 4097, "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}))
