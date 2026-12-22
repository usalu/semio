"""🛂️ Independent oracle of the host preflight of the worker status install (`🧬️service.json#/$defs/hostPreflight`): parses every definition with plistlib, decides the state in SQLite, validates the vectors with the third-party jsonschema where installed, and prints `{name: state}` as JSON; exits 1 when a state differs from the stored expectation. Shares no code with `🍎️macos/🟦️.ts`.
@see ./🧪️host-preflight.json
@see ./🧪️host-preflight.schema.json"""
import json
import os
import plistlib
import sqlite3
import sys
from pathlib import Path

HERE = Path(__file__).parent
ROWS = json.loads((HERE / "🧪️host-preflight.json").read_text(encoding="utf8"))
SUFFIX = "/SemioFleetHost.app/Contents/MacOS/SemioFleetHost"

try:
    import jsonschema
    jsonschema.validate(ROWS, json.loads((HERE / "🧪️host-preflight.schema.json").read_text(encoding="utf8")))
    SERVICE = json.loads((HERE / "🧬️service.json").read_text(encoding="utf8"))["$defs"]
    jsonschema.validate([row["expected"] for row in ROWS], {"type": "array", "items": SERVICE["hostPreflight"]})
except ImportError:
    print("jsonschema is not installed: schema validation skipped", file=sys.stderr)

db = sqlite3.connect(":memory:")
db.execute("create table cases(name text, program text, absolute integer, file text)")
for row in ROWS:
    programs = plistlib.loads(row["plist"].encode()).get("ProgramArguments", [])
    first = programs[0] if programs else ""
    db.execute("insert into cases values (?,?,?,?)", (row["name"], first, os.path.isabs(first), row["file"]))
query = """select name, case
  when not absolute or substr(program, -length(:suffix)) <> :suffix then 'host-not-first'
  when file = 'executable' then 'ready'
  when file = 'missing' then 'host-missing'
  else 'host-not-executable' end from cases"""
states = dict(db.execute(query, {"suffix": SUFFIX}).fetchall())
print(json.dumps(states, ensure_ascii=False))
sys.exit(0 if all(states[row["name"]] == row["expected"] for row in ROWS) else 1)
