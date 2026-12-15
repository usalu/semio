from pathlib import Path
import json
import struct

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "🧰️framework").is_dir())
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/📜️event-log-stream/🧫️archive-frame.json"
case = json.loads(fixture.read_text())

def encode(kind, timestamp, primary, secondary):
    key, metadata = case["documentId"].encode(), case["schema"].encode()
    payload = bytes([kind]) + struct.pack("<Q", timestamp)
    payload += struct.pack("<I", len(key)) + key + struct.pack("<I", len(metadata)) + metadata
    payload += struct.pack("<Q", len(primary)) + primary + struct.pack("<Q", len(secondary)) + secondary
    checksum = 0xcbf29ce484222325
    for byte in payload:
        checksum = ((checksum ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    return payload, b"SEMIOEL1" + struct.pack("<QQ", len(payload), checksum) + payload

payload, frame = encode(4, case["timestamp"], bytes.fromhex(case["archiveHex"]), b"")
assert payload.hex() == case["payloadHex"] and frame.hex() == case["frameHex"]
_, pair = encode(1, 43, b"pair", b"spr")
assert pair.hex() == case["pairFrameHex"]
print("archive and pair frames match independent Python struct/FNV")
