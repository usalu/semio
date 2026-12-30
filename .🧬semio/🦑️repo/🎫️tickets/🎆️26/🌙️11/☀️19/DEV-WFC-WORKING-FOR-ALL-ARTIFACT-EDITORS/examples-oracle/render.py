"""Tiny PNG rasteriser used to look at solved examples (standard library only)."""

import struct
import zlib


class Canvas:
    def __init__(self, width, height, background=(255, 255, 255)):
        self.w, self.h = width, height
        self.px = [list(background) for _ in range(width * height)]

    def put(self, x, y, color):
        if 0 <= x < self.w and 0 <= y < self.h:
            a = color[3] / 255 if len(color) > 3 else 1
            old = self.px[y * self.w + x]
            self.px[y * self.w + x] = [round(o * (1 - a) + c * a) for o, c in zip(old, color[:3])]

    def polygon(self, points, color):
        ys = [p[1] for p in points]
        for y in range(max(0, int(min(ys))), min(self.h, int(max(ys)) + 1)):
            cy = y + 0.5
            hits = []
            for (x1, y1), (x2, y2) in zip(points, points[1:] + points[:1]):
                if (y1 <= cy) != (y2 <= cy):
                    hits.append(x1 + (cy - y1) * (x2 - x1) / (y2 - y1))
            hits.sort()
            for a, b in zip(hits[::2], hits[1::2]):
                for x in range(int(a + 0.5), int(b + 0.5)):
                    self.put(x, y, color)

    def line(self, a, b, width, color):
        dx, dy = b[0] - a[0], b[1] - a[1]
        length = (dx * dx + dy * dy) ** 0.5 or 1
        ox, oy = -dy / length * width / 2, dx / length * width / 2
        self.polygon([(a[0] + ox, a[1] + oy), (b[0] + ox, b[1] + oy), (b[0] - ox, b[1] - oy), (a[0] - ox, a[1] - oy)], color)

    def save(self, path):
        raw = b"".join(b"\0" + bytes(c for p in self.px[y * self.w : (y + 1) * self.w] for c in p) for y in range(self.h))
        chunk = lambda tag, data: struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))
        open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", self.w, self.h, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))


def paths(canvas, ox, oy, size_x, size_y, shapes):
    """A shape is (points in unit space, fill or None, stroke or None, width, closed)."""
    for points, fill, stroke, width, closed in shapes:
        screen = [(ox + x * size_x, oy + y * size_y) for x, y in points]
        if fill:
            canvas.polygon(screen, fill)
        if stroke:
            ring = screen + screen[:1] if closed else screen
            for a, b in zip(ring, ring[1:]):
                canvas.line(a, b, width * size_x, stroke)
