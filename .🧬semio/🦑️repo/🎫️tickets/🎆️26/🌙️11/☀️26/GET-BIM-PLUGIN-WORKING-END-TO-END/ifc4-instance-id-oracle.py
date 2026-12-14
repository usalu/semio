import itertools
import sqlite3

def first_duplicate(values):
    if all(left < right for left, right in zip(values, values[1:])):
        return None
    seen = set()
    for value in values:
        if value in seen:
            return value
        seen.add(value)
    return None

db = sqlite3.connect(":memory:")
db.execute("create table instances(ordinal integer primary key, id text)")
def expected(values):
    db.execute("delete from instances")
    db.executemany("insert into instances values (?, ?)", enumerate(map(str, values)))
    row = db.execute("""
        select id from (
            select ordinal, id, row_number() over (partition by id order by ordinal) as occurrence
            from instances
        ) where occurrence = 2 order by ordinal limit 1
    """).fetchone()
    return int(row[0]) if row else None

cases = ([800, 2, 1], [2, 4, 2, 1, 1], [0, 2**64 - 1], [2**64 - 1, 0, 2**64 - 1])
count = 0
for values in itertools.chain(cases, *(itertools.product(range(3), repeat=n) for n in range(8))):
    assert first_duplicate(values) == expected(values), values
    count += 1
print(f"{count} ID rosters agreed with SQLite in encounter order")
