"""🔎️ Compares a file the website exported with what an imported test file must look like, without any code of ours.

`python3 site-test-files-check.py <test file name> <exported.png|jpg> [--at X Y] [--full]`

A JPEG export is first decoded by `sips`. The image is looked for at the top left and at the centre of the export unless `--at` says where it is."""

import json, os, pathlib, struct, subprocess, sys, tempfile, zlib

FILES = pathlib.Path(os.environ.get("SITE_TEST_FILES", "/private/tmp/site-test-files"))


def read_png(path):
    """8-bit RGB or RGBA non-interlaced PNG to (width, height, RGBA bytes)."""
    data = path.read_bytes()
    at, idat, header, palette, alpha = 8, [], None, None, b""
    while at < len(data):
        length, kind = struct.unpack(">I4s", data[at:at + 8])
        body = data[at + 8:at + 8 + length]
        if kind == b"IHDR":
            header = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat.append(body)
        elif kind == b"PLTE":
            palette = body
        elif kind == b"tRNS":
            alpha = body
        at += 12 + length
    width, height, depth, colour, _, _, interlace = header
    assert interlace == 0 and depth in (8, 16)
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[colour]
    step = channels * depth // 8
    stride, raw = width * step, zlib.decompress(b"".join(idat))
    prior, out = bytearray(stride), bytearray()
    for y in range(height):
        start = y * (stride + 1)
        mode, line = raw[start], bytearray(raw[start + 1:start + 1 + stride])
        if mode:
            for i in range(stride):
                a = line[i - step] if i >= step else 0
                b = prior[i]
                c = prior[i - step] if i >= step else 0
                if mode == 1:
                    p = a
                elif mode == 2:
                    p = b
                elif mode == 3:
                    p = (a + b) // 2
                else:
                    q = a + b - c
                    pa, pb, pc = abs(q - a), abs(q - b), abs(q - c)
                    p = a if pa <= pb and pa <= pc else b if pb <= pc else c
                line[i] = (line[i] + p) & 255
        prior = line
        for x in range(width):
            sample = line[x * step:(x + 1) * step]
            if depth == 16:
                sample = [((sample[2 * i] << 8 | sample[2 * i + 1]) + 128) // 257 for i in range(channels)]
            if colour == 0:
                out += bytes((sample[0],) * 3 + (255,))
            elif colour == 2:
                out += bytes(sample) + b"\xff"
            elif colour == 3:
                i = sample[0]
                out += palette[3 * i:3 * i + 3] + bytes((alpha[i] if i < len(alpha) else 255,))
            elif colour == 4:
                out += bytes((sample[0],) * 3 + (sample[1],))
            else:
                out += bytes(sample)
    return width, height, bytes(out)


def rgba(path, folder):
    if path.suffix.lower() != ".png":
        target = pathlib.Path(folder, path.name + ".png")
        subprocess.run(["sips", "-s", "format", "png", str(path), "--out", str(target)], check=True, capture_output=True)
        path = target
    return read_png(path)


def differs(got, want):
    return abs(got[3] - want[3]) if want[3] == 0 else max(abs(a - b) for a, b in zip(got, want))


def main(arguments):
    name, export = arguments[0], pathlib.Path(arguments[1])
    case = next(c for c in json.loads((FILES / "expected.json").read_text())["cases"] if c["file"] == name)
    if case["expect"] != "imported":
        sys.exit(f"{name} must be refused, so there is nothing to compare")
    with tempfile.TemporaryDirectory() as folder:
        width, height, pixels = rgba(export, folder)
        tolerance = case["tolerance"] + (10 if export.suffix.lower() != ".png" else 1)
        offsets = [(0, 0), ((width - case["width"]) // 2, (height - case["height"]) // 2)]
        if "--at" in arguments:
            i = arguments.index("--at")
            offsets = [(int(arguments[i + 1]), int(arguments[i + 2]))]
        results = []
        for dx, dy in offsets:
            rows = []
            for x, y, *want in case["samples"]:
                px, py = x + dx, y + dy
                if 0 <= px < width and 0 <= py < height:
                    got = list(pixels[(py * width + px) * 4:(py * width + px) * 4 + 4])
                    rows.append((x, y, want, got, differs(got, want)))
            results.append((sum(row[4] > tolerance for row in rows) if rows else 99, dx, dy, rows))
        bad, dx, dy, rows = min(results, key=lambda r: r[0])
        print(f"export {width}x{height}, image {case['width']}x{case['height']} taken at {dx},{dy}, tolerance {tolerance}")
        for x, y, want, got, delta in rows:
            print(f"  {x},{y}: expected {want} got {got} {'ok' if delta <= tolerance else 'DIFFERENT'}")
        if len(rows) < len(case["samples"]):
            print(f"  {len(case['samples']) - len(rows)} samples lie outside the export")
        if "--full" in arguments:
            source = FILES / name
            sw, sh, reference = rgba(source, folder) if source.suffix.lower() != ".png" else read_png(source)
            if (sw, sh) != (case["width"], case["height"]):
                sys.exit("--full does not turn rotated sources; use the samples")
            worst = count = 0
            for y in range(max(0, -dy), min(sh, height - dy)):
                for x in range(max(0, -dx), min(sw, width - dx)):
                    i, j = ((y + dy) * width + x + dx) * 4, (y * sw + x) * 4
                    delta = differs(pixels[i:i + 4], reference[j:j + 4])
                    worst, count = max(worst, delta), count + (delta > tolerance)
            print(f"  whole image: largest difference {worst}, pixels over tolerance {count}")
            bad += count
        print("PASS" if not bad else "FAIL")
        return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
