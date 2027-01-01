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
for vector in vectors["gestures"]:
    runs = vector["runs"]
    ranked = db.execute("""
        with samples as (
          select r.key as run, s.value, row_number() over (partition by r.key order by s.value) as rank,
            count(*) over (partition by r.key) as count
          from json_each(?) r join json_each(r.value) s
        )
        select value from samples where rank = (count * 95 + 99) / 100
    """, (json.dumps(runs),)).fetchall()
    flattened = [value for run in runs for value in run]
    accepted = len(ranked) == len(runs) and all(value <= 16.7 for (value,) in ranked)
    accepted = accepted and vector.get("aggregate", flattened) == flattened
    assert accepted == vector["accepted"], vector["name"]
print("SQLite speed vectors passed")
