"""🧪 Check cooperative turn and cancellation vectors against SQLite."""
import json,sqlite3
from pathlib import Path
rows=json.loads((Path(__file__).resolve().parent/"cad-checkin-cooperative-vectors.json").read_text())
with sqlite3.connect(":memory:") as db:
 for row in rows:
  yields,outcome=db.execute("select case when ? is not null and ?<=?/64 then ? else ?/64 end, case when ? is not null and ?<=?/64 then ? else ? end",(row["cancelAtYield"],row["cancelAtYield"],row["rows"],row["cancelAtYield"],row["rows"],row["cancelAtYield"],row["cancelAtYield"],row["rows"],"cancelled","ok")).fetchone()
  assert (yields,outcome)==(row["yields"],row["outcome"]),row["id"]
laws=(Path(__file__).resolve().parent/"cad-checkin-cooperative-laws.rs").read_text()
for i,row in enumerate(rows):
 cancel="None" if row["cancelAtYield"] is None else f"Some({row["cancelAtYield"]})"
 expected=f"#[test] fn vector_{i}(){{check_case({row["rows"]},{cancel},{row["yields"]},{str(row["outcome"]=="cancelled").lower()});}}"
 assert expected in laws,row["id"]
assert laws.count("#[test] fn vector_")==len(rows)
print(f"{len(rows)} vectors matched SQLite and native law inputs")
