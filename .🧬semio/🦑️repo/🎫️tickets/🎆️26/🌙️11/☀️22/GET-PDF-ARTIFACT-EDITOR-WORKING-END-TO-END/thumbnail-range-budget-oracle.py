"""🧪 Compact one-based thumbnail selections using independent SQLite islands."""
from pathlib import Path
import json
import sqlite3

fixture = json.loads(Path(__file__).with_name("thumbnail-range-budget-cases.json").read_text())
connect = sqlite3.connect(":memory:")
connect.execute("create table selected (page integer primary key)")
for case in fixture:
    connect.execute("delete from selected")
    pages = [first + 1 + at * step for first, count, step in case["segments"] for at in range(count)]
    connect.executemany("insert into selected values (?)", [(page,) for page in pages])
    ranges = connect.execute("""
      with rows as (select page, page-row_number() over (order by page) as segment from selected)
      select min(page), max(page) from rows group by segment order by min(page)
    """).fetchall()
    wire = ",".join(f"{first}-{last}" if first != last else str(first) for first, last in ranges)
    if "length" in case:
        assert len(wire) == case["length"], (case, len(wire))
    expected = case["expected"]
    if expected is None:
        assert not wire or len(wire) > 512, case
    elif expected == "fits":
        assert len(wire) <= 512, case
    else:
        assert wire == expected, (case, wire)
print(f"{len(fixture)} independent thumbnail range cases")
