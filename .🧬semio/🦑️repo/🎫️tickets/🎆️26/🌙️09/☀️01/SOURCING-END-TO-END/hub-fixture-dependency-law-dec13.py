import json
import pathlib
import sqlite3
import sys
import tomllib

base = pathlib.Path(__file__).parent
root = pathlib.Path.cwd()
manifest = tomllib.loads((root / '🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/📦️packages/🦀️rust/Cargo.toml').read_text())
name = 'semio-hub-stdio-catalog'
production = manifest['dependencies'].get(name, {})
dev = manifest.get('dev-dependencies', {}).get(name, {})
feature = manifest.get('features', {}).get('integration-fixtures', [])
cases = json.loads((base / 'hub-fixture-dependency-cases-dec13.json').read_text())['cases']
db = sqlite3.connect(':memory:')
db.execute('CREATE TABLE scenario (id TEXT, fixture INTEGER, testing INTEGER, expected INTEGER)')
db.executemany('INSERT INTO scenario VALUES (:id,:feature,:test,:linked)', cases)
optional = bool(production.get('optional'))
feature_edge = 'dep:' + name in feature
dev_edge = dev.get('workspace') is True
rows = db.execute('SELECT id FROM scenario WHERE expected != (NOT ? OR (fixture AND ?) OR (testing AND ?))', (optional, feature_edge, dev_edge)).fetchall()
assert production.get('workspace') is True
assert dev_edge
assert 'semio-hub-trusted-catalog-contract/integration-fixtures' in feature
if rows:
 print('fixture dependency mismatches:', rows)
 sys.exit(1)
print('SQLite/TOML fixture dependency law:', len(cases), 'scenarios passed')
