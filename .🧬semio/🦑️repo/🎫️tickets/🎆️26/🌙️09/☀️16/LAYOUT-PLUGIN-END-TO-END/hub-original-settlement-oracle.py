import json
import sqlite3
from pathlib import Path

rows = json.loads((Path(__file__).parent / "hub-original-settlement-cases.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    actual = db.execute("""
        SELECT CASE
          WHEN :page AND :stale = 2 AND :page_close THEN 'store'
          WHEN :page AND :cancel_binding = 2 AND :page_close THEN 'store'
          WHEN :page AND :stale = 2 THEN 'stale'
          WHEN :page AND :cancel_binding = 2 THEN 'cancelled'
          WHEN :page THEN 'ready'
          WHEN :wrong_op THEN 'stale'
          WHEN :cancel_at = 1 THEN 'cancelled'
          WHEN :missing THEN 'none'
          WHEN :close_fail THEN 'store'
          WHEN :cancel_at IN (2, 4) THEN 'cancelled'
          WHEN :limit < 3 THEN 'limit'
          WHEN :bad_digest THEN 'digest'
          WHEN :stale = 1 THEN 'stale'
          ELSE 'ready' END
    """, {"page": bool(row.get("page")), "stale": row.get("staleAt", 0), "page_close": bool(row.get("pageCloseFail")), "cancel_binding": row.get("cancelRevalidateAt", 0), "wrong_op": bool(row.get("wrongOp")), "cancel_at": row.get("cancelAt", 0), "missing": bool(row.get("missing")), "close_fail": bool(row.get("closeFail")), "limit": row.get("limit", 8), "bad_digest": bool(row.get("digestBad"))}).fetchone()[0]
    expected = row["expected"].split("|", 1)[0]
    assert actual == expected, (row["id"], actual, expected)
print(f"SQLite settlement oracle: {len(rows)} cases passed")
