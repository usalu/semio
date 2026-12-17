import json
import pathlib
import re
import sqlite3

here = pathlib.Path(__file__).parent
root = pathlib.Path.cwd()
source = next(root.glob('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs')).read_text()
branch = source.split('store::PersistedDocumentHydrationStep::Pending(progress) => {', 1)[1].split('}', 1)[0]
assert re.search(r'PluginLifecycleStep::Progress\(spent\)', branch), 'pending hydration must return actual paid receipt'
db = sqlite3.connect(':memory:')
db.execute('create table cases(name text, items integer, bytes integer, capacity integer, released integer)')
for case in json.loads((here / 'hydration-pending-receipt.json').read_text()):
    db.execute('insert into cases values(?,?,?,?,?)', tuple(case[k] for k in ('name', 'copiedItems', 'copiedBytes', 'capacityBytes', 'releasedBytes')))
assert db.execute('select count(*) from cases where items=0 and bytes=0 and capacity=0 and released=0').fetchone()[0] == 1
assert db.execute('select released from cases where name=?', ('paid retirement',)).fetchone()[0] == 64
print('pending hydration receipt law passed')
