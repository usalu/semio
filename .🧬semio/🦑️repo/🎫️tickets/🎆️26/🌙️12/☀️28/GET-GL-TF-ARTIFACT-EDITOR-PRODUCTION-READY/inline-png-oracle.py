import base64
import binascii
import json
import struct
import sys
from pathlib import Path

PNG_MAGIC = bytes.fromhex("89504e470d0a1a0a")
U64 = (1 << 64) - 1
CONTENT_MULTIPLIER = 0x9E3779B97F4A7C15


def content_key(data):
    words = [len(data)]
    aligned = len(data) - len(data) % 8
    words.extend(word for (word,) in struct.iter_unpack("<Q", data[:aligned]))
    words.extend(data[aligned:])
    state = 0
    for word in words:
        product = ((state ^ word) * CONTENT_MULTIPLIER) & U64
        state = ((product << 29) | (product >> 35)) & U64
    return f"{state:016x}"


def canonical_png(uri):
    header, _, payload = uri.partition(",")
    if not header.lower().endswith(";base64"):
        return None
    try:
        data = base64.b64decode(payload, validate=True)
    except binascii.Error:
        return None
    if base64.b64encode(data).decode() != payload or not data.startswith(PNG_MAGIC):
        return None
    return data


fixture = json.loads(Path(sys.argv[1]).read_text())
for case in fixture["cases"]:
    data = canonical_png(case["uri"])
    assert data is not None, case["uri"]
    assert len(data) == case["length"], case
    assert content_key(data) == case["key"], case
    size = list(struct.unpack_from(">II", data, 16)) if len(data) >= 24 else None
    assert size == case["size"], case
for uri in fixture["fallback"]:
    assert canonical_png(uri) is None, uri
print(f'Python confirmed {len(fixture["cases"])} PNG keys and {len(fixture["fallback"])} fallback cases.')
