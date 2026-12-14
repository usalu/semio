"""🧮️ Compare neutral cache laws with SQLite's relational placement."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("range-cache.json").read_text(encoding="utf-8"))["cases"]
db = sqlite3.connect(":memory:")
db.execute("create table cells (ordinal integer primary key, kind text not null)")
for case in cases:
    first_row, first_col, last_row, last_col = case["bounds"]
    db.execute("delete from cells")
    db.executemany("insert into cells values (?, ?)", enumerate(case["cache"]))
    accepted = db.execute("""select ? between 1 and 1048576 and ? between 0 and 16383
        and ? between ? and 1048576 and ? between ? and 16383
        and (select count(*) from cells) = (? - ? + 1) * (? - ? + 1)
        and not exists (select 1 from cells where kind not in ('number','boolean','inlineString','error'))""",
        (first_row, first_col, last_row, first_row, last_col, first_col, last_row, first_row, last_col, first_col)).fetchone()[0]
    actual = None
    if accepted:
        width = last_col - first_col + 1
        actual = [list(row) for row in db.execute("select ? + cast(ordinal / ? as integer), ? + ordinal % ? from cells order by ordinal", (first_row, width, first_col, width))]
    assert actual == case["expected"], case["id"]
print(f"SQLite matched {len(cases)} range-cache cases")
