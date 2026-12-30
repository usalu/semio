from pathlib import Path
import sqlite3,json
r=next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
f=json.loads(next(r.glob("*viewer/*scene/*paint/*tests/*fixtures/editor-linked-interaction.json")).read_text())
with sqlite3.connect(":memory:") as db:
 for c in f["cases"]:
  granularity=db.execute("select case when ? like 'container:%' then 'container' else 'instance' end",(c["id"],)).fetchone()[0]
  assert granularity==c["granularity"]
print("PASS SQLite linked and primitive pick identity fixture")
