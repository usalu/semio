"""Check both table-pick fixtures against the closed schema and UTF-8 framing."""
import json
from pathlib import Path
from jsonschema import Draft202012Validator
root = Path('🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick')
schema = json.loads((root / '🔣️.schema.json').read_text())
fixture = json.loads((root / '🧪️tests/🧫️fixtures/table-cell-pick.json').read_text())
renderer = json.loads(Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/active-table-cell.json').read_text())
Draft202012Validator.check_schema(schema)
validator = Draft202012Validator(schema)
for case in fixture['cases']:
    pick = {key: case[key] for key in ('row','column','window','table','scope')}
    validator.validate(pick)
    wire = f"table-cell:{pick['row']}:{pick['column']}:{len(pick['window'].encode())}:{len(pick['table'].encode())}:{pick['window']}{pick['table']}{pick['scope']}"
    assert wire == case['id']
    assert not validator.is_valid({**pick, 'operation':'1'})
for case in renderer['cases']:
    last = renderer['picks'][case['ids'][-1]] if case['ids'] else None
    expected = case['ids'][-1] if last and last['window'] == case['window'] else None
    assert expected == case['pick'], case['name']
print(f"validated {len(fixture['cases'])} canonical picks and {len(renderer['cases'])} renderer selection cases")
