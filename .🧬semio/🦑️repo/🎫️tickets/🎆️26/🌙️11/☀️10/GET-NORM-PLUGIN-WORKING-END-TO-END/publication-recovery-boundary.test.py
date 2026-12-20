from pathlib import Path
import sqlite3
p = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🦀️.rs")
s = p.read_text()
checks = ["pub fn requires_receiving_recovery(", "pub fn receiving_recovery_demand(", "pub fn recover_receiving("]
db = sqlite3.connect(":memory:")
for needle in checks:
    assert db.execute("select instr(?, ?)", (s, needle)).fetchone()[0] == 0, needle
assert "pub fn close_step(" in s and "pub fn close_step_controlled(" in s
print("publication recovery boundary: 4 checks passed")
