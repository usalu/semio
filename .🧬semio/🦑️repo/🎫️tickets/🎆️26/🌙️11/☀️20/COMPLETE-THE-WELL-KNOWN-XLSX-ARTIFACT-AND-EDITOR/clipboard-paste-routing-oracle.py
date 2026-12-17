"""🧭 Independently check the neutral paste-factory routing contract with SQLite."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("clipboard-paste-routing-cases.json").read_text())["cases"]
db = sqlite3.connect(":memory:")
db.execute("create table cases(id text primary key, request text, body text, hook text, expected text)")
db.executemany("insert into cases values (:id,:request,:body,:hook,:route)", cases)
rows = db.execute("""select id, expected, case
 when body = 'unknown' then 'refuse'
 when body = 'custom-paste' and request = 'none' and hook = 'error' then 'error'
 when body = 'custom-paste' and request = 'none' and hook = 'accepted' then 'custom'
 when body = 'default-clipboard' and request = 'none' then 'clipboard'
 when body != 'empty' then 'refuse'
 when request = 'natural-paged' then 'paged-natural'
 when request = 'natural-media' then 'natural'
 when request in ('copy-action', 'cut-action') then 'clipboard'
 when request = 'paste-action' and hook = 'pending' then 'pending'
 when request = 'paste-action' and hook = 'accepted' then 'custom'
 when request = 'paste-action' and hook = 'absent' then 'clipboard'
 else 'refuse' end as actual from cases order by id""").fetchall()
for name, expected, actual in rows:
    assert actual == expected, (name, expected, actual)
print(f"{len(rows)} independent SQLite routing expectations passed")
