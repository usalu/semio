"""🧪 Compare the committed evidence cases with SQLite relational equality."""
from pathlib import Path
import sqlite3

fixture = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️native-archive/🧪️committed-evidence.tsv")
for line in fixture.read_text().splitlines():
    case, expected = line.split("\t")
    trusted = [("revision", "2"), ("member", "child"), ("owner", "parts"), ("root", "file:1:17")]
    proposed = trusted.copy()
    if case in ("revision", "member", "owner", "root", "kind", "extent"):
        row = {"kind": "root", "extent": "root"}.get(case, case)
        proposed = [(k, {"root": "file:3:17", "kind": "image:1:17", "extent": "file:1:18"}.get(case, "other") if k == row else v) for k, v in proposed]
    elif case == "missing": proposed = [r for r in proposed if r[0] != "member"]
    elif case == "extra": proposed.append(("member", "foreign"))
    elif case == "duplicate": proposed.append(proposed[-1])
    db = sqlite3.connect(":memory:")
    db.execute("create table evidence(side text, field text, value text)")
    db.executemany("insert into evidence values (?, ?, ?)", [(side, *row) for side, rows in (("trusted", trusted), ("proposed", proposed)) for row in rows])
    diff = db.execute("select field,value from evidence where side='trusted' except select field,value from evidence where side='proposed'").fetchall()
    diff += db.execute("select field,value from evidence where side='proposed' except select field,value from evidence where side='trusted'").fetchall()
    duplicate = db.execute("select 1 from evidence group by side,field,value having count(*) > 1").fetchone()
    actual = not diff and not duplicate and case != "stale"
    assert actual == (expected == "true"), case
print("SQLite committed evidence cases passed")
