import base64, json, struct, sys, zlib

def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

def png(side, tile, pixels):
    out = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", side, side, 8, 6, 0, 0, 0)) + chunk(b"IDAT", b"\x78\x01")
    raw = b""
    for y in range(side):
        for x in range(0, side, tile):
            width = min(tile, side - x)
            payload = (b"\0" if x == 0 else b"") + bytes(pixels[(y * side + x) * 4:(y * side + x + width) * 4])
            last = y + 1 == side and x + width == side
            raw += payload
            out += chunk(b"IDAT", bytes([last]) + struct.pack("<HH", len(payload), len(payload) ^ 0xFFFF) + payload)
    assert zlib.decompress(b"\x78\x01" + b"".join([bytes([1]) + struct.pack("<HH", len(raw), len(raw) ^ 0xFFFF) + raw, struct.pack(">I", zlib.adler32(raw))])) == raw
    return out + chunk(b"IDAT", struct.pack(">I", zlib.adler32(raw))) + chunk(b"IEND", b"")

side, tile = 7, 3
pixels = [(index * 37 + 11) % 256 for index in range(side * side * 4)]
rects = [{"x": 0, "y": 0, "width": 1, "height": 1}, {"x": 2, "y": 3, "width": 4, "height": 2}, {"x": 6, "y": 6, "width": 1, "height": 1}, {"x": 0, "y": 0, "width": 7, "height": 7}]
steps = [{"base64": base64.b64encode(png(side, tile, pixels)).decode()}]
for number, rect in enumerate(rects):
    for y in range(rect["y"], rect["y"] + rect["height"]):
        for x in range(rect["x"], rect["x"] + rect["width"]):
            for channel in range(4):
                pixels[(y * side + x) * 4 + channel] = (number * 53 + x * 7 + y * 13 + channel) % 256
    steps.append({"rect": rect, "value": number, "base64": base64.b64encode(png(side, tile, pixels)).decode()})
json.dump({"side": side, "tile": tile, "steps": steps}, open(sys.argv[1], "w"), indent=2)
