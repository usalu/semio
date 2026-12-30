"""🧾️ Independent SQLite witness for the two wide Save receipts."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("wide-save-evidence-cases.json").read_text())
db = sqlite3.connect(":memory:")
sql = """
WITH case_row(mode, value) AS (SELECT ?,?),
detail(mode,d) AS (SELECT mode, json_extract(value,'$[1].evidence') FROM case_row),
files(f) AS (SELECT json_extract(d,'$.fileBeforeReload') FROM detail
             UNION ALL SELECT json_extract(d,'$.fileAfterReload') FROM detail)
SELECT json_extract(d,'$.pageCount') = 200
   AND json_type(d,'$.reopened') = 'true'
   AND json_type(d,'$.stamped') = 'true'
   AND json_type(d,'$.unstamped') = CASE WHEN mode = 'plain' THEN 'true' ELSE 'false' END
   AND (SELECT count(*) FROM files
         WHERE json_type(f,'$.ok') = 'true'
           AND json_type(f,'$.elapsedMs') = 'integer'
           AND json_extract(f,'$.elapsedMs') >= 0
           AND json_extract(f,'$.verified.pages') = 200
           AND json_extract(f,'$.verified.mode') = mode
           AND json_extract(f,'$.verified.bytes') > 0
           AND length(json_extract(f,'$.verified.sha256')) = 64
           AND NOT json_extract(f,'$.verified.sha256') GLOB '*[^0-9a-f]*'
           AND json_extract(f,'$.verified.readers') = '["pypdf","PyMuPDF"]'
       ) = 2
FROM detail
"""
for case in cases:
    mode = "plain" if case["job"] == "save-plain" else "numbered"
    result = db.execute(sql, [mode, json.dumps(case["data"])]).fetchone()[0]
    assert bool(result) == case["expected"], case["name"]
print(f"{len(cases)} independent SQLite wide Save cases passed")
