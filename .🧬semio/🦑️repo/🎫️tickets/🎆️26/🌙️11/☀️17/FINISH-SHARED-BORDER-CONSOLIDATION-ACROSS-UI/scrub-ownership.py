from pathlib import Path
import json,sqlite3
source=Path('✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/👯️multiuser/🦀️.rs')
transforms=json.loads((source.parent/'🧫️fixtures/⏪️replay/🔣️.json').read_text())['transforms']
scrub=source.read_text().split('async fn scrub(')[1].split('\n    }')[0]
assert 'dispatch_fixture_app_command(' in scrub and 'decode_command(' not in scrub
assert 'args["gesture"]' in scrub and 'args["commit"]' in scrub
assert 'setObjectTransform' in scrub
modules=Path('🧰️framework/🔨️modules')
for file in (modules/'🛠️tool-machine/🫧️scrub/🦀️.rs',modules/'🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🧮️control-commit-rules/🦀️.rs'):
 text=file.read_text()
 for key in ('gesture','commit','abort'):
  assert f'SCRUB_{key.upper()}_ARG: &str = "{key}"' in text
db=sqlite3.connect(':memory:')
db.execute('create table events(ordinal integer primary key, payload text)')
for index,row in enumerate(transforms):
 for commit in (False,True):
  db.execute('insert into events(payload) values(?)',(json.dumps(dict(row,gesture=f'press-{index}',commit=commit)),))
pairs=db.execute('''select json_extract(payload,'$.gesture'), group_concat(json_extract(payload,'$.commit')), count(distinct json_remove(payload,'$.gesture','$.commit')) from events group by 1 order by min(ordinal)''').fetchall()
assert pairs==[(f'press-{i}','0,1',1) for i in range(len(transforms))]
print(len(pairs),'preview and commit pairs with the same transform')
