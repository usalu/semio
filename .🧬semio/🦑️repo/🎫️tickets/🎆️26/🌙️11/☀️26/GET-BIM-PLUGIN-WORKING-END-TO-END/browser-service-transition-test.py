from pathlib import Path
import json
import sqlite3

p = Path(__file__).parent
rows = json.loads((p / "browser-service-transition.vectors.json").read_text())

def decision(row):
    if not all(row[k] for k in ("owner", "ready", "proof", "tree", "idle", "ledger")) or row["measuredMiB"] <= 0 or row["serviceMiB"] < row["measuredMiB"] + row["marginMiB"]:
        return "retain"
    return "queue-work" if row["demand"] else "serve"

db = sqlite3.connect(":memory:")
query = """select case when not (? and ? and ? and ? and ? and ?) or ? <= 0 or ? < ? + ? then 'retain' when ? then 'queue-work' else 'serve' end"""
for row in rows:
    values = [row[k] for k in ("owner", "ready", "proof", "tree", "idle", "ledger", "measuredMiB", "serviceMiB", "measuredMiB", "marginMiB", "demand")]
    assert decision(row) == db.execute(query, values).fetchone()[0] == row["decision"], row["name"]
print(f"{len(rows)} transition vectors match SQLite")
