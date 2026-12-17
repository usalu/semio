"""🧪 Independently check STEP output page-count vectors with SQLite."""
import json
import sqlite3
from pathlib import Path
ROOT = Path(__file__).resolve().parents[7]
FIXTURE = ROOT / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-output/🧪️tests/🔣️.json"
fixture = json.loads(FIXTURE.read_text())
cases = fixture["cases"]
assert fixture["seededQueue"] == "measured"
db = sqlite3.connect(":memory:")
db.execute("create table cases (body text not null)")
db.executemany("insert into cases values (?)", [(json.dumps(case),) for case in cases])
rows = db.execute("""
select json_extract(body, '$.id'), json_extract(body, '$.pages'),
  case when json_extract(body, '$.cancelAfter') is not null or json_extract(body, '$.cancelAtMetadata') = 1 or json_extract(body, '$.cancelAfterName') = 1 or json_extract(body, '$.releaseLimited') = 1 or json_extract(body, '$.queueReleaseLimited') = 1 or json_extract(body, '$.releaseAfterQueue') = 1 or json_extract(body, '$.metadataReleaseLimited') = 1 then 0
       else (json_extract(body, '$.size') + 4095) / 4096 end
from cases order by 1
""").fetchall()
assert len(rows) == len(cases)
for name, expected, actual in rows:
    assert expected == actual, (name, expected, actual)
    print(name, actual)

for case in fixture["seedAdmission"]:
    admitted = db.execute("select ? + ? <= ?", (case["source"], case["queue"], case["limit"])).fetchone()[0]
    assert bool(admitted) == case["admit"]
    print("seed admission", bool(admitted))

metadata = db.execute("select json_extract(?, '$.filename'), json_extract(?, '$.mime'), json_extract(?, '$.denied'), json_extract(?, '$.paid')", (json.dumps(fixture["download"]),) * 4).fetchone()
assert metadata == ("geometry.step", "application/step", "preserve", "transfer")
assert db.execute("select json_extract(?, '$.birth')", (json.dumps(fixture["download"]),)).fetchone()[0] == "original-paid"
print("download metadata and custody", metadata)
