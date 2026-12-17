import hashlib, json
from pathlib import Path
fixture = json.loads(Path(__file__).with_name('browser-verify-fixture.json').read_text())
data = fixture['bytesUtf8'].encode()
assert len(data) == fixture['bytes']
assert hashlib.sha256(data).hexdigest() == fixture['sha256']
print('Python hashlib oracle passed')
