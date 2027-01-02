import json
from pathlib import Path
import sqlite3

def fixture(file):
    return json.loads(Path(file).read_bytes())

database = sqlite3.connect(":memory:")
database.executescript("""
    create table picture (
        instance integer, revision integer, build integer, width real,
        primary key (instance, revision, build)
    );
    create table window (
        instance integer, name text,
        primary key (instance, name)
    );
    create table window_intent (
        instance integer, name text, picture text, retiring integer default 0,
        primary key (instance, name)
    );
    create table resource_reference (
        reference text, payload text,
        primary key (reference, payload)
    );
""")

builds = 0
for row in fixture("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🧪️tests/🔬️unit/🔣️projection-authority.json"):
    if "close" in row:
        database.execute("delete from picture where instance=?", (row["close"],))
        continue
    key = (row["instance"], row["revision"], row["build"])
    builds += database.execute("insert or ignore into picture values (?,?,?,?)", (*key,row["width"])).rowcount
    width, = database.execute("select width from picture where instance=? and revision=? and build=?", key).fetchone()
    assert builds == row["builds"] and width == row["width"]

law = fixture("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/♻️window-cache/🔣️.json")
closing, unaffected = law["closing"], law["unaffected"]
database.executemany("insert into window values (?,?)", [(closing, name) for name in law["windows"]] + [(unaffected, law["windows"][0])])
database.execute("savepoint denied")
database.execute("delete from window where instance=?", (closing,))
database.execute("rollback to denied")
database.execute("release denied")
assert database.execute("select count(*) from window where instance=?", (closing,)).fetchone()[0] == len(law["windows"])
database.execute("delete from window where instance=?", (closing,))
assert database.execute("select name from window where instance=?", (unaffected,)).fetchone()[0] == law["windows"][0]

intent = law["windowIntent"]
left = (intent["instance"], intent["closed"])
right = (intent["instance"], intent["stillOpen"])
other = (intent["unaffected"], intent["closed"])
database.executemany("insert into window_intent(instance,name,picture) values (?,?,?)", [(*key, key[1]) for key in (left,right,other)])
for _ in range(2):
    database.execute("update window_intent set retiring=1 where instance=? and name=?", left)
assert database.execute("select instance,name from window_intent where retiring=1").fetchall() == [left]
database.execute("savepoint denied_window")
database.execute("delete from window_intent where instance=? and name=?", left)
database.execute("rollback to denied_window")
database.execute("release denied_window")
assert database.execute("select picture from window_intent where instance=? and name=?", left).fetchone() == (intent["closed"],)
database.execute("delete from window_intent where instance=? and name=? and retiring=1", left)
assert database.execute("select instance,name from window_intent order by instance").fetchall() == [right,other]
database.execute("insert into window_intent(instance,name,picture) values (?,?,?)", (*left,intent["restored"]))
assert database.execute("select picture from window_intent where instance=? and name=?", left).fetchone() == (intent["restored"],)

bound = law["cacheBound"]
database.execute("create table recency (slot integer primary key, accessed integer)")
database.executemany("insert into recency values (?,?)", [(index, index) for index in range(bound["limit"])])
database.execute("update recency set accessed=? where slot=?", (bound["limit"], bound["revisited"]))
assert database.execute("select slot from recency order by accessed limit 1").fetchone() == (bound["evicted"],)
database.execute("delete from recency where slot=?", (bound["evicted"],))
database.execute("insert into recency values (?,?)", (bound["limit"], bound["limit"]+1))
assert database.execute("select count(*) from recency").fetchone() == (bound["limit"],)
assert database.execute("select count(*) from recency where slot=?", (bound["revisited"],)).fetchone() == (1,)

law = fixture("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🧪️tests/🚚️scene-resources/shared-content.json")
common = law["pageCharacter"]
for suffix in law["suffixes"]:
    database.executemany("insert or ignore into resource_reference values (?,?)", [(suffix,common),(suffix,suffix)])
database.execute("insert or ignore into resource_reference values (?,?)", (law["suffixes"][1],common))
database.execute("delete from resource_reference where reference=?", (law["suffixes"][0],))
assert database.execute("select count(*) from resource_reference where payload=?", (common,)).fetchone()[0] == 1
database.execute("delete from resource_reference where reference=?", (law["suffixes"][1],))
assert database.execute("select count(*) from resource_reference").fetchone()[0] == 0

print("Viewer projection, exact window close, and shared resource cases match the SQLite oracle")
