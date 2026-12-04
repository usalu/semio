"""🧬️ Verifies the actual framework exporter uses one exact Rust library test."""
from pathlib import Path
import json
import re
import sqlite3
import tomllib

root = Path("🧰️framework/📦️packages/🦀️rust")
manifest = tomllib.loads((root / "Cargo.toml").read_text())
module_source = (root / manifest["lib"]["path"]).read_text()
module = re.search(r'#\[path = "([^"]+)"\]\s*mod (typegen_tests);', module_source)
assert module
source = (root / module[1]).read_text()
test = re.search(r"#\[test\]\s*fn (exports_typescript_bindings)\(", source)
assert test
name = module[2] + "::" + test[1]
script = (root / "📜️script.ts").read_text()
declaration = re.search(r"^const TYPEGEN_TEST_ARGS = (\[.*\]);$", script, re.MULTILINE)
assert declaration, "the exporter shares no exact Cargo target selection"
arguments = json.loads(declaration[1])
with sqlite3.connect(":memory:") as db:
    observed = db.execute("""
        with command as (select value, key from json_each(?))
        select
          (select value from command where key=0),
          (select value from command where key=1),
          (select value from command where key=2),
          (select value from command where key=3),
          (select value from command where key=4),
          (select count(*) from command)
    """, (json.dumps(arguments),)).fetchone()
assert observed == ("test", "--lib", name, "--", "--exact", 5), (observed, name)
assert "kernel-event-receiving" in {target["name"] for target in manifest["test"]}
calls = [line for line in script.splitlines() if "captureCargo(" in line and "TYPEGEN_TEST_ARGS" in line]
assert len(calls) == 2, calls
assert sum('captureCargo' in line and 'TYPEGEN_TEST_ARGS' not in line and "TYPEGEN_TEST_FILTER" in line for line in script.splitlines()) == 0
print("Framework export, check, and preview select the exact library test.")
