import json
import sqlite3
from pathlib import Path

document = json.loads(Path(__file__).with_name("xlsx-range-cache-consumer-dec13.json").read_text())
assert document["version"] == 1
db = sqlite3.connect(":memory:")
db.execute("create table cells (ordinal integer primary key, kind text not null)")
for case in document["cases"]:
    first_row, first_col, last_row, last_col = case["bounds"]
    db.execute("delete from cells")
    db.executemany("insert into cells values (?, ?)", enumerate(case["cache"]))
    accepted = bool(db.execute(
        """select ? and ? and ? and not ? and not ?
           and ? >= 1 and ? >= 0 and ? >= ? and ? >= ?
           and (select count(*) from cells) = (? - ? + 1) * (? - ? + 1)
           and not exists (select 1 from cells where kind not in ('number','boolean','inlineString','error'))""",
        (case["currentAddress"], case["groupAnchor"], case["anchorFormula"], case["replacement"], case["restore"],
         first_row, first_col, last_row, first_row, last_col, first_col,
         last_row, first_row, last_col, first_col),
    ).fetchone()[0])
    actual = None
    if accepted:
        width = last_col - first_col + 1
        actual = [{"row": row, "column": col, "kind": kind, "anchor": bool(anchor)}
                  for row, col, kind, anchor in db.execute(
                      "select ? + cast(ordinal / ? as integer), ? + ordinal % ?, kind, ordinal = 0 from cells order by ordinal",
                      (first_row, width, first_col, width))]
    assert actual == case["expected"], case["id"]
print(f"SQLite matched {len(document['cases'])} existing array-cache consumer cases")
db.close()
