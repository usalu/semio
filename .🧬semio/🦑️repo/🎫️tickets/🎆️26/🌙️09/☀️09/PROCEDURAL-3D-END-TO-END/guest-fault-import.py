from pathlib import Path
import re
import sqlite3
import tomllib

base = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
source = (base / "🧬️schema/🩹️guest-fault/🦀️.rs").read_text()
manifest = tomllib.loads((base / "🚪️io/📦️packages/🦀️rust/Cargo.toml").read_text())
facade = Path("🧰️framework/📦️packages/🦀️rust/🦀️.rs").read_text()
diagnostic = Path("🧰️framework/🔨️modules/⚠️diagnostic/🦀️.rs").read_text()
names = ("Fault", "FaultCode", "FaultOrigin")
match = re.search(r"use semio_framework_diagnostic::\{([^}]*)\};", source)
assert match is not None
imports = set(map(str.strip, match.group(1).split(",")))
with sqlite3.connect(":memory:") as oracle:
    oracle.execute("create table identities(name text primary key, imported integer, owned integer, reexported integer)")
    for name in names:
        owned = bool(re.search(r"pub (?:struct|enum) " + name + r"\b", diagnostic))
        reexported = f"pub use semio_framework_diagnostic::{name};" in facade
        oracle.execute("insert into identities values (?, ?, ?, ?)", (name, name in imports, owned, reexported))
    print(oracle.execute("select * from identities order by name").fetchall())
    assert oracle.execute("select count(*) from identities where not imported or not owned or not reexported").fetchone()[0] == 0
assert "semio-framework-diagnostic" in manifest["dependencies"]
assert "semio-framework" not in manifest["dependencies"]
