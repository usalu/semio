import json
from pathlib import Path
import sqlite3

fixture = json.loads(Path(__file__).with_suffix(".json").read_bytes())
source = Path(fixture["source"]).read_text()
consumer = Path(fixture["consumer"]).read_text()
facade = fixture["facade"]
expected = [(f"{facade}_{owner}::{module}::{name}", name) for owner, module, name in fixture["types"]]
exports = {line.removeprefix("pub use ").removesuffix(";") for line in source.splitlines() if line.startswith("pub use ")}
imports = set()
for line in consumer.splitlines():
    prefix = f"use {facade}::{{"
    if line.startswith(prefix):
        imports.update(name.strip() for name in line.removeprefix(prefix).removesuffix("};").split(","))

with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE expected (export TEXT, name TEXT)")
    db.execute("CREATE TABLE exports (export TEXT)")
    db.execute("CREATE TABLE imports (name TEXT)")
    db.executemany("INSERT INTO expected VALUES (?, ?)", expected)
    db.executemany("INSERT INTO exports VALUES (?)", ((name,) for name in exports))
    db.executemany("INSERT INTO imports VALUES (?)", ((name,) for name in imports))
    missing = db.execute(
        "SELECT expected.name FROM expected LEFT JOIN exports USING (export) "
        "LEFT JOIN imports USING (name) WHERE exports.export IS NULL OR imports.name IS NULL"
    ).fetchall()

assert not missing, f"Raster append mutations missing from the public mutation API: {missing}"
for qualified, name in expected:
    assert qualified not in consumer and f"RasterMutation::{name}({name} " in consumer, name
print(f"Verified {len(expected)} imported and constructed public Raster mutation types")
