import base64, ctypes, json, pathlib, sys
root = pathlib.Path(__file__).parent
fixture = json.loads(pathlib.Path(sys.argv[1]).read_text())
raw = base64.b64decode("UklGRj4AAABXRUJQVlA4TDIAAAAvD8ADEAoFbRs5YJ/k87vxE0DUnqLkpuv9nwC2jsvM5URySxFwzycsyb30B/TYAhVbAQ==")
assert raw[12:16] == b"VP8L"
case = next(v for v in fixture["valid"] if v.get("reference"))
assert list(raw[20:25]) == case["bytes"]
file = root / "🗑️generated" / "vp8l-reference.webp"
file.write_bytes(raw)
library = ctypes.CDLL(str(root / "🗑️generated" / "vp8l-imageio-reference.dylib"))
library.inspect.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_int), ctypes.POINTER(ctypes.c_int)]
width, height = ctypes.c_int(), ctypes.c_int()
assert library.inspect(str(file).encode(), ctypes.byref(width), ctypes.byref(height)) == 0
assert (width.value, height.value) == (case["width"], case["height"])
print("independent ImageIO decoded VP8L reference:", width.value, height.value)

import struct
bits = [0, 0, 0] + [1, 0, 0, 0] * 3 + [1, 0, 1] + [1] * 8 + [1, 0, 0, 0]
packed = bytes(sum(bit << i for i, bit in enumerate(bits[k:k+8])) for k in range(0, len(bits), 8))
payload = bytes.fromhex("2f00000000") + packed
assert payload.hex() == "2f000000008888fe07"
chunk = b"VP8L" + struct.pack("<I", len(payload)) + payload + bytes(len(payload) % 2)
file.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(chunk)) + b"WEBP" + chunk)
width, height = ctypes.c_int(), ctypes.c_int()
assert library.inspect(str(file).encode(), ctypes.byref(width), ctypes.byref(height)) == 0
assert (width.value, height.value) == (1, 1)
print("independent ImageIO decoded synthetic simple-prefix VP8L: 1 1")

bits = [0,0,0] + [0] + [0,0,0,0] + [0,0,0]*2 + [1,0,0]*2 + [1] + [0,0,0] + [0,0] + [1,1] + [1,0,0,0]*2 + [1,0,1] + [1]*8 + [1,0,0,0] + [0]
packed = bytes(sum(bit << i for i, bit in enumerate(bits[k:k+8])) for k in range(0, len(bits), 8))
payload = bytes.fromhex("2f00000000") + packed
assert payload.hex() == "2f000000000040121cd1ff00"
chunk = b"VP8L" + struct.pack("<I", len(payload)) + payload + bytes(len(payload) % 2)
file.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(chunk)) + b"WEBP" + chunk)
width, height = ctypes.c_int(), ctypes.c_int()
assert library.inspect(str(file).encode(), ctypes.byref(width), ctypes.byref(height)) == 0
assert (width.value, height.value) == (1, 1)
print("independent ImageIO decoded synthetic normal-prefix VP8L: 1 1")

bits = [0,0,0]+[0]+[0,0,0,0]+[1,0,0]+[0,0,0]+[0,0,0]+[1,0,0]+[1]+[0,0,0]+[1,0]+[0,1,0,0,0,0]+[1,0,0,0]*2+[1,0,1]+[1]*8+[1,0,0,0]+[0]
packed = bytes(sum(bit << i for i, bit in enumerate(bits[k:k+8])) for k in range(0, len(bits), 8))
payload = bytes.fromhex("2f00000000") + packed
assert payload.hex() == "2f000000000001120911fd0f"
chunk = b"VP8L" + struct.pack("<I", len(payload)) + payload + bytes(len(payload) % 2)
file.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(chunk)) + b"WEBP" + chunk)
width, height = ctypes.c_int(), ctypes.c_int()
assert library.inspect(str(file).encode(), ctypes.byref(width), ctypes.byref(height)) == 0
assert (width.value, height.value) == (1, 1)
print("independent ImageIO decoded VP8L normal repeat-token tree: 1 1")

payload = bytes.fromhex("2f000000000001120911fd8f")
chunk = b"VP8L" + struct.pack("<I", len(payload)) + payload + bytes(len(payload) % 2)
file.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(chunk)) + b"WEBP" + chunk)
library.rgba.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_ubyte)]
pixel = (ctypes.c_ubyte * 4)()
assert library.rgba(str(file).encode(), pixel) == 0
assert list(pixel) == [0, 4, 0, 255]
print("independent ImageIO decoded VP8L literal RGBA:", list(pixel))

payload = bytes.fromhex("2f00000000684b2f3ad4ff00")
chunk = b"VP8L" + struct.pack("<I", len(payload)) + payload + bytes(len(payload) % 2)
file.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(chunk)) + b"WEBP" + chunk)
pixel = (ctypes.c_ubyte * 4)()
assert library.rgba(str(file).encode(), pixel) == 0
assert list(pixel) == [23,45,67,255]
print("independent ImageIO decoded distinct VP8L channels:", list(pixel))

payload = bytes.fromhex("2f03000000000812facfd68b0ef53f05")
chunk = b"VP8L" + struct.pack("<I", len(payload)) + payload + bytes(len(payload) % 2)
file.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(chunk)) + b"WEBP" + chunk)
library.rgba_row.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_ubyte)]
row = (ctypes.c_ubyte * 16)()
assert library.rgba_row(str(file).encode(), row) == 0
assert list(row) == [23,0,67,255] * 4
print("independent ImageIO decoded overlapping VP8L row:", list(row))

payload = bytes.fromhex("2f05000000000812faefd68b0ef53f05")
chunk = b"VP8L" + struct.pack("<I", len(payload)) + payload + bytes(len(payload) % 2)
file.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(chunk)) + b"WEBP" + chunk)
library.rgba_six.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_ubyte)]
row = (ctypes.c_ubyte * 24)()
assert library.rgba_six(str(file).encode(), row) == 0
assert list(row) == [23,0,67,255] * 6
print("independent ImageIO decoded extra-bit overlapping VP8L row:", list(row))

payload = bytes.fromhex("2f00000000455b7ad1a1fe07")
chunk = b"VP8L" + struct.pack("<I", len(payload)) + payload + bytes(len(payload) % 2)
file.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(chunk)) + b"WEBP" + chunk)
pixel = (ctypes.c_ubyte * 4)()
assert library.rgba(str(file).encode(), pixel) == 0
assert list(pixel) == [68,45,112,255]
print("independent ImageIO decoded subtract-green VP8L:", list(pixel))

payload = bytes.fromhex("2f000000004529aa5ff8fe07")
chunk = b"VP8L" + struct.pack("<I", len(payload)) + payload + bytes(len(payload) % 2)
file.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(chunk)) + b"WEBP" + chunk)
pixel = (ctypes.c_ubyte * 4)()
assert library.rgba(str(file).encode(), pixel) == 0
assert list(pixel) == [14,20,4,255]
print("independent ImageIO decoded subtract-green wrap:", list(pixel))
