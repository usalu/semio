"""📐️ Writes DXF plans (millimetres, 60 x 40 m) whose stored underlay has a wanted size, just below and just above what one import may record (IMPORT_LIMIT of 📥️import/🖇️underlay) and far above it, and two small files that show every entity, style and layer state the importer reads: make-test-dxf.py <folder>.
The stored size is an estimate: varint deltas at 0.1 mm, a chunk for every 87,040 bytes before DEFLATE, fixed codes like the repo's encoder, and 1,024 bytes a row (the chunks, the file, the underlay)."""
import math, os, random, sys, zlib

def vu(n):
    o = bytearray()
    while n > 127: o.append(n & 127 | 128); n >>= 7
    o.append(n); return bytes(o)

vz = lambda n: vu(n << 1 if n >= 0 else (-n << 1) - 1)

RAW, ROW, LIMIT = 87_040, 1_024, min(983_040, 262_144) - 16_384

def stored(paths):
    """📏️ The bytes an import of `paths` records, and its rows."""
    total, rows, raw, px, py = 0, 2, bytearray(), 0, 0
    def close():
        nonlocal total, rows, raw, px, py
        c = zlib.compressobj(6, zlib.DEFLATED, -15, 8, zlib.Z_FIXED); total += len(c.compress(bytes(raw)) + c.flush()); rows += 1; raw, px, py = bytearray(), 0, 0
    for points in paths:
        raw += vu(len(points) << 1)
        for x, y in points:
            a, b = round(x * 10), round(y * 10); raw += vz(a - px) + vz(b - py); px, py = a, b
        if len(raw) > RAW: close()
    if raw: close()
    return total + rows * ROW, rows

def curve(rng):
    x, y, a, points = rng.uniform(0, 60000), rng.uniform(0, 40000), rng.uniform(0, 6.28), []
    for _ in range(12):
        points.append((round(x, 4), round(y, 4))); a += rng.uniform(-.5, .5); x += 120 * math.cos(a); y += 120 * math.sin(a)
    return points

def dxf(paths):
    walls = [[(0, 0), (60000, 0)], [(60000, 0), (60000, 40000)], [(60000, 40000), (0, 40000)], [(0, 40000), (0, 0)], [(20000, 0), (20000, 40000)], [(0, 15000), (60000, 15000)]]
    out = ["0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n"]
    for (x, y), (u, v) in walls: out.append(f"0\nLINE\n8\nA-WALL\n10\n{x}\n20\n{y}\n30\n0.0\n11\n{u}\n21\n{v}\n31\n0.0\n")
    for points in paths: out.append(f"0\nLWPOLYLINE\n8\nA-DETAIL\n90\n{len(points)}\n70\n0\n" + "".join(f"10\n{x}\n20\n{y}\n" for x, y in points))
    return "".join(out) + "0\nENDSEC\n0\nEOF\n"

def pairs(*values):
    return "".join(f"{code}\n{value}\n" for code, value in values)

def section(name, body):
    return pairs((0, "SECTION"), (2, name)) + body + pairs((0, "ENDSEC"))

def features(version, codepage):
    """🧪️ Walls, umlaut texts, a spline, an ellipse, a dimension, a dashed red layer, a frozen layer and a paper space object."""
    header = pairs((9, "$ACADVER"), (1, version), (9, "$DWGCODEPAGE"), (3, codepage), (9, "$INSUNITS"), (70, 4), (9, "$LTSCALE"), (40, 1.0))
    linetypes = pairs((0, "TABLE"), (2, "LTYPE"), (0, "LTYPE"), (2, "DASHED"), (70, 0), (73, 2), (40, 450), (49, 300), (49, -150), (0, "ENDTAB"))
    layers = pairs((0, "TABLE"), (2, "LAYER"))
    for name, flags, colour, kind in (("WALLS", 0, 7, "CONTINUOUS"), ("AXES", 0, 1, "DASHED"), ("FROZEN", 1, 3, "CONTINUOUS"), ("NOTES", 0, 5, "CONTINUOUS")):
        layers += pairs((0, "LAYER"), (2, name), (70, flags), (62, colour), (6, kind))
    layers += pairs((0, "ENDTAB"))

    def line(layer, x0, y0, x1, y1, *more):
        return pairs((0, "LINE"), (8, layer), *more, (10, x0), (20, y0), (11, x1), (21, y1))

    def text(layer, x, y, height, value, *more):
        return pairs((0, "TEXT"), (8, layer), *more, (10, x), (20, y), (40, height), (1, value))

    arrow = line("0", 0, 4600, 6000, 4600) + line("0", 0, 4000, 0, 4800) + line("0", 6000, 4000, 6000, 4800) + line("0", -100, 4500, 100, 4700) + line("0", 5900, 4500, 6100, 4700) + text("0", 2600, 4700, 250, "6,00 m")
    block = pairs((0, "BLOCK"), (8, "0"), (2, "*D1"), (70, 1), (10, 0), (20, 0)) + arrow + pairs((0, "ENDBLK"), (8, "0"))
    entities = "".join(line("WALLS", *ends) for ends in ((0, 0, 6000, 0), (6000, 0, 6000, 4000), (6000, 4000, 0, 4000), (0, 4000, 0, 0)))
    entities += line("AXES", -500, 2000, 6500, 2000) + line("AXES", 3000, -500, 3000, 4500)
    entities += line("FROZEN", 0, 0, 6000, 4000) + line("WALLS", 0, 0, 20000, 20000, (67, 1))
    entities += text("NOTES", 300, 3200, 250, "Küche und Büro, Maße in mm")
    entities += pairs((0, "MTEXT"), (8, "NOTES"), (10, 300), (20, 2800), (40, 200), (41, 2500), (71, 1), (1, "Grüße\\PØ 90 ± 2°"))
    entities += text("WALLS", 300, 1500, 200, "rot wie Ebene AXES?", (62, 1))
    knots = (0, 0, 0, 0, 1, 1, 1, 1)
    control = ((3500, 500), (4000, 1800), (5000, -200), (5600, 1200))
    entities += pairs((0, "SPLINE"), (8, "WALLS"), (70, 8), (71, 3), (72, len(knots)), (73, len(control)), *[(40, knot) for knot in knots], *[pair for x, y in control for pair in ((10, x), (20, y), (30, 0))])
    entities += pairs((0, "ELLIPSE"), (8, "WALLS"), (10, 4500), (20, 3000), (30, 0), (11, 900), (21, 0), (31, 0), (40, 0.5), (41, 0.0), (42, 6.283185307179586))
    entities += pairs((0, "DIMENSION"), (8, "NOTES"), (2, "*D1"), (10, 6000), (20, 4600), (11, 3000), (21, 4700), (70, 32), (13, 0), (23, 4000), (14, 6000), (24, 4000))
    return section("HEADER", header) + section("TABLES", linetypes + layers) + section("BLOCKS", block) + section("ENTITIES", entities) + pairs((0, "EOF"))

rng, folder = random.Random(3), sys.argv[1]
os.makedirs(folder, exist_ok=True)
for name, version, codepage, encoding in (("features", "AC1027", "ANSI_1252", "utf-8"), ("cp1252", "AC1015", "ANSI_1252", "cp1252")):
    text = features(version, codepage)
    open(os.path.join(folder, name + ".dxf"), "w", encoding=encoding, newline="\n").write(text)
    print(f"{name}.dxf: {len(text.encode(encoding)):,} bytes, {encoding}")
per = (stored([curve(rng) for _ in range(20000)])[0] - 2 * ROW) / 20000
for name, want in (("just-below-the-limit", 0.93 * LIMIT), ("just-above-the-limit", 1.07 * LIMIT), ("30-MB-refused", 0)):
    paths = [curve(rng) for _ in range(round((want - 2 * ROW) / per) if want else 83_000)]
    text, (size, rows) = dxf(paths), stored(paths); open(os.path.join(folder, name + ".dxf"), "w").write(text)
    outcome = f"refused: more than {LIMIT >> 10} KiB" if size > LIMIT else f"imported, {rows} rows"
    print(f"{name}.dxf: file {len(text) / 1e6:.2f} MB, {11 * len(paths):,} segments, recorded about {size:,} of {LIMIT:,} bytes, {outcome}")
