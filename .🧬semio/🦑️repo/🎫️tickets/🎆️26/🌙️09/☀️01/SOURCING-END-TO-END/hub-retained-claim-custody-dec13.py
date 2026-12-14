import json
import pathlib
import sqlite3
import sys

root = pathlib.Path.cwd()
base = pathlib.Path(__file__).parent
case = json.loads((base / 'hub-retained-claim-custody-dec13.json').read_text())
source = (root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained/🟦️.ts').read_text()
name = 'export async function withPreparedRetainedComponentClaimV1'
pos = source.find(name)
body = source[pos:] if pos >= 0 else ''
db = sqlite3.connect(':memory:')
db.execute('CREATE TABLE check_row (group_id TEXT, ordinal INTEGER, fragment TEXT, pos INTEGER)')
for group, subject in [('required', body), ('retained', source)]:
 for index, value in enumerate(case[group]):
  db.execute('INSERT INTO check_row VALUES (?, ?, ?, ?)', (group, index, value, subject.find(value)))
fail = db.execute('SELECT group_id, fragment FROM check_row WHERE pos < 0').fetchall()
fail += db.execute("SELECT a.group_id, a.fragment FROM check_row a JOIN check_row b ON a.group_id=b.group_id AND b.ordinal=a.ordinal+1 WHERE a.group_id='required' AND a.pos>=0 AND b.pos>=0 AND a.pos>=b.pos").fetchall()
if fail:
 print('Custody law failed:', fail)
 sys.exit(1)
print('SQLite custody law: all', db.execute('SELECT count(*) FROM check_row').fetchone()[0], 'source and ordered custody requirements passed')
