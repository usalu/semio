from pathlib import Path
import json
import re
import sqlite3

root = Path.cwd()
relative = Path("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any")
live = root / relative
held = Path("/Users/ueli/.l/3f08/c/298e3db96fb2") / relative
fixture = json.loads((live / "🧪️tests/🪞️mirrors/dispatch-ownership.json").read_text())
original = (held / "✏️editor/🦀️.rs").read_text()
actual = (live / "✏️editor/🎮️commands/🧬️dispatch/🦀️.rs").read_text()
bridge = (live / "✏️editor/🌉️args-bridge/🦀️.rs").read_text()
def block(text):
    start = text.index("semio_plugin::app_commands! {")
    end = text.index("//#endregion 🔖️Commands", start)
    return text[start:end]
assert block(actual) == block(original), "dispatch command declaration or imports changed"
rows = re.findall(r'"([^"]+)"\s+as\s+"([^"]+)"\s*=>', block(actual))
actions = re.findall(r'^\s*"([^"]+)"\s*=>', bridge, re.M)
assert len(rows) == fixture["actionCount"] and list(rows[0]) == fixture["first"] and list(rows[-1]) == fixture["last"]
db = sqlite3.connect(":memory:")
db.execute("create table commands (ordinal integer primary key, action text unique, wire text unique)")
db.executemany("insert into commands values (?,?,?)", ((i, *row) for i, row in enumerate(rows)))
db.execute("create table bridge (action text primary key)")
db.executemany("insert into bridge values (?)", ((action,) for action in actions))
missing = db.execute("select action from commands except select action from bridge").fetchall()
extra = db.execute("select action from bridge except select action from commands").fetchall()
assert not missing and not extra, (missing, extra)
print(f"{len(rows)} exact held command rows; SQLite confirms unique names and bridge coverage")
