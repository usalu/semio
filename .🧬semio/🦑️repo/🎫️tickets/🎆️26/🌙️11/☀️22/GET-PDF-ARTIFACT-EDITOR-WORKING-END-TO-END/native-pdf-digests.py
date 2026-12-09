import hashlib
import json
from pathlib import Path

rows = json.loads(Path(__file__).with_suffix('.json').read_text(encoding='utf-8'))
for row in rows:
    assert hashlib.sha256(row['payload'].encode('utf-8')).hexdigest() == row['sha256']
print(f'{len(rows)} SHA-256 vectors verified with Python hashlib')
