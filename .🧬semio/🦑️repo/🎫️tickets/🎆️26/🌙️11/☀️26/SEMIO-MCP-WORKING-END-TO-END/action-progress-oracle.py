import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔀️dispatch/🧪️tests/🧫️fixtures/action-progress.json'
data = json.loads(fixture.read_text(encoding='utf-8'))
phases = ['resolving-component', 'reading-component', 'hashing-component', 'loading-compiled-code', 'compiling-component', 'opening-guest', 'loading-document', 'reading-document']
spans = {'target': (0.0, 0.2), 'prepare': (0.2, 0.8)}
last = {'target': -1.0, 'prepare': -1.0}
output = []
for step in data['steps']:
    start, span = spans[step['scope']]
    progress = start + span * (phases.index(step['phase']) + min(1.0, max(0.0, step['fraction']))) / len(phases)
    if progress > last[step['scope']]:
        last[step['scope']] = progress
        output.append({'message': step['phase'], 'progress': progress})
assert len(output) == len(data['expected'])
for actual, expected in zip(output, data['expected']):
    assert actual['message'] == expected['message']
    assert abs(actual['progress'] - expected['progress']) < 1e-9
assert all(a['progress'] <= b['progress'] for a, b in zip(output, output[1:]))
print('action progress fixture passed')
