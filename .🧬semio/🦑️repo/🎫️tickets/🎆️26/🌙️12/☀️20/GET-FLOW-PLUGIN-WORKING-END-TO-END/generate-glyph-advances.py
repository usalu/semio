#!/usr/bin/env python3
"""🔤️ Writes the shared glyph-advance table of canvas labels from the bundled label face: generate-glyph-advances.py <font.ttf> <table.json>"""
import json, struct, sys

data = open(sys.argv[1], "rb").read()
tables = {}
for index in range(struct.unpack(">H", data[4:6])[0]):
    tag, _, offset, length = struct.unpack(">4sIII", data[12 + 16 * index : 28 + 16 * index])
    tables[tag.decode("latin1")] = offset
units = struct.unpack(">H", data[tables["head"] + 18 : tables["head"] + 20])[0]
metrics = struct.unpack(">H", data[tables["hhea"] + 34 : tables["hhea"] + 36])[0]
advance = lambda glyph: struct.unpack(">H", data[tables["hmtx"] + 4 * min(glyph, metrics - 1) : tables["hmtx"] + 4 * min(glyph, metrics - 1) + 2])[0]
cmap = tables["cmap"]
glyphs = {}
for index in range(struct.unpack(">H", data[cmap + 2 : cmap + 4])[0]):
    start = cmap + struct.unpack(">HHI", data[cmap + 4 + 8 * index : cmap + 12 + 8 * index])[2]
    if struct.unpack(">H", data[start : start + 2])[0] != 4:
        continue
    seg = struct.unpack(">H", data[start + 6 : start + 8])[0]
    count = seg // 2
    ends = struct.unpack(">%dH" % count, data[start + 14 : start + 14 + seg])
    at = start + 16 + seg
    starts = struct.unpack(">%dH" % count, data[at : at + seg])
    deltas = struct.unpack(">%dh" % count, data[at + seg : at + 2 * seg])
    ranges_at = at + 2 * seg
    ranges = struct.unpack(">%dH" % count, data[ranges_at : ranges_at + seg])
    for k in range(count):
        for code in range(starts[k], ends[k] + 1):
            if code == 0xFFFF:
                continue
            if ranges[k] == 0:
                glyph = (code + deltas[k]) & 0xFFFF
            else:
                entry = ranges_at + 2 * k + ranges[k] + 2 * (code - starts[k])
                glyph = struct.unpack(">H", data[entry : entry + 2])[0]
                glyph = (glyph + deltas[k]) & 0xFFFF if glyph else 0
            if glyph:
                glyphs[code] = advance(glyph)
table = {
    "table": "semio.canvas.glyph-advances/v1",
    "font": "MapLabelSans",
    "unitsPerEm": units,
    "lineHeight": 1.2,
    "fallbackAdvance": units,
    "wideAdvance": units * 5 // 4,
    "zeroWidth": [[0x0300, 0x036F], [0x200B, 0x200F], [0x20D0, 0x20FF], [0xFE00, 0xFE0F], [0x1F3FB, 0x1F3FF], [0xE0020, 0xE007F]],
    "wide": [[0x1100, 0x115F], [0x2600, 0x27BF], [0x2B00, 0x2BFF], [0x2E80, 0xA4CF], [0xAC00, 0xD7A3], [0xF900, 0xFAFF], [0xFF00, 0xFF60], [0x1F000, 0x1FAFF], [0x20000, 0x3FFFD]],
    "joiner": 0x200D,
    "glyphs": {str(code): glyphs[code] for code in sorted(glyphs)},
}
open(sys.argv[2], "w", encoding="utf-8").write(json.dumps(table, ensure_ascii=False, separators=(",", ":")) + "\n")
print(len(glyphs), "glyphs", units, "units per em")
