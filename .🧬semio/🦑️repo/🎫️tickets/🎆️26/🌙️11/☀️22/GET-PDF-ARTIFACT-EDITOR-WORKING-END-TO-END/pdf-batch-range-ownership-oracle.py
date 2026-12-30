"""🧪 Compare declared page selections with an independent SQLite set."""
from pathlib import Path
import json
import re
import sqlite3

fixture = json.loads(Path(__file__).with_name("pdf-batch-range-ownership-cases.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table selected (nth integer primary key, page integer)")
for case in fixture:
    spans = re.findall(r"[^,]+", case["range"])
    spans = [part.strip() for part in spans if part.strip()]
    indices = []
    valid = len(spans) > 0
    for part in spans:
        decoded = re.fullmatch(r"([0-9]+)(?:\s*-\s*([0-9]+))?", part)
        if decoded is None:
            valid = False
            break
        first, last = int(decoded[1]), int(decoded[2] or decoded[1])
        if not 1 <= first <= last <= case["total"]:
            valid = False
            break
        indices.extend(range(first - 1, last))
    if not valid:
        assert case["ordered"] is None and case["batch"] is None, case
        continue
    db.execute("delete from selected")
    db.executemany("insert into selected values (?,?)", enumerate(indices))
    batch = [r[0] for r in db.execute("select distinct page from selected order by page")]
    assert indices == case["ordered"] and batch == case["batch"], (case, indices, batch)
print(f"{len(fixture)} independent batch range and ordered range cases")
