# 🧪️ SQLite independently checks the shared hourly evidence fixture boundaries.
import json
import sqlite3
from pathlib import Path

fixture = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🧫️hourly-comfort/🔣️.json")
data = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
for case in data["cases"]:
    record = dict(data["evidence"])
    sample = dict(data["sample"])
    sample["occupiedFraction"] = case.get("occupiedFraction", sample["occupiedFraction"])
    record["samples"] = [sample] * case["hours"]
    record["referenceHeightM"] = case.get("referenceHeightM", record["referenceHeightM"])
    source = json.dumps(record, separators=(",", ":"))
    accepted = db.execute("""select json_valid(:s) and json_array_length(:s, '$.samples') = 8760
      and json_extract(:s, '$.referenceHeightM') > 0
      and not exists(select 1 from json_each(:s, '$.samples')
        where json_type(value, '$.outdoorMeanC') not in ('integer','real')
        or json_type(value, '$.operativeC') not in ('integer','real')
        or json_type(value, '$.occupiedFraction') not in ('integer','real')
        or json_extract(value, '$.occupiedFraction') not between 0 and 1)""", {"s": source}).fetchone()[0]
    assert bool(accepted) == case["accepted"], case["id"]
    print(case["id"], len(source), "accepted" if accepted else "rejected")
