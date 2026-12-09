import json, math, sys

PADDING = 24.0
ZOOM_MIN, ZOOM_MAX = 0.05, 32.0
VIEWPORT = (1280, 800)
CASES = [
    ((10, 20, 100, 50), 1, (1280, 800)),
    ((0, 0, 612, 792), 3, (1280, 800)),
    ((-200, -100, 400, 300), 7, (800, 600)),
    ((5, 5, 1, 1), 1, (1280, 800)),
    ((0, 0, 100000, 100000), 2, (1280, 800)),
    ((40, 60, 0, 0), 9, (800, 600)),
    ((0, 0, 0, 80), 1, (1280, 800)),
    ((300, 10, 900, 0), 5, (468, 600)),
    ((10, 20, 100, 50, math.pi / 2), 4, (1280, 800)),
    ((0, 0, 200, 100, math.pi / 4), 8, (800, 600)),
    ((-50, 30, 80, 40, -math.pi / 6), 2, (1280, 800)),
    ((100, 100, 60, 60, math.pi), 3, (468, 600)),
]


def extent(x, y, w, h, rotation):
    # axis-aligned box of the rectangle rotated about its centre, by its four rotated corners
    cx, cy, c, s = x + w / 2, y + h / 2, math.cos(rotation), math.sin(rotation)
    corners = [(cx + c * dx - s * dy, cy + s * dx + c * dy) for dx in (-w / 2, w / 2) for dy in (-h / 2, h / 2)]
    xs, ys = [p[0] for p in corners], [p[1] for p in corners]
    return min(xs), min(ys), max(xs), max(ys)


def framing(x, y, w, h, rotation, revision):
    min_x, min_y, max_x, max_y = extent(x, y, w, h, rotation)
    return {"revision": revision, "minX": min_x, "minY": min_y, "maxX": max_x, "maxY": max_y, "padding": PADDING}


def host_fit(f, viewport):
    # independent re-derivation of the host-side Canvas2dFraming fit for a measured viewport
    dx, dy = f["maxX"] - f["minX"], f["maxY"] - f["minY"]
    zx = max(viewport[0] - 2 * PADDING, 1.0) / dx if dx > 0 else float("inf")
    zy = max(viewport[1] - 2 * PADDING, 1.0) / dy if dy > 0 else float("inf")
    zoom = 1.0 if dx == 0 and dy == 0 else min(max(min(zx, zy), ZOOM_MIN), ZOOM_MAX)
    return {"x": (f["minX"] + f["maxX"]) / 2, "y": (f["minY"] + f["maxY"]) / 2, "zoom": zoom}


cases = []
for bounds, revision, viewport in CASES:
    x, y, w, h, rotation = (*bounds, 0.0)[:5]
    f = framing(x, y, w, h, rotation, revision)
    cases.append({"bounds": {"x": x, "y": y, "width": w, "height": h, "rotation": rotation}, "revision": revision, "framing": f, "viewport": list(viewport), "camera": host_fit(f, viewport)})
text = json.dumps({"padding": PADDING, "cases": cases}, indent=2) + "\n"
if len(sys.argv) > 1:
    open(sys.argv[1], "w").write(text)
else:
    sys.stdout.write(text)
