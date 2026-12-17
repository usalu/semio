import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔀️dispatch/🧪️tests/🧫️fixtures/target-cancellation.json'
case = json.loads(fixture.read_text(encoding='utf-8'))
assert case['cancelledCode'] == 'CANCELLED'
assert case['firstInstance'] == 2 ** 31
assert all(case[field] for field in ('artifact', 'plugin', 'app', 'capability'))
print('target cancellation fixture passed')
