import json
import sqlite3
import sys

rows = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8") if line.startswith("{")]
assert len(rows) == 3

def violations(entries):
    db = sqlite3.connect(":memory:")
    db.executescript("CREATE TABLE package(id TEXT PRIMARY KEY, version TEXT, position INTEGER); CREATE TABLE dependency(child TEXT, owner TEXT, version TEXT);")
    for position, row in enumerate(entries):
        claim = row["claims"]
        db.execute("INSERT INTO package VALUES (?, ?, ?)", (row["id"], claim["identity"]["version"], position))
        for dep in claim["directDependencies"]:
            db.execute("INSERT INTO dependency VALUES (?, ?, ?)", (row["id"], dep["pluginId"], dep["version"]))
    return db.execute("SELECT d.child, d.owner FROM dependency d JOIN package c ON c.id=d.child LEFT JOIN package p ON p.id=d.owner WHERE p.id IS NULL OR d.version != '=' || p.version OR p.position >= c.position").fetchall()

for row in rows:
    assert not row["findings"]
    assert row["gates"]["committedClaims"] == "passed"
    assert not violations(row["claims"])
    for package in row["selection"]:
        assert package["owned"] == package["packOwned"]
        assert package["hosted"] == package["packHosted"]

candidate = rows[1]
assert [x["id"] for x in candidate["claims"]] == ["sourcing", "space", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"]
assert violations(candidate["claims"][1:])
assert violations(list(reversed(candidate["claims"])))
assert [x["id"] for x in candidate["selection"][0]["owned"]] == ["catalogue.sourcing", "catalogue.kinds", "kit.catalog"]
print("SQLite oracle: three closures and JSON/Pack projections agree; missing and reversed owners rejected")
