import json
from pathlib import Path
from jsonschema import Draft202012Validator
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations')
for name in ['➕️insert-cell','✍️set-cell','➕insert-sheet']:
 schema=json.loads((root/name/'🧬️schema/🔣️.json').read_text())
 fragment={'$schema':'https://json-schema.org/draft/2020-12/schema','$defs':schema['$defs'],'$ref':'#/$defs/XlsxCellValue'}
 Draft202012Validator.check_schema(fragment);v=Draft202012Validator(fragment)
 for text in ['2025-03-04','1900-02-29','2025-03-04T15:06:07+02:00']:
  assert v.is_valid({'kind':'isoDate','value':text})
  assert v.is_valid({'kind':'formula','expr':'NOW()','cached':{'kind':'isoDate','value':text}})
 assert not v.is_valid({'kind':'isoDate','value':3})
 assert not v.is_valid({'kind':'isoDate','value':'2025-03-04','extra':1})
print('jsonschema validated direct and cached ISO values and rejected invalid object shapes across three mutation schemas')
