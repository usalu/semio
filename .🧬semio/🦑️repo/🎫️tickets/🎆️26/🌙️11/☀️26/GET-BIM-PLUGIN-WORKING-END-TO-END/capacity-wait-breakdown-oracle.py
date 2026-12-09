import json
import pathlib
import sqlite3

rows = json.loads(pathlib.Path(__file__).with_name("capacity-wait-breakdown.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table cases(name text, raw integer, floor integer, unrealized integer, ahead integer, lightAhead integer, laneRoom integer, laneHeld integer, pressure integer, budgetRoom integer, lane integer, charged integer, budgetCut integer, spare integer)")
db.executemany("insert into cases values(:name,:raw,:floor,:unrealized,:ahead,:lightAhead,:laneRoom,:laneHeld,:pressure,:budgetRoom,:lane,:charged,:budgetCut,:spare)", rows)
result = db.execute("""with a as (select *,min(raw,max(0,laneRoom-laneHeld)) l from cases),
b as (select *,min(raw-l,pressure) p from a),
c as (select *,raw-l-p-floor-unrealized observed from b)
select name,l,p,max(0,observed-budgetRoom),min(observed,budgetRoom)-ahead,lane,charged,budgetCut,spare from c""")
for name, lane, pressure, budget, spare, want_lane, want_pressure, want_budget, want_spare in result:
    assert (lane, pressure, budget, spare) == (want_lane, want_pressure, want_budget, want_spare), name
print(f"SQLite wait breakdown: {len(rows)} cases passed")
