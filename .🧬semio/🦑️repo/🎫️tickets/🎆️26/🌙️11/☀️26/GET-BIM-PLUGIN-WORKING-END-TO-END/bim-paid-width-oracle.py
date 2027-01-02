import json
import pathlib
import sqlite3

fixture = json.loads(pathlib.Path(__file__).with_name('bim-paid-width.vectors.json').read_text())
db = sqlite3.connect(':memory:')
for case in fixture['cases']:
    height, external = db.execute('select (2 * 1.35 + 0.4) * 2.5 + ? * (1.35 + 0.4) * 2.5, max(? - 64, 0)', (case['rows'], case['columns'])).fetchone()
    assert height == case['height'] and external == case['external'], (case, height, external)
print(f"{len(fixture['cases'])} wide-table boundaries matched SQLite")
