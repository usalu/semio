"""🧪 Independently check activation digest framing and stored evidence with SQLite."""
from pathlib import Path
import hashlib,json,sqlite3
v=json.loads(Path(__file__).with_name("activation-digest-fixture.json").read_text())
actual=hashlib.sha256((v["support"]+v["component"]).encode()).hexdigest()
with sqlite3.connect(":memory:") as db:
    db.execute("create table observed (digest text)")
    db.execute("insert into observed values (?)",(actual,))
    assert db.execute("select digest=? from observed",(v["expected"],)).fetchone()[0]
print("hashlib and SQLite activation digest oracle passed")
