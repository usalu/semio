"""🧪️ Writes the raster import test files and their expected results with the standard library, `sips` and `osascript`.

`python3 site-test-files-generate.py <ticket folder>` fills `/private/tmp/site-test-files` (outside the replicated checkout) and writes the table into the ticket folder."""

import importlib.util, json, pathlib, random, struct, subprocess, sys, zlib

SPEC = importlib.util.spec_from_file_location("check", pathlib.Path(__file__).with_name("site-test-files-check.py"))
CHECK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)
read_png = CHECK.read_png

TICKET = pathlib.Path(sys.argv[1]).resolve()
OUT = CHECK.FILES
WORK = OUT / "sources"
WORK.mkdir(parents=True, exist_ok=True)


def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


def png(path, width, height, rows, depth=8, colour=2, extra=()):
    packer, body = zlib.compressobj(6), []
    for row in rows:
        body.append(packer.compress(b"\0" + row))
    body.append(packer.flush())
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, depth, colour, 0, 0, 0)) + b"".join(chunk(k, d) for k, d in extra) + chunk(b"IDAT", b"".join(body)) + chunk(b"IEND", b""))


def photo(width, height, seed=1, grain_levels=7):
    """A smooth sky-and-ground gradient with light grain, one saturated disc and a white and a black square for orientation."""
    rng = random.Random(seed)
    grain = [bytes(rng.randrange(grain_levels) for _ in range(width * 3)) for _ in range(31)]
    base_red = [40 + 150 * x // width for x in range(width)]
    for y in range(height):
        t = y * 256 // height
        green = 90 + t * 100 // 256
        blue = 220 - t * 160 // 256
        row = bytearray()
        for red in base_red:
            row += bytes((red, green, blue))
        cy, radius = height // 3, height // 8
        if abs(y - cy) < radius:
            half = int((radius * radius - (y - cy) ** 2) ** 0.5)
            left, right = max(0, width * 2 // 3 - half), min(width, width * 2 // 3 + half)
            row[left * 3:right * 3] = bytes((245, 200, 30)) * (right - left)
        mark = max(4, min(width, height) // 10)
        if y < mark:
            row[0:mark * 3] = b"\xff" * (mark * 3)
        if y >= height - mark:
            row[(width - mark) * 3:width * 3] = bytes(mark * 3)
        noise = grain[rng.randrange(31)]
        yield bytes(min(255, a + b) for a, b in zip(row, noise))


def noise(width, height, levels, seed):
    rng = random.Random(seed)
    table = bytes((i % levels) * (255 // (levels - 1)) for i in range(256))
    for _ in range(height):
        yield rng.randbytes(width * 3).translate(table)


def sips(*arguments):
    subprocess.run(["sips", *map(str, arguments)], check=True, capture_output=True)


def decoded(path):
    """macOS's own decode of a file, as (width, height, RGBA bytes) in stored orientation."""
    target = WORK / (path.name + ".oracle.png")
    sips("-s", "format", "png", path, "--out", target)
    return read_png(target)


def points(width, height):
    mark = max(4, min(width, height) // 10) // 2
    return [(mark, mark), (width // 2, height // 2), (width * 2 // 3, height // 3), (width - 1 - mark, height - 1 - mark), (width // 4, height * 3 // 4)]


def sample(width, height, rgba):
    return [[x, y, *rgba[(y * width + x) * 4:(y * width + x) * 4 + 4]] for x, y in points(width, height)]


CASES = []


BUDGET, ONE_IMAGE = 73_400_320, 66_977_792


def imported(name, width, height, samples, tolerance=0, note=""):
    stored = (width * height * 4 + 2) // 3 * 4
    if stored > min(BUDGET, ONE_IMAGE):
        refused(name, f"raster.image.too-large: Image of {width} × {height} pixels refused: {stored} bytes, … of {BUDGET} are free. Scale it down to at most … pixels. (the generic notice may show instead)", f"over the image budget: {width}×{height}, samples in expected.json. {note}")
        CASES[-1].update(width=width, height=height, tolerance=tolerance, samples=samples)
        return
    CASES.append({"file": name, "expect": "imported", "width": width, "height": height, "tolerance": tolerance, "samples": samples, "note": note})


def refused(name, message, note=""):
    CASES.append({"file": name, "expect": "refused", "message": message, "note": note})


def raw_samples(width, height, rows):
    wanted, found = points(width, height), {}
    for y, row in enumerate(rows):
        for x, py in wanted:
            if py == y:
                found[(x, py)] = [x, py, *row[x * 3:x * 3 + 3], 255]
    return [found[p] for p in wanted]


def lossless(name, width, height, make):
    png(OUT / name, width, height, make())
    imported(name, width, height, raw_samples(width, height, make()))


for side in (500, 1000, 3000):
    lossless(f"photo-{side}.png", side, side, lambda: photo(side, side))
    lossless(f"noise-{side}.png", side, side, lambda: noise(side, side, 256 if side < 3000 else 8, side))

png(OUT / "over-16mib.png", 2400, 2400, noise(2400, 2400, 256, 7))
assert (OUT / "over-16mib.png").stat().st_size > 16 * 1024 * 1024
refused("over-16mib.png", "EN “over-16mib.png” exceeds the 16.0 MiB limit for this import. | DE „over-16mib.png“ überschreitet die Grenze von 16.0 MiB für diesen Import. (the figure is written in the locale's decimal style)")
png(OUT / "over-pixels.png", 4100, 4100, (bytes((10, 120, 200)) * 4100 for _ in range(4100)))
PIXELS = "Images above 16,777,216 pixels (width × height) cannot be imported. Scale the image down and pick it again. | Bilder über 16.777.216 Pixel (Breite × Höhe) können nicht importiert werden. Verkleinere das Bild und wähle es erneut aus."
refused("over-pixels.png", PIXELS)

W, H = 400, 300
rgba = [bytes(v for x in range(W) for v in (200, 40, x * 255 // (W - 1), y * 255 // (H - 1))) for y in range(H)]
png(OUT / "alpha.png", W, H, rgba, colour=6)
imported("alpha.png", W, H, sample(W, H, b"".join(rgba)), note="alpha rises top (0) to bottom (255)")
deep = [b"".join(struct.pack(">HHH", x * 65535 // (W - 1), y * 65535 // (H - 1), 32896) for x in range(W)) for y in range(H)]
png(OUT / "depth16.png", W, H, deep, depth=16)
imported("depth16.png", *((lambda w, h, p: (w, h, sample(w, h, p)))(*read_png(OUT / "depth16.png"))), note="16 bit is reduced to 8 bit as (s+128)//257")
grey = [bytes(x * 255 // (W - 1) for x in range(W)) for _ in range(H)]
png(OUT / "grey.png", W, H, grey, colour=0)
imported("grey.png", W, H, sample(W, H, b"".join(bytes((v, v, v, 255)) for row in grey for v in row)))
table = bytes((220, 30, 30, 30, 160, 60, 40, 60, 200, 240, 220, 0))
indexed = [bytes(((x // 50) + (y // 50)) % 4 for x in range(W)) for y in range(H)]
png(OUT / "palette.png", W, H, indexed, colour=3, extra=[(b"PLTE", table), (b"tRNS", bytes((255, 255, 128, 255)))])
imported("palette.png", W, H, sample(W, H, b"".join(table[3 * i:3 * i + 3] + bytes(((255, 255, 128, 255)[i],)) for row in indexed for i in row)), note="colour 2 is half transparent")

png(WORK / "photo-12mp.png", 4000, 3000, photo(4000, 3000, 12))
baseline = OUT / "photo-12mp-baseline.jpg"
sips("-s", "format", "jpeg", "-s", "formatOptions", "85", WORK / "photo-12mp.png", "--out", baseline)
progressive = OUT / "photo-12mp-progressive.jpg"
script = f"""ObjC.import('ImageIO'); ObjC.import('Foundation');
var src = $.CGImageSourceCreateWithURL($.NSURL.fileURLWithPath({json.dumps(str(WORK / 'photo-12mp.png'))}), $());
var image = $.CGImageSourceCreateImageAtIndex(src, 0, $());
var dest = $.CGImageDestinationCreateWithURL($.NSURL.fileURLWithPath({json.dumps(str(progressive))}), $('public.jpeg'), 1, $());
var options = $.NSMutableDictionary.alloc.init; var jfif = $.NSMutableDictionary.alloc.init;
jfif.setObjectForKey($.NSNumber.numberWithBool(true), $('IsProgressive'));
options.setObjectForKey(jfif, $('{{JFIF}}')); options.setObjectForKey($.NSNumber.numberWithDouble(0.85), $('kCGImageDestinationLossyCompressionQuality'));
$.CGImageDestinationAddImage(dest, image, options); $.CGImageDestinationFinalize(dest);"""
subprocess.run(["osascript", "-l", "JavaScript", "-e", script], check=True, capture_output=True)


def frame_marker(path):
    data, at = path.read_bytes(), 2
    while at < len(data):
        marker, length = data[at + 1], struct.unpack(">H", data[at + 2:at + 4])[0]
        if marker in (0xC0, 0xC1, 0xC2):
            return marker
        at += 2 + length
    return None


assert frame_marker(progressive) == 0xC2, "not progressive"


def with_orientation(source, target, orientation):
    data = source.read_bytes()
    at, kept = 2, b""
    while data[at + 1] != 0xDA:
        length = struct.unpack(">H", data[at + 2:at + 4])[0]
        segment = data[at:at + 2 + length]
        if not (segment[1] == 0xE1 and segment[4:8] == b"Exif"):
            kept += segment
        at += 2 + length
    tiff = b"MM\0*" + struct.pack(">IHHHIHHI", 8, 1, 0x0112, 3, 1, orientation, 0, 0)
    exif = b"Exif\0\0" + tiff
    target.write_bytes(b"\xff\xd8\xff\xe1" + struct.pack(">H", len(exif) + 2) + exif + kept + data[at:])


def upright(width, height, pixels, orientation):
    if orientation == 1:
        return width, height, sample(width, height, pixels)
    assert orientation == 6
    out = []
    for x, y in points(height, width):
        i = ((height - 1 - x) * width + y) * 4
        out.append([x, y, *pixels[i:i + 4]])
    return height, width, out


for source, kind in ((baseline, "baseline"), (progressive, "progressive")):
    width, height, pixels = decoded(source)
    imported(source.name, *upright(width, height, pixels, 1), tolerance=6, note=f"{kind}; reference is the macOS decode")
    turned = OUT / f"photo-12mp-{kind}-exif6.jpg"
    with_orientation(source, turned, 6)
    imported(turned.name, *upright(width, height, pixels, 6), tolerance=6, note="EXIF orientation 6: stored 4000x3000, shown 3000x4000, white square top right")

lossless("near-budget-3900x3000.png", 3900, 3000, lambda: photo(3900, 3000, 39, 2))
assert (OUT / "near-budget-3900x3000.png").stat().st_size < 16 * 1024 * 1024
near = OUT / "near-budget-3900x3000.jpg"
sips("-s", "format", "jpeg", "-s", "formatOptions", "85", OUT / "near-budget-3900x3000.png", "--out", near)
width, height, pixels = decoded(near)
imported(near.name, width, height, sample(width, height, pixels), tolerance=6, note="just below the budget; reference is the macOS decode")

png(WORK / "small.png", 600, 400, photo(600, 400, 5))
_, _, small = read_png(WORK / "small.png")
for extension, format_name in (("bmp", "bmp"), ("tiff", "tiff")):
    sips("-s", "format", format_name, WORK / "small.png", "--out", OUT / f"photo.{extension}")
    imported(f"photo.{extension}", 600, 400, sample(600, 400, small))
cmyk = OUT / "cmyk.jpg"
sips("-s", "format", "jpeg", "-m", "/System/Library/ColorSync/Profiles/Generic CMYK Profile.icc", WORK / "small.png", "--out", cmyk)
data = cmyk.read_bytes()
at = 2
while data[at + 1] not in (0xC0, 0xC1, 0xC2):
    at += 2 + struct.unpack(">H", data[at + 2:at + 4])[0]
assert data[at + 9] == 4, "not a CMYK JPEG"
PROFILE = "This kind of colour profile is not supported (only RGB matrix and grey profiles). Convert the image to sRGB and import it again. | Diese Art von Farbprofil wird nicht unterstützt (nur RGB-Matrix- und Graustufenprofile). Wandle das Bild in sRGB um und importiere es erneut."
refused("cmyk.jpg", PROFILE, "the CMYK profile is read before the image")
kept, at = data[:2], 2
while data[at + 1] != 0xDA:
    length = struct.unpack(">H", data[at + 2:at + 4])[0]
    segment = data[at:at + 2 + length]
    if not (segment[1] == 0xE2 and segment[4:15] == b"ICC_PROFILE"):
        kept += segment
    at += 2 + length
(OUT / "cmyk-no-profile.jpg").write_bytes(kept + data[at:])
refused("cmyk-no-profile.jpg", "Unsupported JPEG frame", "four components")


class Bits:
    def __init__(self):
        self.value, self.count, self.out = 0, 0, bytearray()

    def put(self, value, width):
        self.value |= value << self.count
        self.count += width
        while self.count >= 8:
            self.out.append(self.value & 255)
            self.value >>= 8
            self.count -= 8

    def done(self):
        if self.count:
            self.out.append(self.value & 255)
        return bytes(self.out)


REVERSED = [int(f"{i:08b}"[::-1], 2) for i in range(256)]


def webp(path, width, height, pixels):
    """Lossless WebP with no transform and flat 8-bit prefix codes."""
    bits = Bits()
    bits.put(width - 1, 14), bits.put(height - 1, 14), bits.put(1, 1), bits.put(0, 3)
    bits.put(0, 1), bits.put(0, 1), bits.put(0, 1)
    for alphabet in (280, 256, 256, 256):
        bits.put(0, 1), bits.put(12 - 4, 4)
        for length in (0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1):
            bits.put(length, 3)
        bits.put(0, 1)
        for symbol in range(alphabet):
            bits.put(1 if symbol < 256 else 0, 1)
    bits.put(1, 1), bits.put(0, 1), bits.put(0, 1), bits.put(0, 1)
    for i in range(0, len(pixels), 4):
        r, g, b, a = pixels[i:i + 4]
        bits.put(REVERSED[g] | REVERSED[r] << 8 | REVERSED[b] << 16 | REVERSED[a] << 24, 32)
    body = b"\x2f" + bits.done()
    padded = body + b"\0" * (len(body) & 1)
    path.write_bytes(b"RIFF" + struct.pack("<I", 12 + len(padded)) + b"WEBPVP8L" + struct.pack("<I", len(body)) + padded)


webp(OUT / "photo.webp", 600, 400, small)
assert decoded(OUT / "photo.webp")[2] == small, "macOS reads other pixels from the WebP"
imported("photo.webp", 600, 400, sample(600, 400, small), note="lossless WebP; macOS decodes it to the same pixels")


def gif(path, width, height, palette, frames, transparent=None):
    out = bytearray(b"GIF89a" + struct.pack("<HHBBB", width, height, 0xF7, 0, 0) + palette.ljust(768, b"\0"))
    if len(frames) > 1:
        out += b"\x21\xff\x0bNETSCAPE2.0\x03\x01\x00\x00\x00"
    for frame in frames:
        out += b"\x21\xf9\x04" + struct.pack("<BHB", 1 if transparent is not None else 0, 50, transparent or 0) + b"\0"
        out += b"\x2c" + struct.pack("<HHHHB", 0, 0, width, height, 0) + b"\x08"
        bits = Bits()
        for start in range(0, len(frame), 250):
            bits.put(256, 9)
            for index in frame[start:start + 250]:
                bits.put(index, 9)
        bits.put(257, 9)
        data = bits.done()
        for start in range(0, len(data), 255):
            piece = data[start:start + 255]
            out += bytes((len(piece),)) + piece
        out += b"\0"
    path.write_bytes(bytes(out + b"\x3b"))


first = bytes(((x // 40) + (y // 40)) % 3 for y in range(H) for x in range(W))
second = bytes(3 for _ in range(W * H))
colours = bytes((220, 30, 30, 30, 160, 60, 40, 60, 200, 0, 0, 0))
gif(OUT / "animated.gif", W, H, colours, [first, second])
imported("animated.gif", W, H, sample(W, H, b"".join(colours[3 * i:3 * i + 3] + b"\xff" for i in first)), note="two frames; only the first is imported, never black")
gif(OUT / "transparent.gif", W, H, colours, [first], transparent=1)
imported("transparent.gif", W, H, sample(W, H, b"".join(colours[3 * i:3 * i + 3] + (b"\0" if i == 1 else b"\xff") for i in first)), note="colour 1 is transparent: compare alpha only there")

(OUT / "drawing.svg").write_text('<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"><rect width="200" height="100" fill="#dc1e1e"/></svg>\n')
refused("drawing.svg", "not offered by the file picker; dropped or forced: Raster import requires a bounded image data URL", "SVG is not an image format of the import")
whole = (OUT / "photo-500.png").read_bytes()
(OUT / "cut-off.png").write_bytes(whole[:len(whole) // 2])
refused("cut-off.png", "Invalid chunk length", "cut inside the image data")
jpeg = baseline.read_bytes()
(OUT / "cut-off.jpg").write_bytes(jpeg[:len(jpeg) // 2])
refused("cut-off.jpg", "Truncated JPEG source")
(OUT / "png-named.jpg").write_bytes(whole)
imported("png-named.jpg", 500, 500, next(c for c in CASES if c["file"] == "photo-500.png")["samples"], note="wrong extension: the content decides")
(OUT / "text-named.png").write_text("This is not an image.\n" * 20)
refused("text-named.png", "Invalid PNG input contract")
(OUT / "empty.png").write_bytes(b"")
refused("empty.png", "Raster import requires a bounded image data URL", "0 bytes")

(OUT / "expected.json").write_text(json.dumps({"cases": CASES}, ensure_ascii=False, indent=1))
lines = ["# Expected results of the site test files (generated by `site-test-files-generate.py`)", "", "Files: `/private/tmp/site-test-files/` (one machine only). For the build with `image-limits-on-l2-2026-12-24.patch`. Samples are `x,y → r,g,b,a` of the upright imported image.", "", "| File | Bytes | Expected | Samples / message | Note |", "| --- | ---: | --- | --- | --- |"]
for case in CASES:
    size = (OUT / case["file"]).stat().st_size
    if case["expect"] == "imported":
        expected = f"imported {case['width']}×{case['height']}" + (f", ±{case['tolerance']}" if case["tolerance"] else ", exact")
        detail = "; ".join(f"{x},{y} → {r},{g},{b},{a}" for x, y, r, g, b, a in case["samples"])
    else:
        expected, detail = "refused", case["message"].replace("|", "\\|")
    lines.append(f"| `{case['file']}` | {size} | {expected} | {detail} | {case['note']} |")
(TICKET / "site-test-files-expected-2026-12-24.md").write_text("\n".join(lines) + "\n")
total = sum(f.stat().st_size for f in OUT.rglob("*") if f.is_file())
print(len(CASES), "cases,", round(total / 1048576, 1), "MiB with sources")
