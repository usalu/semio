import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🌱️values/🏟️collection-arena/🌱️opening/closing-phase.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table registration (stage integer not null, open integer not null)")
db.execute("insert into registration values (0, 1)")
def state():
    closing, borrowable = db.execute("select stage > 0 and open = 1, stage = 0 and open = 1 from registration").fetchone()
    return {"closing": bool(closing), "borrowable": bool(borrowable)}
assert state() == fixture["before"]
db.execute("update registration set stage = 1")
assert state() == fixture["after"]
db.execute("update registration set stage = 4, open = 0")
assert (db.execute("select open = 0 from registration").fetchone()[0] == 1) == fixture["complete"]
print("SQLite phase witness agrees with the neutral fixture")
