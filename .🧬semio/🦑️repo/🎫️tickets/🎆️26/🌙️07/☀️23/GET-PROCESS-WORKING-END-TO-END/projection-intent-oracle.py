import json
import pathlib
import sqlite3

root = pathlib.Path(__file__).parent
cases = json.loads((root / 'projection-intent.fixture.json').read_text())['cases']
db = sqlite3.connect(':memory:')
for case in cases:
    actual = db.execute('select ? and ? and not ? and (? or ? or ?)', (case['sameSource'], case['sameOperation'], case['oppositeLatched'], case['latched'], case['fullyRead'], case['intent'] == 'cancel')).fetchone()[0]
    assert bool(actual) == case['allowed'], case
source = pathlib.Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/projection-owner.rs').read_text()
for required in ('projection_capture_begin_ack', 'projection_capture_begin_cancel', 'mailbox.fully_read()', 'source.matches(cx)', 'self.projection.ack = None', 'self.projection.cancel = None', 'self.projection.cancel.is_none() &&', 'self.projection.ack.is_none() &&'):
    assert required in source, required
print(f'{len(cases)} intent vectors and 8 source assertions passed (SQLite {sqlite3.sqlite_version})')
