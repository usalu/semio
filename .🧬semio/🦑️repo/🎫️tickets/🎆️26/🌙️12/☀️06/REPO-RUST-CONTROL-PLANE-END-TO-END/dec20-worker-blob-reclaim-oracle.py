import json
from pathlib import Path
import sqlite3

cases = json.loads(Path(__file__).with_name("dec20-worker-blob-reclaim-fixture.json").read_text())
for case in cases:
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE blob (name, age, bytes, eligible, allocation, original)")
    for row in case["rows"]:
        observed = row if case["dryRun"] else row | row.get("again", {})
        allocation = observed["blocks"] * 512 if observed["nlink"] == 1 else None
        eligible = observed["age"] >= 600_000 and not (not case["dryRun"] and row.get("vanishes", False))
        db.execute("INSERT INTO blob VALUES (?, ?, ?, ?, ?, ?)", (row["name"], row["age"], observed["size"], eligible, allocation, row["size"]))
    assert case["maximum"] >= sum(row["size"] for row in case["rows"]) or case["dryRun"]
    total, = db.execute("SELECT SUM(original) FROM blob").fetchone()
    cap = case["maximum"] * .9 if total > case["maximum"] else total
    normal = []
    for name, old_bytes in db.execute("SELECT name,original FROM blob WHERE eligible ORDER BY age DESC"):
        if total <= cap:
            break
        normal.append(name)
        total -= old_bytes
    db.execute("CREATE TABLE selected (name PRIMARY KEY)")
    db.executemany("INSERT INTO selected VALUES (?)", ((name,) for name in normal))
    observed, = db.execute("SELECT COALESCE(SUM(allocation),0) FROM blob JOIN selected USING(name)").fetchone()
    for name, allocation in db.execute("SELECT name,allocation FROM blob WHERE eligible AND allocation > 0 AND name NOT IN (SELECT name FROM selected) ORDER BY age DESC"):
        if observed >= case["reclaim"]:
            break
        observed += allocation
        db.execute("INSERT INTO selected VALUES (?)", (name,))
    found = db.execute("SELECT COUNT(*),SUM(bytes),SUM(allocation),COUNT(allocation) FROM blob JOIN selected USING(name)").fetchone()
    assert dict(zip(("count", "logicalBytes", "observedAllocatedBytes", "observedAllocationCount"), found)) == case["report"], (case["name"], found)
    print(case["name"], found)
