"""🧪️ Compares current Graph ingress context against an independent SQLite selector."""
import json
from pathlib import Path
import sqlite3
import sys

corpus = json.loads(Path(sys.argv[1]).read_bytes())
connection = sqlite3.connect(":memory:")
select = """select case
  when ?3 is not null then 'decline'
  when ?1 is null and ?2 is null then 'direct'
  when length(?1) > 0 and length(?2) > 0 then 'borrow'
  else 'decline'
end"""
for row in corpus:
    (actual,) = connection.execute(select, (row["grant"], row["plan"], row["other"])).fetchone()
    assert actual == row["expected"], row["id"]
print(json.dumps({"vectors": len(corpus)}))
