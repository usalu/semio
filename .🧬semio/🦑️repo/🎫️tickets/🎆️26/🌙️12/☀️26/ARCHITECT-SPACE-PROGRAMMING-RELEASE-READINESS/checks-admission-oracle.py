import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🎟️capture/🧪️tests/🔣️.json").read_text())
rows = fixture["mountedHeader"]["checksAdmission"]
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE authority (instance INTEGER, incarnation INTEGER, revision BLOB, config INTEGER, issuer TEXT, decoder TEXT, operation_generation INTEGER)")
db.execute("INSERT INTO authority VALUES (71, 6, ?, 13, 'original', 'original', 3)", (bytes([49])*32,))
for row in rows:
    case = row["case"]
    values = (72 if case == "foreign-instance" else 71, 7 if case == "stale-incarnation" else 6,
              bytes([82 if case == "stale-revision" else 49])*32, 14 if case == "stale-config" else 13,
              "foreign" if case == "foreign-issuer" else "original", "foreign" if case == "foreign-decoder" else "original",
              4 if case == "rebase" else 3)
    current = db.execute("SELECT EXISTS(SELECT 1 FROM authority WHERE instance=? AND incarnation=? AND revision=? AND config=? AND issuer=? AND decoder=? AND operation_generation=?)", values).fetchone()[0]
    result = "Rejected" if not current else "Pending" if case == "busy" else "Applied"
    assert result == row["result"], (case, result, row["result"])
print(f"SQLite: {len(rows)} exact source, rebase and busy vectors pass")
