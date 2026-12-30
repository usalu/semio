"""🏷️ SQL page-label merge oracle and an independent natural PDF reader check."""
import json
import pathlib
import sqlite3
import sys

import pymupdf
import pypdf

directory = pathlib.Path(__file__).parent
controls = json.loads((directory / "merged-page-labels-cases.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE labels (owner, start_index, style, prefix, start)")

for control in controls:
    db.execute("DELETE FROM labels")
    for owner in ("target", "source"):
        db.executemany("INSERT INTO labels VALUES (?, ?, ?, ?, ?)", [(owner, *row) for row in control[owner]])
    count = len(control["picks"])
    total = control["targetPages"] + (0 if control["replace"] else count)
    db.execute("CREATE TEMP TABLE positions (ordinal, owner, original)")
    for ordinal in range(total):
        start = control["start"]
        if start <= ordinal < start + count:
            owner, original = "source", control["picks"][ordinal - start]
        else:
            owner, original = "target", ordinal if ordinal < start or control["replace"] else ordinal - count
        db.execute("INSERT INTO positions VALUES (?, ?, ?)", (ordinal, owner, original))
    columns = db.execute(
        """WITH candidates AS (
             SELECT p.ordinal, l.style, l.prefix,
                    CASE WHEN l.rowid IS NULL THEN p.original + 1
                         WHEN l.style IS NULL THEN 1 ELSE MAX(1,l.start) + p.original - l.start_index END AS number,
                    CASE WHEN l.rowid IS NULL THEN 'D' ELSE l.style END AS effective_style,
                    row_number() OVER (PARTITION BY p.ordinal ORDER BY l.start_index DESC, l.rowid DESC) AS rank
             FROM positions p LEFT JOIN labels l ON l.owner=p.owner AND l.start_index<=p.original
           ), selected AS (
             SELECT ordinal,effective_style AS style,prefix,number FROM candidates WHERE rank=1
           ), observed AS (
             SELECT *, lag(style) OVER w AS prior_style, lag(prefix) OVER w AS prior_prefix,
                       lag(number) OVER w AS prior_number
             FROM selected WINDOW w AS (ORDER BY ordinal)
           )
           SELECT ordinal,style,prefix,number FROM observed
           WHERE ordinal=0 OR style IS NOT prior_style OR prefix IS NOT prior_prefix
                 OR (style IS NOT NULL AND number != prior_number+1)
           ORDER BY ordinal"""
    )
    ranges = [list(row) for row in columns]
    actual = None if any(row[3] > 4_294_967_295 for row in ranges) else ranges
    assert actual == control["expected"], (control["id"], actual)
    db.execute("DROP TABLE positions")

output = pathlib.Path(sys.argv[1])
output.mkdir(exist_ok=True)
path = output / "page-label-upper-bound.pdf"
with pymupdf.open() as doc:
    for _ in range(3):
        doc.new_page(width=200,height=100)
    doc.xref_set_key(doc.pdf_catalog(),"PageLabels","<< /Nums [0 << /S /D /P (X-) /St 4294967295 >>] >>")
    doc.save(path)
reader = pypdf.PdfReader(path,strict=True)
first = reader.trailer["/Root"]["/PageLabels"]["/Nums"][1]
assert first["/St"] == 4_294_967_295
format_expected = [f"X-{4_294_967_295 + i}" for i in range(3)]
assert reader.page_labels == format_expected, reader.page_labels
with pymupdf.open(path) as doc:
    secondary = [page.get_label() for page in doc]
print(json.dumps({"vectors": len(controls), "pypdf": reader.page_labels, "pymupdf": secondary}, ensure_ascii=False))
