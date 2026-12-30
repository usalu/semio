import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("wfc-actor-settlement-cases.json").read_text())
for case in cases:
    db = sqlite3.connect(":memory:")
    db.executescript("CREATE TABLE cells (cell INTEGER PRIMARY KEY); CREATE TABLE ranges (first INTEGER, count INTEGER, PRIMARY KEY(first,count)); CREATE TABLE state (outcome TEXT, published INTEGER); INSERT INTO state VALUES ('active',0);")
    for event in case["events"]:
        kind = event["kind"]
        if kind == "offer" and event["source"] == "owned" and event["first"] + event["count"] <= case["total"]:
            overlap = db.execute("SELECT COUNT(*) FROM ranges WHERE first < ? AND ? < first+count AND NOT(first=? AND count=?)", (event["first"]+event["count"],event["first"],event["first"],event["count"])).fetchone()[0]
            if overlap: continue
            db.execute("INSERT OR IGNORE INTO ranges SELECT ?,? WHERE (SELECT outcome FROM state)='active'",(event["first"],event["count"]))
            for i in range(event["first"], event["first"] + event["count"]):
                db.execute("INSERT OR IGNORE INTO cells SELECT ? WHERE (SELECT outcome FROM state)='active'", (i,))
        elif kind == "settle":
            db.execute("UPDATE state SET outcome=? WHERE outcome='active'", (event["outcome"],))
        elif kind == "revoke":
            db.execute("UPDATE state SET outcome='revoked' WHERE outcome!='published'")
        elif kind == "publish" and event["result"] == "accept":
            db.execute("UPDATE state SET outcome='published',published=published+1 WHERE outcome IN ('complete','partial') AND (SELECT COUNT(*) FROM cells)=?", (case["total"],))
    assert db.execute("SELECT published FROM state").fetchone()[0] == case["published"], case["id"]
    db.close()
print(f"SQLite oracle: {len(cases)} cases passed")
