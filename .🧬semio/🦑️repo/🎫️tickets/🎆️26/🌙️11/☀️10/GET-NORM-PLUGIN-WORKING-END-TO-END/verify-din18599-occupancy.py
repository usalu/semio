"""🕰️ Independently checks the authored occupancy catalogue, kernel and TSV."""
import csv
import json
import re
import sqlite3
from pathlib import Path

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any")
catalogue = json.loads((root / "🧬️schema/🕰️occupancy-profile/📚️catalogue.json").read_text(encoding="utf-8"))["profiles"]
schema = json.loads((root / "🧬️schema/🕰️occupancy-profile/🔣️.json").read_text(encoding="utf-8"))["enum"]
source = (root / "🧬️schema/💡️inferences/⚖️checks/🕰️occupancy-profile/🦀️.rs").read_text(encoding="utf-8")
pattern = r'schedule\("([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)", (\d+), (\d+), (\d+)\)'
rows = re.findall(pattern, source)
with (root / "🧪️tests/🧫️fixtures/🕰️occupancy-profiles/🔣️.tsv").open(encoding="utf-8") as stream:
    vectors = list(csv.DictReader(stream, delimiter="\t"))
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE schedule (key TEXT PRIMARY KEY, start INTEGER, end INTEGER, days INTEGER)")
db.executemany("INSERT INTO schedule VALUES (?, ?, ?, ?)", [(r[0], int(r[4]), int(r[5]), int(r[6])) for r in rows])
calculated = dict(db.execute("SELECT key, (CASE WHEN end < start THEN 24-start+end ELSE end-start END)*days FROM schedule"))
assert len(rows) == len(catalogue) == len(schema) == len(vectors) == 43
assert [r[0] for r in rows] == schema == [r["key"] for r in catalogue] == [r["profile"] for r in vectors]
for row, item, vector in zip(rows, catalogue, vectors):
    assert row[:4] == (item["key"], item["table"], item["labelEn"], item["labelDe"])
    assert tuple(map(int, row[4:])) == (item["startHour"], item["endHour"], item["daysPerYear"])
    assert calculated[row[0]] == int(vector["annual"])
    assert tuple(map(int, row[4:])) == tuple(int(vector[k]) for k in ("start", "end", "days"))
print(f"Verified {len(rows)} occupancy schedules and annual-hour vectors with SQLite.")
