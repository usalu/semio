import json, sqlite3
from pathlib import Path
fixture=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧪️tests/🧫️fixtures/cli.json")
rows=json.loads(fixture.read_text())["ladder"]
db=sqlite3.connect(":memory:")
db.execute("create table actions(position integer, id text, gain integer)")
for row in rows:
    db.execute("delete from actions")
    db.executemany("insert into actions values(?,?,?)",[(i,s["id"],s["gain"]) for i,s in enumerate(row["stages"])])
    refused=db.execute("select ? = ?",(str(row["gate"]),str((1<<64)-1))).fetchone()[0]
    free=row["free"];ran=[]
    if not refused:
        for name,gain in db.execute("select id,gain from actions order by position"):
            if free>=row["gate"]:break
            ran.append(name);free+=gain
    assert ran==row["ran"] and (not refused and free>=row["gate"])==row["met"] and bool(refused)==row.get("refused",False),row["name"]
print("SQLite ladder parity:",len(rows),"cases; sentinel invokes no measurement or action")
