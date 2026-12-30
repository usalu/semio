"""🚫️ Replays the shared refusal vectors through SQLite CHECK constraints. Usage: 🐍️limits-oracle.py 🚫️limits.json"""
import copy
import json
import sqlite3
import sys

SCOPE = "scope text not null check(scope in ('unconfirmed','cylindrical-steel'))"
NAMED = "text not null check(trim({0})<>'')"
FLOORED = ("bottomM", "radiusM", "thicknessM", "modulusPa", "yieldPa", "minPressurePa", "maxPressurePa", "elasticDemandPa", "plasticDemandPa")
TABLES = {
    "open": f"id {NAMED.format('id')}, tankId {NAMED.format('tankId')}, {SCOPE}, heightM real not null check(heightM>0), sections integer not null check(sections=0)",
    "basis": f"tankId {NAMED.format('tankId')}, {SCOPE}, heightM real not null check(heightM>0)",
    "document": f"id {NAMED.format('id')}, quality text not null check(quality in ('unconfirmed','normal','quality','very-high')), topM real not null check(topM>0), " + ", ".join(f"{name} real not null check({name}>=0)" for name in FLOORED),
}
OWNER = {"open": "assessment", "document": "section"}


def admitted(db, event, wire):
    """🧾️ Whether the constraints of `event` admit the row the wire holds."""
    row = wire[OWNER[event]] if event in OWNER else wire
    names = [column[1] for column in db.execute(f"pragma table_info({event}_row)")]
    try:
        db.execute(f"insert into {event}_row values ({','.join('?' * len(names))})", [len(row[name]) if name == "sections" else row[name] for name in names])
    except sqlite3.IntegrityError:
        return False
    return True


vectors = json.load(open(sys.argv[1], encoding="utf-8"))
db = sqlite3.connect(":memory:")
for event, columns in TABLES.items():
    db.execute(f"create table {event}_row({columns})")
checked = 0
for limit in vectors["limits"]:
    for values, expected in ((limit["refused"], False), (limit["accepted"], True)):
        for value in values:
            wire = copy.deepcopy(vectors["events"][limit["event"]])
            owner = wire
            for key in limit["path"][:-1]:
                owner = owner[key]
            owner[limit["path"][-1]] = value
            assert admitted(db, limit["event"], wire) is expected, (limit["kind"], limit["event"], limit["path"], value)
            checked += 1
print(f"{checked} values, {len(vectors['limits'])} limits")
