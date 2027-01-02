import json
from pathlib import Path
import sqlite3

law = json.loads(Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🗺️window-picture/🧪️authority/🔣️.json").read_bytes())
database = sqlite3.connect(":memory:")
database.executescript("""
    create table authored (
        instance integer, revision integer, layer text, name text,
        primary key (instance, revision)
    );
    create table outline (
        instance integer, revision integer, visual integer, point text, option text, label text,
        primary key (instance, revision, visual, point, option)
    );
""")

instance = law["instance"]
visual = law["visual"]
for row in law["layers"]:
    revision = row["revision"]
    database.execute("insert or ignore into authored values (?,?,?,?)", (instance,revision,row["id"],row["name"]))
    database.execute(
        "insert or ignore into outline select instance,revision,?,'','',name from authored where instance=? and revision=?",
        (visual,instance,revision),
    )
    label, = database.execute("select label from outline where instance=? and revision=? and visual=?", (instance,revision,visual)).fetchone()
    assert label == row["name"]
    assert database.execute("select count(*) from outline").fetchone()[0] == row["recomputed"]

option = law["pointOption"]
database.executemany("insert into outline values (?,?,?,?,?,?)", (
    (instance, revision, visual, option, "", "point"),
    (instance, revision, visual, "", option, "option"),
    (instance + 1, revision, visual, "", "", "other window"),
))
assert database.execute("select label from outline where point=?", (option,)).fetchone()[0] == "point"
assert database.execute("select label from outline where option=?", (option,)).fetchone()[0] == "option"
assert database.execute("select label from outline where instance=?", (instance + 1,)).fetchone()[0] == "other window"
print("All authored, visual, point, option, and instance cases match the SQLite key oracle")
