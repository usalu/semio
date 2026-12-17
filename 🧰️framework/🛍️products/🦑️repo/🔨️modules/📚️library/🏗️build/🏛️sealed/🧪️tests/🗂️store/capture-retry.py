import json
import sqlite3
from pathlib import Path

rows = json.loads(Path(__file__).with_name('capture-retry.json').read_text(encoding='utf-8'))
db = sqlite3.connect(':memory:')
for row in rows:
    actual = db.execute("select case when not ? and ? and ?>=10000 then 'serve' else 'retry' end", (row['demanding'], row['hasPrior'], row['elapsedMilliseconds'])).fetchone()[0]
    assert actual == row['expected'], row['name']
