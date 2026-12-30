import json
import re
import sqlite3
import sys
from pathlib import Path

import pymupdf

db = sqlite3.connect(":memory:")
db.execute("create table hit (ordinal integer primary key, object text, visible integer)")
vectors = json.loads(Path(sys.argv[1]).read_text())
for case in vectors["findRunAddresses"]:
    pattern = re.compile("(?=" + re.escape(case["query"]) + ")")
    for run, count, bounds in zip(case["runs"], case["counts"], case["bounds"], strict=True):
        offsets = [hit.start() for hit in pattern.finditer(run[1] * run[2])]
        assert len(offsets) == count
        assert ([offsets[0], offsets[-1]] if offsets else None) == bounds

for case in vectors["findRunHighlights"]:
    db.execute("delete from hit")
    hits = [(object_id, visible) for object_id, count, visible in case["runs"] for _ in range(count)]
    db.executemany("insert into hit values (?,?,?)", ((i, *hit) for i, hit in enumerate(hits)))
    rows = db.execute("""
        select object || '.hit' || min(ordinal), max(ordinal is ?) from hit
        where visible group by object order by min(ordinal)
    """, (case["active"],))
    assert [list(row) for row in rows] == case["expected"], case

def pixel(passes, color, opacity):
    with pymupdf.open() as doc:
        page = doc.new_page(width=20, height=20)
        for _ in range(passes):
            page.draw_rect((2, 2, 18, 18), color=None, fill=color, fill_opacity=opacity)
        return page.get_pixmap().pixel(10, 10)

faint = pixel(1, (1, .9, .1), .4)
repeated = pixel(4, (1, .9, .1), .4)
active = pixel(1, (1, .55, 0), .55)
assert faint[2] > repeated[2] and faint[2] > active[2] and active[1] < repeated[1]
print("Three match-address vectors passed Python regex; six overlay vectors passed SQLite and MuPDF compositing")
