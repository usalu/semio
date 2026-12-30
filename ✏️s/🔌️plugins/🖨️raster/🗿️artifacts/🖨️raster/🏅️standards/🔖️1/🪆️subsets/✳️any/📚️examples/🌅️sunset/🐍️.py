"""🌅️ Writes the sunset example: its document carrier and the pixels of its layers, from the standard library and the shipped Anta font only."""

import math
import struct
import sys
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ASSETS = HERE.parents[1] / "🖼️assets" / "🌅️sunset"
FONT = Path("🧰️framework/🛍️products/📓️print/🖼️assets/🔤️font/🅰️anta/🅰️Anta-Regular.ttf")
CANVAS = (1200, 800)
TITLE, TITLE_SIZE = "semio raster", 72
SUN_SIDE, SUN_COLOR = 208, "#ffd58aff"
CARD, CARD_RADIUS, CARD_COLOR = (512, 112), 24, "#141c38a6"


def png(width, height, pixel):
    """🖼️ An RGBA PNG whose pixel at `(x, y)` is `pixel(x, y)`."""
    rows = b"".join(b"\x00" + bytes(channel for x in range(width) for channel in pixel(x, y)) for y in range(height))

    def chunk(tag, body):
        return struct.pack(">I", len(body)) + tag + body + struct.pack(">I", zlib.crc32(tag + body))

    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")


def mix(stops, at):
    """🎨️ The colour at `at` of ascending `(position, channels)` stops."""
    for (left, first), (right, second) in zip(stops, stops[1:]):
        if at <= right:
            share = max(0.0, at - left) / (right - left)
            return tuple(round(a + (b - a) * share) for a, b in zip(first, second))
    return stops[-1][1]


def rgba(color):
    return tuple(int(color[index:index + 2], 16) for index in (1, 3, 5, 7))


def painted(width, height, color, inside, samples=4):
    """🖌️ One flat paint over the region `inside(x, y)`, antialiased by supersampling."""
    red, green, blue, alpha = rgba(color)

    def pixel(x, y):
        hits = sum(inside(x + (i + 0.5) / samples, y + (j + 0.5) / samples) for i in range(samples) for j in range(samples))
        covered = round(alpha * hits / samples ** 2)
        return (red, green, blue, covered) if covered else (0, 0, 0, 0)

    return png(width, height, pixel)


def ellipse(width, height):
    return lambda x, y: ((x - width / 2) / (width / 2)) ** 2 + ((y - height / 2) / (height / 2)) ** 2 <= 1


def rounded(width, height, radius):
    return lambda x, y: math.hypot(max(radius - x, x - (width - radius), 0), max(radius - y, y - (height - radius), 0)) <= radius


def ridge(width, height, base, waves, top, bottom):
    """⛰️ A hill silhouette with a soft vertical gradient; `waves` are `(amplitude, periods, phase)` of the crest."""
    crest = [base + sum(amplitude * math.sin(math.tau * (periods * x / width + phase)) for amplitude, periods, phase in waves) for x in range(width)]

    def pixel(x, y):
        coverage = min(1.0, max(0.0, y + 1 - crest[x]))
        red, green, blue = mix([(0.0, top), (1.0, bottom)], y / (height - 1))
        return (red, green, blue, round(255 * coverage)) if coverage else (0, 0, 0, 0)

    return png(width, height, pixel)


class Font:
    """🔤️ Glyph outlines of one TrueType font."""

    def __init__(self, data):
        self.data = data
        self.tables = {data[12 + 16 * i:16 + 16 * i]: struct.unpack_from(">I", data, 20 + 16 * i)[0] for i in range(struct.unpack_from(">H", data, 4)[0])}
        self.units = struct.unpack_from(">H", data, self.tables[b"head"] + 18)[0]
        self.long_loca = struct.unpack_from(">h", data, self.tables[b"head"] + 50)[0]
        self.metrics = struct.unpack_from(">H", data, self.tables[b"hhea"] + 34)[0]

    def glyph(self, character):
        cmap = self.tables[b"cmap"]
        for record in range(struct.unpack_from(">H", self.data, cmap + 2)[0]):
            table = cmap + struct.unpack_from(">I", self.data, cmap + 8 + 8 * record)[0]
            if struct.unpack_from(">H", self.data, table)[0] != 4:
                continue
            segments = struct.unpack_from(">H", self.data, table + 6)[0] // 2
            code = ord(character)
            for index in range(segments):
                end, start = (struct.unpack_from(">H", self.data, table + offset + 2 * index)[0] for offset in (14, 16 + 2 * segments))
                if start <= code <= end:
                    delta = struct.unpack_from(">H", self.data, table + 16 + 4 * segments + 2 * index)[0]
                    place = table + 16 + 6 * segments + 2 * index
                    shift = struct.unpack_from(">H", self.data, place)[0]
                    if shift:
                        found = struct.unpack_from(">H", self.data, place + shift + 2 * (code - start))[0]
                        return (found + delta) % 65536 if found else 0
                    return (code + delta) % 65536
        raise ValueError(f"no glyph for {character!r}")

    def advance(self, glyph):
        return struct.unpack_from(">H", self.data, self.tables[b"hmtx"] + 4 * min(glyph, self.metrics - 1))[0]

    def contours(self, glyph):
        loca, glyf = self.tables[b"loca"], self.tables[b"glyf"]
        if self.long_loca:
            start, end = struct.unpack_from(">II", self.data, loca + 4 * glyph)
        else:
            start, end = (2 * value for value in struct.unpack_from(">HH", self.data, loca + 2 * glyph))
        if start == end:
            return []
        at = glyf + start
        count = struct.unpack_from(">h", self.data, at)[0]
        at += 10
        if count < 0:
            found, more = [], True
            while more:
                flags, part = struct.unpack_from(">HH", self.data, at)
                wide = flags & 1
                dx, dy = struct.unpack_from(">hh" if wide else ">bb", self.data, at + 4)
                at += 4 + (4 if wide else 2) + (2 if flags & 8 else 4 if flags & 64 else 8 if flags & 128 else 0)
                found += [[(x + dx, y + dy, on) for x, y, on in contour] for contour in self.contours(part)]
                more = flags & 32
            return found
        ends = struct.unpack_from(f">{count}H", self.data, at)
        at += 2 * count
        at += 2 + struct.unpack_from(">H", self.data, at)[0]
        flags = []
        while len(flags) <= ends[-1]:
            flag = self.data[at]
            at += 1
            flags.append(flag)
            if flag & 8:
                flags += [flag] * self.data[at]
                at += 1

        def axis(at, short, same):
            values, value = [], 0
            for flag in flags:
                if flag & short:
                    value += self.data[at] if flag & same else -self.data[at]
                    at += 1
                elif not flag & same:
                    value += struct.unpack_from(">h", self.data, at)[0]
                    at += 2
                values.append(value)
            return values, at

        xs, at = axis(at, 2, 16)
        ys, at = axis(at, 4, 32)
        points = [(x, y, flag & 1) for x, y, flag in zip(xs, ys, flags)]
        return [points[first:last + 1] for first, last in zip((0, *(end + 1 for end in ends)), ends)]


def flattened(contour, steps=12):
    """〰️ The polygon of one quadratic TrueType contour."""
    points = []
    for index, (x, y, on) in enumerate(contour):
        nx, ny, next_on = contour[(index + 1) % len(contour)]
        points.append((x, y, on))
        if not on and not next_on:
            points.append(((x + nx) / 2, (y + ny) / 2, 1))
    first = next(index for index, point in enumerate(points) if point[2])
    points = points[first:] + points[:first] + [points[first]]
    out, index = [points[0][:2]], 1
    while index < len(points):
        x, y, on = points[index]
        if on:
            out.append((x, y))
            index += 1
            continue
        (ax, ay), (bx, by) = out[-1], points[index + 1][:2]
        out += [((1 - t) ** 2 * ax + 2 * (1 - t) * t * x + t * t * bx, (1 - t) ** 2 * ay + 2 * (1 - t) * t * y + t * t * by) for t in (step / steps for step in range(1, steps + 1))]
        index += 2
    return out


def text_image(font, text, size, color, samples=4):
    """🔤️ The text cropped to its ink, filled by the non-zero rule."""
    scale, pen, polygons = size / font.units, 0, []
    for character in text:
        glyph = font.glyph(character)
        polygons += [[(pen + x * scale, -y * scale) for x, y in flattened(contour)] for contour in font.contours(glyph)]
        pen += font.advance(glyph) * scale
    xs, ys = [x for polygon in polygons for x, _ in polygon], [y for polygon in polygons for _, y in polygon]
    left, top = math.floor(min(xs)), math.floor(min(ys))
    width, height = math.ceil(max(xs)) - left, math.ceil(max(ys)) - top
    covered = [[0] * width for _ in range(height)]
    for line in range(height * samples):
        level = top + (line + 0.5) / samples
        crossings = sorted((ax + (level - ay) * (bx - ax) / (by - ay), 1 if by > ay else -1) for polygon in polygons for (ax, ay), (bx, by) in zip(polygon, polygon[1:]) if (ay <= level) != (by <= level))
        winding = 0
        for (x, step), (following, _) in zip(crossings, crossings[1:]):
            winding += step
            if winding:
                for column in range(math.ceil((x - left) * samples - 0.5), math.ceil((following - left) * samples - 0.5)):
                    covered[line // samples][column // samples] += 1
    red, green, blue, alpha = rgba(color)

    def pixel(x, y):
        value = round(alpha * covered[y][x] / samples ** 2)
        return (red, green, blue, value) if value else (0, 0, 0, 0)

    return width, height, png(width, height, pixel)


def number(value):
    return str(int(value)) if value == int(value) else repr(float(value))


def layer(ordinal, identity, name, *, kind="pixel", parent=None, blend="normal", opacity=1, at=(0, 0), size=None, image=None, mask=None, content=None, adjustment=None, parameters=()):
    """🧱️ One layer row of the carrier in its printed field order."""
    head = f"{f'parent={parent} ' if parent else ''}ordinal={ordinal} kind={kind} id={identity} name={name if name.isalnum() else chr(34) + name + chr(34)} visible=true locked=false clipping=false alpha-locked=false opacity={number(opacity)} blend={blend}"
    if size:
        head += f" width={size[0]} height={size[1]}"
    if image:
        head += f" image={image}"
    if adjustment:
        head += f" adjustment={adjustment}"
    body = [head, f"transform {{\n  x={number(at[0])} y={number(at[1])} a=1 b=0 c=0 d=1\n}}"]
    if mask:
        body.append(f"mask {{\n  enabled=true linked=true invert=false width={mask[0]} height={mask[1]} image-key={mask[2]}\n  transform {{\n    x=0 y=0 a=1 b=0 c=0 d=1\n  }}\n}}")
    body.append("content {\n" + (f"  {content}\n" if content else "") + "}")
    body.append("parameters=[" + "".join(f" {{ key={key} root={root} }}" for key, root in parameters) + " ]")
    return "{ " + "\n".join(body) + " }"


def document(layers, keys, values):
    assets = " ".join(f"{{ key={key} child=child_id=raster-asset-{index:016x} target=artifact-id={key}-image artifact-kind=s.stdio.semio standard=v1 subset=image }}" for key, index in sorted(zip(keys, range(1, len(keys) + 1))))
    rows = "".join(f" {{ kind=signed signed={value} }}" for value in values)
    return (
        "semio raster.raster.dsl v1\n"
        'schema=raster.document id=semio-sunset title=Sunset\n'
        f"canvas {{\n  x={-CANVAS[0] // 2} y={-CANVAS[1] // 2} width={CANVAS[0]} height={CANVAS[1]}\n}}\n"
        f"guides=[ ] layers=[ {' '.join(layers)} ] assets=[ {assets} ] values=[{rows} ] items=[ ] members=[ ]\n"
    )


def build(root):
    font = Font((root / FONT).read_bytes())
    sky = [(0.0, (24, 32, 72)), (0.45, (92, 68, 128)), (0.72, (232, 118, 104)), (1.0, (255, 196, 128))]
    title_width, title_height, title = text_image(font, TITLE, TITLE_SIZE, "#ffffffff")
    images = {
        "sky": png(96, 200, lambda x, y: (*mix(sky, y / 199), 255)),
        "sun": painted(SUN_SIDE, SUN_SIDE, SUN_COLOR, ellipse(SUN_SIDE, SUN_SIDE)),
        "hills-far": ridge(400, 100, 34, [(16, 1.3, 0.1), (7, 3.1, 0.6)], (116, 78, 128), (82, 58, 108)),
        "hills-near": ridge(400, 80, 30, [(13, 1.1, 0.55), (6, 2.7, 0.2)], (46, 74, 96), (18, 34, 58)),
        "glow": png(96, 64, lambda x, y: (255, 170, 110, 150)),
        "glow-mask": png(32, 64, lambda x, y: (*mix([(0.0, (0, 0, 0)), (0.62, (255, 255, 255)), (1.0, (0, 0, 0))], y / 63), 255)),
        "card": painted(*CARD, CARD_COLOR, rounded(*CARD, CARD_RADIUS)),
        "title": title,
    }
    card_at, sun_at = (-300, -276), (210, 70)
    shape = lambda body, color: f'shape fill="{color}"\n  shape {{\n    {body}\n  }}'
    layers = [
        layer(0, "sky", "Sky", size=CANVAS, image="sky"),
        layer(1, "sun", "Sun", blend="screen", at=sun_at, size=(SUN_SIDE, SUN_SIDE), image="sun", content=shape(f"ellipse x=0 y=0 width={SUN_SIDE} height={SUN_SIDE}", SUN_COLOR)),
        '{ ordinal=2 kind=group id=hills name=Hills visible=true locked=false clipping=false alpha-locked=false opacity=1 blend=normal\ntransform {\n  x=0 y=0 a=1 b=0 c=0 d=1\n}\ncontent {\n}\nparameters=[ ] }',
        layer(0, "hills-far", "Far hills", parent=3, at=(0, 250), size=(1200, 300), image="hills-far"),
        layer(1, "hills-near", "Near hills", parent=3, blend="multiply", at=(0, 280), size=(1200, 240), image="hills-near"),
        layer(3, "glow", "Evening glow", blend="softLight", at=(0, 80), size=(1200, 480), image="glow", mask=(1200, 480, "glow-mask")),
        layer(4, "warmth", "Warmth", kind="adjustment", adjustment="hueSaturation", parameters=(("hue", 1), ("lightness", 2), ("saturation", 3))),
        layer(5, "card", "Title card", at=card_at, size=CARD, image="card", content=shape(f"rounded-rectangle x=0 y=0 width={CARD[0]} height={CARD[1]} radius={CARD_RADIUS}", CARD_COLOR)),
        layer(6, "title", "Title", at=card_at, size=(title_width, title_height), image="title", content=f'text text="{TITLE}" font-family=anta size={TITLE_SIZE} weight=400 italic=false alignment=center color="#ffffffff" line-height=1.25'),
    ]
    return document(layers, list(images), [0, 0, 14]), images


if __name__ == "__main__":
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else next(parent for parent in HERE.parents if (parent / FONT).is_file())
    target = Path(sys.argv[2]) if len(sys.argv) > 2 else ASSETS
    carrier, images = build(root)
    target.mkdir(parents=True, exist_ok=True)
    (target / "🗣️.dsl.semio").write_text(carrier, encoding="utf-8")
    for key, data in images.items():
        (target / f"🖼️{key}.png").write_bytes(data)
    print(f"{len(images)} images, {sum(map(len, images.values()))} bytes, carrier {len(carrier.encode())} bytes")
