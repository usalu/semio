"""📝 Independently classify draft revisions from the checked-in Unicode run fixture."""
import json
from pathlib import Path
import sqlite3

root = Path.cwd()
ticket = Path(__file__).parent
fixture = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🔤️unicode-text/🧪️unicode-text.json'
case = json.loads(fixture.read_text())['setPage']
prior, changed = ('\n'.join(case[key]) for key in ('inserted', 'replaced'))

def revision(text):
    value = 0xcbf29ce484222325
    for byte in text.encode('utf8'):
        value = ((value ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    return format(value, '016x')

db = sqlite3.connect(':memory:')
db.create_function('revision', 1, revision)
query = "select case when ? != revision(?) then 'conflict' when ? = ? then 'no-op' else 'rewrite' end"
for vector in json.loads((ticket / 'page-text-prior-cases.json').read_text()):
    text = prior if vector['text'] == 'prior' else changed
    token = revision(prior) if vector['revision'] == 'current' else revision(changed)
    result = db.execute(query, (token, prior, text, prior)).fetchone()[0]
    assert result == vector['expected'], vector
    print(vector['name'] + ': ' + result)
print('SQLite evaluated four Unicode prior/revision controls')
