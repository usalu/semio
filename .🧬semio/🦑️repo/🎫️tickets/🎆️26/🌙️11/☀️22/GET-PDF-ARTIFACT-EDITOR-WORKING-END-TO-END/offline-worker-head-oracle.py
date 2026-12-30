import hashlib
import json
import sqlite3
import sys

db = sqlite3.connect(":memory:")
db.executescript("""
    CREATE TABLE pin(client TEXT PRIMARY KEY, release TEXT NOT NULL);
    CREATE TABLE head(release TEXT NOT NULL, query TEXT NOT NULL, etag TEXT NOT NULL);
""")
for name in ("old", "fresh"):
    db.execute("INSERT INTO pin VALUES (?, ?)", (name, name))
    digest = hashlib.sha256(name.encode()).hexdigest()
    db.execute("INSERT INTO head VALUES (?, '', ?)", (name, '"' + digest + '"'))
observations = []
for item in json.load(sys.stdin):
    row = db.execute("""
        SELECT etag FROM pin JOIN head USING (release)
        WHERE client = ? AND query = ?
    """, (item["client"], item["query"])).fetchone()
    observations.append([200, row[0]] if row else [503, None])
print(json.dumps(observations))
