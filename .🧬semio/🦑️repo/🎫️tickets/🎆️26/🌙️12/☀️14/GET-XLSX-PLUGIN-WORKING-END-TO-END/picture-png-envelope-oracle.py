"""🖼 Confirm bounded PNG envelope decisions against independent Pillow files and chunk rules."""
import io
import json
import struct
import subprocess
import sys
import zlib
from pathlib import Path
from PIL import Image

fixture = json.loads(Path(sys.argv[1]).read_text())
output = Path(__file__).parent / "🗑️generated/png-envelope"
output.mkdir(parents=True, exist_ok=True)
modes = {"rgb": "RGB", "rgba": "RGBA", "gray": "L", "indexed": "P", "mono": "1"}
signature = b"\x89PNG\r\n\x1a\n"


def chunks(png):
    offset = len(signature)
    while offset < len(png):
        size = struct.unpack_from(">I", png, offset)[0]
        yield png[offset + 4:offset + 8], png[offset + 8:offset + 8 + size]
        offset += 12 + size
    assert offset == len(png)


def encode(items):
    return signature + b"".join(struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data)) for kind, data in items)


def verify(name, payload):
    valid = name in fixture["accepted"]
    target = output / f"{name}.png"
    target.write_bytes(payload)
    if valid:
        with Image.open(target) as image:
            image.verify()
        with Image.open(target) as image:
            image.load()
            assert list(image.size) == fixture["imageSize"]
    result = subprocess.check_output([sys.argv[2], target], text=True).strip()
    assert result == str(valid).lower(), (name, result)


images = {}
for name, mode in modes.items():
    stream = io.BytesIO()
    Image.new(mode, tuple(fixture["imageSize"])).save(stream, "PNG")
    images[name] = stream.getvalue()
    verify(name, images[name])

rgb = images["rgb"]
header, image, end = list(chunks(rgb))
assert (header[0], image[0], end[0]) == (b"IHDR", b"IDAT", b"IEND")
data = image[1]
left, right = (b"IDAT", data[:3]), (b"IDAT", data[3:])
verify("consecutive-idat", encode([header, left, (b"IDAT", b""), right, end]))
paged = fixture["pagedText"]
text = paged["key"].encode() + b"\0" + bytes([paged["byte"]]) * paged["length"]
assert zlib.crc32(b"tEXt" + text) == paged["crc32"]
verify("paged-text", encode([header, image, (b"tEXt", text), end]))
invalid = {
    "header-only": encode([header]),
    "missing-end": encode([header, image]),
    "truncated-crc": rgb[:-1],
    "missing-image-data": encode([header, end]),
    "repeated-header": encode([header, header, image, end]),
    "unknown-critical": encode([header, (b"ABCD", b""), image, end]),
    "nonconsecutive-idat": encode([header, left, (b"tEXt", b"Key\0Value"), right, end]),
    "wrong-color-depth": encode([(b"IHDR", header[1][:8] + bytes([1, 2]) + header[1][10:]), image, end]),
    "missing-palette": encode([(kind, data) for kind, data in chunks(images["indexed"]) if kind != b"PLTE"]),
    "bad-end-size": encode([header, image, (b"IEND", b"1")]),
    "trailing-data": rgb + b"trailing",
}
assert list(invalid) == fixture["refused"]
for name, payload in invalid.items():
    verify(name, payload)
print(f'{len(fixture["accepted"])} Pillow rasters and {len(invalid)} structural refusals matched')
