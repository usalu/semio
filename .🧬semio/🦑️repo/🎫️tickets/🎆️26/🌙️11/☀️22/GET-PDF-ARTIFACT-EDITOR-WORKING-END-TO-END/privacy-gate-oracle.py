"""🧾️ Independent SQLite witness for sanitized privacy-gate evidence."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("privacy-gate-cases.json").read_text())
db = sqlite3.connect(":memory:")
sql = """
WITH row(d) AS (SELECT json_extract(?, '$[0].evidence')),
keys(k,v) AS (SELECT key,value FROM row,json_each(d)),
req(k,v) AS (SELECT key,value FROM row,json_each(d,'$.network.counts'))
SELECT
  (SELECT group_concat(k,',') FROM (SELECT k FROM keys ORDER BY k))
    = 'contextCloseFailed,coverage,network,readers'
  AND json_type(d,'$.contextCloseFailed') = 'false'
  AND json_extract(d,'$.readers') = 'pypdf and PyMuPDF'
  AND json_extract(d,'$.coverage') = 'page and page-attached dedicated worker CDP request events only'
  AND json_extract(d,'$.network.workers') > 0
  AND json_extract(d,'$.network.total') BETWEEN 1 AND 20000
  AND json_extract(d,'$.network.total') = (SELECT sum(v) FROM req)
  AND (SELECT count(*) FROM req WHERE k NOT IN ('page:site:safe','page:local-resource:safe','worker:site:safe','worker:local-resource:safe') OR typeof(v) != 'integer' OR v < 1) = 0
  AND json_extract(d,'$.network.dropped') + json_extract(d,'$.network.malformed')
      + json_extract(d,'$.network.observationErrors') + json_extract(d,'$.network.disallowed') = 0
FROM row
"""
for case in cases:
    result = db.execute(sql, [json.dumps(case["verdict"])]).fetchone()[0]
    assert bool(result) == case["expected"], case["name"]
print(f"{len(cases)} independent SQLite privacy cases passed")
