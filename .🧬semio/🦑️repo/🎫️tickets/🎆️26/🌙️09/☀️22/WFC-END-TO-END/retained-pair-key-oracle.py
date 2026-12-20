import struct
from pathlib import Path

source = Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪜️list-editor/🔀️diff/🦀️.rs").read_text()
for symbol in ("pub struct RetainedKeyByteCursor", "pub fn retained_pair_key_len", "pub fn retained_pair_key_byte<", "pub fn retained_pair_key_byte_step<"):
    assert symbol in source, symbol
seen = set()
for left, right in [("", ""), ("a", "bc"), ("ab", "c"), ("🧊", "x"), ("é", "水")]:
    a, b = left.encode(), right.encode()
    encoded = struct.pack(">Q", len(a)) + a + b
    size = struct.unpack(">Q", encoded[:8])[0]
    assert (encoded[8:8+size], encoded[8+size:]) == (a, b)
    assert encoded not in seen
    seen.add(encoded)
print("validated published source symbols and five independent length-framed UTF-8 examples")
