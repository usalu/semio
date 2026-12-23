#!/usr/bin/env python3
"""Writes the BMP header and RLE variant fixtures (argument: the target .json) from the Windows bitmap structures."""
import json, struct, sys

RED, GREEN, BLUE, WHITE = (255, 0, 0, 255), (0, 255, 0, 255), (0, 0, 255, 255), (255, 255, 255, 255)
PALETTE = [RED, GREEN, BLUE, WHITE]

def file(header, palette, pixels):
    offset = 14 + len(header) + len(palette)
    return b"BM" + struct.pack("<IHHI", offset + len(pixels), 0, 0, offset) + header + palette + pixels

def info(size, width, height, bits, compression, colors=0, image=0, masks=()):
    header = struct.pack("<IiiHHIIiiII", size, width, height, 1, bits, compression, image, 2835, 2835, colors, 0)
    if size > 40:
        header += b"".join(struct.pack("<I", mask) for mask in masks)
        header = header.ljust(size, b"\0")
        if size >= 108:
            header = header[:56] + struct.pack("<I", 0x73524742) + header[60:]
    return header

def quads(colors):
    return b"".join(bytes((b, g, r, 0)) for r, g, b, _ in colors)

def case(name, data, width, height, top_down_rows, notices):
    return {"name": name, "width": width, "height": height, "rgba": [list(pixel) for row in top_down_rows for pixel in row], "notices": notices, "hex": data.hex()}

def bgr_rows(rows):
    return b"".join(b"".join(bytes((b, g, r)) for r, g, b, _ in row).ljust((len(row) * 3 + 3) // 4 * 4, b"\0") for row in reversed(rows))

rows = [[RED, GREEN, BLUE], [WHITE, BLUE, RED]]
variant = "bmp.header.variant"
rle = "bmp.compression.rle"
cases = [case("OS/2 core 24-bit", file(struct.pack("<IHHHH", 12, 3, 2, 1, 24), b"", bgr_rows(rows)), 3, 2, rows, [variant])]
core_palette = b"".join(bytes((b, g, r)) for r, g, b, _ in PALETTE) + bytes(3 * 252)
cases.append(case("OS/2 core 8-bit palette", file(struct.pack("<IHHHH", 12, 3, 2, 1, 8), core_palette, bytes((3, 2, 0, 0, 0, 1, 2, 0))), 3, 2, rows, [variant]))
for size in (52, 56, 108, 124):
    cases.append(case(f"{size}-byte header 24-bit", file(info(size, 3, 2, 24, 0), b"", bgr_rows(rows)), 3, 2, rows, [variant]))
alpha = [[(255, 0, 0, 0), (0, 255, 0, 128)], [(0, 0, 255, 255), (255, 255, 255, 64)]]
bgra = b"".join(bytes((b, g, r, a)) for row in reversed(alpha) for r, g, b, a in row)
for size in (108, 124):
    cases.append(case(f"{size}-byte header with alpha", file(info(size, 2, 2, 32, 3, masks=(0xFF0000, 0xFF00, 0xFF, 0xFF000000)), b"", bgra), 2, 2, alpha, [variant]))
rle8 = bytes((3, 0, 0, 0, 0, 3, 1, 2, 3, 0, 0, 1))
indexed = [[PALETTE[1], PALETTE[2], PALETTE[3]], [RED, RED, RED]]
cases.append(case("RLE8 runs and absolute run", file(info(40, 3, 2, 8, 1, colors=4, image=len(rle8)), quads(PALETTE), rle8), 3, 2, indexed, [rle]))
rle4 = bytes((5, 0x12, 0, 0, 0, 5, 0x30, 0x12, 0x30, 0, 0, 1))
indexed4 = [[PALETTE[3], PALETTE[0], PALETTE[1], PALETTE[2], PALETTE[3]], [PALETTE[1], PALETTE[2], PALETTE[1], PALETTE[2], PALETTE[1]]]
cases.append(case("RLE4 alternating and absolute run", file(info(40, 5, 2, 4, 2, colors=4, image=len(rle4)), quads(PALETTE), rle4), 5, 2, indexed4, [rle]))
json.dump({"cases": cases}, open(sys.argv[1], "w"), indent=1)
