import json
import sqlite3
from pathlib import Path

root = Path.cwd() / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
fixture = json.loads(Path(__file__).with_suffix(".json").read_text())
db = sqlite3.connect(":memory:")
rust = "\n".join(p.read_text() for p in (root / "🔄️sync").rglob("*.rs"))
for value in fixture["absent"]:
    assert db.execute("select instr(?,?)", (rust, value)).fetchone()[0] == 0
for value in fixture["cancel"]:
    assert db.execute("select instr(?,?)", (rust, value)).fetchone()[0] > 0
worker = "\n".join(p.read_text() for p in (root / "👷️worker").rglob("*.ts"))
for value in fixture["wire"]:
    assert db.execute("select instr(?,?)", (worker, value)).fetchone()[0] > 0
print("retired Rust relay and retained worker wire verified")
