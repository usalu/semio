import json
import sqlite3
from pathlib import Path

db = sqlite3.connect(":memory:")
db.executescript("create table events(case_name text, position integer, event text); insert into events values ('success', 1, 'admit'), ('success', 2, 'stage'), ('success', 3, 'release'), ('success', 4, 'test'), ('success', 5, 'commit'), ('cancel', 1, 'admit'), ('cancel', 2, 'stage'), ('cancel', 3, 'release'), ('cancel', 4, 'discard');")
actual = {name: [row[0] for row in db.execute('select event from events where case_name=? order by position', (name,))] for name in ('success', 'cancel')}
expected = json.loads(Path(__file__).with_name('verified-capacity.json').read_text(encoding='utf-8'))
assert actual == expected
