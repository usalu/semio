import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as source:
    vectors = json.load(source)

database = sqlite3.connect(":memory:")
database.execute("create table ticks (milliseconds integer)")
database.executemany("insert into ticks values (?)", ((tick,) for tick in vectors["ticks"]))
print(json.dumps([row[0] for row in database.execute("select milliseconds / 1000 from ticks order by milliseconds")]))
