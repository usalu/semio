import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
path = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️compiler-proof.vectors.json"
for row in json.loads(path.read_text()):
    record = row["record"]
    with sqlite3.connect(":memory:") as db:
        db.execute("create table artifacts(manifest text, sha text)")
        db.executemany("insert into artifacts values (?, ?)", [(unit["message"].get("manifest_path"), artifact["sha256"]) for unit in record["units"] for artifact in unit["artifacts"]])
        count = db.execute("select count(*) from artifacts where manifest = ? and sha = ?", (row["manifest"], row["sha256"])).fetchone()[0]
    actual = record["status"] == 0 and not record["cancelled"] and count == 1
    assert actual == row["accept"], row["name"]
print("component compiler selection vectors passed")
