import hashlib
import json
import pathlib
import struct
import zlib
from PIL import Image
import fitz

root = pathlib.Path(__file__).parent
out = root / "🗑️generated"
out.mkdir(exist_ok=True)
case = json.loads((root / "png-decode-expansion-case.json").read_text())
w, h = case["width"], case["height"]
pixel = bytes(case["pixel"])
row = pixel * w
raw = (b"\0" + row) * h
compressed = zlib.compress(raw, 9)

def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

pieces = []
at = 0
sizes = (1, 2, 3, 5, 7, 11, 13, 17)
while at < len(compressed):
    n = sizes[len(pieces) % len(sizes)]
    pieces.append(compressed[at:at+n])
    at += n
png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
png += b"".join(chunk(b"IDAT", p) for p in pieces) + chunk(b"IEND", b"")
path = out / "split-idat-expansion.png"
path.write_bytes(png)
expected = pixel * (w * h)
assert zlib.decompress(b"".join(pieces)) == raw
assert Image.open(path).convert("RGBA").tobytes() == expected
pix = fitz.Pixmap(str(path))
assert pix.n == 4 and pix.width == w and pix.height == h and pix.samples == expected
manifest = {"width":w, "height":h, "pixels":w*h, "rgbaBytes":len(expected), "rawScanlineBytes":len(raw), "compressedBytes":len(compressed), "pngBytes":len(png), "idatChunks":len(pieces), "rgbaSha256":hashlib.sha256(expected).hexdigest(), "pngSha256":hashlib.sha256(png).hexdigest(), "independentReaders":["Pillow", "MuPDF", "zlib"]}
for key in ("width", "height", "pixels", "rgbaBytes", "rawScanlineBytes", "compressedBytes", "pngBytes", "idatChunks", "rgbaSha256"):
    assert manifest[key] == case[key], (key, manifest[key], case[key])
print(json.dumps(manifest, indent=2))
