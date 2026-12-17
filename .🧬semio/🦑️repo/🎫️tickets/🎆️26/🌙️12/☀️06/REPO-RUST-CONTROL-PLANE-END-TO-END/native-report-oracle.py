"""Validate the report cancellation fixture with SQLite transactions."""
import json
from pathlib import Path
import sqlite3

fixture=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📊️reporting/🧪️tests/cancellation.json")
for row in json.loads(fixture.read_bytes())["cases"]:
    with sqlite3.connect(":memory:") as database:
        database.execute("CREATE TABLE reports (name TEXT PRIMARY KEY)")
        database.executemany("INSERT INTO reports VALUES (?)", ((name,) for name in row["initial"]))
        database.commit()
        database.execute("SAVEPOINT publish")
        database.execute("DELETE FROM reports WHERE name LIKE '%~________'")
        database.execute("INSERT OR REPLACE INTO reports VALUES ('new.json')")
        if row["cancelled"]:
            database.execute("ROLLBACK TO publish")
        database.execute("RELEASE publish")
        remaining=[name for name, in database.execute("SELECT name FROM reports ORDER BY name")]
        assert remaining==row["remaining"], row["name"]
print("SQLite matched all five report cancellation and publication cases")
