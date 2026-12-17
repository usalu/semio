#!/usr/bin/env python3
"""🧮 Check neutral guest witness cases with SQLite predicates."""
import json
from pathlib import Path
import sqlite3

root = Path(__file__).resolve().parents[7]
path = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🛡️wire-limits/witness-cases.json"
fixture = json.loads(path.read_text(encoding="utf-8"))
database = sqlite3.connect(":memory:")
for row in fixture["cases"]:
    result = database.execute("select ? and ? = ? and ? != 0 and ? = ? and ? is not null and ? is not null",
                              (row["live"], row["request"], fixture["lifetime"]["instanceId"],
                               row["ownerAllocation"], row["ownerAllocation"], row["allocation"], row["incarnation"], row.get("generation"))).fetchone()[0]
    assert bool(result) == row["accept"], row["name"]
print("guest witness cases passed")
