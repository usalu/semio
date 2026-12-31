"""🧪️ Check Nest mutation descriptors against the command vocabulary using SQLite."""
from pathlib import Path
import json
import re
import sqlite3

ticket = Path(__file__).parent
root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts")
linear = root / "◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📏️linear-result/🦀️.rs"
command = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🦀️.rs")
expected = json.loads((ticket / "linear-semantic-verbs.json").read_text())
actual = dict(re.findall(r'mutation!\((\w+),\s*"([a-z]+)"', linear.read_text()))
assert actual == expected
approved = re.findall(r'\("([a-z]+)", "[A-Za-z]+"\)', command.read_text())
db = sqlite3.connect(":memory:")
db.execute("create table approved(verb text primary key)")
db.executemany("insert into approved values (?)", ((verb,) for verb in approved))
for path in root.rglob("*.rs"):
    if "mutations" not in str(path):
        continue
    for verb in re.findall(r'verb:\s*"([^"]+)"', path.read_text()):
        assert db.execute("select count(*) from approved where verb = ?", (verb,)).fetchone()[0] == 1, (path, verb)
for verb in actual.values():
    assert db.execute("select count(*) from approved where verb = ?", (verb,)).fetchone()[0] == 1, verb
print("Nest mutation verbs agree with approved command vocabulary")
