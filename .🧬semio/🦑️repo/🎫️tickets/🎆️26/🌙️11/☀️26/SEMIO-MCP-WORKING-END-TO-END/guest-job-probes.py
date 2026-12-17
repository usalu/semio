import json
import sqlite3
from pathlib import Path

root = Path.cwd()
source = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/💼️jobs/🦀️.rs").read_text()
fixture = json.loads(Path(__file__).with_suffix(".json").read_text())
db = sqlite3.connect(":memory:")
for value in fixture["absent"]:
    assert db.execute("select instr(?, ?)", (source, value)).fetchone()[0] == 0
for value in fixture["preserved"]:
    assert db.execute("select instr(?, ?)", (source, value)).fetchone()[0] > 0
print("guest-job probes and retained failure routes verified")
