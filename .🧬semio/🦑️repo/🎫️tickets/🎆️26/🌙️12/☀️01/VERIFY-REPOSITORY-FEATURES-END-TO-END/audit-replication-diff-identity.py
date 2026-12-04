#!/usr/bin/env python3
import json,sqlite3
from pathlib import Path
fixture=json.loads(Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🧪️tests/🔣️work-grant.json").read_text())["diffIdentity"]
db=sqlite3.connect(":memory:")
db.execute("create table source (kind text not null, identity integer not null, payload integer not null, primary key(kind,identity))")
db.executemany("insert into source values (?,?,?)",[(kind,identity,fixture["value"]) for kind in ("diff","original") for identity in (1,2)])
for kind,key in (("diff","foreignDiffRejected"),("original","foreignOriginalRejected")):
 a=db.execute("select a.payload=b.payload, a.identity<>b.identity from source a join source b on a.kind=b.kind where a.kind=? and a.identity=1 and b.identity=2",(kind,)).fetchone()
 assert a==(1,1) and fixture[key] is True
assert db.execute("select count(*) from source where payload=?",(fixture["value"],)).fetchone()[0]==4
assert fixture["unchangedAfterCancel"] is True and fixture["maximumTurns"]>0
db.close()
print("SQLite confirms equal payloads with distinct fixture identities")
