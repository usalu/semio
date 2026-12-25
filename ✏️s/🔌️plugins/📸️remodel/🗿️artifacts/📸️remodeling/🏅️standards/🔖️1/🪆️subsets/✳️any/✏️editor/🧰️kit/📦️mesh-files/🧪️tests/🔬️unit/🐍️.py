# 🛰️ Independent LAS 1.2 reader for the oracle: a LAS file on stdin, its header and points as JSON on stdout.
import json, struct, sys

data = sys.stdin.buffer.read()
assert data[:4] == b"LASF"
header_size, offset = struct.unpack_from("<H", data, 94)[0], struct.unpack_from("<I", data, 96)[0]
kind, length, count = struct.unpack_from("<BHI", data, 104)
scale = struct.unpack_from("<3d", data, 131)
origin = struct.unpack_from("<3d", data, 155)
extent = struct.unpack_from("<6d", data, 179)
assert header_size == offset and len(data) == offset + length * count
points = []
for index in range(count):
    at = offset + index * length
    grid = struct.unpack_from("<3i", data, at)
    color = struct.unpack_from("<3H", data, at + 20)
    points.append({"position": [grid[a] * scale[a] + origin[a] for a in range(3)], "color": [c >> 8 for c in color]})
json.dump({"version": f"{data[24]}.{data[25]}", "format": kind, "min": list(extent[1::2]), "max": list(extent[0::2]), "points": points}, sys.stdout)
