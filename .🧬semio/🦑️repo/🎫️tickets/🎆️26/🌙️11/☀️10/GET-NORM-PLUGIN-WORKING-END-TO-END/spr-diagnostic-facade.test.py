from pathlib import Path
import sqlite3
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs")
s=p.read_text()
db=sqlite3.connect(":memory:")
expected="pub use crate::command::retained::diagnostic::{RetainedDiagnosticList, RetainedDiagnosticPart, TextReadView};"
assert db.execute("select instr(?,?)",(s,expected)).fetchone()[0]
for name in ("RetainedDiagnosticList","RetainedDiagnosticPart","TextReadView"):
    assert s.count(name)==1,name
print("SPR diagnostic facade: exact owner and three exports checked")
