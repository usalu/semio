import base64
import json
from pathlib import Path

path = Path(__file__).parent / "🗑️generated/model-e2e-note.jsonl"
with path.open() as stream:
    for line in stream:
        call = json.loads(line)
        if call["call"]["name"] == "artifact_snapshot":
            snapshot = call["reply"]
        elif call["call"]["name"] == "artifact_export":
            export = call["reply"]
            break
assert snapshot["artifactId"] == export["artifactId"]
raw = base64.b64decode(export["untrusted"]["content"]["contentBase64"], validate=True)
assert len(raw) == export["contentBytes"] and raw.startswith(b"pk:")
payload = base64.b64decode(raw[3:], validate=True)
assert payload[0] == 1
cursor = 1
for key in ("pack", "spr"):
    expected = base64.b64decode(snapshot["untrusted"]["content"][key + "Base64"], validate=True)
    size = 0
    for shift in range(0, 64, 7):
        byte = payload[cursor]
        cursor += 1
        size |= (byte & 127) << shift
        if byte < 128:
            break
    assert size == len(expected) == snapshot[key + "Bytes"]
    assert payload[cursor:cursor + size] == expected
    cursor += size
assert payload[cursor:] == bytes([0]), "Note archive must have zero child members and no trailing data"
print("The export contains exactly the snapshot pack and SPR.")
