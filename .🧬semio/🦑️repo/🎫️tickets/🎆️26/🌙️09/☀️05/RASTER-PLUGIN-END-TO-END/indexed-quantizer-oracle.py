import base64, json, struct, zlib
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = json.loads((root / "🧰️framework/🔨️modules/🖱️ui/🖼️row-thumbnail/🧪️tests/🧫️fixtures/🔣️.json").read_text())
def quantize(cells):
    groups = [list(range(256))]
    preserve = len(set(cells)) > 16 and any(c[3] == 0 for c in cells) and any(c[3] != 0 for c in cells)
    while len(groups) < 16:
        chosen = None
        best = 0
        for group, indexes in enumerate(groups):
            for channel in range(4):
                span = max(cells[i][channel] for i in indexes) - min(cells[i][channel] for i in indexes)
                if span > best: best, chosen = span, (group, channel)
        if chosen is None: break
        group, channel = (0, 3) if preserve and len(groups) == 1 else chosen
        values = sorted(groups[group], key=lambda i: (cells[i][channel], cells[i]))
        mid = len(values) // 2
        if preserve and len(groups) == 1: cut = next(i for i, index in enumerate(values) if cells[index][3])
        else:
            boundaries = [i for i in range(1, len(values)) if cells[values[i]][channel] != cells[values[i-1]][channel]]
            cut = next((i for i in boundaries if i >= mid), boundaries[-1])
        groups[group] = values[:cut]
        groups.append(values[cut:])
    palette, indexes = [], [0] * 256
    for color, group in enumerate(groups):
        palette.append(tuple((sum(cells[i][channel] for i in group) + len(group)//2)//len(group) for channel in range(4)))
        for i in group: indexes[i] = color
    return palette, indexes
def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
def encode(cells):
    palette, indexes = quantize(cells)
    raw = bytes(byte for y in range(16) for byte in [0] + [(indexes[y*16+x] << 4) | indexes[y*16+x+1] for x in range(0, 16, 2)])
    payload = b"\x78\x01\x01" + struct.pack("<HH", len(raw), 65535-len(raw)) + raw + struct.pack(">I", zlib.adler32(raw))
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 16,16,4,3,0,0,0)) + chunk(b"PLTE",bytes(x for color in palette for x in color[:3])) + chunk(b"tRNS", bytes(color[3] for color in palette)) + chunk(b"IDAT",payload) + chunk(b"IEND",b"")
    return "data:image/png;base64," + base64.b64encode(png).decode()
count = 0
for case in fixture["cases"]:
    rows = case["rows"]
    if len(rows) == 1 and len(rows[0]) == 1:
        cells = [tuple(case["colors"][int(rows[0][0], 36)])] * 256
    elif len(rows) == 16 and len(rows[0]) == 16:
        cells = [tuple(case["colors"][int(char, 36)]) for row in rows for char in row]
    else: continue
    assert encode(cells) == case["url"], case["name"]
    count += 1
print(str(count) + " neutral indexed fixtures agree with Python zlib and the median-cut model")
