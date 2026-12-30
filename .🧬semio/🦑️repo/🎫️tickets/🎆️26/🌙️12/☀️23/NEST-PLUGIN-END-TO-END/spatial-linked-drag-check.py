from pathlib import Path
import sqlite3,json
r=next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
f=json.loads(next(r.glob("*editor/*tests/*fixtures/linked-drag.json")).read_text())
with sqlite3.connect(":memory:") as db:
 x=db.execute("select ? + ?",(f["placedX"],f["deltaX"])).fetchone()[0]
 assert x==f["expectedX"]
 assert all(0 < n < 20 for n in f["waitingCentre"])
 rotated=db.execute("select 1.5 - (1.0 - 1.5), 1.5 + (1.0 - 1.5)").fetchone()
 assert list(rotated)==f["quarterTurnOrigin"]
print("PASS SQLite linked drag fixture")
