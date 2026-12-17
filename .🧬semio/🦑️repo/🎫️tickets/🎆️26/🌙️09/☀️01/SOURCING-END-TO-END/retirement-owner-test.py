from pathlib import Path
import sqlite3

root = Path.cwd()
modules = root / '🧰️framework/🔨️modules'
decode = modules / '🌱️value/🛬️decode'
source = (decode / '🦀️.rs').read_text()
retirement = (decode / '♻️retirement/🦀️.rs').read_text()
rows = [
    ('decoder owns retirement implementation', '#[path="♻️retirement/🦀️.rs"]' in source and 'mod retirement;' in source),
    ('decoder exports actual retirement controls', all(name in source for name in ('NativeRetirementDecodeControl', 'NativePreparedDecodeControl', 'NativeDecodeCloseControl'))),
    ('inherent methods remain in owned implementation', "impl<'decode> NativeDecodeControl<'decode>" in retirement),
    ('no missing standalone package references', not any('semio-framework-value-native-decoding-retirement' in p.read_text() for p in modules.rglob('Cargo.toml'))),
    ('no missing standalone crate references', not any('semio_framework_value_native_decoding_retirement' in p.read_text() for p in modules.rglob('*.rs'))),
    ('no undefined extension trait import', not any('NativeDecodeWithRetirement' in p.read_text() for p in modules.rglob('*.rs'))),
]
db = sqlite3.connect(':memory:')
db.execute('create table checks(name text, passed integer)')
db.executemany('insert into checks values (?,?)', rows)
failures = list(db.execute('select name from checks where passed = 0 order by name'))
for name, passed in rows:
    print(('PASS ' if passed else 'FAIL ') + name)
if failures:
    raise SystemExit(1)
