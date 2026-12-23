"""Independent reference of the BMP, TIFF, GIF and WebP writers; writes each format's golden fixture."""
import json, os, struct

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)).split("/.🧬semio/")[0], "🧰️framework/🔨️modules/🔲️pixels")
W, H = 8, 4

def source():
    out = []
    for y in range(H):
        for x in range(W):
            if y < 2: out += [255, 0, 0, 255] if x < 4 else [0, 0, 255, 255]
            elif y == 2: out += [x * 36, 255 - x * 36, x * 17, 255]
            else: out += [10, 20, 30, x * 36]
    return bytes(out)

def pixels(data): return [data[i:i + 4] for i in range(0, len(data), 4)]

def bmp(data, w, h):
    size = 122 + 4 * w * h
    head = b"BM" + struct.pack("<IIIIiiHHIIiiII", size, 0, 122, 108, w, -h, 1, 32, 3, 4 * w * h, 2835, 2835, 0, 0)
    head += struct.pack("<IIII", 0xFF0000, 0xFF00, 0xFF, 0xFF000000) + struct.pack("<I", 0x73524742) + bytes(48)
    return head + b"".join(bytes([p[2], p[1], p[0], p[3]]) for p in pixels(data))

def tiff(data, w, h):
    tags = [(256, 4, 1, w), (257, 4, 1, h), (258, 3, 4, 146), (259, 3, 1, 1), (262, 3, 1, 2), (273, 4, 1, 154), (277, 3, 1, 4), (278, 4, 1, h), (279, 4, 1, 4 * w * h), (284, 3, 1, 1), (338, 3, 1, 2)]
    head = b"II" + struct.pack("<HIH", 42, 8, len(tags)) + b"".join(struct.pack("<HHII", *t) for t in tags) + struct.pack("<IHHHH", 0, 8, 8, 8, 8)
    return head + data

def webp(data, w, h):
    bits = []
    def put(value, count): bits.extend((value >> i) & 1 for i in range(count))
    put(0x2F, 8); put(w - 1, 14); put(h - 1, 14); put(1, 1); put(0, 3); put(0, 3)
    for unused in (24, 0, 0, 0):
        put(0, 1); put(8, 4)
        for i in range(12): put(int(i in (2, 11)), 3)
        put(0, 1)
        for symbol in range(256 + unused): put(int(symbol < 256), 1)
    put(1, 4)
    for p in pixels(data):
        for value in (p[1], p[0], p[2], p[3]): put(int(f"{value:08b}"[::-1], 2), 8)
    payload = bytes(sum(bit << i for i, bit in enumerate(bits[at:at + 8])) for at in range(0, len(bits), 8))
    return b"RIFF" + struct.pack("<I", len(payload) + 12) + b"WEBPVP8L" + struct.pack("<I", len(payload)) + payload

BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]

def index(p, x, y):
    if p[3] < 128: return 255
    threshold = (2 * BAYER[(y & 3) * 4 + (x & 3)] + 1) * 255
    level = lambda value, levels: (value * (levels - 1) * 32 + threshold) // (255 * 32)
    return (level(p[0], 6) * 7 + level(p[1], 7)) * 6 + level(p[2], 6)

def gif(data, w, h, band_rows=256, per_call=1024):
    state = {"acc": 0, "pending": 0, "width": 9}
    out = bytearray(b"GIF89a" + struct.pack("<HHBBB", w, h, 0xF7, 0, 0))
    for e in range(256):
        out += bytes([e // 42 * 51, (e // 6 % 7 * 255 + 3) // 6, e % 6 * 51] if e < 252 else [0, 0, 0])
    out += bytes([0x21, 0xF9, 4, 1, 0, 0, 255, 0, 0x2C, 0, 0, 0, 0]) + struct.pack("<HH", w, h) + bytes([0, 8])
    total, at, all_pixels = w * h, 0, pixels(data)
    while at < total:
        end = min(total, (at // w // band_rows + 1) * band_rows * w, at + per_call)
        run = bytearray()
        def code(value):
            state["acc"] |= value << state["pending"]; state["pending"] += state["width"]
            while state["pending"] >= 8:
                run.append(state["acc"] & 255); state["acc"] >>= 8; state["pending"] -= 8
        def widen(nxt):
            if nxt >= 1 << state["width"] and state["width"] < 12: state["width"] += 1
        code(256); state["width"] = 9
        table, nxt, prefix = {}, 258, None
        for position in range(at, end):
            symbol = index(all_pixels[position], position % w, position // w)
            if prefix is None: prefix = symbol; continue
            if (prefix, symbol) in table: prefix = table[(prefix, symbol)]; continue
            code(prefix); widen(nxt); table[(prefix, symbol)] = nxt; nxt += 1; prefix = symbol
        code(prefix); widen(nxt)
        at = end
        if at == total:
            code(257)
            if state["pending"]: run.append(state["acc"] & 255); state["pending"] = 0
        for i in range(0, len(run), 255):
            block = run[i:i + 255]; out += bytes([len(block)]) + block
    return bytes(out + b"\x00\x3b")

NOTES = {
    "bmp": "32-bit BITMAPV4HEADER, top-down rows, channel masks with alpha.",
    "tiff": "Little-endian RGBA, unassociated alpha, one uncompressed strip.",
    "gif": "Fixed 6x7x6 colour cube with 4x4 ordered dithering, alpha below 128 transparent, one LZW run per encode call.",
    "webp": "VP8L literals under one fixed 8-bit prefix code, no transforms.",
}
for name, folder, encode in (("bmp", "🪟️bmp", bmp), ("tiff", "🖼️tiff", tiff), ("gif", "🎞️gif", gif), ("webp", "🕸️webp", webp)):
    data = source()
    fixture = {
        "description": NOTES[name] + " Golden pixels and file are exact bytes. The banded image's byte i is (i * 37 + i / 5) % 256.",
        "golden": {"width": W, "height": H, "pixels": list(data), "fileHex": encode(data, W, H).hex()},
        "banded": {"width": 61, "height": 263, "bandRows": 256},
    }
    with open(os.path.join(ROOT, folder, "✍️encode/🧪️tests/🧫️fixtures/🔣️.json"), "w", encoding="utf8") as f:
        json.dump(fixture, f, ensure_ascii=False); f.write("\n")
    print(name, len(bytes.fromhex(fixture["golden"]["fileHex"])))
