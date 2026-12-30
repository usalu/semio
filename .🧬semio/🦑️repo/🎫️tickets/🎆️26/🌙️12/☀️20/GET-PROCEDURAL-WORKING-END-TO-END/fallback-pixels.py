"""🔬️ Prints which pixels of a PNG region are lit (r+g+b > 250): `fallback-pixels.py <png> x0 x1 y0 y1`."""
import struct, sys, zlib

data = open(sys.argv[1], "rb").read()
x0, x1, y0, y1 = map(int, sys.argv[2:6])
p, idat = 8, b""
while p < len(data):
    n, kind = struct.unpack(">I4s", data[p:p + 8])
    body = data[p + 8:p + 8 + n]
    if kind == b"IHDR":
        width, height, depth, colour = struct.unpack(">IIBB", body[:10])
    if kind == b"IDAT":
        idat += body
    p += 12 + n
raw, size = zlib.decompress(idat), {2: 3, 6: 4}[colour]
stride, previous = width * size, bytearray(width * size)
for y in range(y1):
    f, line = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
    for i in range(stride):
        a = line[i - size] if i >= size else 0
        b, c = previous[i], previous[i - size] if i >= size else 0
        paeth = a if abs(b - c) <= min(abs(a - c), abs(a + b - 2 * c)) else b if abs(a - c) <= abs(a + b - 2 * c) else c
        line[i] = (line[i] + (0, a, b, (a + b) // 2, paeth)[f]) & 255
    previous = line
    if y >= y0:
        print(y, " ".join(f"{sum(line[x * size:x * size + 3]):3d}" for x in range(x0, x1, 3)))
