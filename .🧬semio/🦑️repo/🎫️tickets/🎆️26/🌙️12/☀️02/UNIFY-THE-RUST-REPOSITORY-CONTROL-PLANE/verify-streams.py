"""📏 Verify the neutral capture bounds with Python byte-stream semantics."""
from pathlib import Path
import json

root = next(p for p in Path(__file__).resolve().parents if (p / 'Cargo.toml').exists())
fixture = next(root.glob('🧰️framework/🛍️products/*repo/*modules/🔌️mcp/🧪️tests/🧫️fixtures/build-output.json'))
for case in json.loads(fixture.read_text())['cases']:
    data = b''.join(part.encode() for part in case['chunks'])
    assert len(data) == case['bytes']
    assert data[:case['headLimit']].decode() == case['head']
    assert data[len(data) - min(len(data), case['tailLimit']):].decode() == case['tail']
    assert (len(data) > case['tailLimit']) == case['truncated']
print('5 capture vectors verified')
