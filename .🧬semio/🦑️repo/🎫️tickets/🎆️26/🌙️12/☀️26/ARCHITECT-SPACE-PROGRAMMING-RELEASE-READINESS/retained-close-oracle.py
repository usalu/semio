import sqlite3

cases = [
    (1, 1, 1, 1, 0, 0, 0, 0, 1),
    (1, 1, 1, 1, 1, 0, 0, 0, 0),
    (1, 1, 1, 1, 0, 1, 0, 0, 1),
    (1, 1, 1, 1, 0, 0, 1, 0, 0),
    (1, 1, 1, 1, 0, 0, 0, 1, 0),
    (0, 1, 1, 1, 0, 0, 0, 0, 0),
    (1, 0, 1, 1, 0, 0, 0, 0, 0),
    (1, 1, 0, 1, 0, 0, 0, 0, 0),
    (1, 1, 1, 0, 0, 0, 0, 0, 0),
]
connection = sqlite3.connect(":memory:")
for opted, source, funded, work, early, wire, raw, child, expected in cases:
    actual = int(bool(opted and source and funded and work and not early and (wire or not (raw or child))))
    sql = connection.execute("select cast(? and ? and ? and ? and not ? and (? or not (? or ?)) as integer)", (opted, source, funded, work, early, wire, raw, child)).fetchone()[0]
    assert actual == sql == expected

for report, posted, expected in [(0, 0, 0), (1, 0, 1), (1, 1, 0), (7, 3, 4), (0, 1, None)]:
    direct = report - posted if report >= posted else None
    sql = connection.execute("select case when ? >= ? then ? - ? else null end", (report, posted, report, posted)).fetchone()[0]
    assert direct == sql == expected
print("14 neutral source, frontier, funding and receipt vectors match SQLite")
