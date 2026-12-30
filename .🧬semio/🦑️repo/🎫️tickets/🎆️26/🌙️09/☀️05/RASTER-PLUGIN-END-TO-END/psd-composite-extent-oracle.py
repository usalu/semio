"""📏 Independently check composite framing against zlib and literal PackBits."""
from pathlib import Path
import struct
import zlib

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/composite-extent.txt")
for line in fixture.read_text().splitlines():
    version, depth, width, height, count, method, exact, bound = line.split("|")
    depth, width, height, count, bound = map(int, (depth, width, height, count, bound))
    row = bytes(width * (depth // 8))
    data = row * height * count
    if method == "raw":
        encoded = struct.pack(">H", 0) + data
    elif method == "zip":
        encoded = struct.pack(">H", 2) + zlib.compress(data)
        assert zlib.decompress(encoded[2:]) == data
    else:
        chunks = [row[i:i + 128] for i in range(0, len(row), 128)]
        packed = b"".join(bytes([len(chunk) - 1]) + chunk for chunk in chunks)
        counts = struct.pack(">I" if version == "psb" else ">H", len(packed)) * (height * count)
        encoded = struct.pack(">H", 1) + counts + packed * (height * count)
    assert len(encoded) <= bound, (line, len(encoded))
    if exact != "-":
        assert len(encoded) == int(exact)
print("independent composite extent vectors passed")
