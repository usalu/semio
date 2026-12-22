import json
import os
import plistlib
import sqlite3
from pathlib import Path

rows = json.loads((Path(__file__).parent / "🧪️host-preflight.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table cases(name text, program text, absolute integer, ready integer, expected integer)")
for row in rows:
    value = plistlib.loads(row["plist"].encode())
    programs = value.get("ProgramArguments", [])
    first = programs[0] if programs else ""
    db.execute("insert into cases values (?,?,?,?,?)", (row["name"],first,os.path.isabs(first),row["ready"],row["allow"]))
suffix = "/SemioFleetHost.app/Contents/MacOS/SemioFleetHost"
for name, expected, actual in db.execute("select name, expected, absolute and ready and substr(program, -length(?)) = ? from cases", (suffix,suffix)):
    assert bool(expected) == bool(actual), (name,expected,actual)
print(f"plistlib and SQLite validated {len(rows)} host preflight vectors")
