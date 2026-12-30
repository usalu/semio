"""🧾️ Independent SQLite witness for run-local request equivalence."""
import json
import re
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("startup-request-group.cases.json").read_text())
db = sqlite3.connect(":memory:")
db.create_function("known", 1, lambda search: bool(not search or re.fullmatch(r"\?(?:h=[a-f0-9]{32}|v=[A-Za-z0-9_.-]{1,128})", search)))
db.execute("create table request(rowid integer primary key,path text,method text,search text)")
db.executemany("insert into request(path,method,search) values (:path,:method,:search)", cases)
result = db.execute("""
WITH groups AS (
  SELECT path,method,search,row_number() OVER (ORDER BY min(rowid)) AS identity
  FROM request WHERE known(search) GROUP BY path,method,search
)
SELECT groups.identity FROM request
LEFT JOIN groups USING (path,method,search) ORDER BY request.rowid
""")
assert [row[0] for row in result] == [case["expected"] for case in cases]
print(f"{len(cases)} independent SQLite request equivalence cases passed")
