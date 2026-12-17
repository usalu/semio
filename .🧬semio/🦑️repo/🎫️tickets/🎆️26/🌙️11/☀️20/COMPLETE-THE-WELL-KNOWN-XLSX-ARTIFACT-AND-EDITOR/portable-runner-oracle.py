"""🧪 Check shared portable browser selector vectors with SQLite."""
from pathlib import Path
import json,sqlite3
f=json.loads(Path(__file__).with_name("portable-runner-fixture.json").read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table selectors (name text, script text, locale text)")
    db.executemany("insert into selectors values (:name,:script,:locale)",f["selectors"])
    rows=db.execute("select name,script,locale from selectors order by locale").fetchall()
    assert rows==[("mixed-clipboard-de","e2e-mixed-clipboard.ts","de"),("mixed-clipboard-en","e2e-mixed-clipboard.ts","en")]
    assert db.execute("select count(distinct name) from selectors").fetchone()[0]==2
assert f["platforms"]==["darwin","linux","win32"] and len(set(f["roles"]))==7
print("SQLite shared platform and selector vectors passed")
