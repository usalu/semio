from pathlib import Path
import json,sqlite3
f=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🚪️natural-file-law/native-json-refusal.json")
samples=json.loads(f.read_text())['cases']
stmt="""
select case
 when json_type(?, '$') <> 'object' then 'foreign'
 when json_type(?, '$.schema') is not null then case when json_extract(?, '$.schema') = 'energy.model' then 'native' else 'foreign' end
 when json_type(?, '$.Building')='object' then 'energyplus'
 else 'foreign' end
"""
def route(text):
 text=text.removeprefix('\ufeff')
 return db.execute(stmt,(text,)*4).fetchone()[0]
with sqlite3.connect(':memory:') as db:
 checked=0
 for sample in samples:
  code=sample['code']
  if code.endswith('malformed-json'): continue
  expected='foreign' if code.endswith('not-energy-json') else 'energyplus' if sample['id']=='invalid epJSON model' else 'native'
  assert route(sample['text'])==expected,sample
  checked+=1
print(f'{checked} parsed JSON ownership cases match SQLite')
source=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🗂️any/🦀️.rs").read_text()
assert 'map_or_else(|| crate::epjson::is_epjson(&document)' in source,'unqualified foreign objects currently enter the native model reader'
