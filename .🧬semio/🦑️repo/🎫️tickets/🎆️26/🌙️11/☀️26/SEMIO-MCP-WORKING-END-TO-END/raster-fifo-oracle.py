import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/🧪️tests/queue.json"
data = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
db.execute("create table queue(seq integer primary key autoincrement, value text not null)")
held = stale = None
for action in data["actions"]:
    op = action["op"]
    if op == "push":
        ok = db.execute("select count(*) < ? from queue", (data["capacity"],)).fetchone()[0] == 1
        if ok: db.execute("insert into queue(value) values (?)", (action["id"],))
        assert ok == action["ok"]
    elif op == "checkout":
        row = db.execute("select seq,value from queue order by seq limit 1").fetchone() if held is None else None
        assert (row[1] if row else None) == action["id"]
        if row: held = row
    elif op == "handback":
        assert held is not None and action["ok"]
        held = None
    elif op == "take":
        assert held is not None and held[1] == action["id"]
        assert db.execute("delete from queue where seq=?", (held[0],)).rowcount == 1
        stale, held = held, None
    elif op == "take-stale":
        assert stale is not None and (held is None or held[0] != stale[0]) and action["id"] is None
    else: raise AssertionError(op)
assert held is None and db.execute("select count(*) from queue").fetchone()[0] == 0
print(f"SQLite validated {len(data["actions"])} FIFO fixture transitions")
