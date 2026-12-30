"""🏷️ Verify numeric projection bounds and preserve original label keys in a natural PDF."""
import json
import pathlib
import sqlite3
import sys

import pymupdf
import pypdf

directory = pathlib.Path(__file__).parent
controls = json.loads((directory / "raw-page-label-index-cases.json").read_text())
db = sqlite3.connect(":memory:")
for control in controls:
    (index,) = db.execute(
        "SELECT CASE WHEN x BETWEEN 0 AND 4294967295 THEN x ELSE NULL END FROM (SELECT CAST(? AS INTEGER) AS x)",
        (control["raw"],),
    ).fetchone()
    assert index == control["expected"]

output = pathlib.Path(sys.argv[1])
output.mkdir(exist_ok=True)
path = output / "page-label-malformed-index.pdf"
with pymupdf.open() as doc:
    for _ in range(2):
        doc.new_page(width=200,height=100)
    doc.xref_set_key(doc.pdf_catalog(),"PageLabels","<< /Nums [-1 << /P (InvalidNegative) >> 0 << /S /D /P (Valid-) >> 4294967296 << /P (InvalidHigh) >>] >>")
    doc.save(path)
reader = pypdf.PdfReader(path,strict=True)
numbers = reader.trailer["/Root"]["/PageLabels"]["/Nums"]
assert [int(numbers[index]) for index in (0,2,4)] == [-1,0,4_294_967_296]
assert reader.page_labels == ["Valid-1","Valid-2"], reader.page_labels
with pymupdf.open(path) as doc:
    secondary = [page.get_label() for page in doc]
    assert secondary == reader.page_labels
print(json.dumps({"vectors": len(controls), "pypdf": reader.page_labels, "pymupdf": secondary}, ensure_ascii=False))
