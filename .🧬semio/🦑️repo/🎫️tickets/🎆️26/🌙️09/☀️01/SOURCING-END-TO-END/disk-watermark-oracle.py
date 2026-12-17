import copy
import json
from pathlib import Path

from jsonschema import Draft7Validator

root = Path.cwd()
base = root / '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark'
ticket = Path(__file__).parent
schema = json.loads((base / '🧬️schema/🔣️.json').read_text())
policy = json.loads((base / '🔣️.json').read_text())
cases = json.loads((ticket / 'disk-watermark-contract.json').read_text())['cases']
Draft7Validator.check_schema(schema)
validator = Draft7Validator(schema)
for case in cases:
    value = copy.deepcopy(policy)
    action = case['mutation']
    if action == 'admission.extra':
        value['admission']['extra'] = 1
    elif action == 'delete admission.hostEmergencyBytes':
        del value['admission']['hostEmergencyBytes']
    elif action == 'admission.hostEmergencyBytes=-1':
        value['admission']['hostEmergencyBytes'] = -1
    elif action == 'floor.extra':
        value['floor']['extra'] = 1
    elif action == 'images.extra':
        value['images']['extra'] = 1
    elif action == 'floor.sparseImages.0.extra':
        value['floor']['sparseImages'][0]['extra'] = 1
    elif action != 'none':
        raise AssertionError(action)
    actual = validator.is_valid(value)
    assert actual == case['valid'], (case['name'], actual, list(validator.iter_errors(value)))
    print(case['name'], 'PASS')
assert policy['admission']['hostEmergencyBytes'] == 4 * 1024**3
print('authored emergency: 4 GiB')
