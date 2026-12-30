"""Lets Apple ImageIO (`sips`, macOS) read every document the encoder wrote and compares its pixels."""
import pathlib, struct, subprocess, sys, zlib


def decode_png(data):
    at, ihdr, idat = 8, None, b""
    while at < len(data):
        n = struct.unpack(">I", data[at:at + 4])[0]
        kind, body = data[at + 4:at + 8], data[at + 8:at + 8 + n]
        ihdr = body if kind == b"IHDR" else ihdr
        idat += body if kind == b"IDAT" else b""
        at += 12 + n
    w, h, depth, colour = struct.unpack(">IIBB", ihdr[:10])
    channels = {0: 1, 2: 3, 4: 2, 6: 4}[colour]
    step, stride, raw, rows, previous = channels * depth // 8, w * channels * depth // 8, zlib.decompress(idat), [], None
    previous = bytes(stride)
    for y in range(h):
        kind, line = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a, b, c = line[i - step] if i >= step else 0, previous[i], previous[i - step] if i >= step else 0
            p = a + b - c
            paeth = a if abs(p - a) <= abs(p - b) and abs(p - a) <= abs(p - c) else b if abs(p - b) <= abs(p - c) else c
            line[i] = (line[i] + [0, a, b, (a + b) // 2, paeth][kind]) & 255
        rows.append(bytes(line))
        previous = line
    return w, h, depth, channels, rows


folder, results = pathlib.Path(sys.argv[1]), {}
for path in sorted(folder.glob("*.ps[db]")):
    name, method = path.stem.rsplit("-", 1)
    out = path.with_suffix(".png")
    ran = subprocess.run(["sips", "-s", "format", "png", str(path), "--out", str(out)], capture_output=True)
    if ran.returncode or not out.exists():
        results[path.name] = "unreadable"
        continue
    w, h, depth, channels, rows = decode_png(out.read_bytes())
    gray = name.startswith("gray")
    worst = 0
    for y in range(h):
        for x in range(w):
            for k in range(min(channels, 1 if gray else 3)):
                value = rows[y][(x * channels + k) * depth // 8]
                worst = max(worst, abs(value - (x // 3 * 17 + y * 5 + k * 70) % 256))
    results[path.name] = "exact" if worst == 0 and (w, h) == (37, 23) else f"max difference {worst} at {w}x{h}x{channels}"
    out.unlink()
for name, result in results.items():
    print(name, result)
print(sum(r == "exact" for r in results.values()), "of", len(results), "exact")


def composite(data):
    psb, channels = data[5] == 2, struct.unpack(">H", data[12:14])[0]
    height, width, depth = struct.unpack(">IIH", data[14:24])
    at = 26
    for wide in (False, False, psb):
        size = 8 if wide else 4
        at += size + int.from_bytes(data[at:at + size], "big")
    method = struct.unpack(">H", data[at:at + 2])[0]
    return method, data[at + 2:], width * depth // 8, height * channels, depth


checked = 0
for path in sorted(folder.glob("*-[23].ps[db]")):
    method, body, row, rows, depth = composite(path.read_bytes())
    raw = composite((folder / f"{path.stem[:-2]}-0{path.suffix}").read_bytes())[1]
    out = bytearray(zlib.decompress(body))
    if method == 3:
        for start in range(0, len(out), row):
            for at in range(start + depth // 8, start + row, depth // 8):
                n = depth // 8
                value = (int.from_bytes(out[at:at + n], "big") + int.from_bytes(out[at - n:at], "big")) % (1 << depth)
                out[at:at + n] = value.to_bytes(n, "big")
    assert bytes(out) == raw and len(raw) == row * rows, path.name
    checked += 1
print(checked, "ZIP composites equal the raw ones after Python zlib")
