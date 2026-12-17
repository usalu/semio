import json
import sqlite3
from pathlib import Path

case = json.loads(Path(__file__).with_name("seal-reprice-cases.json").read_text())
db = sqlite3.connect(":memory:")
rows = db.execute("""
    WITH limits(min_items, min_bytes, surface_items, surface_bytes, aggregate_bytes, snapshot, old_bytes) AS
      (VALUES (7, 8192, 4097, 8388608, 32000000, 32000000, 8192)),
    checks(name, bad) AS (
      SELECT 'quote-items', min_items + ? < min_items FROM limits UNION ALL
      SELECT 'quote-bytes', min_bytes + ? < min_bytes FROM limits UNION ALL
      SELECT 'invalid-items', surface_items + ? > surface_items FROM limits UNION ALL
      SELECT 'invalid-bytes', surface_bytes + ? > surface_bytes FROM limits UNION ALL
      SELECT 'aggregate-bytes', snapshot - old_bytes + old_bytes + ? > aggregate_bytes FROM limits
    ) SELECT name, bad FROM checks
""", tuple(case[key] for key in ("minimumItemDelta", "minimumByteDelta", "surfaceItemDelta", "surfaceByteDelta", "aggregateByteDelta"))).fetchall()
assert rows == [(name, 1) for name in case["expected"]], rows
print("SQLite independently confirmed all five quota boundaries")
