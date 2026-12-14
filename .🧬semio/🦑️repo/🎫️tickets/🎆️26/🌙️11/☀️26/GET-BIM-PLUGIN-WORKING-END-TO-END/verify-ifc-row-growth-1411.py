"""🧮 Verify the funded IFC row reserve policy independently in SQLite."""
from pathlib import Path
import sqlite3
import sys

db = sqlite3.connect(":memory:")
cases = [(0, 0, 64, 16), (0, 0, 1, 1), (64, 64, 128, 96), (64, 64, 80, 80),
         (64, 64, 65, 65), (64, 64, 64, 65), (60, 64, 128, 61)]
for length, capacity, awarded_slots, expected in cases:
    result, = db.execute("""
        select case when :n < :cap then :n + 1
              else max(:n + 1, min(:cap + max(16, cast(:cap as integer) / 2), :award)) end
    """, {"n": length, "cap": capacity, "award": awarded_slots}).fetchone()
    assert result == expected

rows = 6052
reserve_calls, examined, capacity = db.execute("""
  with recursive growth(calls, copied, cap) as (
     values (0, 0, 0)
     union all
     select calls + 1, copied + cap, cap + max(16, cap / 2) from growth where cap < ?
  )
  select calls, copied, cap from growth order by calls desc limit 1
""", (rows,)).fetchone()
assert reserve_calls <= 17 and examined < 3 * rows and capacity >= rows
if len(sys.argv) > 1:
    source = Path(sys.argv[1]).read_text()
    assert "next_row_capacity(" in source, "row admission grows by one row"
print(f"{len(cases)} grant vectors; {rows} rows in {reserve_calls} model allocations; {examined} copied row headers")
