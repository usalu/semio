"""Validate CMYK vectors through SQLite joins and independent integer rounding."""
import sqlite3
import sys
from pathlib import Path

db = sqlite3.connect(":memory:")
db.execute("create table source (plate integer primary key, sample integer not null)")
for line in Path(sys.argv[1]).read_text().splitlines():
    name, version, depth, section, samples, expected = line.split("|")
    maximum = (1 << int(depth)) - 1
    db.execute("delete from source")
    if samples != "-":
        db.executemany("insert into source values (?, ?)", [tuple(map(int, item.split(":"))) for item in samples.split(",")])
    count, = db.execute("select count(*) from source where plate between 0 and 3").fetchone()
    if int(section):
        outcome = "-"
    elif 0 < count < 4:
        outcome = "refuse"
    else:
        rows = db.execute("""
            select src.plate, round(1.0 * src.sample * black.sample / :maximum)
            from source src join source black on black.plate = 3
            where src.plate between 0 and 2
            union all select plate, sample from source where plate < 0 or plate > 3
            order by plate desc
        """, {"maximum": maximum}).fetchall()
        outcome = {int(plate): int(sample) for plate, sample in rows}
        expected = {} if expected == "-" else dict(tuple(map(int, item.split(":"))) for item in expected.split(","))
    assert outcome == expected, (name, outcome, expected)
    print(name, "passed")
