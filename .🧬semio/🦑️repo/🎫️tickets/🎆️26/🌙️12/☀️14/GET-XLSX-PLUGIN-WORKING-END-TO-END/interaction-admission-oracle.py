import json
import jsonschema
from pathlib import Path
rows = json.loads(Path(__file__).with_name('interaction-admission-cases.json').read_text())
jsonschema.validate(rows, {'type': 'array', 'minItems': 1, 'items': {'type': 'object', 'required': ['name', 'reserved', 'bound', 'cancelled', 'queued', 'issuer', 'currentIssuer', 'leaseCurrent'], 'properties': {'name': {'type': 'string'}, 'reserved': {'type': ['integer', 'null']}, 'bound': {'type': ['integer', 'null']}, 'cancelled': {'type': 'boolean'}, 'queued': {'type': 'boolean'}, 'issuer': {'type': 'integer'}, 'currentIssuer': {'type': 'integer'}, 'leaseCurrent': {'type': 'boolean'}}, 'additionalProperties': False}})
for row in rows:
    expected = row['reserved'] is not None and row['reserved'] == row['bound'] and not row['cancelled'] and row['issuer'] == row['currentIssuer'] and row['leaseCurrent']
    assert expected == row['queued'], row['name']
print(f"{len(rows)} admission cases passed")
