"""Validate interaction-write confirmation fixtures with SQLite and JSON Schema."""
import json
from pathlib import Path
import sqlite3
from jsonschema import Draft202012Validator
root = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🕹️interaction-selection-laws')
cases = json.loads((root / 'interaction-write-confirmation.json').read_text())
schema = json.loads((root / 'interaction-write-confirmation.schema.json').read_text())
Draft202012Validator.check_schema(schema)
Draft202012Validator(schema).validate(cases)
db = sqlite3.connect(':memory:')
db.execute('CREATE TABLE selection (side TEXT, domain TEXT, value TEXT, PRIMARY KEY(side,domain))')
for case in cases:
    db.execute('DELETE FROM selection')
    for side in ('expected','actual'):
        for domain, value in case[side].items():
            db.execute('INSERT INTO selection VALUES (?,?,?)', (side,domain,json.dumps(value,sort_keys=True,separators=(',',':'))))
    confirmed = all(db.execute('SELECT e.value = a.value FROM selection e JOIN selection a ON a.domain=e.domain WHERE e.side=? AND a.side=? AND e.domain=?', ('expected','actual',domain)).fetchone() == (1,) for domain in case['domains'])
    assert confirmed == case['confirmed'], case['name']
print(f"validated {len(cases)} raw Store confirmation cases")
