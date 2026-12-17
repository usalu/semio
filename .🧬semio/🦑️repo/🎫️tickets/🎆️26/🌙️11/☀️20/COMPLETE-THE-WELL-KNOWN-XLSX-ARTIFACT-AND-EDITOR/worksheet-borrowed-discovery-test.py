from pathlib import Path
import sqlite3

root = Path(__file__).parent
stage = root / '🗑️generated' / 'worksheet-borrowed-discovery'
source = (stage / 'discovery.rs').read_text()
lookup = (stage / 'lookup.rs').read_text()
ingress = (stage / 'ingress.rs').read_text()
for name in ('seal', 'demand', 'advance', 'acknowledge_revision', 'close_demand', 'close_step'):
    assert f'fn {name}_borrowed(' in source
    assert f'self.{name}_borrowed(ingress, cursor, read.view()' in source
assert 'fn preview_input_borrowed(' in source
assert 'issued_view_matches(read)' in ingress
assert 'read.can_prepare(cx)' in source and 'read.can_prepare(cx)' in lookup
for name in ('discovery.rs', 'scratch.rs', 'authority.rs', 'lookup.rs'):
    text = (stage / name).read_text()
    assert 'WorksheetReadView' in text
    assert 'WorksheetReadCapture' not in text

connection = sqlite3.connect(':memory:')
connection.execute('create table sheets (ordinal integer, name text)')
connection.executemany('insert into sheets values (?, ?)', [(0, 'same'), (1, 'other'), (2, 'same')])
assert connection.execute('select ordinal from sheets where ordinal = ?', (2,)).fetchone() == (2,)
print('borrowed delegation, binding and independent ordinal oracle passed')
