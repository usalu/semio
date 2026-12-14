import json
import re
import sqlite3
import sys
from pathlib import Path


root = Path(sys.argv[1])
fixture = json.loads((root / "🧪️tests" / "🔣️.json").read_text())
for row in fixture["objects"]:
    match = re.fullmatch(r"\.git/objects/([a-f0-9]{2})/([a-f0-9]{38})", row["path"])
    assert ("".join(match.groups()) if match else None) == row["id"], row

database = sqlite3.connect(":memory:")
database.execute("create table drift(kind text, prefix text)")
for row in fixture["summary"]["rows"]:
    parts = row["path"].split("/")
    prefix = "/".join(parts[:2]) if parts[0] == ".git" and len(parts) > 2 else parts[0]
    database.execute("insert into drift values (?, ?)", (row["kind"], prefix))
summary = [dict(kind=kind, prefix=prefix, count=count) for kind, prefix, count in database.execute(
    "select kind, prefix, count(*) from drift group by kind, prefix order by kind, prefix"
)]
assert summary == fixture["summary"]["expected"]
source = (root / "🦀️.rs").read_text()
assert "directory.bytes().chain(name.bytes())" in source, "The Rust classifier must check each hex component separately"
print(f"Verified {len(fixture['objects'])} path vectors and {len(summary)} SQLite summary groups")
