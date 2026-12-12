from pathlib import Path
import json,sqlite3
vectors=json.loads((Path(__file__).parent/"ifc-bcf-driven-vectors.json").read_text())
db=sqlite3.connect(":memory:")
for row in vectors:
 actual=db.execute("select coalesce(? = ?, 0) and not ? and not ?",(row["settled"],row["requested"],row["stale"],row["cancelled"])).fetchone()[0]
 assert bool(actual)==row["read"], row
print("SQLite exact-settled-revision and cancellation vectors passed")
