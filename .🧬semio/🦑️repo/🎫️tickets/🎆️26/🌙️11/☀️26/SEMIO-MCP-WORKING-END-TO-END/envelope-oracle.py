import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🚚️transport/🧪️tests/🔣️envelope.json'
data = json.loads(fixture.read_text(encoding='utf-8'))
active = set()
cancelled = set()
errors = []
for request in data['requests']:
    if request.get('jsonrpc') != '2.0':
        if 'id' in request:
            errors.append((-32600, 'jsonrpc must be 2.0'))
        continue
    if request['method'] == 'tools/call' and 'id' in request:
        active.add(request['id'])
    elif request['method'] == 'notifications/cancelled':
        request_id = request.get('params', {}).get('requestId')
        if request_id in active:
            cancelled.add(request_id)
expected = data['expected']
assert errors == [(expected['firstErrorCode'], expected['firstErrorMessage'])]
assert (7 in active) == expected['secondAdmitted']
assert (7 in cancelled) == expected['secondCancelled']
print('envelope fixture passed')
