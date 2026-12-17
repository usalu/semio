#!/usr/bin/env python3
"""🧮 Check the command work-liveness cases independently with SQLite."""
import json
from pathlib import Path
import sqlite3

root = Path(__file__).resolve().parents[7]
path = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔀️dispatch/🔌️channel-port/interactive-command-budget-cases.json"
db = sqlite3.connect(":memory:")
for row in json.loads(path.read_text(encoding="utf-8")):
    last_work, previous, allowed = 0, None, True
    for now, fuel in row["samples"]:
        alive = db.execute("select ? < ? and ? - ? < ?", (now, row["wall"], now, last_work, row["idle"])).fetchone()[0]
        if not alive:
            allowed = False
            break
        if previous is not None and fuel > previous:
            last_work = now
        previous = fuel if previous is None else max(previous, fuel)
    assert allowed == row["allowed"], row["name"]
print("interactive command budget cases passed")
