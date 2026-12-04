#!/usr/bin/env python3
import json,sqlite3
from pathlib import Path
p=Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🧪️tests/🧫️fixtures/🔣️.json")
rows=json.loads(p.read_text());db=sqlite3.connect(":memory:")
for row in rows:
 d=row["diff"]; admitted,expected=db.execute("select not ?, case when ? then ? else ? end",(d["refused"],d["refused"],row["before"],d["set"])).fetchone()
 assert bool(admitted)==row["admitted"] and expected==row["expected"]
db.close();print("SQLite agrees with",len(rows),"authored preflight outcome cases")
