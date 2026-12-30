"""🧮 Independently checks nearest-rank speed vectors using SQLite window functions."""
import json
import pathlib
import sqlite3

vectors = json.loads(pathlib.Path(__file__).with_name("bim-speed-proof-vectors.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table samples (value real)")
for case in vectors["missing"]:
    allowed = db.execute("select ? = 'empty' and ? in ('hover.plan', 'hover.world', 'switchStorey.plan', 'switchStorey.world', 'switchStorey.section')", (case["model"], case["action"])).fetchone()[0]
    assert bool(allowed) == case["allowed"], case
for case in vectors["cases"]:
    db.execute("delete from samples")
    db.executemany("insert into samples values (?)", ((value,) for value in case["samples"]))
    value = db.execute("select value from (select value, row_number() over (order by value) as n, count(*) over () as total from samples) where n = (95 * total + 99) / 100").fetchone()[0]
    assert (value <= case["target"]) == case["pass"], case["name"]
print("SQLite speed vectors passed")
