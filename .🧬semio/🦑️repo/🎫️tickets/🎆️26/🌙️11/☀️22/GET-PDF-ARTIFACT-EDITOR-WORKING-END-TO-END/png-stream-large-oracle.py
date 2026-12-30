"""📐 Verify the large source without materializing its inflated PNG data."""
import hashlib
from pathlib import Path
import struct
import sys
import zlib

path = Path(sys.argv[1])
png = path.read_bytes()
assert png[:8] == b"\x89PNG\r\n\x1a\n"
decoder = zlib.decompressobj()
used = 0
digest = hashlib.sha256()
position = 8
chunks = 0
dimensions = None

def record(block):
    global used
    used += len(block)
    digest.update(block)

while position < len(png):
    size = struct.unpack_from(">I", png, position)[0]
    kind = png[position+4:position+8]
    data = png[position+8:position+8+size]
    assert struct.unpack_from(">I", png, position+8+size)[0] == zlib.crc32(kind+data)
    if kind == b"IHDR":
        assert position == 8
        dimensions = struct.unpack(">IIBBBBB", data)
    elif kind == b"IDAT":
        chunks += 1
        while data:
            record(decoder.decompress(data, 65536))
            data = decoder.unconsumed_tail
    else:
        assert kind == b"IEND" and size == 0 and position+12 == len(png)
    position += size+12

record(decoder.flush())
assert decoder.eof and not decoder.unused_data
assert dimensions == (10000, 4000, 8, 6, 0, 0, 0)
assert used == 4000 * (10000 * 4 + 1)
reference = hashlib.sha256(bytes([1, 9, 18, 27, 255]) + bytes(9999*4))
remaining = bytes([2]) + bytes(10000*4)
for _ in range(3999):
    reference.update(remaining)
assert digest.digest() == reference.digest()
print(f"Exact 40M-pixel PNG verified independently across {chunks} IDAT chunks, CRCs and {used} filtered bytes")
