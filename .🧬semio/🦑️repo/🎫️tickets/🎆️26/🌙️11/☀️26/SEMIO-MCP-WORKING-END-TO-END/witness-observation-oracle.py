#!/usr/bin/env python3
"""⚖️ Check the neutral document observation cases with SQLite."""
import json
from pathlib import Path
import sqlite3

root = Path(__file__).resolve().parents[7]
path = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🛡️wire-limits/witness-observation.json"
db = sqlite3.connect(":memory:")
for row in json.loads(path.read_text()):
    actual = db.execute("select json_type(?,'$.before')='array' and json_type(?,'$.after')='array' and json_extract(?,'$.before[0]')=json_extract(?,'$.after[0]') and json_extract(?,'$.before[1]')=json_extract(?,'$.after[1]')", (json.dumps(row),) * 6).fetchone()[0]
    assert bool(actual) == row["accepted"], row["name"]
print("witness observation cases passed")
