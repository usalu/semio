"""🧾 Check retained object prefixes and selection layout eligibility in SQLite."""
import json
from pathlib import Path
import sqlite3

fixture = json.loads(Path(__file__).with_name("pdf-text-layer-bounds.json").read_text())
database = sqlite3.connect(":memory:")
for slots, report, costs, shown, hidden in fixture["rows"]:
    actual = database.execute("""
        WITH prefixes(n, used) AS (
            SELECT 0, 0
            UNION ALL
            SELECT n + 1, used + json_extract(:costs, '$[' || n || ']')
            FROM prefixes WHERE n < :size
        )
        SELECT max(n), :size - max(n) FROM prefixes
        WHERE used + (n < :size) + :report <= :slots
    """, {"slots": slots, "report": report, "costs": json.dumps(costs), "size": len(costs)}).fetchone()
    assert actual == (shown, hidden), (slots, report, costs, actual)

for mode, active, collapsed, available, use_sheet in fixture["selection"]:
    decoded = mode not in ("idle", "tool-active", "missing")
    actual, _ = database.execute("""
        SELECT :decoded AND NOT :collapsed AND :available > 0, :active
    """, {"decoded": decoded, "collapsed": collapsed, "available": available, "active": active}).fetchone()
    assert bool(actual) is use_sheet, mode

print(f'{len(fixture["rows"])} row cases, {len(fixture["selection"])} selection cases')
