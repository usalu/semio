import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🖼️raster/🧪️tests/🖼️raster-residency/exact-close.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table owners (key text primary key)")
db.executemany("insert into owners values (?)", [(key,) for key in fixture["keys"]])
db.execute("delete from owners where key = ?", (fixture["keys"][0],))
terminal = not bool(db.execute("select exists(select 1 from owners where key = ?)", (fixture["keys"][0],)).fetchone()[0])
other = bool(db.execute("select exists(select 1 from owners where key = ?)", (fixture["keys"][1],)).fetchone()[0])
assert {"terminal": terminal, "otherRetained": other} == fixture["expected"]
print("SQLite exact ownership witness agrees with the neutral fixture")
