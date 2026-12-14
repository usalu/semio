import base64
import json
import struct
import zlib
from pathlib import Path

path = Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎨️export-fidelity/🔣️.json")
fixture = json.loads(path.read_text())
data = base64.b64decode(fixture["artifact"]["document"]["links"][0]["proxyDataUrl"].split(",", 1)[1])
position = 8
chunks = []
while position < len(data):
    length = struct.unpack(">I", data[position:position + 4])[0]
    kind = data[position + 4:position + 8]
    body = data[position + 8:position + 8 + length]
    position += length + 12
    if kind == b"IHDR":
        width, height, depth, color, _, _, _ = struct.unpack(">IIBBBBB", body)
    elif kind == b"IDAT":
        chunks.append(body)
raw = zlib.decompress(b"".join(chunks))
assert (width, height, depth, color, raw[0]) == (2, 1, 8, 6, 0)
assert list(raw[1:]) == fixture["artifact"]["originalRgba"]
print("zlib original image oracle: 2 RGBA pixels passed")
