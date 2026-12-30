from pathlib import Path
import json, sqlite3

root = Path(__file__).parent
fixture = json.loads((root / "typed-preview-ack.json").read_text())
schema = json.loads((root / "typed-preview-ack.schema.json").read_text())
assert set(fixture) == set(schema["required"]) and fixture["version"] == 1
columns = ("owner", "run", "generation", "base", "frame", "held", "publication")

def decide(row):
    if row["retired"] or any(row["candidate"][key] != row["installed"][key] for key in columns):
        return "reject"
    if not row["complete"] or row["event"] in ("begin", "append"):
        return "wait"
    return "promote"

sql = """select case
 when json_extract(?1,'$.retired') = 1 then 'reject'
 when json_extract(?1,'$.candidate.owner') != json_extract(?1,'$.installed.owner')
   or json_extract(?1,'$.candidate.run') != json_extract(?1,'$.installed.run')
   or json_extract(?1,'$.candidate.generation') != json_extract(?1,'$.installed.generation')
   or json_extract(?1,'$.candidate.base') != json_extract(?1,'$.installed.base')
   or json_extract(?1,'$.candidate.frame') != json_extract(?1,'$.installed.frame')
   or json_extract(?1,'$.candidate.held') != json_extract(?1,'$.installed.held')
   or json_extract(?1,'$.candidate.publication') != json_extract(?1,'$.installed.publication') then 'reject'
 when json_extract(?1,'$.complete') = 0 or json_extract(?1,'$.event') in ('begin','append') then 'wait'
 else 'promote' end"""
with sqlite3.connect(":memory:") as db:
    for row in fixture["cases"]:
        assert set(row) == set(schema["properties"]["cases"]["items"]["required"]), row["name"]
        for key in ("candidate", "installed"):
            assert set(row[key]) == set(columns), row["name"]
        model = decide(row)
        oracle = db.execute(sql, (json.dumps(row),)).fetchone()[0]
        assert model == oracle == row["expected"], (row["name"], model, oracle, row["expected"])
old = next(row for row in fixture["cases"] if row["name"] == "repeated replace old receipt")
assert old["candidate"]["publication"] == old["installed"]["publication"] == 0
assert old["candidate"]["frame"] != old["installed"]["frame"]
print(f"PASS: {len(fixture['cases'])} payload-frame acknowledgement cases agree with SQLite")
