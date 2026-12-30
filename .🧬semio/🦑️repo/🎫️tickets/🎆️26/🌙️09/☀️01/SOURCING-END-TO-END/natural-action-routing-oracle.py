from pathlib import Path
import json
import sqlite3

cases = json.loads(Path(__file__).with_name("natural-action-routing-dec29.json").read_text())["cases"]
connection = sqlite3.connect(":memory:")
for row in cases:
    actual = connection.execute("""select case
        when not exists(select 1 from json_each(?) where value=?) then 'default'
        when ?=0 or (select count(*) from json_each(?) where value=?)<>1 then 'refuse'
        else 'owned' end""", (json.dumps(row["opt"]), row["port"], row["args"], json.dumps(row["decl"]), row["port"])).fetchone()[0]
    assert actual == row["expected"], (row, actual)
print(f"SQLite independent routing oracle: {len(cases)} cases passed")
