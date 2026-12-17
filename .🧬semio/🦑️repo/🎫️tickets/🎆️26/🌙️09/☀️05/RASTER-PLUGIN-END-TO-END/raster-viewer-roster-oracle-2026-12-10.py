import hashlib
import json
import sqlite3
import sys
from pathlib import Path

path = Path(sys.argv[1])
data = path.read_bytes()
descriptor = json.loads(data)
apps = descriptor["manifest"]["apps"]
db = sqlite3.connect(":memory:")
db.execute("create table actual(role text, app text, window text, surface text)")
db.execute("create table expected(role text, app text, window text, surface text)")
for app in apps:
    db.executemany("insert into actual values(?,?,?,?)", [(app["role"], app["id"], window["id"], window["surfaceKind"]) for window in app["windowKinds"]])
expected = [("editor", "s.raster.raster@1/*#editor", "raster-composite", "paint-2d"), ("editor", "s.raster.raster@1/*#editor", "raster-navigator", "paint-2d"), ("viewer", "s.raster.raster@1/*#viewer", "framework.window.image", "paint-2d"), ("viewer", "s.raster.raster@1/*#viewer", "raster-view-navigator", "paint-2d")]
db.executemany("insert into expected values(?,?,?,?)", expected)
assert db.execute("select count(*) from actual").fetchone()[0] == len(expected)
assert not db.execute("select * from actual except select * from expected").fetchall()
assert not db.execute("select * from expected except select * from actual").fetchall()
print(json.dumps({"descriptorSha256": hashlib.sha256(data).hexdigest(), "apps": len(apps), "windowCount": len(expected), "runtimeRendered": False}))
