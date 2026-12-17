import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🌎️hub/🏗️bootstrap/🔌️document-socket/📦️original-source/🧪️tests/🔣️wire-refusal.json'
data = json.loads(fixture.read_text(encoding='utf-8'))
for row in data['cases']:
    tag, message = next(iter(row['client'].items()))
    expected = {'OriginalError': {'request_id': message['request_id'], 'code': 'Unavailable' if tag == 'OriginalOpen' else 'InvalidRequest'}}
    assert row['server'] == expected
assert data['invalid'][0]['OriginalRead']['length'] == 0
assert data['invalid'][1]['OriginalCancel']['request_id'] > 2 ** 53 - 1
assert not data['invalid'][2]['OriginalOpen']['link_id']
print('original wire refusal fixture passed')
