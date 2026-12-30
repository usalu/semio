"""🧾️ Independent SQLite witness for localized protected Open evidence."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("protected-open-gate.cases.json").read_text())
db = sqlite3.connect(":memory:")
sql = """
WITH args(locale, doc) AS (SELECT ?,?),
expected(idx,name,is_retry) AS (VALUES
  (0,'encrypted-aes256',1),(1,'encrypted-aes256',0),(2,'encrypted-rc4',1),(3,'encrypted-rc4',0)),
item(locale,idx,name,is_retry,row) AS (
  SELECT locale, idx, name, is_retry, value FROM args,json_each(doc),expected WHERE key=idx)
SELECT json_array_length(doc)=4 AND (SELECT count(*) FROM item WHERE
  json_type(row,'$.pass')='true'
  AND json_extract(row,'$.step')=item.locale||': '||name||CASE is_retry
      WHEN 1 THEN ' refuses a wrong password and opens after retry'
      ELSE ' cancels and preserves the current document' END
  AND json_extract(row,'$.evidence.source')=name||'.pdf'
  AND (CASE is_retry WHEN 0 THEN json_type(row,'$.evidence.preserved')='true' ELSE
    json_type(row,'$.evidence.retry')='true'
    AND json_extract(row,'$.evidence.verified.readers')='["pypdf","PyMuPDF"]'
    AND json_type(row,'$.evidence.verified.passwordRequired')='true'
    AND json_extract(row,'$.evidence.verified.pages')=1
    AND length(json_extract(row,'$.evidence.verified.sha256'))=64
    AND NOT json_extract(row,'$.evidence.verified.sha256') GLOB '*[^0-9a-f]*'
  END)) = 4 FROM args
"""
for case in cases:
    result = db.execute(sql, [case["locale"], json.dumps(case["verdict"])]).fetchone()[0]
    assert bool(result) == case["expected"], case["name"]
print(f"{len(cases)} independent SQLite protected Open cases passed")
