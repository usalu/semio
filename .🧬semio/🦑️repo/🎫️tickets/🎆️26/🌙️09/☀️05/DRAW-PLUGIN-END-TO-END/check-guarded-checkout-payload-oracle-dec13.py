"""🧪 Check the language-neutral pinned-payload cases with Python and SQLite."""
from pathlib import Path
from hashlib import sha256
import json, sqlite3

cases = json.loads((Path(__file__).parent/'guarded-checkout-payload-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as db:
    db.create_function('digest', 1, lambda value: None if value is None else sha256(value.encode()).hexdigest())
    rows = db.execute('''SELECT json_extract(value,'$.accepted'),
        CASE WHEN json_type(value,'$.payload')='null' THEN json_type(value,'$.after')='null'
             ELSE digest(json_extract(value,'$.payload'))=json_extract(value,'$.after') END
        FROM json_each(?)''', (json.dumps(cases),)).fetchall()
    assert len(rows)==len(cases) and all(expected == actual for expected,actual in rows)
    print(f'SQLite {sqlite3.sqlite_version}: {len(rows)} pinned-payload cases agree')
