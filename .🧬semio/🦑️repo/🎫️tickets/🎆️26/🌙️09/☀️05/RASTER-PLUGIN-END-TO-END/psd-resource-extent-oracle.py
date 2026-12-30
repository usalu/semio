"""📏 Independently construct image-resource sections with Python struct."""
from pathlib import Path
import struct

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/resource-extent.txt")
def pad2(data): return data + bytes(len(data) % 2)
for line in fixture.read_text().splitlines():
    version, items, body_expected, framed_expected = line.split("|")
    body = b""
    for item in [] if items == "-" else items.split(","):
        name, length = item.split(":")
        name = b"" if name == "empty" else b"A" * 260 if name == "repeat260" else bytes.fromhex(name)
        name = name[:255]
        data = bytes([7]) * int(length)
        body += b"8BIM" + struct.pack(">H", 1000) + pad2(bytes([len(name)]) + name) + struct.pack(">I", len(data)) + pad2(data)
    body = pad2(body)
    framed = struct.pack(">I", len(body)) + body
    assert len(body) == int(body_expected), line
    assert len(framed) == int(framed_expected), line
print("independent PSD resource extent vectors passed")
