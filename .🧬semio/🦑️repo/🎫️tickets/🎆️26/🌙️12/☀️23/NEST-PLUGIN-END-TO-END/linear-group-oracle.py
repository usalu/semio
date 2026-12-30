import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/linear-group.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table copies (distance real not null)")
db.executemany("insert into copies values (?)", [(value,) for value in fixture["initialDistances"]])
query = "select distance + ? from copies order by distance"
actual = [row[0] for row in db.execute(query, (fixture["shift"],))]
assert actual == fixture["expectedDistances"], actual
invalid = db.execute("select count(*) from copies where distance + ? + ? / 2.0 > ?", (fixture["invalidShift"], fixture["elementLength"], fixture["runLength"])).fetchone()[0]
assert invalid > 0, invalid
assert db.execute("select count(*) from copies where distance + ? + ? / 2.0 > ?", (fixture["shift"], fixture["elementLength"], fixture["runLength"])).fetchone()[0] == 0
print("SQLite", sqlite3.sqlite_version, "distances", actual, "invalid group members", invalid)
