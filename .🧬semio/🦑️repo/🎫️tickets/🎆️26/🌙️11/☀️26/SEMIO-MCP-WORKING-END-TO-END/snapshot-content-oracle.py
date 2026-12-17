import hashlib, json, struct
from pathlib import Path
root = Path(__file__).resolve().parents[7]
path = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧬️schema/📄️artifact-tool-schemas/snapshot-content-cases.json'
rows = json.loads(path.read_text())
for row in rows:
    pack, spr = bytes(row['pack']), bytes(row['spr'])
    digest = hashlib.sha256(b'semio.mcp.snapshot-content/v1\0' + struct.pack('>Q',len(pack)) + pack + struct.pack('>Q',len(spr)) + spr).hexdigest()
    assert digest == row['digest'], row['id']
assert rows[1]['digest'] != rows[2]['digest']
print(f'Python hashlib: {len(rows)} framed snapshot pairs passed')
