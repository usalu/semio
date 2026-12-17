"""Cross-check the native packet coverage cases with SQLite JSON."""
from pathlib import Path
import json
import sqlite3

packet = Path(__file__).parent / "🗑️generated/native-packet-coverage-test/packet-coverage.json"
source = packet.read_text()
assert sum(map(len, json.loads(source)["cells"])) == 7
db = sqlite3.connect(":memory:")
rectangles = (None, (0, 0, 3, 2), (0, 1, 0, 2), (0, 1, 2, 1), (1, 0, 3, 2))
query = """
select count(*) from json_each(?,'$.cells') row, json_each(row.value) cell
where cast(row.key as integer) between ? and ?
and cast(cell.key as integer) between ? and ?
and not exists (
    select 1 from json_each(?,'$.arrays') declaration
    where cast(row.key as integer) between json_extract(declaration.value,'$.top') and json_extract(declaration.value,'$.bottom')
    and cast(cell.key as integer) between json_extract(declaration.value,'$.left') and json_extract(declaration.value,'$.right')
)
"""
def count(rectangle):
    if rectangle is None:
        return 0
    top, left, bottom, right = rectangle
    return db.execute(query, (source, top, bottom, left, right, source)).fetchone()[0]

counts = [count(rectangle) for rectangle in rectangles]
assert counts == [0, 5, 0, 1, 4], counts
print(counts)

route = db.execute("""
select cast(row.key as integer), cast(cell.key as integer), exists (
    select 1 from json_each(?,'$.arrays') declaration
    where cast(row.key as integer) between json_extract(declaration.value,'$.top') and json_extract(declaration.value,'$.bottom')
    and cast(cell.key as integer) between json_extract(declaration.value,'$.left') and json_extract(declaration.value,'$.right')
) from json_each(?,'$.cells') row, json_each(row.value) cell
order by 1, 2
""", (source, source)).fetchall()
assert route == [(0, 0, 0), (0, 1, 1), (0, 2, 1), (1, 0, 0), (2, 0, 0), (2, 1, 0), (3, 0, 0)], route
print(route)

rows = db.execute("""
with widths as (
    select cast(key as integer) row_no, json_array_length(value) width from json_each(?,'$.cells')
)
select row_no, width, coalesce(sum(width) over (
    order by row_no rows between unbounded preceding and 1 preceding
), 0) first_ordinal
from widths
order by row_no
""", (source,)).fetchall()
assert rows == [(0, 3, 0), (1, 1, 3), (2, 2, 4), (3, 1, 6)], rows
assert all(row != 4 for row, _, _ in rows)
print(rows)
