import json
import re
import sqlite3
from pathlib import Path

root = Path.cwd() / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io"
facade = (root / "🦀️.rs").read_text()
owner = (root / "💾️binary/📸️export/🦀️.rs").read_text()
fixture = json.loads(Path(__file__).with_suffix(".json").read_text())
exports = re.search(r"pub use original_snapshot_pack_export::\{([^}]+)\}", facade).group(1).split(",")
db = sqlite3.connect(":memory:")
for name in fixture["defined"]:
    assert name in exports
    assert db.execute("select instr(?, ?)", (owner, "pub struct " + name)).fetchone()[0] > 0
for name in fixture["absent"]:
    assert name not in exports
    assert db.execute("select instr(?, ?)", (owner, "pub struct " + name)).fetchone()[0] == 0
print("export facade matches its owner")
