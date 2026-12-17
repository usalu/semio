from pathlib import Path
import sqlite3
import tomllib

root = Path.cwd()
manifest = tomllib.loads((root / 'Cargo.toml').read_text())
base = root / '🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity'
decision = (base / '📏️decision/🦀️.rs').read_text()
decision_manifest = tomllib.loads((base / '📏️decision/📦️packages/🦀️rust/Cargo.toml').read_text())
orphan = '🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/📜️protocol/📦️packages/🦀️rust'
checks = [
    ('orphan absent from workspace', orphan not in manifest['workspace']['members']),
    ('decision package owns source', decision_manifest['lib']['path'] == '../../🦀️.rs'),
    ('decision owns protocol and host pressure', all(x in decision for x in ('fn protocol()', 'pub fn backing_pressure(', 'pub fn admission_host('))),
    ('decision does not require missing protocol crate', not any('capacity-protocol' in name for name in decision_manifest['dependencies'])),
]
db = sqlite3.connect(':memory:')
db.execute('create table checks(name text, passed integer)')
db.executemany('insert into checks values (?,?)', checks)
for name, passed in checks:
    print(('PASS ' if passed else 'FAIL ') + name)
if db.execute('select count(*) from checks where passed = 0').fetchone()[0]:
    raise SystemExit(1)
