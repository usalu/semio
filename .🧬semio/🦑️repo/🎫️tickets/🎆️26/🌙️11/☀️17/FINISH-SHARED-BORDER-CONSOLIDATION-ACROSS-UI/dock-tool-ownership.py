"""🧰 Verify focused program tool-tab routing through an independent SQLite trace."""
import json
import sqlite3
from pathlib import Path

fixture = next(Path("🧰️framework/🛍️products/💻️os").rglob("tool-owner.json"))
rows = json.loads(fixture.read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
db.execute("create table trace (step integer, owner integer, active text, selected text)")
db.executemany("insert into trace values (?, ?, ?, ?)", [
    (i, row["owner"], row["active"], row["selected"]) for i, row in enumerate(rows)
])
actual = db.execute("""
with transitions as (
    select *, lag(owner) over (order by step) as previous_owner from trace
)
select case
           when selected is active then 'idle'
           when previous_owner is not null and previous_owner <> owner then 'select'
           else 'activate'
       end,
       case
           when selected is active then null
           when previous_owner is not null and previous_owner <> owner then active
           else selected
       end
from transitions order by step
""").fetchall()
expected = [(row["outcome"], row["tool"]) for row in rows]
assert actual == expected, (actual, expected)
print(f"{len(rows)} focused program tool transitions matched SQLite")

focus = json.loads(fixture.with_name("tool-focus.json").read_text(encoding="utf-8"))
db.execute("create table panes (program text, id text, utility text, mounted boolean)")
db.executemany("insert into panes values (?, ?, ?, ?)", [
    ("draw-2", id, utility, True)
    for id, utility in zip(focus["windows"], ("select", "pan"))
] + [("other", focus["windows"][0], "orbit", True)])
db.execute("create table tools (program text primary key, active text)")
db.executemany("insert into tools values (?, ?)", [("draw-2", "brush"), ("other", "fill")])
projection = [
    dict(zip(("windowId", "focusedWindowId", "activeUtilityId", "activeToolId"), db.execute(
        "select id, id, utility, active from panes join tools using (program) where program = ? and id = ? and mounted",
        ("draw-2", id),
    ).fetchone()))
    for id in focus["windows"]
]
assert focus["expected"] == projection, projection
assert db.execute("select json_array_length(?) > 0", (json.dumps(focus["tools"]),)).fetchone() == (1,)
print(f"{len(projection)} mounted pane projections matched SQLite")

native = next(Path("🧰️framework/🛍️products/💻️os").rglob("tool-measure-focus.json"))
native_focus = json.loads(native.read_text(encoding="utf-8"))
first, second = native_focus["windows"]
actual = [
    bool(db.execute("select ? is not ?", (focused, published)).fetchone()[0])
    for focused, published in [(first, first), (second, first), (second, second)]
]
assert actual == native_focus["needsRefresh"], actual
print(f"{len(actual)} native focus transitions matched SQLite")
assert db.execute(
    "select key from json_each(?) where type = 'true'",
    (json.dumps(native_focus["scope"]),),
).fetchall() == [("tools",)]
