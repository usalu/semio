"""🧾 Compare the neutral product-record event fixture with SQLite JSON1."""
import json
from pathlib import Path
import sqlite3

root = Path.cwd() / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
fixture = root / '🧪️tests/🧫️fixtures/🧬️mutations/🧾️change-product-records/✅apply'
read = lambda name: json.loads((fixture / f'🔣️.{name}.json').read_text())
before, event, expected = read('before'), read('mutation')['ChangeProductRecords'], read('after')
db = sqlite3.connect(':memory:')
product_index = db.execute("SELECT key FROM json_each(?, '$.catalog.products') WHERE json_extract(value, '$.id') = ?", (json.dumps(before), event['id'])).fetchone()[0]
actual = db.execute("SELECT json_set(?, ?, json(?))", (json.dumps(before), f"$.catalog.products[{product_index}].records[{event['recordIndex']}].fields", json.dumps(event['newFields']))).fetchone()[0]
assert json.loads(actual) == expected
assert before != expected
print('SQLite JSON1 matches the native-record mutation fixture')

import importlib.util
import sys

host = Path.cwd() / '✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️execution'
for name, folder in [('semio_norm_vocabulary_document', '📄️document'), ('semio_norm_vocabulary_verbs', '🔧️verbs')]:
    spec = importlib.util.spec_from_file_location(name, host / folder / '🐍️.py')
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
verbs = sys.modules['semio_norm_vocabulary_verbs']
taxonomy = json.loads((Path.cwd() / '✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v1/🔣️.json').read_text())
verbs.declare_kinds([row for row in taxonomy['rows'] if row.get('artifact') == '🏭️vdi3805'])
changed = verbs.apply_mutation(before, 'change-product-records', event)
assert changed == expected
for kind, payload in verbs.inverse_mutation(['change-product-records'], before, 'change-product-records', event):
    changed = verbs.apply_mutation(changed, kind, payload)
assert changed == before
print('Independent mutation engine matches and restores the native-record fixture')

new_record = {'family': '710.52', 'fields': ['710.52'], 'extensions': {'fields': {}}}
source = json.dumps(before)
record_path = f'$.catalog.products[{product_index}].records'
with_record = db.execute("SELECT json_insert(?, ? || '[#]', json(?))", (source, record_path, json.dumps(new_record))).fetchone()[0]
assert json.loads(with_record)['catalog']['products'][product_index]['records'][-1] == new_record
index = len(before['catalog']['products'][product_index]['records'])
restored = db.execute('SELECT json_remove(?, ?)', (with_record, f'{record_path}[{index}]')).fetchone()[0]
assert json.loads(restored) == before
print('SQLite JSON1 appends and removes a new source record losslessly')

collision = json.loads((fixture / '🔣️.identity-collision.json').read_text())
rows = json.dumps(collision['products'])
for case in collision['cases']:
    count_id, count_article, same_row = db.execute("""SELECT
        sum(json_extract(value, '$.id') = ?),
        sum(json_extract(value, '$.articleNumber') = ?),
        sum(json_extract(value, '$.id') = ? AND json_extract(value, '$.articleNumber') = ?)
        FROM json_each(?)""", (case['id'], case['id'], case['id'], case['id'], rows)).fetchone()
    assert (count_id == 1 and count_article == 1 and same_row == 1) == case['allowed']
print('SQLite rejects colliding source-record product identities')
