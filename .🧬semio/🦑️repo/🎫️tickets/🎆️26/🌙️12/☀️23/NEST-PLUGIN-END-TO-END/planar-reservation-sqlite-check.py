from pathlib import Path
import sqlite3
schema = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql").read_text()
with sqlite3.connect(":memory:") as db:
    db.execute("pragma foreign_keys=on")
    db.executescript(schema)
    db.execute("insert into nest2d_document values (1, 's.nest.nest2d')")
    db.executemany("insert into nest2d_waiting_reservation (document_id, ordinal, part_id, copy_index) values (1, ?, ?, ?)", [(0, 'a#🪺', 0), (1, 'a#🪺', 2)])
    assert db.execute("select part_id, copy_index from nest2d_waiting_reservation order by ordinal").fetchall() == [('a#🪺', 0), ('a#🪺', 2)]
    try:
        db.execute("insert into nest2d_waiting_reservation (document_id, ordinal, part_id, copy_index) values (1, 2, 'x', -1)")
    except sqlite3.IntegrityError:
        pass
    else:
        raise AssertionError('negative copy index accepted')
print("SQLite reservation schema and Unicode row round trip passed")
