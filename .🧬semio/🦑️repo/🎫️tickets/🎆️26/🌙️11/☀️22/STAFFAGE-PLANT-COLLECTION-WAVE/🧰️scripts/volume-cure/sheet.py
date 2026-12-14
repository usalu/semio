"""🗞️ One sheet per plant: the greyscale PNGs of look.sh (one per scale, three views side by side) stacked from 1:50 down to 1:500 and halved, so one picture shows the tree at every scale. Usage: python3 sheet.py <look folder> <label> <plant>... writes <look folder>/<plant>.<label>.sheet.png"""
import struct, sys, zlib


def load(path):
    """📥 Reads an 8 bit greyscale PNG whose rows carry no filter, as draw.ts writes it."""
    data = open(path, "rb").read()
    at, chunks = 8, {}
    while at < len(data):
        size, kind = struct.unpack(">I4s", data[at:at + 8])
        chunks[kind] = chunks.get(kind, b"") + data[at + 8:at + 8 + size]
        at += 12 + size
    width, height = struct.unpack(">II", chunks[b"IHDR"][:8])
    raw = zlib.decompress(chunks[b"IDAT"])
    return width, height, [raw[j * (width + 1) + 1:(j + 1) * (width + 1)] for j in range(height)]


def save(path, width, rows):
    """📤 Writes rows of grey bytes as an 8 bit greyscale PNG."""
    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    raw = b"".join(b"\0" + row for row in rows)
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, len(rows), 8, 0, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))


folder, label = sys.argv[1], sys.argv[2]
for plant in sys.argv[3:]:
    panels = [load(f"{folder}/{plant}.{label}.s{scale}.png") for scale in (50, 100, 200, 500)]
    width = max(p[0] for p in panels) // 2
    rows = []
    for w, h, lines in panels:
        for j in range(0, h - 1, 2):
            rows.append(bytes(min(lines[j][i], lines[j][i + 1], lines[j + 1][i], lines[j + 1][i + 1]) for i in range(0, w - 1, 2)).ljust(width, b"\xff"))
        rows.append(b"\x80" * width)
    save(f"{folder}/{plant}.{label}.sheet.png", width, rows)
    print(f"{folder}/{plant}.{label}.sheet.png")
