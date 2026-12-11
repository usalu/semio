"""🏠️ Models the cover house of the finger exercise "Large-Language-Models" in 3D and writes it as TikZ.

A massive single-family house of exposed reinforced concrete in Oulu: three stacked and offset volumes with
0.5 m walls, windows on the inside face of the walls, flat roofs with parapets. Everything is a box in building
coordinates (metres, x east, y north, z up). The script projects isometrically from the south-east
(x=(.866,-.5), y=(.866,.5), z=(0,1), the projection of the energy cover), removes hidden surfaces exactly by
clipping every face against the faces in front of it, casts sun shadows onto ground, roofs, walls, sills and
glass, derives the outline hierarchy from the visible regions and clips the catalogue staffage against the house.

Usage (from the repo root): python <ticket>/cover-model.py [draft]
Reads `🗑️generated/staffage/staffage.tex` and `staffage.json` (cover-staffage-tikz.py) and writes
`🎓️teaching/🏛️architecture/🤖️ai/📝️assignment/model.tex`; with `draft` it writes `🗑️generated/model.tex` instead.
"""
import json
import math
import sys
from pathlib import Path

ticket = Path(__file__).resolve().parent
repo = next(p for p in ticket.parents if (p / "CLAUDE.md").exists())
generated = ticket / "🗑️generated"
target = repo / "🎓️teaching" / "🏛️architecture" / "🤖️ai" / "📝️assignment" / "model.tex"

WALL = 0.5
PARAPET = 0.3
SUN_AZIMUTH = 202.5
SUN_ELEVATION = 33.0
WIDTH_CM = 15.8
HEIGHT_CM = 16.6
E = 1e-9

# name, x0, x1, y0, y1, z0, z1, south openings (x0, x1, z0, z1), east openings (y0, y1, z0, z1)
VOLUMES = [
    ("ground", 0, 6.5, 0, 10, 0, 3.1, [(1.1, 2.5, 0.15, 2.55), (3.5, 5.6, 0.95, 2.55)], [(1.9, 5.6, 0.15, 2.6), (7.6, 9.2, 1.2, 2.4)]),
    ("upper", 1.5, 11, 1.5, 6, 3.1, 6.3, [(2.4, 3.1, 3.5, 5.9), (4.5, 10.2, 4.25, 5.45)], [(2.6, 5.2, 3.75, 5.7)]),
    ("tower", 2.5, 8, 7.5, 11.5, 3.1, 7.5, [(3.4, 4.7, 3.25, 5.5), (6.4, 7.1, 3.6, 7.0)], [(8.6, 10.6, 4.9, 6.5)]),
]
# x0, x1, y0, y1, z0, z1
SOLIDS = [
    ("plinth", -0.5, 12, -2, 0, 0, 0.15),
    ("plinth", 6.5, 12, 0, 7, 0, 0.15),
    ("chimney", 2.3, 3.2, 3.6, 4.5, 6.3, 7.4),
]
GROUND = [(-2.5, -2.5), (2, -5.5), (9, -6), (14.5, -2.5), (16, 4), (14, 9.5), (10, 13.5), (4, 15.5), (-1.5, 13), (-5, 8), (-5.5, 1.5)]
PATHS = [[(1.0, -2), (2.6, -2), (2.6, -7), (1.0, -7)]]
# macro, position, scale, shadow boxes relative to the position (x0, x1, y0, y1, z0, z1)
PERSON = [(-.22, .22, -.15, .15, 0, 1.75)]
STAFFAGE = [
    ("Pine", (-3.0, 9.5, 0), 0.4, [(-.15, .15, -.15, .15, 0, 6), ("ball", 0, 0, 7.2, 2.3, 1.5)]),
    ("Spruce", (-4.0, 5.6, 0), 0.33, [("cone", 1.4, 1.5, 9.8)]),
    ("Spruce", (-4.4, 3.0, 0), 0.25, [("cone", 1.1, 1.1, 7.4)]),
    ("Pine", (12.8, 10.4, 0), 0.3, [(-.12, .12, -.12, .12, 0, 4.5), ("ball", 0, 0, 5.4, 1.7, 1.1)]),
    ("Deer", (-3.4, 0.6, 0), 1, [(-.3, .3, -.1, .1, .3, .75)]),
    ("Coffee", (9.6, 2.2, 0.15), 1, PERSON),
    ("Walker", (2.9, -1.1, 0.15), 1, PERSON),
    ("Child", (4.1, -1.35, 0.15), 1, [(-.18, .18, -.12, .12, 0, 1.25)]),
    ("Dog", (5.6, -3.4, 0), 1, [(-.4, .4, -.12, .12, .25, .6)]),
]
TONE = {"ground": 0, "path": 7, "ground-shadow": 15, "top": 3, "top-shadow": 26, "terrace": 10, "terrace-shadow": 30, "south": 23, "south-shadow": 45, "east": 50, "reveal": 62,
        "glass-south": 72, "glass-south-shadow": 84, "glass-east": 80, "joint-south": 40, "joint-east": 63, "mullion": 35}


def project(p):
    return (0.866 * (p[0] + p[1]), -0.5 * p[0] + 0.5 * p[1] + p[2])


def plane_depth(axis, value):
    if axis == 0:
        return lambda s: 3 * value - 1.5 * s[0] / 0.866 + s[1]
    if axis == 1:
        return lambda s: 1.5 * s[0] / 0.866 - 3 * value + s[1]
    if axis == 2:
        return lambda s: 3 * value - 2 * s[1]
    return lambda s: 1.5 * value + s[1]


def area(poly):
    return sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly))) / 2


def ccw(poly):
    return poly if area(poly) > 0 else poly[::-1]


def centroid(poly):
    return (sum(p[0] for p in poly) / len(poly), sum(p[1] for p in poly) / len(poly))


def bounds(poly):
    xs = [p[0] for p in poly]
    ys = [p[1] for p in poly]
    return (min(xs), min(ys), max(xs), max(ys))


def apart(a, b):
    return a[2] <= b[0] + 1e-7 or b[2] <= a[0] + 1e-7 or a[3] <= b[1] + 1e-7 or b[3] <= a[1] + 1e-7


def cut(poly, a, b):
    out = []
    dx, dy = b[0] - a[0], b[1] - a[1]
    n = len(poly)
    side = [dx * (p[1] - a[1]) - dy * (p[0] - a[0]) for p in poly]
    for i in range(n):
        p, q, sp, sq = poly[i], poly[(i + 1) % n], side[i], side[(i + 1) % n]
        if sp >= -E:
            out.append(p)
        if (sp > E and sq < -E) or (sp < -E and sq > E):
            t = sp / (sp - sq)
            out.append((p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])))
    return out


def solid(poly):
    return len(poly) > 2 and abs(area(poly)) > 1e-7


def split(poly, clip):
    outside = []
    for i in range(len(clip)):
        a, b = clip[i], clip[(i + 1) % len(clip)]
        rest = cut(poly, b, a)
        if solid(rest):
            outside.append(rest)
        poly = cut(poly, a, b)
        if not solid(poly):
            return None, None
    return poly, outside


def subtract(pieces, clip):
    out = []
    for piece in pieces:
        inner, outer = split(piece, clip)
        out.extend([piece] if inner is None else outer)
    return out


def hull(points):
    points = sorted(set((round(p[0], 9), round(p[1], 9)) for p in points))
    if len(points) < 3:
        return points
    def half(sequence):
        out = []
        for p in sequence:
            while len(out) > 1 and (out[-1][0] - out[-2][0]) * (p[1] - out[-2][1]) - (out[-1][1] - out[-2][1]) * (p[0] - out[-2][0]) <= 1e-12:
                out.pop()
            out.append(p)
        return out[:-1]
    return half(points) + half(points[::-1])


class Face:
    def __init__(self, box, axis, kind, rect=None):
        x0, x1, y0, y1, z0, z1 = box if rect is None else rect
        self.box, self.axis, self.kind = box, axis, kind
        if axis == 0:
            self.value, self.corners = x1, [(x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1)]
        elif axis == 1:
            self.value, self.corners = y0, [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)]
        else:
            self.value, self.corners = z1, [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)]
        self.poly = ccw([project(c) for c in self.corners])
        self.bounds = bounds(self.poly)
        self.depth = plane_depth(axis, self.value)
        self.volume = None
        self.pieces = []
        self.shadow = []


def cells(u0, u1, v0, v1, openings):
    us = sorted({u0, u1} | {o[0] for o in openings} | {o[1] for o in openings})
    vs = sorted({v0, v1} | {o[2] for o in openings} | {o[3] for o in openings})
    grid = [[not any(o[0] <= us[i] and us[i + 1] <= o[1] and o[2] <= vs[j] and vs[j + 1] <= o[3] for o in openings) for j in range(len(vs) - 1)] for i in range(len(us) - 1)]
    out = []
    for j in range(len(vs) - 1):
        i = 0
        while i < len(us) - 1:
            if not grid[i][j]:
                i += 1
                continue
            k = i
            while k + 1 < len(us) - 1 and grid[k + 1][j]:
                k += 1
            m = j
            while m + 1 < len(vs) - 1 and all(grid[n][m + 1] for n in range(i, k + 1)):
                m += 1
            for n in range(i, k + 1):
                for o in range(j, m + 1):
                    grid[n][o] = False
            out.append((us[i], us[k + 1], vs[j], vs[m + 1]))
            i = k + 1
    return out


def build():
    faces, casters = [], []
    for index, (name, x0, x1, y0, y1, z0, z1, south, east) in enumerate(VOLUMES):
        roof = z1 - PARAPET
        boxes = [((x0, x1 - WALL, y0 + WALL, y1, z0, roof), "core")]
        boxes += [((u0, u1, y0, y0 + WALL, v0, v1), "south-wall") for u0, u1, v0, v1 in cells(x0, x1, z0, z1, south)]
        boxes += [((x1 - WALL, x1, u0, u1, v0, v1), "east-wall") for u0, u1, v0, v1 in cells(y0 + WALL, y1, z0, z1, east)]
        boxes += [((x0, x1 - WALL, y1 - WALL, y1, roof, z1), "parapet"), ((x0, x0 + WALL, y0 + WALL, y1 - WALL, roof, z1), "parapet")]
        own = []
        for box, role in boxes:
            for axis in (0, 1, 2):
                reveal = (role == "south-wall" and axis == 0 and box[1] < x1) or (role == "east-wall" and axis == 1 and box[2] > y0 + WALL)
                kind = "hidden" if role == "core" and axis != 2 else "reveal" if reveal and axis == 0 else ("east", "south", "top")[axis]
                face = Face(box, axis, kind)
                face.volume = index
                face.outer = (role == "south-wall" and (axis == 1 or (axis == 0 and box[1] == x1))) or (role == "east-wall" and axis == 0)
                faces.append(face)
            own.append(box)
        core = boxes[0][0]
        for u0, u1, v0, v1 in south:
            face = Face(core, 1, "glass-south", (u0, u1, y0 + WALL, y1, v0, v1))
            face.volume = index
            faces.append(face)
            count = max(1, round((u1 - u0) / 1.3))
            face.lines = [((u0 + (u1 - u0) * i / count, y0 + WALL, v0), (u0 + (u1 - u0) * i / count, y0 + WALL, v1)) for i in range(1, count)]
        for u0, u1, v0, v1 in east:
            face = Face(core, 0, "glass-east", (x0, x1 - WALL, u0, u1, v0, v1))
            face.volume = index
            faces.append(face)
            count = max(1, round((u1 - u0) / 1.3))
            face.lines = [((x1 - WALL, u0 + (u1 - u0) * i / count, v0), (x1 - WALL, u0 + (u1 - u0) * i / count, v1)) for i in range(1, count)]
        casters.append({"volume": index, "envelope": (x0, x1, y0, y1, z0, z1), "boxes": own})
    for name, *box in SOLIDS:
        box = tuple(box)
        for axis in (0, 1, 2):
            face = Face(box, axis, "terrace" if name == "plinth" and axis == 2 else ("east", "south", "top")[axis])
            face.volume = -1
            face.outer = name == "chimney" and axis != 2
            faces.append(face)
        casters.append({"volume": -1, "envelope": box, "boxes": [box]})
    for macro, (px, py, pz), _, boxes in STAFFAGE:
        for b in boxes:
            ring = [(math.cos(i * math.pi / 8), math.sin(i * math.pi / 8)) for i in range(16)]
            if b[0] == "cone":
                casters.append({"volume": -3, "points": [(px, py, pz + b[3])] + [(px + b[1] * c, py + b[1] * s, pz + b[2]) for c, s in ring]})
            elif b[0] == "ball":
                casters.append({"volume": -3, "points": [(px + b[1] + b[4] * c * k, py + b[2] + b[4] * s * k, pz + b[3] + b[5] * h) for c, s in ring for k, h in ((1, 0), (.7, .7), (.7, -.7))]})
            else:
                casters.append({"volume": -2, "envelope": (px + b[0], px + b[1], py + b[2], py + b[3], pz + b[4], pz + b[5]), "boxes": []})
    return faces, casters


def visible(poly, depth, occluders, box):
    pieces = [poly]
    limits = bounds(poly)
    for other in occluders:
        if other.box is box or apart(limits, other.bounds):
            continue
        kept = []
        for piece in pieces:
            if apart(bounds(piece), other.bounds):
                kept.append(piece)
                continue
            inside, outside = split(piece, other.poly)
            if inside is None:
                kept.append(piece)
            elif other.depth(centroid(inside)) > depth(centroid(inside)) + 1e-4:
                kept.extend(outside)
            else:
                kept.append(piece)
        pieces = kept
        if not pieces:
            break
    return pieces


def visible_segment(a, b, depth, occluders, box):
    spans = [(0.0, 1.0)]
    for other in occluders:
        if other.box is box:
            continue
        t0, t1 = 0.0, 1.0
        clip = other.poly
        for i in range(len(clip)):
            p, q = clip[i], clip[(i + 1) % len(clip)]
            dx, dy = q[0] - p[0], q[1] - p[1]
            sa = dx * (a[1] - p[1]) - dy * (a[0] - p[0])
            sb = dx * (b[1] - p[1]) - dy * (b[0] - p[0])
            if sa < 0 and sb < 0:
                t0, t1 = 1.0, 0.0
                break
            if sa < 0:
                t0 = max(t0, sa / (sa - sb))
            elif sb < 0:
                t1 = min(t1, sa / (sa - sb))
        if t1 - t0 < 1e-6:
            continue
        middle = (a[0] + (b[0] - a[0]) * (t0 + t1) / 2, a[1] + (b[1] - a[1]) * (t0 + t1) / 2)
        if other.depth(middle) > depth(middle) + 1e-4:
            spans = [s for u0, u1 in spans for s in ((u0, min(u1, t0)), (max(u0, t1), u1)) if s[1] - s[0] > 1e-6]
    return [((a[0] + (b[0] - a[0]) * u0, a[1] + (b[1] - a[1]) * u0), (a[0] + (b[0] - a[0]) * u1, a[1] + (b[1] - a[1]) * u1)) for u0, u1 in spans]


def sun():
    azimuth, elevation = math.radians(SUN_AZIMUTH), math.radians(SUN_ELEVATION)
    return (-math.sin(azimuth) * math.cos(elevation), -math.cos(azimuth) * math.cos(elevation), -math.sin(elevation))


def cast(box, axis, value, ray):
    x0, x1, y0, y1, z0, z1 = box
    if axis == 2:
        z0 = max(z0, value)
        if z1 <= z0 + 1e-6:
            return None
    else:
        y1 = min(y1, value)
        if y1 <= y0 + 1e-6:
            return None
    points = []
    for x in (x0, x1):
        for y in (y0, y1):
            for z in (z0, z1):
                t = (value - (x, y, z)[axis]) / ray[axis]
                p = (x + t * ray[0], y + t * ray[1], z + t * ray[2])
                points.append((p[0], p[1]) if axis == 2 else (p[0], p[2]))
    return hull(points)


def lift(points, axis, value):
    return [(p[0], p[1], value) if axis == 2 else (p[0], value, p[1]) for p in points]


def shadows(face, casters, ray):
    if face.axis == 0 or face.kind == "hidden":
        return []
    cs = face.corners
    rect = [(c[0], c[1]) if face.axis == 2 else (c[0], c[2]) for c in cs]
    rect = ccw(rect)
    limits = bounds(rect)
    pieces = []
    for caster in casters:
        if "points" in caster:
            continue
        boxes = caster["boxes"] if caster["volume"] == face.volume and caster["volume"] >= 0 else [caster["envelope"]]
        for box in boxes:
            if box == face.box:
                continue
            shape = cast(box, face.axis, face.value, ray)
            if not shape or len(shape) < 3 or apart(bounds(shape), limits):
                continue
            shape, _ = split(ccw(shape), rect)
            if shape is None:
                continue
            fresh = [shape]
            for old in pieces:
                fresh = subtract(fresh, old)
            pieces.extend(fresh)
    return [ccw([project(p) for p in lift(piece, face.axis, face.value)]) for piece in pieces]


def outline(pieces):
    lines = {}
    for piece in pieces:
        for i in range(len(piece)):
            a, b = piece[i], piece[(i + 1) % len(piece)]
            dx, dy = b[0] - a[0], b[1] - a[1]
            length = math.hypot(dx, dy)
            if length < 1e-7:
                continue
            dx, dy = dx / length, dy / length
            sign = 1
            if dx < -1e-9 or (abs(dx) <= 1e-9 and dy < 0):
                dx, dy, sign = -dx, -dy, -1
            key = (round(math.atan2(dy, dx), 5), round(dx * a[1] - dy * a[0], 4))
            entry = lines.setdefault(key, [dx, dy, dx * a[1] - dy * a[0], []])
            ta, tb = dx * a[0] + dy * a[1], dx * b[0] + dy * b[1]
            entry[3].append((min(ta, tb), sign))
            entry[3].append((max(ta, tb), -sign))
    out = []
    for dx, dy, offset, events in lines.values():
        events.sort()
        level, start = 0, None
        merged = []
        i = 0
        while i < len(events):
            t = events[i][0]
            change = 0
            while i < len(events) and events[i][0] - t < 1e-6:
                change += events[i][1]
                i += 1
            if change == 0:
                continue
            if level != 0:
                merged.append((start, t, level))
            level += change
            start = t
        for t0, t1, level in merged:
            p = (dx * t0 - dy * offset, dy * t0 + dx * offset)
            q = (dx * t1 - dy * offset, dy * t1 + dx * offset)
            out.append((p, q) if level > 0 else (q, p))
    return out


def node(p):
    return (round(p[0], 3), round(p[1], 3))


def loops(segments):
    start = {}
    for a, b in segments:
        if node(a) != node(b):
            start.setdefault(node(a), []).append((a, b))
    out = []
    while start:
        key = next(iter(start))
        first = key
        loop = []
        while True:
            options = start.get(key)
            if not options:
                return None
            a, b = options.pop()
            if not options:
                del start[key]
            loop.append(a)
            key = node(b)
            if key == first:
                break
        out.append(loop)
    return out


def tidy(points, closed):
    points = [p for i, p in enumerate(points) if i == 0 or node(p) != node(points[i - 1])]
    if closed and len(points) > 1 and node(points[0]) == node(points[-1]):
        points.pop()
    changed = True
    while changed and len(points) > 2:
        changed = False
        for i in range(len(points)):
            if not closed and i in (0, len(points) - 1):
                continue
            a, b, c = points[i - 1], points[i], points[(i + 1) % len(points)]
            if abs((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) < 1e-5 and (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1]) > 0:
                del points[i]
                changed = True
                break
    return points


def number(value):
    text = f"{value:.2f}".rstrip("0").rstrip(".")
    text = text.replace("0.", ".", 1) if text.startswith(("0.", "-0.")) else text
    return "0" if text in ("", "-", "-0") else text


def path(points, closed):
    text = "--".join("(" + number(p[0]) + "," + number(p[1]) + ")" for p in points)
    return text + "--cycle" if closed else text


def region(pieces):
    segments = outline(pieces)
    traced = loops(segments)
    if traced is None:
        degree = {}
        for a, b in segments:
            degree[node(a)] = degree.get(node(a), 0) + 1
            degree[node(b)] = degree.get(node(b), 0) - 1
        print("[DEBUG] unbalanced", [(k, v) for k, v in degree.items() if v][:8])
        print("[DEBUG] region fallback to raw pieces", len(pieces))
        traced = pieces
    return " ".join(path(tidy(loop, True), True) for loop in traced if len(tidy(loop, True)) > 2)


def chains(segments):
    ends = {}
    for index, (a, b) in enumerate(segments):
        ends.setdefault(node(a), []).append(index)
        ends.setdefault(node(b), []).append(index)
    used = set()
    out = []
    for index in range(len(segments)):
        if index in used:
            continue
        used.add(index)
        line = list(segments[index])
        for forward in (True, False):
            while True:
                tip = node(line[-1] if forward else line[0])
                following = [i for i in ends[tip] if i not in used]
                if len(ends[tip]) != 2 or not following:
                    break
                used.add(following[0])
                a, b = segments[following[0]]
                other = b if node(a) == tip else a
                if forward:
                    line.append(other)
                else:
                    line.insert(0, other)
        closed = len(line) > 3 and node(line[0]) == node(line[-1])
        out.append((tidy(line, closed), closed))
    return out


def merge_lines(weighted):
    lines = {}
    for (a, b), weight in weighted:
        dx, dy = b[0] - a[0], b[1] - a[1]
        length = math.hypot(dx, dy)
        if length < 1e-6:
            continue
        dx, dy = dx / length, dy / length
        if dx < -1e-9 or (abs(dx) <= 1e-9 and dy < 0):
            dx, dy = -dx, -dy
        key = (round(math.atan2(dy, dx), 5), round(dx * a[1] - dy * a[0], 3))
        entry = lines.setdefault(key, [dx, dy, dx * a[1] - dy * a[0], []])
        ta, tb = dx * a[0] + dy * a[1], dx * b[0] + dy * b[1]
        entry[3].append((min(ta, tb), max(ta, tb), weight))
    out = {0: [], 1: []}
    for dx, dy, offset, spans in lines.values():
        cuts = sorted({round(t, 5) for s in spans for t in s[:2]})
        current = None
        for t0, t1 in zip(cuts, cuts[1:]):
            middle = (t0 + t1) / 2
            weights = [s[2] for s in spans if s[0] - 1e-5 < middle < s[1] + 1e-5]
            weight = max(weights) if weights else None
            if current and current[2] == weight and abs(current[1] - t0) < 1e-6:
                current[1] = t1
            else:
                if current and current[2] is not None:
                    out[current[2]].append(((dx * current[0] - dy * offset, dy * current[0] + dx * offset), (dx * current[1] - dy * offset, dy * current[1] + dx * offset)))
                current = [t0, t1, weight]
        if current and current[2] is not None:
            out[current[2]].append(((dx * current[0] - dy * offset, dy * current[0] + dx * offset), (dx * current[1] - dy * offset, dy * current[1] + dx * offset)))
    return out


def inside(point, poly):
    return all((poly[(i + 1) % len(poly)][0] - poly[i][0]) * (point[1] - poly[i][1]) - (poly[(i + 1) % len(poly)][1] - poly[i][1]) * (point[0] - poly[i][0]) >= -1e-9 for i in range(len(poly)))


def joint_lines(face):
    x0, x1, y0, y1, z0, z1 = face.box
    volume = VOLUMES[face.volume]
    base = volume[5]
    out = []
    level = base + 1.05
    while level < volume[6] - 0.2:
        if z0 + 1e-6 < level < z1 - 1e-6:
            out.append(((x0, y0, level), (x1, y0, level)) if face.axis == 1 else ((x1, y0, level), (x1, y1, level)))
        level += 1.05
    start, lo, hi = (volume[1], x0, x1) if face.axis == 1 else (volume[3], y0, y1)
    position = start + 2.5
    while position < hi:
        if lo + 1e-6 < position < hi - 1e-6:
            out.append(((position, y0, z0), (position, y0, z1)) if face.axis == 1 else ((x1, position, z0), (x1, position, z1)))
        position += 2.5
    return out


def write(file, text):
    file.parent.mkdir(parents=True, exist_ok=True)
    if file.exists():
        with open(file, "r+", encoding="utf8", newline="\n") as handle:
            handle.write(text)
            handle.truncate()
    else:
        with open(file, "x", encoding="utf8", newline="\n") as handle:
            handle.write(text)


def main():
    ray = sun()
    faces, casters = build()
    shown = [f for f in faces if f.kind != "hidden"]
    for face in shown:
        face.pieces = visible(face.poly, face.depth, faces, face.box)
    for face in shown:
        if face.pieces:
            face.shadow = [piece for shape in shadows(face, casters, ray) for piece in visible(shape, face.depth, faces, face.box)]
    print("[DEBUG] faces", len(faces), "visible pieces", sum(len(f.pieces) for f in shown), "shadow pieces", sum(len(f.shadow) for f in shown))

    fills = {}
    for face in shown:
        fills.setdefault((0 if not face.kind.startswith("glass") else 2, TONE[face.kind]), []).extend(face.pieces)
        if face.shadow:
            fills.setdefault((1 if not face.kind.startswith("glass") else 3, TONE[face.kind + "-shadow"]), []).extend(face.shadow)

    everything = [(bounds(piece), piece) for face in shown for piece in face.pieces]
    groups = {}
    for face in shown:
        groups.setdefault((face.axis, round(face.value, 4), face.kind.startswith("glass")), []).extend(face.pieces)
    weighted = []
    for pieces in groups.values():
        for a, b in outline(pieces):
            dx, dy = b[0] - a[0], b[1] - a[1]
            length = math.hypot(dx, dy)
            probe = ((a[0] + b[0]) / 2 + dy / length * 0.02, (a[1] + b[1]) / 2 - dx / length * 0.02)
            covered = any(limits[0] <= probe[0] <= limits[2] and limits[1] <= probe[1] <= limits[3] and inside(probe, piece) for limits, piece in everything)
            weighted.append(((a, b), 0 if covered else 1))
    edges = merge_lines(weighted)

    thin = {}
    for face in shown:
        if not face.pieces:
            continue
        if getattr(face, "outer", False):
            for a, b in joint_lines(face):
                thin.setdefault(TONE["joint-south" if face.axis == 1 else "joint-east"], []).extend(visible_segment(project(a), project(b), face.depth, faces, face.box))
        for a, b in getattr(face, "lines", []):
            thin.setdefault(TONE["mullion"], []).extend(visible_segment(project(a), project(b), face.depth, faces, face.box))

    ground_shadow = []
    for caster in casters:
        shape = hull([(p[0] - p[2] / ray[2] * ray[0], p[1] - p[2] / ray[2] * ray[1]) for p in caster["points"]]) if "points" in caster else cast(caster["envelope"], 2, 0, ray)
        if shape:
            fresh = [ccw([project((p[0], p[1], 0)) for p in shape])]
            for old in ground_shadow:
                fresh = subtract(fresh, old)
            ground_shadow.extend(fresh)

    staffage_file = generated / "staffage" / "staffage.tex"
    boxes = json.loads((generated / "staffage" / "staffage.json").read_text(encoding="utf8")) if staffage_file.exists() else {}
    figures = []
    backdrop = [project((x, y, 0)) for x, y in GROUND]
    for macro, position, size, _ in STAFFAGE:
        if macro not in boxes:
            continue
        anchor = project(position)
        x0, y0, x1, y1 = (size * v for v in boxes[macro])
        backdrop += [(anchor[0] + 0.8 * x0, anchor[1] + 1.04 * y1), (anchor[0] + 0.8 * x1, anchor[1] + 1.04 * y1), (anchor[0] + 1.1 * x0, anchor[1] + 0.6 * y1), (anchor[0] + 1.1 * x1, anchor[1] + 0.6 * y1)]
        rect = [(anchor[0] + x0, anchor[1] + y0), (anchor[0] + x1, anchor[1] + y0), (anchor[0] + x1, anchor[1] + y1), (anchor[0] + x0, anchor[1] + y1)]
        depth = plane_depth(3, position[0] - position[1])
        pieces = visible(rect, depth, faces, None)
        whole = len(pieces) == 1 and abs(area(pieces[0]) - area(rect)) < 1e-6
        if pieces:
            figures.append((1.5 * (position[0] - position[1]) + anchor[1], macro, anchor, None if whole else pieces, size, rect))
    figures.sort(key=lambda f: f[0])

    backdrop = hull(backdrop)
    points = [p for face in shown for piece in face.pieces for p in piece] + backdrop + [p for figure in figures for p in figure[5]]
    limits = bounds(points)
    scale = min(WIDTH_CM / (limits[2] - limits[0]), HEIGHT_CM / (limits[3] - limits[1]))
    print("[DEBUG] extent m", round(limits[2] - limits[0], 2), round(limits[3] - limits[1], 2), "scale", round(scale, 3))

    out = ["\\newcommand{\\LlmCoverAxonometry}{%", "\\begin{center}",
           "\\begin{tikzpicture}[scale=" + number(scale) + ",x=1cm,y=1cm,line join=round,line cap=round,semio-dark,", "  ink/.style={semio-dark!##1!semio-light},staffage/.style={shift={(##1)}}]",
           "\\begin{scope}", "\\clip plot[smooth cycle,tension=.6] coordinates{" + " ".join("(" + number(p[0]) + "," + number(p[1]) + ")" for p in backdrop) + "};",
           "\\fill[ink=" + str(TONE["ground"]) + "] (" + number(limits[0] - 1) + "," + number(limits[1] - 1) + ") rectangle (" + number(limits[2] + 1) + "," + number(limits[3] + 1) + ");"]
    for shape in PATHS:
        out.append("\\fill[ink=" + str(TONE["path"]) + "] " + path([project((x, y, 0)) for x, y in shape], True) + ";")
    out.append("\\fill[ink=" + str(TONE["ground-shadow"]) + "] " + region(ground_shadow) + ";")
    out.append("\\end{scope}")
    for (layer, tone), pieces in sorted(fills.items()):
        text = region(pieces)
        if text:
            out.append("\\fill[ink=" + str(tone) + "] " + text + ";")
    for tone, segments in sorted(thin.items()):
        out.append("\\draw[ink=" + str(tone) + ",line width=.2pt] " + " ".join(path(line, closed) for line, closed in chains(segments)) + ";")
    for weight, width in ((0, ".35pt"), (1, ".8pt")):
        out.append("\\draw[line width=" + width + "] " + " ".join(path(line, closed) for line, closed in chains(edges[weight])) + ";")
    for _, macro, anchor, pieces, size, _ in figures:
        place = "\\begin{scope}[staffage={" + number(anchor[0]) + "," + number(anchor[1]) + "}" + ("" if size == 1 else ",scale=" + number(size)) + "]\\LlmStaffage" + macro + "\\end{scope}"
        out.append(place if pieces is None else "\\begin{scope}\\clip " + region(pieces) + ";" + place + "\\end{scope}")
    out += ["\\end{tikzpicture}", "\\end{center}}", ""]
    used = {figure[1] for figure in figures}
    macros = [m for m in staffage_file.read_text(encoding="utf8").split("\\newcommand")[1:] if m[len("{\\LlmStaffage"):m.index("}")] in used] if staffage_file.exists() else []
    text = "".join("\\newcommand" + m for m in macros) + "\n".join(out)
    destination = generated / "model.tex" if "draft" in sys.argv else target
    write(destination, text)
    print("[DEBUG] wrote", destination, len(text.encode("utf8")), "bytes")


main()
