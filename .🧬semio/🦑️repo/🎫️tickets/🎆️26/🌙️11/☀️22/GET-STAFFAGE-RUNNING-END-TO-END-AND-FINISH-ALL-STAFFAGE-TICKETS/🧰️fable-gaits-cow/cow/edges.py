"""🪒 Hand cleaning of the serrated coat patch outlines of the dairy cow, edited in place as text so that every other byte of the asset stays: in the closed outlines of `patch-barrel`, `patch-chest`, `patch-rump` and `rumen-flank` (every scale and view that draws them as a polygon) each run of corners that turn left and right in alternation over edges shorter than six smallest features of the scale (a saw of the traced visibility edge) is replaced by the centre line through the midpoints of its teeth, then thinned to a quarter of the smallest feature of the scale; corners outside such a run keep their coordinates. usage: cow-edges.py <asset json> [--dry]"""
import json
import math
import sys

DECODER = json.JSONDecoder()
FEATURE = {"50": 0.0075, "100": 0.015, "200": 0.03, "500": 0.075}
NAMES = ("patch-barrel", "patch-chest", "patch-rump", "rumen-flank")
TOOTH_DEG = 12.0
TOOTH_FEATURES = 6.0


def skip(text, i):
    """⏭️ Index of the first character at or after i that is not white space."""
    while text[i] in " \t\r\n":
        i += 1
    return i


def span(text, start, path):
    """🔎 Start and end of the value that `path` (keys and list indices) reaches from the value starting at `start`."""
    start = skip(text, start)
    if not path:
        return start, DECODER.raw_decode(text, start)[1]
    i, index = skip(text, start + 1), 0
    while True:
        if text[start] == "{":
            key, i = DECODER.raw_decode(text, i)
            i = skip(text, skip(text, i) + 1)
        else:
            key = index
        if key == path[0]:
            return span(text, i, path[1:])
        i = skip(text, DECODER.raw_decode(text, i)[1])
        if text[i] != ",":
            raise KeyError(path)
        i, index = skip(text, i + 1), index + 1


def turn(a, b, c):
    """↩️ Signed turn in degrees at b on the way from a to c."""
    x1, y1, x2, y2 = b[0] - a[0], b[1] - a[1], c[0] - b[0], c[1] - b[1]
    return math.degrees(math.atan2(x1 * y2 - y1 * x2, x1 * x2 + y1 * y2))


def saws(points, reach):
    """🪚 Runs (first index, length) of at least three neighbouring corners whose turns alternate in sign and exceed the tooth angle and whose joining edges are shorter than `reach`, on the closed outline; a run never wraps more than once."""
    n = len(points)
    turns = [turn(points[i - 1], points[i], points[(i + 1) % n]) for i in range(n)]
    tooth = [abs(t) >= TOOTH_DEG for t in turns]
    linked = [tooth[i] and tooth[(i + 1) % n] and turns[i] * turns[(i + 1) % n] < 0 and math.dist(points[i], points[(i + 1) % n]) <= reach for i in range(n)]
    if all(linked):
        return [(0, n)]
    start = next(i for i in range(n) if not linked[i - 1])
    runs, i = [], 0
    while i < n:
        j = (start + i) % n
        if linked[j]:
            length = 1
            while linked[(j + length) % n]:
                length += 1
            if length + 1 >= 3:
                runs.append((j, length + 1))
            i += length + 1
        else:
            i += 1
    return runs


def thin(line, tolerance):
    """📏 Douglas-Peucker of an open line."""
    if len(line) < 3:
        return line
    (ax, ay), (bx, by) = line[0], line[-1]
    span_len = math.hypot(bx - ax, by - ay) or 1e-12
    worst, at = 0.0, 0
    for k in range(1, len(line) - 1):
        d = abs((bx - ax) * (line[k][1] - ay) - (by - ay) * (line[k][0] - ax)) / span_len
        if d > worst:
            worst, at = d, k
    if worst <= tolerance:
        return [line[0], line[-1]]
    return thin(line[: at + 1], tolerance)[:-1] + thin(line[at:], tolerance)


def off(p, outline):
    """📐 Distance of a point to a closed outline."""
    best = math.inf
    for (ax, ay), (bx, by) in zip(outline, outline[1:] + outline[:1]):
        t = max(0.0, min(1.0, ((p[0] - ax) * (bx - ax) + (p[1] - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2 or 1e-12)))
        best = min(best, math.hypot(p[0] - ax - t * (bx - ax), p[1] - ay - t * (by - ay)))
    return best


def clean(points, tolerance, reach):
    """🧼 The outline with every saw replaced by its thinned centre line, repeated until no saw is left (at most six passes)."""
    points = [tuple(p) for p in points]
    for _ in range(6):
        runs = saws(points, reach)
        if not runs:
            break
        n = len(points)
        drop, put = set(), {}
        for first, length in runs:
            ids = [(first + k) % n for k in range(length)]
            mids = [((points[a][0] + points[b][0]) / 2, (points[a][1] + points[b][1]) / 2) for a, b in zip(ids, ids[1:])]
            line = thin([points[ids[0] - 1]] + mids + [points[(ids[-1] + 1) % n]], tolerance)[1:-1]
            drop.update(ids)
            put[ids[0]] = line
        out = []
        for i in range(n):
            if i in put:
                out.extend(put[i])
            if i not in drop:
                out.append(points[i])
        points = out
    return [[round(x, 4), round(y, 4)] for x, y in points]


def main(path, dry):
    text = open(path, encoding="utf-8").read()
    asset = json.loads(text)["asset"]
    edits = []
    for scale, representation in asset["representations"].items():
        for view, shapes in representation.get("geometry", {}).items():
            for index, shape in enumerate(shapes):
                if shape["id"] not in NAMES or shape["kind"] != "poly" or not shape.get("closed"):
                    continue
                reach = FEATURE[scale] * TOOTH_FEATURES
                new = clean(shape["points"], FEATURE[scale] / 4, reach)
                if new == shape["points"]:
                    continue
                moved = max(off(p, [tuple(q) for q in shape["points"]]) for p in new)
                a, b = span(text, 0, ["asset", "representations", scale, "geometry", view, index, "points"])
                indent = " " * (a - text.rfind("\n", 0, a) - 1)
                edits.append((a, b, json.dumps(new, indent=2).replace("\n", "\n" + indent)))
                print(f"1:{scale} {view} {shape['id']}: {len(shape['points'])} -> {len(new)} corners, saws left {len(saws([tuple(p) for p in new], reach))}, farthest new corner from the old outline {moved * 1000:.1f} mm")
    for a, b, new in sorted(edits, reverse=True):
        text = text[:a] + new + text[b:]
    json.loads(text)
    if not dry:
        open(path, "w", encoding="utf-8").write(text)
    print(f"{len(edits)} outlines, {len(text)} characters{' (dry run, nothing written)' if dry else ''}")


main(sys.argv[1], "--dry" in sys.argv)
