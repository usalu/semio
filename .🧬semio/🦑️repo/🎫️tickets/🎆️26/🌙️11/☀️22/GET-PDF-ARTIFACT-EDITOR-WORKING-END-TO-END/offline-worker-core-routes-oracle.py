import json
import sqlite3
import sys

fixture = json.load(sys.stdin)
core = fixture["core"]
database = sqlite3.connect(":memory:")
database.executescript("""
    CREATE TABLE pin(client TEXT PRIMARY KEY, generation TEXT NOT NULL);
    CREATE TABLE asset(
        generation TEXT NOT NULL, url TEXT NOT NULL, body TEXT NOT NULL,
        PRIMARY KEY (generation, url)
    );
""")
for client, tag in fixture["componentTags"].items():
    database.execute("INSERT INTO pin VALUES (?,?)", (client, tag))
    database.execute("INSERT INTO asset VALUES (?,?,?)", (tag, core + "?h=" + tag, client))
observed = []
for case in fixture["cases"]:
    query = case["query"].replace("$OLD", fixture["componentTags"]["old"]).replace("$NEW", fixture["componentTags"]["fresh"])
    row = database.execute("""
        SELECT asset.body FROM pin JOIN asset USING (generation)
        WHERE pin.client = ? AND asset.url = ?
    """, (case["client"], core + query)).fetchone()
    observed.append(None if row is None else row[0])
print(json.dumps(observed))
