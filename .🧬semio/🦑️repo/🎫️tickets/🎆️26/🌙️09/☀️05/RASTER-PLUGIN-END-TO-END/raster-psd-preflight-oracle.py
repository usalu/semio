"""📏 Check Raster's neutral merged-image fixture using independent zlib and framing."""
import json
from pathlib import Path
import struct
import zlib

fixture = Path("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🥞️psd/📤️export/🧪️tests/projection.json")
case = json.loads(fixture.read_text())
rgba = bytes(case["rgba"])
planes = [rgba[channel::4] for channel in range(4)]
assert len(rgba) == case["width"] * case["height"] * 4
assert [list(plane) for plane in planes] == case["planes"]
raw = struct.pack(">H", 0) + b"".join(planes)
compressed = struct.pack(">H", 2) + zlib.compress(b"".join(planes))
rows = [plane[i:i + case["width"]] for plane in planes for i in range(0, len(plane), case["width"])]
packed = [bytes([len(row) - 1]) + row for row in rows]
rle = struct.pack(">H", 1) + b"".join(struct.pack(">H", len(row)) for row in packed) + b"".join(packed)
assert len(raw) == case["compositeExtents"]["raw"]
assert len(rle) <= case["compositeExtents"]["rleMaximum"]
assert len(compressed) <= case["compositeExtents"]["zipMaximum"]
assert zlib.decompress(compressed[2:]) == b"".join(planes)
print("independent Raster PSD preflight fixture passed")
