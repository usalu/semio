from pathlib import Path
import hashlib, json

rows = json.loads((Path(__file__).parent / '🗑️generated/din18599-candidates.json').read_text())
def check(row):
    raw = Path(row['path']).read_bytes()
    assert hashlib.sha256(raw).hexdigest() == row['sha256'], row['path']
for row in rows: check(row)
for row in rows:
    check(row)
    Path(row['path']).write_text(row['text'])
print(len(rows), 'guarded canonical DIN18599 fixture wires applied')
