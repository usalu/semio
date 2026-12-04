import hashlib
import json
import sys

with open(sys.argv[1], encoding="utf-8") as source:
    fixture = json.load(source)
rows = [[path, hashlib.sha256(fixture["files"][path].encode()).hexdigest()] for path in sorted(fixture["selected"], key=lambda value: value.encode())]
payload = json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode()
print(hashlib.sha256(payload).hexdigest())
