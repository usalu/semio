from pathlib import Path
import json, sqlite3
root = Path("🧰️framework/🔨️modules/⏯️tool-run/📨️payload/🌊️stream/🧪️tests/🧫️fixtures")
law = json.loads((root / "page-lookup.json").read_text())
stream = json.loads((root / "🔣️.json").read_text())
con = sqlite3.connect(":memory:")
con.execute("create table pages(source text, idx integer, length integer)")
con.executemany("insert into pages values('complete',?,?)", enumerate(stream["lengths"]))
con.execute("insert into pages values('captured',0,?)", (stream["lengths"][0],))
for row in law["cases"]:
    found = con.execute("select length from pages where source=? and idx=?", (row["source"], row["index"])).fetchone()
    available = found is not None and row["budget"] != "short"
    assert available == row["available"]
    assert (found[0] if available else None) == row["length"]
assert stream["offsets"][-1] + stream["lengths"][-1] == stream["totalBytes"]
print(f"PASS: SQLite independently verified {len(law['cases'])} page, partial, captured and EOF cases")
