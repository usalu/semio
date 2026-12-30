"""Author the neutral grid tile PNG vectors using the Python standard library."""
from base64 import b64encode
from pathlib import Path
from struct import pack
from zlib import compress, crc32

signature = bytes.fromhex("89504e470d0a1a0a")


def chunk(kind, data):
    return pack(">I", len(data)) + kind + data + pack(">I", crc32(kind + data))


def rgba_png(width, height, rgba, metadata=b""):
    header = pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    stride = width * 4
    rows = b"".join(b"\x00" + rgba[start:start + stride] for start in range(0, len(rgba), stride))
    return signature + chunk(b"IHDR", header) + metadata + chunk(b"IDAT", compress(rows)) + chunk(b"IEND", b"")


if __name__ == "__main__":
    import sys
    colors = ("fd040aff", "11223300", "00996670", "ffffff80")
    indices = bytes((0, 1, 0, 2, 3, 1))
    pixels = b"".join(bytes.fromhex(colors[index]) for index in indices)
    ok = rgba_png(3, 2, pixels)
    many = rgba_png(17, 16, b"".join(bytes((index % 256, index // 256, 21, 255)) for index in range(272)))
    wide = rgba_png(65, 1, bytes((15, 23, 45, 50)) * 65)
    capsule = chunk(b"zTXt", b"Description\x00\x00" + compress(b"x" * (2 * 1024 * 1024)))
    noisy = rgba_png(3, 2, pixels, capsule)
    rows = [
        ("ok", ok, 3, 2, ",".join(colors), b64encode(indices).decode()),
        ("palette", many, 17, 16, "-", "-"),
        ("extent", wide, 65, 1, "-", "-"),
        ("invalid", ok[:26], 0, 0, "-", "-"),
        ("decode-limit", noisy, 3, 2, "-", "-"),
    ]
    text = "result\tpngBase64\twidth\theight\tpaletteRGBAHex\tindexBase64\n"
    for result, png, width, height, palette, indices in rows:
        text += "\t".join((result, b64encode(png).decode(), str(width), str(height), palette, indices)) + "\n"
    Path(sys.argv[1]).write_text(text, encoding="utf-8")
