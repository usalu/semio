"""Validate proposed receipt-bound reveal cases with SQLite and JSON Schema."""
import json
from pathlib import Path
import sqlite3
from jsonschema import Draft202012Validator
root = Path(__file__).parent
data = json.loads((root / 'repeat-reveal-cases.json').read_text())
schema = json.loads((root / 'repeat-reveal-cases.schema.json').read_text())
Draft202012Validator.check_schema(schema)
Draft202012Validator(schema).validate(data)
db = sqlite3.connect(':memory:')
db.execute('CREATE TABLE event (owner TEXT, event_owner TEXT, window TEXT, event_window TEXT, target_table TEXT, event_table TEXT, current_cell TEXT, target_cell TEXT, committed INTEGER, token TEXT, last_token TEXT, issued_token TEXT)')
query = 'SELECT committed AND owner=event_owner AND window=event_window AND target_table=event_table AND current_cell=target_cell AND token<>\'\' AND token<>last_token AND token=issued_token FROM event'
for case in data['cases']:
    db.execute('DELETE FROM event')
    db.execute('INSERT INTO event VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)', tuple(case[key] for key in ['owner','eventOwner','window','eventWindow','table','eventTable','current','target','committed','token','lastToken','issuedToken']))
    assert bool(db.execute(query).fetchone()[0]) == case['expect'], case['name']
print(f"validated {len(data['cases'])} proposed reveal cases")
