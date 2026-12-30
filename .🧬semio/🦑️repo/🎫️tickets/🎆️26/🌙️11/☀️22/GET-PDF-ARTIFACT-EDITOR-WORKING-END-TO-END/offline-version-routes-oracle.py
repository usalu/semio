"""🧮️ Independent SQLite model of generation-pinned exact version aliases."""
import json
import sqlite3
import sys

fixture = json.load(sys.stdin)
db = sqlite3.connect(":memory:")
db.executescript("""
CREATE TABLE pin(client TEXT PRIMARY KEY, generation TEXT NOT NULL);
CREATE TABLE version_route(generation TEXT NOT NULL, path TEXT NOT NULL, query TEXT NOT NULL, body TEXT NOT NULL,
                           PRIMARY KEY(generation,path,query));
""")
for generation, token in fixture["tokens"].items():
    db.execute("INSERT INTO pin VALUES (?, ?)", (generation, generation))
    for path in ("bridge", "receipt", "shim", "component"):
        db.execute("INSERT INTO version_route VALUES (?, ?, ?, ?)", (generation, path, "?v=" + token, generation))
out = []
for case in fixture["cases"]:
    if case["path"] == "core":
        out.append("base")
        continue
    if case["method"] != "GET" or case["mode"] == "navigate" or "#" in case["query"]:
        out.append(None)
        continue
    row = db.execute("""SELECT body FROM pin JOIN version_route USING (generation)
                        WHERE client = ? AND path = ? AND query = ?""", (case["client"], case["path"], case["query"])).fetchone()
    out.append(row[0] if row else None)
print(json.dumps(out))
