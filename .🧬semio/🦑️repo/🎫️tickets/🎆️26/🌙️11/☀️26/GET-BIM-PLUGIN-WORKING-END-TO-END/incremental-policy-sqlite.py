from pathlib import Path
import json, sqlite3
base=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache")
schema=json.loads((base/"🧬️schema/🔣️.json").read_text())["definitions"]["Policy"]["const"]["incremental"]
rows=json.loads((base/"🧪️tests/📈️lane-growth/🔣️.json").read_text())["incrementalModeVectors"]
db=sqlite3.connect(":memory:")
for row in rows:
    purpose=db.execute("select coalesce(json_extract(?, '$.' || ?), ?)", (json.dumps(schema["subcommands"]), row["subcommand"] or "__none__", schema["defaultPurpose"])).fetchone()[0]
    mode=db.execute("select coalesce(json_extract(?, '$.' || ?), ?)", (json.dumps(schema["purposes"]),purpose,schema["default"])).fetchone()[0]
    value=db.execute("select json_extract(?, '$.' || ?)", (json.dumps(schema["values"]),mode)).fetchone()[0]
    assert (purpose,mode,value)==(row["purpose"],row["mode"],row["value"]), row
print(f"SQLite independently validates {len(rows)} schema-derived Cargo lane vectors")
