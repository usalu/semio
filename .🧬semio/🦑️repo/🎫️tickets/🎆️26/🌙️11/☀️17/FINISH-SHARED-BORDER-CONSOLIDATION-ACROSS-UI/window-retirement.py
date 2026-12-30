"""🧹 Check the shell close and canvas display-scale fixtures independently in SQLite."""
import json
from pathlib import Path
import sqlite3

root = Path("🧰️framework")
close = next(root.rglob("🪟️window-host-events/retirement.json"))
ratios = root / "🔨️modules/🖼️canvas/📏️pixel-ratio/🧪️tests/🔣️.json"
db = sqlite3.connect(":memory:")
fixture = json.loads(close.read_text(encoding="utf-8"))
db.execute("create table mounted (id text primary key)")
db.executemany("insert into mounted values (?)", [(window,) for window in fixture["windows"]])
for step in fixture["steps"]:
    result = db.execute("delete from mounted where id = ? returning id", (step["windowId"],)).fetchone()
    assert (result is not None) == step["accepted"]
    if result:
        assert result[0] == step["windowId"]
assert db.execute("select id from mounted").fetchall() == [(fixture["windows"][0],)]
scale = json.loads(ratios.read_text(encoding="utf-8"))
db.execute("create table ratios (position integer, ratio real)")
db.executemany("insert into ratios values (?, ?)", enumerate([scale["initial"], *(event["ratio"] for event in scale["events"])]))
reported = db.execute("""
  select ratio from (
    select ratio, lag(ratio) over (order by position) as previous from ratios
  ) where previous is not null and ratio <> previous
""").fetchall()
assert reported == [(ratio,) for ratio in scale["reported"]]
print(f"{len(fixture['steps'])} retirement requests and {len(reported)} display scale changes matched SQLite")
