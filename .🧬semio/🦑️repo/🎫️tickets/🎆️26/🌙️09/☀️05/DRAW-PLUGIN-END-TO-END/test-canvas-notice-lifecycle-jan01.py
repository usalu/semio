import json
from pathlib import Path
import sqlite3

fixture = Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/🧪️tests/🔣️preparation-notice.json")
cases = json.loads(fixture.read_bytes())
database = sqlite3.connect(":memory:")
database.execute("create table mounts (id integer primary key, revision integer not null, warning text)")
failure_labels = {
    "Painted scene cache count limit exceeded": "points",
    "drawing segment limit exceeded": "segments",
}

def notice(instance, revision):
    row = database.execute("select warning from mounts where id=? and revision=?", (instance, revision)).fetchone()
    return row[0] if row else None

database.execute("insert into mounts values (710278, 11, null)")
for step, case in enumerate(cases):
    current = 2 * step + 11
    database.execute("insert into mounts values (710279, ?, null)", (current,))
    database.execute("update mounts set warning=? where id=710279 and revision=?", (failure_labels.get(case["reason"]), current))
    assert notice(710279, current) == case["current"]
    assert notice(710278, 11) == case["other"]
    database.execute("update mounts set revision=?,warning=null where id=710279", (current + 1,))
    assert notice(710279, current + 1) == case["replacement"]
    assert notice(710279, current) is None
    database.execute("delete from mounts where id=710279")
    assert notice(710279, current + 1) is None

print(f"{len(cases)} exact mount and revision cases match the SQLite owner table")
