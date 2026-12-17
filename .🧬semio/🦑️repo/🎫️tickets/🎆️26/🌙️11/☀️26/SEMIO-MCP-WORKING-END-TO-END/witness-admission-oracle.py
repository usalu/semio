#!/usr/bin/env python3
"""⚖️ Independently compare neutral lifetime and incarnation admission cases."""
import json
from pathlib import Path
import sqlite3

root = Path(__file__).resolve().parents[7]
path = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🛡️wire-limits/witness-admission.json"
fixture = json.loads(path.read_text(encoding="utf-8"))
expected = fixture["expected"]
life = expected["lifetime"]
db = sqlite3.connect(":memory:")
for row in fixture["cases"]:
    equal = db.execute("select ? = ? and ? = ? and ? = ? and ? = ? and ? = ?", (row["activation"], life["activationGeneration"], row["instance"], life["instanceId"], row["guest"], life["guestLifetime"], row["incarnation"], expected["incarnation"], row["generation"], expected["generation"])).fetchone()[0]
    assert bool(equal) == row["admit"], row["name"]
print("witness admission cases passed")
