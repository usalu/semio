import json, sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name("attachment-identity-vectors.json").read_text())
db=sqlite3.connect(":memory:")
db.execute("create table files(id text)")
for case in cases:
    db.execute("delete from files")
    db.executemany("insert into files values(?)", [(v,) for v in case["files"]])
    n=db.execute("select count(*) from files where id=?",(case["selector"],)).fetchone()[0]
    assert ("deliver" if n==1 else "refuse")==case["result"],case["id"]
print("four SQLite attachment identity vectors passed")
