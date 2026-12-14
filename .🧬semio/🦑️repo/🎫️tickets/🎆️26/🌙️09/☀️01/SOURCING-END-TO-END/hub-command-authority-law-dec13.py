import json
import pathlib
import sqlite3
import sys

root = pathlib.Path.cwd()
base = pathlib.Path(__file__).parent
cases = json.loads((base / 'hub-command-authority-cases-dec13.json').read_text())['cases']
command = (root / '🌎️hub/🎛️commands/🏷️trusted-catalog/🟦️.ts').read_text()
scopes = {
 'preflight': command.split('export class TrustedCatalogPreflightScript', 1)[1].split('export class TrustedCatalogBootstrapScript', 1)[0],
 'bootstrap': command.split('export class TrustedCatalogBootstrapScript', 1)[1],
 'retained': (root / '🌎️hub/🎛️commands/🏷️trusted-catalog/🧩️retained-preflight/🟦️.ts').read_text(),
 'materializer': (root / '🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts').read_text(),
 'producer': (root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏭️fresh-component/🟦️.ts').read_text(),
}
db = sqlite3.connect(':memory:')
db.executescript('CREATE TABLE expectation(case_id TEXT, fragment TEXT, required INTEGER, present INTEGER);')
for case in cases:
 for required, key in [(1, 'required'), (0, 'forbidden')]:
  for fragment in case[key]:
   db.execute('INSERT INTO expectation VALUES (?, ?, ?, ?)', (case['id'], fragment, required, int(fragment in scopes[case['scope']])))
failures = db.execute('SELECT case_id, fragment, required FROM expectation WHERE required != present').fetchall()
for failure in failures:
 print('FAIL', failure)
if failures:
 sys.exit(1)
print('SQLite command authority law:', db.execute('SELECT COUNT(*) FROM expectation').fetchone()[0], 'expectations passed')
