"""🧷️ Validate qualified trace selectors and showcase isolation ownership independently."""
from pathlib import Path
import json,re,sqlite3
root=Path('✏️s/🔌️plugins/📕️norm')
r=Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any")
trace=root/'⚖️compliance/🧭️spec-trace'
vectors=json.loads((trace/'🧪️tests/🔬️unit/🔣️selectors.json').read_text())
fixture=json.loads((r/'🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json').read_text())
items={row['id']:row for row in json.loads((r/'🧭️spec-trace/🔣️.json').read_text())['items']}
with sqlite3.connect(':memory:') as db:
 for selector,id,expected in vectors:
  if '*' in selector:
   pattern=selector.replace('*','?*') if not selector.startswith('*') and '**' not in selector and selector.count('*')<=2 else None
   actual=db.execute('SELECT coalesce(? GLOB ?, 0)',(id,pattern)).fetchone()[0]
  else:
   actual=db.execute("SELECT ? <> '' AND instr(?, ?) > 0",(selector,id,selector)).fetchone()[0]
  assert bool(actual)==expected,(selector,id,expected,actual)
 clauses=[(name,items[name]['realisation']['checks'][0].replace('*','?*')) for name in ('SEI-53','BR-10')]
 observed=db.execute("""
 WITH owner AS (
 SELECT json_extract(value,'$.id') AS id,
        CASE WHEN json_extract(value,'$.buildingId') <> '' THEN 1 ELSE 2 END AS part,
        CASE WHEN json_extract(value,'$.buildingId') <> '' THEN json_extract(value,'$.buildingId') ELSE json_extract(value,'$.bridgeId') END AS host
 FROM json_each(?, '$.isolationSystems')
 ), probes AS (
 SELECT id,host, printf('en1998.%d.isolation.%s.displacement',part,id) AS key FROM owner
 ), clauses(name,selector) AS (VALUES (?,?),(?,?))
 SELECT name, id, key, host FROM clauses JOIN probes ON key GLOB selector ORDER BY 1
 """, [json.dumps(fixture),*clauses[0],*clauses[1]]).fetchall()
 assert observed==[('BR-10','iso-1','en1998.2.isolation.iso-1.displacement','br-1'),('SEI-53','iso-office','en1998.1.isolation.iso-office.displacement','bldg-office')],observed
 print(f'{len(vectors)} independent SQLite selector vectors and {len(observed)} authored showcase isolation links passed')
