"""🔎️ Checks the lettering of the candidate document of this folder: every `text` shape of every drawing, in English and German and as the product sets it on paper (anchor, rotation, mirrored reverse views), must keep clear of every drawn line that no later fill covers, of the cut-line markers the product adds, of cut material and of every other text (python3, stdlib only).

Usage: `python3 check-lettering-slope-cantilever-house.py [scale,…]` prints one line per clash and the number of texts checked.
"""
import json
import math
import os
import re
import sys

NARROW, WIDE = "iljtfr.,:;'|· ()", "mwMW"


def width(text, size, bold):
    """📏️ The set width of a text in metres, from Helvetica-like advance widths."""
    total = sum(0.28 if c in NARROW else 0.86 if c in WIDE else 0.34 if c == "²" else 0.68 if c.isupper() else 0.57 for c in text)
    return total * size * (1.06 if bold else 1.0)


def box(text, language, scale, mirrored):
    """⬛️ The paper box of a text as (anchor, angle, x0, x1, y0, y1): the box is axis-aligned in the frame turned by the angle about the anchor."""
    size = text.get("sizeMm", 2.5) * scale / 1000
    anchor, turn = text.get("anchor", "start"), text.get("rotationDeg", 0)
    x = text["x"]
    if mirrored:
        x = -x
        if turn != 90:
            anchor, turn = {"start": "end", "middle": "middle", "end": "start"}[anchor], -turn
    w = width(text["text"][language], size, text.get("weight") == "bold")
    x0 = {"start": 0.0, "middle": -w / 2, "end": -w}[anchor]
    low = -0.22 * size if re.search("[gjpqy,()]", text["text"][language]) else 0.0
    pad = 0.12 * size
    return (x, text["y"]), turn, x0 - pad, x0 + w + pad, low - pad, 0.74 * size + pad


def local(point, origin, turn):
    """🔄️ A paper point in the frame of a text box."""
    c, s = math.cos(math.radians(-turn)), math.sin(math.radians(-turn))
    dx, dy = point[0] - origin[0], point[1] - origin[1]
    return dx * c - dy * s, dx * s + dy * c


def crosses(a, b, x0, x1, y0, y1):
    """✂️ Whether the segment a-b touches the axis-aligned box (Liang-Barsky)."""
    t0, t1 = 0.0, 1.0
    for p, q in ((a[0] - b[0], a[0] - x0), (b[0] - a[0], x1 - a[0]), (a[1] - b[1], a[1] - y0), (b[1] - a[1], y1 - a[1])):
        if abs(p) < 1e-12:
            if q < 0:
                return False
        else:
            t = q / p
            if p < 0:
                t0 = max(t0, t)
            else:
                t1 = min(t1, t)
    return t0 <= t1


def rings_of(shape):
    """➰️ The polylines of a shape as (points, closed)."""
    if shape.get("kind") == "poly":
        return [(shape["points"], shape.get("closed", True))]
    if shape.get("kind") == "path":
        out = []
        for part in shape["d"].split("M")[1:]:
            numbers = [float(n) for n in re.findall(r"-?\d+(?:\.\d+)?(?:e-?\d+)?", part)]
            out.append((list(zip(numbers[0::2], numbers[1::2])), "Z" in part))
        return out
    return []


def inside(point, ring):
    """🎯️ Whether a point lies inside a ring (even-odd)."""
    hit = False
    for (ax, ay), (bx, by) in zip(ring, ring[1:] + ring[:1]):
        if (ay > point[1]) != (by > point[1]) and point[0] < ax + (point[1] - ay) * (bx - ax) / (by - ay):
            hit = not hit
    return hit


def corners(origin, turn, x0, x1, y0, y1):
    """📐️ The paper corners of a text box."""
    c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    return [(origin[0] + x * c - y * s, origin[1] + x * s + y * c) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]


def check(scale, drawings, drawing):
    """🩺️ The clashes of one drawing as text lines."""
    mirrored = drawing["facing"] == "reverse"
    flip = -1 if mirrored else 1
    segments, fills = [], []
    for order, shape in enumerate(drawing["geometry"]):
        rings = [([(flip * x, y) for x, y in points], closed) for points, closed in rings_of(shape)]
        if shape.get("filled"):
            fills.append((order, [points for points, _ in rings]))
        for points, closed in rings:
            for a, b in zip(points, points[1:] + (points[:1] if closed else [])):
                segments.append((shape["id"], a, b, order))
    far = 1e3
    if scale <= 200:
        if drawing["viewpoint"] == "plan":
            for other in drawings:
                if other["kind"] == "section":
                    at = other["section"]["plane"]
                    segments.append((f"marker-{other['id']}", (-far, at), (far, at), far) if other["viewpoint"] == "elevation" else (f"marker-{other['id']}", (at, -far), (at, far), far))
        elif drawing["kind"] == "section":
            for other in drawings:
                if other["kind"] == "floor-plan":
                    segments.append((f"marker-{other['id']}", (-far, other["section"]["plane"]), (far, other["section"]["plane"]), far))
    cuts = [(shape["id"], [[(flip * x, y) for x, y in points] for points, _ in rings_of(shape)]) for shape in drawing["geometry"] if shape.get("cut")]
    texts = [t for t in drawing["geometry"] if t.get("kind") == "text"]
    out = []
    for language in ("en", "de"):
        boxes = [(t, box(t, language, scale, mirrored)) for t in texts]
        for n, (t, (origin, turn, x0, x1, y0, y1)) in enumerate(boxes):
            said = f"1:{scale} {drawing['id']} {language} '{t['text'][language]}' ({t['id']})"
            mine = corners(origin, turn, x0, x1, y0, y1)
            covered = max((order for order, rings in fills if all(sum(inside(corner, ring) for ring in rings) % 2 for corner in mine)), default=-1)
            hits = sorted({id for id, a, b, order in segments if order > covered and crosses(local(a, origin, turn), local(b, origin, turn), x0, x1, y0, y1)})
            if hits:
                out.append(f"{said} touches {', '.join(hits[:6])}")
            centre = corners(origin, turn, (x0 + x1) / 2, (x0 + x1) / 2, (y0 + y1) / 2, (y0 + y1) / 2)[0]
            over = [id for id, rings in cuts if sum(inside(centre, ring) for ring in rings) % 2]
            if over:
                out.append(f"{said} lies on cut {', '.join(over[:4])}")
            for other, (o2, turn2, a0, a1, b0, b1) in boxes[n + 1:]:
                theirs = corners(o2, turn2, a0, a1, b0, b1)
                if any(crosses(local(p, o2, turn2), local(q, o2, turn2), a0, a1, b0, b1) for p, q in zip(mine, mine[1:] + mine[:1])) or any(crosses(local(p, origin, turn), local(q, origin, turn), x0, x1, y0, y1) for p, q in zip(theirs, theirs[1:] + theirs[:1])):
                    out.append(f"{said} touches text '{other['text'][language]}'")
    return out, len(texts)


document = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))
asset = document.get("asset", document)
scales = sys.argv[1].split(",") if len(sys.argv) > 1 else sorted(asset["representations"], key=int)
count, clashes = 0, 0
for key in scales:
    drawings = asset["representations"][key]["drawings"]
    for drawing in drawings:
        lines, texts = check(int(key), drawings, drawing)
        count += texts
        clashes += len(lines)
        for line in lines:
            print(line)
print(f"{count} texts checked in English and German, {clashes} clashes")
