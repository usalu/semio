"""🏀 A cream block with fat sunflower larch timbers stuck upright into its skin shoves its top storey over the street and wears a cherry ball court caged by seven sky-blue hoops."""
import math
import sys
from house_kit import House, soft

EAST, WEST, GARDEN, SET_BACK, STREET = ("z", -4.5, -1), ("z", 4.5, 1), ("x", -10.0, -1), ("x", -6.0, -1), ("x", 10.0, 1)

# larch timbers cast into the skin: (middle along the wall, width, foot, head); irregular, and never in front of an opening
TIMBERS = {
    50: dict(east=((-9.55, 0.3, 0.3, 6.3), (-8.8, 0.42, 0.3, 6.3), (-7.75, 0.28, 2.65, 3.95), (-6.6, 0.4, 2.65, 3.95), (-5.45, 0.42, 0.3, 9.6), (-4.75, 0.26, 0.3, 9.6), (-4.0, 0.4, 0.3, 9.6), (-2.85, 0.3, 2.65, 4.45), (-1.75, 0.42, 5.7, 7.05), (-0.65, 0.42, 0.3, 9.6), (0.2, 0.28, 0.3, 9.6), (2.15, 0.44, 0.3, 9.6), (2.9, 0.28, 0.3, 9.6), (5.65, 0.4, 0.3, 9.6), (7.2, 0.3, 2.65, 3.95), (8.15, 0.42, 5.7, 6.95), (9.35, 0.44, 0.3, 9.6)),
             east_nose=((10.7, 0.32, 5.95, 9.6), (11.6, 0.46, 5.95, 9.6), (13.45, 0.36, 5.95, 9.6)),
             west=((-9.55, 0.4, 0.3, 6.3), (-8.75, 0.28, 0.3, 6.3), (-7.1, 0.42, 2.65, 3.95), (-5.4, 0.28, 0.3, 9.6), (-4.7, 0.44, 0.3, 9.6), (-3.95, 0.3, 0.3, 9.6), (-2.3, 0.42, 2.65, 3.95), (-0.55, 0.3, 0.3, 9.6), (0.2, 0.42, 0.3, 9.6), (2.2, 0.3, 0.3, 9.6), (3.0, 0.46, 0.3, 9.6), (3.85, 0.26, 0.3, 9.6), (6.25, 0.4, 0.3, 9.6), (7.7, 0.42, 2.65, 3.95), (9.5, 0.36, 0.3, 9.6)),
             west_nose=((10.75, 0.46, 5.95, 9.6), (11.65, 0.3, 5.95, 9.6), (13.45, 0.4, 5.95, 9.6)),
             garden=((-4.1, 0.34, 0.3, 6.3), (-2.7, 0.3, 2.65, 3.95), (-1.5, 0.42, 2.65, 3.95), (0.0, 0.46, 0.3, 6.3), (1.6, 0.3, 2.65, 3.95), (2.8, 0.42, 2.65, 3.95), (4.1, 0.34, 0.3, 6.3)),
             set_back=((-3.9, 0.3, 6.6, 9.6), (-2.7, 0.44, 6.6, 9.6), (-1.2, 0.3, 6.6, 9.6), (1.1, 0.44, 6.6, 9.6), (3.4, 0.36, 6.6, 9.6)), street=((-0.75, 0.42, 0.3, 5.7), (0.05, 0.28, 0.3, 5.7), (0.8, 0.42, 0.3, 5.7))),
    100: dict(east=((-9.2, 0.54, 0.3, 6.3), (-7.1, 0.5, 2.65, 3.95), (-5.25, 0.42, 0.3, 9.6), (-4.2, 0.6, 0.3, 9.6), (-2.3, 0.5, 2.65, 4.45), (-0.1, 0.6, 0.3, 9.6), (2.55, 0.5, 0.3, 9.6), (5.75, 0.5, 0.3, 9.6), (7.65, 0.5, 2.65, 3.95), (9.4, 0.5, 0.3, 9.6)), east_nose=((11.3, 0.6, 5.95, 9.6),),
              west=((-9.2, 0.54, 0.3, 6.3), (-5.2, 0.6, 0.3, 9.6), (-4.15, 0.42, 0.3, 9.6), (-0.1, 0.6, 0.3, 9.6), (2.5, 0.42, 0.3, 9.6), (3.6, 0.6, 0.3, 9.6), (9.55, 0.42, 0.3, 9.6)), west_nose=((11.3, 0.6, 5.95, 9.6),),
              garden=((-4.0, 0.46, 0.3, 6.3), (0.0, 0.6, 0.3, 6.3), (4.0, 0.46, 0.3, 6.3)), set_back=((-2.2, 0.6, 6.6, 9.6), (3.5, 0.5, 6.6, 9.6)), street=((0.0, 0.6, 0.3, 5.7),)),
    200: dict(east=((-4.6, 0.8, 0.3, 9.6), (-0.1, 0.7, 0.3, 9.6), (2.6, 0.7, 0.3, 9.6), (9.35, 0.62, 0.3, 9.6)), east_nose=((11.2, 0.7, 5.95, 9.6),), west=((-4.6, 0.8, 0.3, 9.6), (-0.1, 0.7, 0.3, 9.6), (3.2, 0.8, 0.3, 9.6)), west_nose=((11.2, 0.7, 5.95, 9.6),), garden=((0.0, 0.7, 0.3, 6.3),), set_back=(), street=()),
    500: dict(east=((-4.7, 1.2, 0.3, 9.6), (1.0, 1.2, 0.3, 9.6)), east_nose=((11.0, 1.1, 5.95, 9.6),), west=((-4.7, 1.2, 0.3, 9.6), (3.2, 1.2, 0.3, 9.6)), west_nose=(), garden=(), set_back=(), street=()),
}

# windows: (name, from, to, sill, head, coarsest scale that draws it)
WINDOWS = dict(
    east=(("kitchen", -3.5, -1.1, 1.25, 2.5, 200), ("garage", 6.45, 8.85, 1.5, 2.5, 100), ("bedroom-1", -8.3, -5.9, 4.1, 5.6, 500), ("bath", -3.5, -1.1, 4.6, 5.6, 200), ("laundry", 0.85, 1.65, 4.6, 5.6, 100), ("shower", 3.9, 4.7, 4.6, 5.6, 100),
          ("family", 6.45, 8.85, 4.1, 5.6, 500), ("study", -3.3, -1.3, 7.2, 8.65, 500), ("top-shower", 0.85, 1.65, 7.65, 8.65, 100), ("main-bath", 3.45, 5.15, 7.4, 8.65, 200), ("bed", 8.25, 8.85, 7.22, 7.88, 200), ("loggia", 12.4, 13.0, 7.07, 7.73, 500)),
    west=(("living-1", -8.3, -5.9, 0.2, 2.5, 500), ("living-2", -3.5, -1.1, 0.2, 2.5, 200), ("wc", 5.0, 5.8, 1.5, 2.5, 100), ("entrance", 6.7, 9.1, 1.05, 2.5, 200), ("bedroom-2", -8.3, -5.9, 4.1, 5.6, 200), ("bedroom-3", -3.5, -1.1, 4.1, 5.6, 200), ("desk", 5.0, 5.8, 4.6, 5.6, 100),
          ("bedroom-4", 6.7, 9.1, 4.1, 5.6, 500), ("stair-low", 0.85, 1.65, 2.6, 4.45, 200), ("stair-high", 0.85, 1.65, 5.7, 7.55, 200), ("guest", -3.3, -1.3, 7.2, 8.65, 500), ("dressing", 5.0, 5.8, 7.65, 8.65, 100), ("vanity", 7.6, 8.2, 7.42, 8.08, 200), ("loggia", 12.4, 13.0, 7.07, 7.73, 500)))


def build(scale):
    k = House("street-court-house", scale)
    k.inner, k.boards = ("ink", "plasterboard"), ("shade", "screed")
    P, bar, blob, pane, pick = k.pillow, k.bar, k.blob, k.pane, k.pick
    rich, toy, mid, far = scale == 50, scale <= 100, scale <= 200, scale == 500

    # narrow street plot: soil, lawn, forecourt with the side path, street
    P("soil", "site", "shade", "soil", (-22, 18), (-1.05, -0.4), (-8.5, 8.5), e=20, role="ground")
    P("garden", "site", "grass", "lawn", (-22, 14.2), (-0.6, 0), (-8.5, 8.5), e=14, role="ground")
    P("street", "site", "ink", "asphalt", (14, 18), (-0.65, -0.06), (-8.5, 8.5), e=8, role="ground")
    P("paving", "site", "cream", "paving", (9.6, 14.1), (-0.3, 0.06), (-5.6, 5.6), e=10, role="ground")
    if mid:
        P("path", "site", "cream", "paving", (-5.2, 10.4), (-0.3, 0.05), (-6.2, -4.3), e=8, role="ground")

    # three cream storeys, the top one set back from the garden and 4 m out over the street
    head = 9.65
    k.prism("garden-block", "house", "cream", "skin", soft([(-10, 0, 6.35, -4.5, 4.5), (-5, 0, 6.35, -4.5, 4.5)], 0.4, end=False), e=11)
    k.prism("main-block", "house", "cream", "skin", soft([(-6, 0, head, -4.5, 4.5), (10, 0, head, -4.5, 4.5)], 0.3), e=14)
    if toy:
        k.prism("nose", "cantilever", "cream", "skin", [(9.7, 5.85, head - 0.05, -4.3, 4.3), (11.85, 5.85, head - 0.05, -4.3, 4.3)], e=11)
        P("bridge-wall-east", "cantilever", "cream", "skin", (9.7, 14), (5.75, head), (-4.5, -4.05), along="x", ends=(0, 1), e=6)
        P("bridge-wall-west", "cantilever", "cream", "skin", (9.7, 14), (5.75, head), (4.05, 4.5), along="x", ends=(0, 1), e=6)
        P("loggia-floor", "cantilever", "cream", "skin", (11.75, 14), (5.75, 6.38), (-4.45, 4.45), along="x", ends=(0, 1), e=6)
        P("loggia-head", "cantilever", "cream", "skin", (11.75, 14), (8.95, head), (-4.45, 4.45), along="x", ends=(0, 1), e=6)
    else:
        k.prism("nose", "cantilever", "cream", "skin", soft([(9.7, 5.75, head, -4.5, 4.5), (14, 5.75, head, -4.5, 4.5)], 0.4, start=False), e=11)

    # the roof: a fat cream coping round a deck and the cherry half-court; the garden terrace below it
    top = pick(9.98, 9.98, 10.02, 10.1)
    P("roof-rim", "house", "cream", "coping", (-6.2, 14.2), (9.45, top), (-4.7, 4.7), along="x", e=9)
    P("terrace-rim", "house", "cream", "coping", (-10.2, -5.9), (6.2, 6.68), (-4.7, 4.7), along="x", ends=(1, 0), e=9)
    P("court", "house", "cherry", "court-surface", (-1.0, 13.7), (9.6, top + 0.08), (-4.0, 4.0), along="x", e=12, soft=0.2)
    if mid:
        P("terrace-deck", "house", "shade", "paving", (-9.75, -6.0), (6.3, 6.76), (-4.2, 4.2), along="x", ends=(1, 0), e=10)
        P("roof-deck", "house", "shade", "paving", (-5.75, -1.15), (9.6, top + 0.06), (-4.2, 4.2), along="x", e=10, soft=0.2)
    y = top + 0.08
    if rich:
        for name, a, b in (("side-east", (-0.6, -3.6), (13.2, -3.6)), ("side-west", (-0.6, 3.6), (13.2, 3.6)), ("half", (-0.6, -3.6), (-0.6, 3.6)), ("base", (13.2, -3.6), (13.2, 3.6)), ("key-east", (7.7, -2.0), (13.2, -2.0)), ("key-west", (7.7, 2.0), (13.2, 2.0)), ("key-front", (7.7, -2.0), (7.7, 2.0))):
            bar("court-line-" + name, "house", "cream", "line-paint", (a[0], y, a[1]), (b[0], y, b[1]), 0.055, role="detail")
        k.pipe("court-line-circle", "house", "cream", "line-paint", [(7.7 - 2.0 * math.sin(math.pi * j / 10), y, -2.0 * math.cos(math.pi * j / 10)) for j in range(11)], 0.055, steps=1, role="detail")
    if toy:
        k.line("basket-post", "house", "ink", "steel", [(13.4, 9.7, 0.0), (13.4, 12.45, 0.0), (12.2, 12.45, 0.0)], 0.3, pick(0.08, 0.1, 0, 0))
        P("basket-board", "house", "cream", "rail-glass", (12.02, 12.2), (12.1, 13.05), (-0.75, 0.75), along="x", e=5)
        blob("basket-ring", "house", "sunflower", "steel", (11.7, 12.35, 0.0), (0.34, 0.08, 0.34))

    # larch timbers: sunflower, thick and irregular, cast upright into the skin of all storeys
    timbers = TIMBERS[scale]
    for wall, bone, face in (("east", "house", EAST), ("east_nose", "cantilever", EAST), ("west", "house", WEST), ("west_nose", "cantilever", WEST), ("garden", "house", GARDEN), ("set_back", "house", SET_BACK), ("street", "house", STREET)):
        for j, (at, w, y0, y1) in enumerate(timbers[wall]):
            k.rib("timber-%s-%d" % (wall.replace("_", "-"), j), bone, "sunflower", "larch", face, "y", (at - w / 2, at + w / 2), (y0, y1), c=0.1)

    # the chosen windows of the long walls
    out = pick(0.12, 0.14, 0.18, 0.28)
    for side, face in (("east", EAST), ("west", WEST)):
        for name, a, b, y0, y1, last in WINDOWS[side]:
            if scale <= last:
                g = pick(0.0, 0.04, 0.12, 0.3) if b - a < 0.7 else 0.0
                pane("window-%s-%s" % (name, side), "cantilever" if a > 10 else "house", face, (a - g, b + g), (y0 - g, y1 + g), proud=out, sunk=0.6 if toy and name == "loggia" else 0.14, e=4 if b - a < 0.9 else 5)
    if mid:
        pane("glass-fixed", "house", EAST, (-8.3, -7.05), (0.2, 2.5))
    pane("glass-slider", "sliding-door", EAST, (-7.15, -5.9), (0.2, 2.5), proud=pick(0.24, 0.27, 0.32, 0.42), sunk=pick(-0.03, -0.03, -0.03, 0.1))

    # garden front: two axes on both storeys; the two doors to the terrace
    for name, a, b in (("dining", -3.7, -0.7), ("living", 0.7, 3.7)):
        pane("garden-%s" % name, "house", GARDEN, (a, b), (0.2, 2.5), proud=out)
        if mid:
            pane("garden-bedroom-%s" % name, "house", GARDEN, (a, b), (4.1, 5.6))
    if mid:
        pane("terrace-door", "house", SET_BACK, (-0.5, 0.5), (6.7, 8.55), proud=pick(0.12, 0.14, 0.18, 0.26))
    if toy:
        pane("terrace-door-guest", "house", SET_BACK, (1.75, 2.7), (6.7, 8.55))

    # street face under the cantilever: garage gate, cherry entrance door, two windows above
    if mid:
        pane("garage-gate", "house", STREET, (-3.9, -1.3), (0.1, 2.5), "shade", "frame", role="body")
        pane("door", "house", STREET, (1.25, 2.4), (0.1, 2.5), "cherry", "door", role="body")
    if toy:
        pane("street-window-family", "house", STREET, (-3.9, -1.3), (4.1, 5.6))
        pane("street-window-bedroom", "house", STREET, (1.3, 3.9), (4.1, 5.6))
    if rich:
        pane("door-side-light", "house", STREET, (2.5, 3.9), (0.1, 2.5))
        blob("door-knob", "house", "sunflower", "steel", (k.on(STREET)[0], 1.3, 1.5), (0.08, 0.09, 0.09), near=k.on(STREET)[1])

    # loggia over the street: four panes, a glass plate, one chair
    if toy:
        for j, z in enumerate((-4.05, -2.02, 0.0, 2.02)):
            P("loggia-glass-%d" % j, "cantilever", "sky", "glass", (11.8, 12.02), (6.38, 8.95), (z, z + 2.03), along="x", role="glazing")
        P("loggia-railing", "cantilever", "sky", "rail-glass", (13.68, 13.88), (6.38, 7.45), (-4.03, 4.03), along="x", e=8, role="glazing")
    else:
        for j, (z0, z1) in enumerate(((-3.9, 0.02), (-0.02, 3.9))):
            pane("loggia-glass-%d" % j, "cantilever", ("x", 14.0, 1), (z0, z1), (6.4, 9.0))
    if rich:
        P("loggia-chair", "cantilever", "cherry", "fitout", (12.4, 13.2), (6.36, 6.95), (-3.6, -2.7), e=4)

    # rooms: every wall is a shell with real openings round a dark room; the garden end is two storeys high, the rest three
    k.hollow("garden-block", (-10, -5.4), (-4.5, 4.5), (0, 3.1, 6.35), seams="e", floor=0.17, shift={"e": -1.2})
    k.hollow("main-block", (-5.4, 10), (-4.5, 4.5), (0, 3.1, 6.35, head), seams="w", floor=0.08, shift={"w": 1.2})
    k.hollow("set-back", (-6, -5.4), (-4.5, 4.5), (6.3, head), seams="e", floor=6.66, shift={"e": -1.2}, like="main-block")
    if toy:
        k.hollow("nose", (10, 11.9), (-4.5, 4.5), (5.75, head), seams="w", glazed="e", plates="sn", floor=6.36, soffit=True)
        k.plate("bridge-wall-east", (9.45, -4.5), (14, -4.5), (5.75, head))
        k.plate("bridge-wall-west", (14, 4.5), (9.45, 4.5), (5.75, head))
    else:
        k.hollow("nose", (10, 14), (-4.5, 4.5), (5.75, head), seams="w", floor=6.36, soffit=True, reach={"s": (0.55, 0), "n": (0, 0.55)})

    # seven equal sky-blue hoops: half ellipses that spring plumb from the coping, with three purlins and the ink net
    r = pick(0.12, 0.15, 0.19, 0.28)
    hoops = pick(tuple(-0.75 + 2.4167 * j for j in range(7)), tuple(-0.75 + 2.4167 * j for j in range(7)), tuple(-0.75 + 3.625 * j for j in range(5)), tuple(-0.75 + 4.8333 * j for j in range(4)))
    for j, x in enumerate(hoops):
        k.arch("hoop-%d" % j, "court-fence", "sky", "pipe-steel", (x, top - 0.1, 0.0), 13.44, 4.3, r)
    for j, (z, y1) in enumerate(pick(((0, 13.44), (-3.0, 12.4), (3.0, 12.4)), ((0, 13.44), (-3.0, 12.4), (3.0, 12.4)), ((0, 13.44),), ())):
        bar("purlin-%d" % j, "court-fence", "sky", "pipe-steel", (-0.75, y1, z), (13.75, y1, z), pick(0.07, 0.09, 0.12, 0))
    if rich:
        rise = lambda z: 9.9 + 3.5 * math.sqrt(1 - (z / 4.3) ** 2)
        for j, z in enumerate((-3.75, -1.6, 1.6, 3.75)):
            bar("net-cord-%d" % j, "court-fence", "ink", "net", (-0.75, rise(z), z), (13.75, rise(z), z), 0.035, role="detail")
        for end, x in (("garden", -0.75), ("street", 13.75)):
            for j, z in enumerate((-2.6, 0.0, 2.6)):
                bar("net-%s-upright-%d" % (end, j), "court-fence", "ink", "net", (x, top, z), (x, rise(z), z), 0.035, role="detail")
            for j, h in enumerate((11.1, 12.3)):
                w = 4.3 * math.sqrt(1 - ((h - 9.9) / 3.5) ** 2)
                bar("net-%s-row-%d" % (end, j), "court-fence", "ink", "net", (x, h, -w), (x, h, w), 0.035, role="detail")

    # the light stair from the terrace up to the court: two flights round a landing, each with its bent sky-blue handrail
    if mid:
        k.wedge("court-stair-lower", "house", "cream", "steel", soft([(-3.0, -8.2, -7.2, 7.45, 7.95), (-0.45, -8.2, -7.2, 6.55, 6.95)], 0.1), e=6)
        k.wedge("court-stair-upper", "house", "cream", "steel", soft([(-2.9, -7.1, -6.1, 7.5, 7.95), (-0.5, -7.1, -6.1, 9.2, 9.7), (0.5, -7.1, -6.1, 9.4, 9.7)], 0.1), e=6)
        P("court-stair-landing", "house", "cream", "steel", (-8.2, -6.05), (7.7, 8.0), (-4.15, -2.7), e=6)
    if toy:
        k.line("court-handrail-lower", "house", "sky", "pipe-steel", [(-8.25, 6.7, -0.4), (-8.25, 7.75, -0.4), (-8.25, 9.0, -2.8), (-8.25, 9.0, -4.1), (-6.1, 9.0, -4.1)], 0.3, pick(0.06, 0.08, 0, 0))
        k.line("court-handrail-upper", "house", "sky", "pipe-steel", [(-7.15, 8.0, -2.85), (-7.15, 9.0, -2.85), (-7.15, 10.7, -0.5), (-7.15, 10.7, 0.5), (-6.2, 10.7, 0.5)], 0.3, pick(0.06, 0.08, 0, 0))
        P("terrace-guard-garden", "house", "sky", "rail-glass", (-9.95, -9.78), (6.6, 7.5), (-4.3, 4.3), along="x", e=8, role="glazing")
        k.prism("roof-guard-east", "house", "sky", "rail-glass", soft([(-5.8, 9.9, 10.65, -4.42, -4.26), (-1.0, 9.9, 10.65, -4.42, -4.26)], 0.12), e=6, role="glazing")
    if rich:
        k.prism("terrace-guard-east", "house", "sky", "rail-glass", soft([(-9.7, 6.6, 7.5, -4.42, -4.26), (-6.2, 6.6, 7.5, -4.42, -4.26)], 0.12), e=6, role="glazing")
        k.prism("terrace-guard-west", "house", "sky", "rail-glass", soft([(-9.7, 6.6, 7.5, 4.26, 4.42), (-6.2, 6.6, 7.5, 4.26, 4.42)], 0.12), e=6, role="glazing")
        k.prism("roof-guard-west", "house", "sky", "rail-glass", soft([(-5.8, 9.9, 10.65, 4.26, 4.42), (-1.0, 9.9, 10.65, 4.26, 4.42)], 0.12), e=6, role="glazing")
        P("terrace-table", "house", "cream", "fitout", (-8.9, -7.9), (7.25, 7.45), (1.0, 2.8), e=4)
        bar("terrace-table-leg", "house", "ink", "fitout", (-8.4, 6.7, 1.9), (-8.4, 7.3, 1.9), 0.1)
        for j, z in enumerate((1.3, 2.5)):
            blob("terrace-stool-%d" % j, "house", "cherry", "fitout", (-7.55, 6.98, z), (0.25, 0.28, 0.25))
        P("heat-pump", "house", "sky", "casing", (-4.7, -3.4), (10.0, 10.8), (2.8, 3.6), e=3)
        blob("heat-pump-fan", "house", "ink", "casing", (-4.05, 10.4, 2.8), (0.3, 0.3, 0.06))
        for j, (x, back) in enumerate(((-8.0, True), (-6.8, False))):
            z, rank = k.on(EAST, back)
            bar("glint-%d" % j, "sliding-door" if j else "house", "cream", "glass", (x, 1.5, z), (x + 0.4, 2.1, z), 0.07, role="glazing", near=rank)

    # larch veranda round the garden corner
    P("veranda", "house", "sunflower", "larch", (-13, -9.8), (0, pick(0.24, 0.27, 0.32, 0.45)), (-6.3, 4.5), e=9)
    if mid:
        P("veranda-arm", "house", "sunflower", "larch", (-11, -5.2), (0, pick(0.23, 0.26, 0.31, 0.44)), (-6.3, -4.35), e=9)

    mm = lambda *v: round(2000 * pick(*v))
    fat = round(1000 * max(t[1] for t in timbers["east"]))
    k.publish(
        ("A cream block of three storeys with fat, irregular sunflower larch timbers cast upright into its skin shoves its top storey 4 m over the street; on its roof lies a cherry basketball half-court caged by seven equal sky-blue hoops, a light stair climbs to it from the garden terrace, and a larch veranda turns round the garden corner.", "Ein cremefarbener Block aus drei Geschossen mit dicken, unregelmässigen sonnenblumengelben Lärchenhölzern, aufrecht in seine Haut gegossen, schiebt sein oberstes Geschoss 4 m über die Strasse; auf seinem Dach liegt ein kirschrotes halbes Basketballfeld im Käfig aus sieben gleichen himmelblauen Bögen, eine leichte Treppe steigt von der Gartenterrasse hinauf, und eine Lärchenveranda biegt um die Gartenecke."),
        ("Every mass is a soap bar with soft corners; the timbers are swollen to at most %d mm, the coping to %d mm, the hoops to %d mm." % (fat, round(1000 * (top - 9.45)), mm(0.12, 0.15, 0.19, 0.28)), "Jede Masse ist ein Seifenstück mit weichen Ecken; die Hölzer sind auf höchstens %d mm geschwollen, die Abdeckung auf %d mm, die Bögen auf %d mm." % (fat, round(1000 * (top - 9.45)), mm(0.12, 0.15, 0.19, 0.28))),
        [("The concrete skins and their EPS core are one block; about a third of the timbers, each fatter, run through all storeys between the window axes; the net is four cords and two netted gables.", "Die Betonschalen und ihr EPS-Kern sind ein Block; etwa ein Drittel der Hölzer, jedes dicker, läuft zwischen den Fensterachsen durch alle Geschosse; das Netz sind vier Schnüre und zwei vernetzte Giebel."),
         ("Fewer and fatter timbers; the court is one cherry field, the hoops carry three purlins and no net.", "Weniger und dickere Hölzer; der Platz ist ein kirschrotes Feld, die Bögen tragen drei Pfetten und kein Netz."),
         ("Four broad timbers per long wall, five hoops with one ridge; the nose is one mass with two glass bubbles.", "Vier breite Hölzer je Längswand, fünf Bögen mit einem First; die Nase ist eine Masse mit zwei Glasblasen."),
         ("Two broad stripes per long wall, one big window per storey, four hoops over the cherry court.", "Zwei breite Streifen je Längswand, ein grosses Fenster je Geschoss, vier Bögen über dem kirschroten Platz.")],
        [("Frames, linings, interior, most of the timbers and of the net.", "Rahmen, Laibungen, Innenraum, die meisten Hölzer und der grösste Teil des Netzes."),
         ("Net, court lines, table and stools, heat pump, glints, chair, three of the glass guards.", "Netz, Spielfeldlinien, Tisch und Hocker, Wärmepumpe, Glanzlichter, Stuhl, drei der Glasbrüstungen."),
         ("Basket, handrails, glass guards, loggia parts, the narrow windows of laundry, showers, WC and dressing room.", "Korb, Handläufe, Glasbrüstungen, Loggiateile, die schmalen Fenster von Waschraum, Duschen, WC und Ankleide."),
         ("Outer stair, decks, path, doors, purlins, the windows of kitchen, baths and stair.", "Aussentreppe, Decks, Weg, Türen, Pfetten, die Fenster von Küche, Bädern und Treppe.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
