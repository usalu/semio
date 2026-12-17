import csv
import sqlite3
import sys

connection = sqlite3.connect(":memory:")
for row in csv.reader(open(sys.argv[1], encoding="utf-8"), delimiter="\t"):
    state, acknowledged, borrowed, expected = map(int, row)
    actual = connection.execute(
        "SELECT CASE WHEN ? = 3 AND ((? & 1) = 0 OR (? >= 0 AND (? & 1) != 0)) THEN 1 ELSE 0 END",
        (state, acknowledged, borrowed, borrowed),
    ).fetchone()[0]
    assert actual == expected, row
print("11 neutral handback cases agree with SQLite")
