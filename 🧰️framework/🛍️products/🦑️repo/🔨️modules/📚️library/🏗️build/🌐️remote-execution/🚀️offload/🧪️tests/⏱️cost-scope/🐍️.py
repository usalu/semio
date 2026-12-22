import json
import sqlite3
from pathlib import Path

rows = json.loads((Path(__file__).parent / "cases.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table cases (name text, args text, primary_unit integer, expected integer)")
db.executemany("insert into cases values (?, ?, ?, ?)", [(r["name"], json.dumps(r["args"]), r["primary"], r["scoped"]) for r in rows])
query = """select name, expected, primary_unit and not exists(select 1 from json_each(args) where value = '--test' or value like '--target=wasm%') and exists(select 1 from json_each(args) where value like '--emit=%link%') and not exists(select 1 from json_each(args) where value = 'lib') from cases"""
for name, expected, actual in db.execute(query):
    assert bool(expected) == bool(actual), (name, expected, actual)
assert db.execute("select min(1200000, max(30000, 2 * 45000)), min(1200000, 1200000)").fetchone() == (90000, 1200000)
print(f"SQLite validated {len(rows)} scope vectors and deadline bounds")

remote = json.loads((Path(__file__).parent / "remote-phases.json").read_text())
db.execute("create table remote (name text, cached integer, worker integer, fetch integer, run integer, upload integer, expected integer, deadline integer)")
db.executemany("insert into remote values (:name,:cached,:worker,:fetch,:run,:upload,:expected,:deadline)", remote)
query = """select name, expected, deadline, case when not cached and worker > 0 and worker >= fetch + run + upload then worker else null end from remote"""
for name, expected, deadline, actual in db.execute(query):
    assert expected == actual, (name, expected, actual)
    actual_deadline = db.execute("select case when ? is null then 1200000 else min(1200000,max(30000,2 * ?)) end", (actual,actual)).fetchone()[0]
    assert deadline == actual_deadline, (name,deadline,actual_deadline)
print(f"SQLite validated {len(remote)} remote worker phase and deadline vectors")
