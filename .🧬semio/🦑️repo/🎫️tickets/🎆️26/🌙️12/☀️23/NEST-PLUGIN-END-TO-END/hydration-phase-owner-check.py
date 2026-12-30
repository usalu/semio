from pathlib import Path
import re
import sqlite3
import sys

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path.cwd()
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
hydration = store / "🧾️document/📜️history/💧️hydration"
definition = hydration / "🧬️hydration-types-constructors-and-drive/🦀️.rs"
owner = hydration / "🚶️hydration-step/🦀️.rs"
member = store / "🧩️composition/🚪️open/🏭️operation/🦀️.rs"

enum = re.search(r"pub enum Phase\s*\{(.*?)\n\}", definition.read_text(), re.S)
assert enum is not None, definition
variants = re.findall(r"^\s+(\w+),$", enum[1], re.M)
assert variants and "VerifyHeadSuffix" in variants
cases = {
    "hydration step": set(re.findall(r"\bPhase::(\w+)(?=\s*(?:\||=>))", owner.read_text().split("match self.phase {", 1)[1])),
    "member-open progress": re.findall(r"\bHydration::(\w+)\s*=>", member.read_text()),
}

with sqlite3.connect(":memory:") as db:
    db.execute("create table phase (name text primary key)")
    db.executemany("insert into phase values (?)", ((name,) for name in variants))
    for label, names in cases.items():
        db.execute("create temp table owner (name text primary key)")
        db.executemany("insert into owner values (?)", ((name,) for name in names))
        missing = db.execute("select name from phase except select name from owner").fetchall()
        unknown = db.execute("select name from owner except select name from phase").fetchall()
        assert not missing and not unknown, (label, missing, unknown)
        db.execute("drop table owner")

print(f"Verified the {len(variants)} hydration phases have both a step and member-open progress label.")
