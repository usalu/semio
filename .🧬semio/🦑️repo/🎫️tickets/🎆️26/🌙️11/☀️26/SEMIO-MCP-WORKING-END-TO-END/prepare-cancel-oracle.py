import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔀️dispatch/🧪️tests/🧫️fixtures/prepare-inflight-cancellation.json'
rows = json.loads(fixture.read_text(encoding='utf-8'))
sequence = ['history', 'preview']
for row in rows:
    assert row['commands'] == sequence.index(row['stage'])
print('prepare cancellation fixture passed')
