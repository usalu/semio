from pathlib import Path
import sqlite3

path = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/atomic-requested-event-law.txt')
db = sqlite3.connect(':memory:')
cases = 0
for line in path.read_text().splitlines():
    name, left, right, actor, expected = line.split('|')
    matched, = db.execute('select ? = ? and ? = ?', (bytes.fromhex(left), bytes.fromhex(right), 'actor', actor)).fetchone()
    assert bool(matched) == (expected == 'true'), name
    cases += 1
print(f'{cases} requested atomic event cases matched SQLite')
