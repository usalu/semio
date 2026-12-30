"""📜️ Ink boxes of the export fixture's pages, measured by CoreGraphics (macOS `sips`) on a PDF built from the same description.

Usage: python3 -I export-ink-oracle.py <scratch directory>
"""
import pathlib
import struct
import subprocess
import sys
import zlib


def pdf(word):
    content = f"BT /F1 12 Tf 20 200 Td ({word}) Tj ET".encode()
    bodies = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>", b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 300] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>", b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>", b"<< /Length %d >>\nstream\n%s\nendstream" % (len(content), content)]
    out, offsets = bytearray(b"%PDF-1.7\n"), []
    for number, body in enumerate(bodies, 1):
        offsets.append(len(out))
        out += b"%d 0 obj\n%s\nendobj\n" % (number, body)
    start = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(bodies) + 1) + b"".join(b"%010d 00000 n \n" % offset for offset in offsets)
    out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(bodies) + 1, start)
    return bytes(out)


def pixels(path):
    data, position, idat = path.read_bytes(), 8, b""
    while position < len(data):
        length, kind = struct.unpack(">I4s", data[position:position + 8])
        chunk = data[position + 8:position + 8 + length]
        if kind == b"IHDR":
            width, height, depth, colour = struct.unpack(">IIBB", chunk[:10])
        if kind == b"IDAT":
            idat += chunk
        position += 12 + length
    channels = {0: 1, 2: 3, 4: 2, 6: 4}[colour]
    assert depth == 8
    raw, stride, previous, rows = zlib.decompress(idat), width * channels, bytearray(width * channels), []
    for row in range(height):
        kind, line = raw[row * (stride + 1)], bytearray(raw[row * (stride + 1) + 1:(row + 1) * (stride + 1)])
        for index in range(stride):
            left, up, corner = line[index - channels] if index >= channels else 0, previous[index], previous[index - channels] if index >= channels else 0
            guess = left + up - corner
            paeth = min((left, up, corner), key=lambda value: abs(guess - value))
            line[index] = (line[index] + (0, left, up, (left + up) // 2, paeth)[kind]) & 255
        rows.append(line)
        previous = line
    return width, height, channels, rows


scratch = pathlib.Path(sys.argv[1])
for word in ("One", "Two", "Three"):
    source, target = scratch / f"ink-{word}.pdf", scratch / f"ink-{word}.png"
    source.write_bytes(pdf(word))
    subprocess.run(["sips", "-s", "format", "png", str(source), "--out", str(target)], check=True, capture_output=True)
    width, height, channels, rows = pixels(target)
    dark = [(x, y) for y, row in enumerate(rows) for x in range(width) if row[x * channels] < 96 and (channels in (1, 3) or row[x * channels + channels - 1] > 128)]
    print(word, (width, height), [min(x for x, _ in dark), min(y for _, y in dark), max(x for x, _ in dark), max(y for _, y in dark)])
