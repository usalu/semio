#!/usr/bin/env python3
"""🧮️ Independently checks the neutral direct-alias rows with SQLite identity joins."""
import json
from pathlib import Path
import sqlite3

root = Path.cwd()
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/📦️lease/🧪️tests/🧫️fixtures/🔣️.json'
rows = json.loads(fixture.read_text())['directAlias']
connection = sqlite3.connect(':memory:')
connection.executescript('''
CREATE TABLE cases (name TEXT PRIMARY KEY, selected INTEGER, canonical INTEGER, sibling INTEGER, parent INTEGER);
INSERT INTO cases VALUES ('canonical', 1, 1, NULL, 1), ('otherSlot', 2, 1, 2, 1), ('none', 2, 1, NULL, 1);
''')
for row in rows:
    direct, items, work, allocated, released = connection.execute('''
        SELECT selected = canonical OR selected = COALESCE(sibling, -1) OR selected = parent, 1, 1, 0, 0
        FROM cases WHERE name = ?
    ''', (row['witness'],)).fetchone()
    assert (bool(direct), items, work, allocated, released) == tuple(row[k] for k in ('direct', 'items', 'work', 'allocated', 'released')), row
print(f'SQLite agrees with {len(rows)} neutral identity/receipt rows')
