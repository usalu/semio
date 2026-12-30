import json
from pathlib import Path
import sqlite3

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests")
rows = json.loads((root / "scope.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table windows (id text primary key, kind text)")
db.executemany("insert into windows values (?, ?)", [("left", "dwg-canvas"), ("right", "dwg-canvas"), ("side", "dwg-layers")])
db.execute("create table selected (window_id text primary key, value text)")
for row in rows:
    db.execute("delete from selected")
    db.executemany("insert into selected values (?, ?)", row["selection"].items())
    attached = row["window"] is None or db.execute("select 1 from windows where id = ?", (row["window"],)).fetchone()
    canvas = db.execute("select id from windows where kind = 'dwg-canvas' order by case id when ? then 0 when ? then 1 else 2 end, rowid limit 1", (row["window"], row["focused"])).fetchone()[0] if attached else None
    selected = db.execute("select value from selected where window_id = ?", (canvas,)).fetchone()
    utility = selected[0] if selected else (row["projected"] if row["window"] == canvas or (row["window"] is None and row["focused"] == canvas) else None)
    utility = (utility if utility in {"select", "pan", "zoom-window", "measure-distance", "measure-area", "measure-angle"} else row["tool"]) if canvas else None
    assert (canvas, utility) == (row["canvas"], row["utility"]), row
print(f"{len(rows)} window ownership cases matched SQLite")

fixture = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🧪️tests/🪟️retained-window-input/render-target.json")
rows = json.loads(fixture.read_text())
db.execute("delete from windows")
db.executemany("insert into windows values (?, ?)", [("left", "canvas"), ("right", "canvas"), ("side", "panel"), ("other", "unknown")])
for row in rows:
    target = row["target"]
    found = db.execute("select kind from windows where id = ?", (target,)).fetchone() if target else None
    if target and found is None:
        result = (None, "window-transient.render-target")
    elif target and found[0] != row["kind"]:
        result = (None, "window-transient.render-kind")
    elif target and found[0] != "canvas":
        result = (None, "window-transient.render-owner")
    elif target:
        result = (target, None)
    else:
        kind = db.execute("select kind from windows where id = ?", (row["source"],)).fetchone()[0]
        result = (row["source"] if kind == "canvas" else None, None)
    assert result == (row["captured"], row["error"]), row
print(f"{len(rows)} render address cases matched SQLite")

steps = json.loads((root / "sessions.json").read_text())
db.execute("create table gestures (window_id text primary key, pressed integer)")
for row in steps:
    value = 0 if row["action"] == "canvasEscape" else 1
    db.execute("insert into gestures values (?, ?) on conflict(window_id) do update set pressed=excluded.pressed", (row["window"], value))
    for window, field in [("left", "leftPress"), ("right", "rightPress")]:
        captured = db.execute("select pressed from gestures where window_id = ?", (window,)).fetchone()
        assert bool(captured and captured[0]) == row[field], row
print(f"{len(steps)} alternating gesture steps matched SQLite")
