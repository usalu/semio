"""🖼️ Judges the end screenshot of each recording by its pixels: the outline's box in the preview and whether its aspect fits the Width value: `pill-drawn.py <recording without extension>...`."""
import json, struct, sys, zlib


def rows(path):
    data = open(path, "rb").read()
    width, height, depth, kind = struct.unpack(">IIBB", data[16:26])
    bpp = {2: 3, 6: 4}[kind]
    stream, at = b"", 8
    while at < len(data):
        size = struct.unpack(">I", data[at:at + 4])[0]
        if data[at + 4:at + 8] == b"IDAT":
            stream += data[at + 8:at + 8 + size]
        at += 12 + size
    raw, previous, stride = zlib.decompress(stream), bytearray(width * bpp), width * bpp
    for y in range(min(height, 760)):
        mode, line = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a, b, c = line[i - bpp] if i >= bpp else 0, previous[i], previous[i - bpp] if i >= bpp else 0
            if mode == 1: line[i] = (line[i] + a) & 255
            elif mode == 2: line[i] = (line[i] + b) & 255
            elif mode == 3: line[i] = (line[i] + (a + b) // 2) & 255
            elif mode == 4:
                p = a + b - c
                near = min((abs(p - a), 0, a), (abs(p - b), 1, b), (abs(p - c), 2, c))[2]
                line[i] = (line[i] + near) & 255
        previous = line
        yield y, line, bpp


for path in sys.argv[1:]:
    value = json.loads(open(path + ".jsonl").readline()).get("value") or 75
    xs, ys = [], []
    for y, line, bpp in rows(path + ".png"):
        if y < 140:
            continue
        for x in range(800, 1430):
            r, g, b = line[x * bpp:x * bpp + 3]
            if r + g + b < 62 or (abs(r - 128) < 10 and abs(g - 128) < 10 and abs(b - 128) < 10):
                xs.append(x), ys.append(y)
    box = (max(xs) - min(xs) + 1, max(ys) - min(ys) + 1) if xs else None
    fits = bool(box) and box[1] > 4 and abs(box[0] / box[1] * 11 - 1 - value) <= max(2.5, value * 0.12)
    print(path.rsplit("/", 1)[-1], "DRAWN" if fits else "not drawn", "box", box, "value", value)
