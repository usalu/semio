from pathlib import Path
import json

fixture = Path("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🗂️design-case-surface/✏️case-edits/🧪️tests/🔬️unit/case-action-payload.json")
case = json.loads(fixture.read_text())
case["labelDe"] *= 200
payload = json.dumps(case, ensure_ascii=False, separators=(",", ":"))
chunks = []
while payload:
    end = min(len(payload.encode()), 512)
    while True:
        try:
            part = payload.encode()[:end].decode()
            break
        except UnicodeDecodeError:
            end -= 1
    chunks.append(part)
    payload = payload[len(part):]
assert len(chunks) > 1 and all(len(chunk.encode()) <= 512 for chunk in chunks)
assert json.loads("".join(chunks)) == case
print(f"Independent JSON oracle verified {len(chunks)} bounded UTF-8 chunks and exact case roundtrip.")
