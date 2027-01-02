from pathlib import Path
import json
import sqlite3

root = Path.cwd() / "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📦️canvas-output/🔎️picker-previews/🪟️retention/🔣️.json"
cases = json.loads(root.read_bytes())
with sqlite3.connect(":memory:") as db:
    db.executescript("create table entries(position integer, id integer); create table protected(id integer);")
    for case in cases:
        db.execute("delete from entries")
        db.execute("delete from protected")
        db.executemany("insert into entries values(?, ?)", enumerate(case["entries"]))
        db.executemany("insert into protected values(?)", [(id,) for id in case["visible"] + case["previous"]])
        row = db.execute("select e.id from entries e where (select count(*) from entries) > ? and not exists(select 1 from protected p where p.id=e.id) order by e.position limit 1", (case["limit"],)).fetchone()
        assert (row[0] if row else None) == case["victim"], case["name"]
print(f"SQLite checked {len(cases)} picker retention cases")

entries = []
previous = []
visible = []
with sqlite3.connect(":memory:") as db:
    db.executescript("create table entries(position integer, id integer); create table protected(id integer);")
    for start in range(0, 1024, 8):
        entries.extend(range(start, start + 8))
        previous, visible = visible, list(range(start, start + 8))
        while len(entries) > 32:
            db.execute("delete from entries")
            db.execute("delete from protected")
            db.executemany("insert into entries values(?, ?)", enumerate(entries))
            db.executemany("insert into protected values(?)", [(id,) for id in visible + previous])
            row = db.execute("select e.position, e.id from entries e where not exists(select 1 from protected p where p.id=e.id) order by e.position limit 1").fetchone()
            index = next((i for i, id in enumerate(entries) if id not in visible and id not in previous), None)
            assert (None if index is None else (index, entries[index])) == row
            if index is None:
                break
            entries[index] = entries[-1]
            entries.pop()
        assert len(entries) <= 32 and set(visible + previous).issubset(entries)
print("SQLite checked 1,024 ordered picker rows across 128 windows")

