"""🏸 Hillside badminton house in retro: basalt boxes barred with bold lying cream ribs that step out of a mustard hill one above the other, teal loggia fronts, a few chosen windows, a burnt-orange badminton court on the roof under seven petrol pipe arches, the long cream garden stair beside it and the dark street at the foot."""
import sys

from retro_h_house import House, arc, band, decisions, rect

SLUG = "hillside-badminton-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the ribbed basalt house on the hill, every terrain cut, wall, rib field, chosen window, the garden stair and the court with its seven arches set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des gerippten Basalthauses am Hang, jeder Geländeschnitt, jede Wand, jedes Rippenfeld, jedes gewählte Fenster, die Gartentreppe und das Spielfeld mit seinen sieben Bögen je Massstab von Hand auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    h.frame_sw = "cream"
    dark = "brown-black"
    glass = {3: 0.02, 2: 0.03, 1: 0.05, 0: 0.08}[L]
    S, HO = "site", "house"
    seen = lambda *views: ("elevation", "front", "plan") if L == 3 else views
    skin = dict(sw=dark, mat="skin")
    hill = dict(sw="mustard", mat="lawn", role3="ground")
    soil = dict(sw="burnt-orange-flat", mat="soil", role3="ground")
    ground = dict(sw="cream", role="detail", role3="ground")
    guard = dict(sw="cream", mat="safety-glass", role="detail")
    grade = lambda z: (z + 8.5) * 0.4

    # ── the hill, 40 %, in three cuts: beside the house on both sides and behind it; burnt-orange soil on the cut faces ──
    slope = [(-14.5, -0.85), (17.1, -0.85), (17.1, 10.24), (-8.5, 0), (-14.5, 0)]
    h.cross("hill-west", S, slope, -11, -4.5, views=seen("elevation", "plan"), **hill)
    h.cross("hill-east", S, slope, 4.5, 11, **hill)
    h.cross("hill-behind", S, [(9, -0.85), (17.1, -0.85), (17.1, 10.24), (9, 7.0)], -4.5, 4.5, views=seen("plan"), **hill)
    h.box("forecourt-base", S, (-4.5, 4.5), (-0.85, 0.0), (-14.5, 9), views=seen("plan"), **hill)
    turf = {3: 0.3, 2: 0.4, 1: 0.5, 0: 0.8}[L]
    h.cross("cut-east", S, [(-18.5, -0.85), (17.1, -0.85), (17.1, 10.24 - turf), (-8.5 + turf, -0.2), (-18.5, -0.2)], 11, 11.03, views=("front",), **soil)
    h.again("cut-east", 2, (-22.03, 0, 0))
    h.box("cut-hill", S, (-11, 11), (-0.85, 10.24 - turf), (17.1, 17.13), views=(), **soil)

    # ── street, forecourt between the retaining walls, path to the garden stair ──
    h.box("street", S, (-11, 11), (-0.85, 0.02), (-18.5, -14.5), dark, "asphalt", role3="ground")
    if L >= 2:
        for i, x in enumerate((-8.9, -4.4, 0.1, 4.6, 9.1) if L == 3 else (-7.0, 0.1, 7.2)):
            h.mark("plan", f"street-dash-{i + 1}", S, rect(x - 0.9, x + 0.9, -16.58, -16.42), "cream", "street")
    paved = [(-3.95, -14.5), (-0.15, -14.5), (-0.15, -8.5), (1.8, -8.5), (1.8, -14.5), (4.1, -14.5), (4.1, -9.8), (8.2, -9.8), (8.2, -8.5), (4.1, -8.5), (4.1, 0.5), (-4.1, 0.5), (-4.1, -8.5), (-3.95, -8.5)]
    h.plate("paving", S, paved, 0.0, 0.03, mat="paving", views=seen("plan"), layer=1, **ground)
    wall = [(-8.5, 0), (0.5, 0), (0.5, 2.58), (-2.5, 2.58), (-8.5, 0.2)]
    h.cross("retaining-wall-west", S, wall, -4.5, -4.1, mat="concrete", views=seen("elevation", "plan") if L else (), layer={"elevation": 2}, **ground)
    if L >= 1:
        h.cross("retaining-wall-east", S, wall, 4.1, 4.5, mat="concrete", views=seen("elevation", "plan"), layer={"elevation": 2}, **ground)
    else:
        h.again("retaining-wall-west", 2, (8.6, 0, 0))
    if L >= 2:
        h.cross("retaining-guard", S, [(-8.5, 0.2), (-2.5, 2.58), (-2.5, 3.6), (-8.5, 1.22)], -4.13, -4.1, "mustard-flat", "safety-glass", role="detail", views=seen("front"))
        h.again("retaining-guard", 2, (8.23, 0, 0))

    # ── the garden stair in one line up the hill, landing and larch veranda behind the house ──
    n = {3: 36, 2: 18, 1: 10, 0: 0}[L]
    treads = [q for k in range(n) for q in ((-8.5 + k * 21.2 / n, 0.1 + (k + 1) * 8.94 / n), (-8.5 + (k + 1) * 21.2 / n, 0.1 + (k + 1) * 8.94 / n))] if n else [(-8.5, 0.3), (12.7, 9.04)]
    h.cross("garden-stair", S, [(-8.5, -0.2)] + treads + [(14.2, 9.04), (14.2, 8.6), (12.7, 8.0)], 7, 8.2, "cream", "paving", role="detail", role3="ground", layer={"front": 3, "plan": 2, "elevation": 2})
    h.box("garden-landing", S, (4.5, 7.0), (7.9, 9.04), (12.7, 14.2), mat="paving", views=("plan",) if L else (), layer=2, **ground)
    if L >= 2:
        k = {3: 0.03, 2: 0.035}[L]
        h.cross("garden-stair-rail", S, [(-8.5, 1.02), (12.7, 9.92), (12.7, 9.92 + 2 * k), (-8.5, 1.02 + 2 * k)], 8.12 - k, 8.12 + k, dark, "steel", layer={"front": 4, "plan": 3, "elevation": 3})
        h.again("garden-stair-rail", 2, (-1.04, 0, 0))
    if L >= 2:
        count = {3: 9, 2: 5}[L]
        run = 21.0 / (count - 1)
        h.box("garden-stair-posts", S, (8.09, 8.15), (0.1, 1.08), (-8.44, -8.38), dark, "steel", views=())
        h.again("garden-stair-posts", count, (0, run * 0.42, run))
        h.stripes("front", "garden-stair-posts-side", S, [rect(-8.44 + run * i, -8.38 + run * i, 0.1 + 0.42 * run * i, 1.08 + 0.42 * run * i) for i in range(count)], dark, (8.09, 8.15), layer=4)
    h.box("veranda", HO, (-4.5, 4.5), (8.84 if L else 8.6, 9.04), (9, 14.1), "burnt-orange", "larch", views=seen("front", "plan"), layer={"plan": 2, "front": 1}, **({"hatch": "rule"} if L == 3 else {}))
    if L >= 2:
        h.box("veranda-post", HO, (-4.0, -3.76), (6.6, 8.84), (10.4, 10.64), dark, "larch", views=("plan",) if L == 3 else ())
        h.again("veranda-post", 3, (3.88, 0, 0))

    if L == 3:
        h.stripes("plan", "garden-stair-risers", S, [rect(7.0, 8.2, -8.5 + 21.2 * i / 36 - 0.02, -8.5 + 21.2 * i / 36 + 0.02) for i in range(1, 36)], dark, (0.1, 9.04), layer=3)
        h.box("street-kerb", S, (-11, 11), (0.0, 0.08), (-14.6, -14.4), mat="paving", layer=2, **ground)
        h.box("veranda-table", HO, (-3.2, -1.2), (9.7, 9.76), (11.4, 12.2), dark, "larch", views=("plan",), layer=3)
        h.box("veranda-bench", HO, (-3.2, -1.2), (9.04, 9.45), (10.75, 11.05), dark, "larch", views=("plan",), layer=3)
        h.again("veranda-bench", 2, (0, 0, 1.8))

    # ── three boxes stepping out over the valley: two bridge walls cut in one piece, floors, hill wall ──
    side = [(0.5, 0), (9, 0), (9, 12.6), (8.24, 12.6), (8.24, 12.25), (7.14, 12.25), (7.14, 12.6), (-11.5, 12.6), (-11.5, 8.58), (-5.5, 8.58), (-5.5, 5.58), (-2.5, 5.58), (-2.5, 2.58), (0.5, 2.58)]
    west = [(0.5, 0), (9, 0), (9, 12.6), (-11.5, 12.6)] + side[8:]
    h.cross("wall-east", HO, side, 4.1, 4.5, layer={"plan": 3}, **skin)
    h.cross("wall-west", HO, west, -4.5, -4.1, views=("elevation", "plan"), layer={"plan": 3}, **skin)
    h.box("wall-hill", HO, (-4.1, 4.1), (0.0, 12.6), (8.6, 9), views=("plan",), **skin)
    h.box("wall-entrance", HO, (-4.1, 4.1), (0.0, 2.7), (0.5, 0.9), views=("elevation",), **skin)
    for id, y, z0, z1 in (("ground", 2.58, -2.5, 0.9), ("upper", 5.58, -5.5, -0.4), ("top", 8.58, -11.5, -3.4)):
        h.box(f"floor-{id}", HO, (-4.1, 4.1), (y, y + 0.52), (z0, z1), views=("elevation",), **skin)
    h.box("fascia", HO, (-4.1, 4.1), (11.7, 12.6), (-11.5, -11.1), views=("elevation", "plan"), **skin)
    if L >= 1:
        h.box("roof-deck", HO, (-4.1, 4.1), (11.7, 12.25), (5.1, 8.6), "cream", "paving", role="detail", views=("plan",))
    h.box("court", HO, (-4.1, 4.1), (11.7, 12.25), (-11.1, 5.1 if L else 8.6), "burnt-orange-flat", "sports-floor", views=("plan",))

    # ── the one facade: lying cream ribs of irregular height that turn the corners at one level ──
    beat = {3: ((0.2, 0.1), (0.34, 0.07), (0.18, 0.14), (0.42, 0.08), (0.26, 0.12), (0.3, 0.07)),
            2: ((0.28, 0.14), (0.46, 0.1), (0.26, 0.2), (0.52, 0.12), (0.34, 0.16)),
            1: ((0.4, 0.22), (0.62, 0.16), (0.42, 0.3)),
            0: ((0.6, 0.4), (0.9, 0.3), (0.6, 0.4))}[L]
    rib = dict(beat=beat, sw="cream", lying=True, t={3: 0.03, 2: 0.03, 1: 0.05, 0: 0.08}[L])
    nose = lambda y0, y1: (-2.5 if y0 < 5.58 else -5.5 if y0 < 8.58 else -11.5) + 0.0
    low = 2.62
    h.ribs("ribs-east", HO, (4.5, 1, "x"), (9.0, nose), 12.56, low, spine=-0.05, **rib)
    h.ribs("ribs-west", HO, (-4.5, -1, "x"), (9.0, nose), 12.56, low, spine=-0.05, **rib)
    if L >= 1:
        h.ribs("ribs-hill", HO, (9.0, 1, "z"), (-4.5, 4.5), 12.56, low, spine=0.05, clip=(9.1, 12.6), **rib)
    if L == 3:
        for id, z, y0, y1 in (("top", -11.5, 8.58, 12.6), ("upper", -5.5, 5.58, 8.58), ("ground", -2.5, 2.58, 5.58)):
            jamb = lambda edge, y0=y0: lambda a, b: edge if b > y0 + 0.52 and a < y0 + 3.12 else 4.5
            h.ribs(f"ribs-{id}", HO, (z, -1, "z"), (-4.5, jamb(-4.1)), 12.56, low, spine=0.05, clip=(y0, y1), **rib)
            h.ribs(f"ribs-{id}-jamb", HO, (z, -1, "z"), (4.5, lambda a, b: 4.1), 12.56, low, spine=-0.05, clip=(y0 + 0.52, min(y1, y0 + 3.12)), **rib)
    else:
        for id, z, y0, y1 in (("fascia", -11.5, 11.7, 12.6), ("top", -11.5, 8.58, 9.1), ("upper", -5.5, 5.58, 6.1), ("ground", -2.5, 2.58, 3.1)):
            if L >= 1 or z == -11.5:
                h.ribs(f"ribs-{id}", HO, (z, -1, "z"), (-4.5, 4.5), 12.56, low, spine=0.05, clip=(y0, y1), **rib)

    # ── the lamp-lit rooms behind the openings: one burnt-orange heart stepping up through all storeys, a cream floor behind the sliding pane ──
    h.cross("room", HO, [(1.8, 0), (8.0, 0), (8.0, 11.7), (-8.4, 11.7), (-8.4, 9.1), (-2.4, 9.1), (-2.4, 6.1), (0.5, 6.1), (0.5, 3.1), (1.8, 3.1)], -3.9, 3.9, "burnt-orange-flat", "drywall", role="detail", views=())
    h.box("room-drawn", HO, (-4.1, 4.1), (9.1, 11.7), (-8.4, -8.3), "burnt-orange-flat", "drywall", role="detail", views=("elevation",), d3=False, layer=-1)
    if L == 3:
        h.box("room-floor", HO, (-4.1, 4.1), (9.1, 9.13), (-9.2, -4.0), "cream", "finish", role="detail", views=())

    # ── the chosen windows of the two bridge walls and the hill side ──
    east, west_face, north, entry = (4.5, 1, "x"), (-4.5, -1, "x"), (9.0, 1, "z"), (0.5, -1, "z")
    grow = {3: 0.03, 2: 0.03, 1: 0.08, 0: 0.18}[L]
    chosen = [("ground-loggia", east, -1.9, -1.3, 3.9, 4.5, 0), ("upper-child", east, -0.1, 0.7, 6.9, 8.1, 0), ("upper-bath", east, 2.61, 3.41, 7.5, 8.1, 1), ("upper-hall", east, 4.36, 4.96, 6.9, 8.1, 0),
              ("top-loggia", east, -10.9, -10.3, 9.9, 10.5, 0), ("top-living", east, -7.4, -6.8, 10.2, 10.8, 0), ("top-dining", east, -0.9, 1.5, 9.8, 11.1, 0), ("top-hall", east, 4.36, 4.96, 9.9, 11.1, 1),
              ("upper-loggia-west", west_face, -4.9, -4.3, 6.9, 7.5, 1), ("upper-pillow-west", west_face, -1.2, -0.8, 7.3, 7.7, 2), ("upper-parents-west", west_face, 0.1, 0.9, 6.9, 8.1, 0), ("upper-bath-west", west_face, 5.9, 6.5, 7.5, 8.1, 1), ("upper-laundry-west", west_face, 7.35, 7.95, 7.5, 8.1, 2),
              ("top-loggia-west", west_face, -10.9, -10.3, 9.9, 10.5, 1), ("top-living-west", west_face, -7.4, -6.8, 9.9, 10.5, 1), ("top-kitchen-west", west_face, -2.1, 0.9, 10.15, 11.15, 0),
              ("garden-door", north, -1.3, -0.3, 9.1, 11.2, 1), ("wc", north, -3.12, -2.52, 10.5, 11.1, 2)]
    for id, face, a0, a1, y0, y1, rank in chosen:
        if rank <= L:
            h.pane(f"window-{id}", HO, face, a0 - grow, a1 + grow, y0 - grow, y1 + grow, frame=0.07, framed=L == 3)

    # ── entrance front with its larch doors ──
    h.pane("garage-door", HO, entry, -3.85, -0.25, 0.1, 2.4, sw="burnt-orange-flat", mat="larch", framed=L == 3)
    h.pane("door-entrance", HO, entry, 2.15, 3.25, 0.1, 2.4, sw="burnt-orange-flat", mat="larch", framed=L == 3)
    if L >= 1:
        h.pane("window-entrance", HO, entry, 3.25, 4.0, 0.1, 2.4, framed=L == 3)
    if L == 3:
        h.mark("elevation", "door-grip", HO, rect(3.0, 3.06, 0.9, 1.7), "cream", "door-entrance")
        for i, y in enumerate((0.72, 1.29, 1.86)):
            h.mark("elevation", f"garage-line-{i + 1}", HO, rect(-3.75, -0.35, y, y + 0.05), "cream", "garage-door")

    # ── three loggia fronts: glass, fins, railing ──
    t = 0.05 if L >= 1 else 0.08
    for id, y, z in (("ground", 3.1, -0.42), ("upper", 6.1, -3.42), ("top", 9.1, -9.42)):
        for part, x0, x1 in (("", 0.0, 4.1), ("-west", -4.1, -2.05)) if id == "top" else (("", -4.1, 4.1),):
            h.box(f"glass-{id}{part}", HO, (x0, x1), (y, y + 2.6), (z, z + t), "teal-flat", "glass", role="glazing", views=("elevation",))
        if L >= 2:
            h.box(f"fin-{id}", HO, (-2.09, -2.01), (y, y + 2.6), (z - 0.06, z), "cream", "frame", views=())
            h.again(f"fin-{id}", 3, (2.05, 0, 0))
            h.stripes("elevation", f"fins-{id}", HO, [rect(x - 0.04, x + 0.04, y, y + 2.6) for x in (-2.05, 0.0, 2.05)], "cream", (z - 0.06, z), layer=1)
        front = z - 1.9
        if L == 0 and id != "top":
            continue
        if L == 3:
            h.box(f"railing-cap-{id}", HO, (-4.1, 4.1), (y + 1.1, y + 1.15), (front - 0.02, front + 0.04), dark, "frame", views=("elevation",), layer=1)
        h.box(f"railing-{id}", HO, (-4.1, 4.1), (y, y + 1.1), (front, front + glass), "mustard-flat", "safety-glass", role="detail", views=("elevation",))
    h.box("glass-top-slider", "slide-top", (-2.11, 0.04), (9.1, 11.7), (-9.36, -9.31) if L else (-9.33, -9.25), "teal-flat", "glass", role="glazing", views=("elevation",))

    # ── roof: court lines, net, lift overrun, glass guard, steel stair from the landing to the gate ──
    y, line = 12.25, {3: 0.07, 2: 0.1, 1: 0.16, 0: 0.28}[L]
    paint = dict(sw="cream", mat="line-paint", views=("plan",), layer=1)
    ring = lambda x, z0, z1: dict(outline=rect(-x, x, z0, z1), holes=[rect(-x + line, x - line, z0 + line, z1 - line)])
    frame = ring(3.05, -9.7, 3.7)
    h.plate("line-border", HO, frame["outline"], y, y + 0.02, holes=frame["holes"], **paint)
    if L >= 2:
        inner = ring(2.59, -8.94, 2.94)
        h.plate("line-single", HO, inner["outline"], y, y + 0.02, holes=inner["holes"], **paint)
    if L >= 1:
        for id, x0, x1, z0, z1, step in (("service", -3.0, 3.0, -4.98 - line / 2, -4.98 + line / 2, (0, 0, 3.96)), ("middle", -line / 2, line / 2, -9.7, -4.98, (0, 0, 8.68))):
            h.box(f"line-{id}", HO, (x0, x1), (y, y + 0.02), (z0, z1), "cream", "line-paint", views=(), layer=1)
            h.again(f"line-{id}", 2, step)
            h.stripes("plan", f"lines-{id}", HO, [rect(x0, x1, z0 + step[2] * k, z1 + step[2] * k) for k in (0, 1)], "cream", (y, y + 0.02), layer=1)
    k = {3: 0.03, 2: 0.04, 1: 0.05, 0: 0.09}[L]
    if L >= 1:
        h.box("net-post", HO, (3.1 - k, 3.1 + k), (12.25, 13.8), (-3 - k, -3 + k), dark, "white-steel", views=("front",), layer=1)
        h.again("net-post", 2, (-6.2, 0, 0))
    if L >= 1:
        h.box("net-tape", HO, (-3.1, 3.1), (13.8 - 2.5 * k, 13.8), (-3 - k / 2, -3 + k / 2), "cream", "net", role="detail", views=("elevation", "plan") if L >= 2 else ("elevation",), layer=2)
    if L >= 2:
        rows = {3: 3, 2: 2}[L]
        c = {3: 0.012, 2: 0.015}[L]
        h.box("net-cord", HO, (-3.1, 3.1), (13.05 - c, 13.05 + c), (-3 - c, -3 + c), dark, "net", views=seen("elevation") if L >= 2 else (), layer=2)
        h.again("net-cord", rows, (0, 0.2, 0))
    if L == 3:
        h.box("roof-gate", HO, (4.22, 4.26), (12.3, 13.3), (7.16, 8.22), "mustard-flat", "safety-glass", role="detail", views=("front",), layer=3)
        h.box("net-mesh", HO, (-2.62, -2.6), (13.05, 13.75), (-3.01, -2.99), dark, "net", views=())
        h.again("net-mesh", 11, (0.522, 0, 0))
        h.stripes("elevation", "net-meshes", HO, [rect(-2.62 + 0.522 * i, -2.6 + 0.522 * i, 13.05, 13.75) for i in range(11)], dark, (-3.01, -2.99), layer=2)
        for i, x in enumerate((-3.7, 3.7)):
            h.mark("plan", f"roof-drain-{i + 1}", HO, rect(x - 0.12, x + 0.12, 5.6, 5.84), dark, "roof-deck")
    h.box("lift-overrun", HO, (-0.07, 1.9), (12.25, 12.85), (5.26, 7.31), dark, "skin", views=("plan",))
    if L >= 1:
        h.box("heat-pump", HO, (-4.0, -2.9), (12.25, 13.15), (8.0, 8.45), "burnt-orange-flat", "unit", views=seen("plan") if L >= 2 else ())
        h.plate("roof-guard", HO, band([(4.24, 7.1), (4.24, -11.24), (-4.24, -11.24), (-4.24, 8.74), (4.24, 8.74), (4.24, 8.3)], glass), 12.6, 13.3, layer={"plan": 2}, views=("elevation", "front", "plan") if L >= 2 else ("elevation", "front"), **guard)
    n = {3: 16, 2: 8, 1: 5, 0: 0}[L]
    climb = [q for i in range(n) for q in ((13.1 - i * 4.86 / n, 9.04 + (i + 1) * 3.21 / n), (13.1 - (i + 1) * 4.86 / n, 9.04 + (i + 1) * 3.21 / n))] if n else [(13.1, 9.2), (8.24, 12.25)]
    h.cross("roof-stair", HO, [(12.7, 9.04), (13.1, 9.04)] + climb + [(7.14, 12.25), (7.14, 12.0), (8.24, 12.0)], 4.55, 5.55, dark, "steel", views=("front", "plan"), layer={"front": 2, "plan": 3})
    if L >= 1:
        h.cross("roof-stair-guard", HO, [(13.0, 9.25), (8.24, 12.3), (7.14, 12.3), (7.14, 13.25), (8.24, 13.25), (13.0, 10.2)], 5.55, 5.55 + glass, views=("front",), layer=3, **guard)

    # ── the seven equal pipe arches, their purlins and the net ──
    r = {3: 0.09, 2: 0.1, 1: 0.12, 0: 0.16}[L]
    pipe = dict(sw="teal-flat", mat="emerald-steel")
    h.arches("arches", HO, -11.1, 2.7, 7, 12.6, 4.3, 4.3, r, n={3: 28, 2: 22, 1: 16, 0: 10}[L], lie="left", plumb=0.6, layer=6, **pipe)
    q = r * 0.5
    h.box("purlin-ridge", HO, (-q, q), (17.41 - q, 17.41 + q), (-11.1, 5.1), views=("front", "plan") if L else ("front",), layer=5, **pipe)
    for id, x, y in (("upper", 2.98, 16.18), ("lower", 4.21, 13.2)) if L >= 1 else (("upper", 2.98, 16.18),):
        h.box(f"purlin-{id}", HO, (x - q, x + q), (y - q, y + q), (-11.1, 5.1), views=("front",), layer=5, **pipe)
        h.again(f"purlin-{id}", 2, (-2 * x, 0, 0))
    if L == 3:
        h.stripes("plan", "purlins-plan", HO, [rect(x - q, x + q, -11.1, 5.1) for x in (-2.98, 2.98)], "teal-flat", (16.1, 16.3), layer=5)
    c = {3: 0.012, 2: 0.016, 1: 0.024}.get(L)
    cords = {3: ((4.05, 14.3), (3.66, 15.3), (2.25, 16.76), (1.15, 17.24)), 2: ((3.75, 15.1), (1.9, 16.95)), 1: ((3.75, 15.1),), 0: ()}[L]
    for i, (x, y) in enumerate(cords):
        h.box(f"net-line-{i + 1}", HO, (x - c, x + c), (y - c, y + c), (-11.1, 5.1), dark, "net", views=("front",), layer=4)
        h.again(f"net-line-{i + 1}", 2, (-2 * x, 0, 0))
    if L >= 2:
        for i, bay in enumerate((0.9, 1.8) if L == 3 else (1.35,)):
            loop = [(4.24, 12.65, -11.1 + bay)] + [(a, b, -11.1 + bay) for a, b in arc(0, 13.2, 4.24, 4.24, 0, 180, n=20)] + [(-4.24, 12.65, -11.1 + bay)]
            h.tube(f"net-hoop-{i + 1}", HO, loop, c, dark, "net", views=())
            h.again(f"net-hoop-{i + 1}", 6, (0, 0, 2.7))
            h.stripes("front", f"net-hoops-{i + 1}", HO, [rect(-11.1 + bay + 2.7 * j - c, -11.1 + bay + 2.7 * j + c, 12.65, 17.44) for j in range(6)], dark, (-4.24, 4.24), layer=4)

    # ── glints of the print ──
    if L >= 2:
        h.mark("elevation", "glint-top", HO, [(3.0, 11.55), (3.7, 11.55), (2.35, 10.25), (2.35, 10.9)], "cream", "glass-top")
        h.mark("elevation", "glint-upper", HO, [(-3.3, 8.5), (-2.8, 8.5), (-3.95, 7.25), (-3.95, 7.85)], "cream", "glass-upper")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of house and hill; the ribs are 70 to 140 mm high and set two to three times wider apart than in truth, the arches drawn 180 mm thick.", "Wahre Masse von Haus und Hang; die Rippen sind 70 bis 140 mm hoch und zwei- bis dreimal weiter gesetzt als in Wahrheit, die Bögen 180 mm stark gezeichnet."),
        2: ("As 1:50; ribs 100 to 200 mm high, arches 200 mm thick.", "Wie 1:50; Rippen 100 bis 200 mm hoch, Bögen 200 mm stark."),
        1: ("As 1:100; ribs 160 to 300 mm high, arches 240 mm, court lines 160 mm, and guard glass 50 mm thick, small windows 0.76 m wide.", "Wie 1:100; Rippen 160 bis 300 mm hoch, Bögen 240 mm, Spielfeldlinien 160 mm, Brüstungsglas 50 mm stark, kleine Fenster 0,76 m breit."),
        0: ("As 1:200; ribs 300 to 400 mm high, arches 320 mm, panes 80 mm thick, small windows 0.96 m wide.", "Wie 1:200; Rippen 300 bis 400 mm hoch, Bögen 320 mm, Scheiben 80 mm stark, kleine Fenster 0,96 m breit."),
    }[L]
    simplified = {
        3: ("The basalt skin is one brown-black ink with a cream comb of lying ribs per face, all faces in one beat so that the ribs meet at the corners; each bridge wall is one stepped cut over all storeys; the hill is mustard turf over burnt-orange soil; the net is a wide mesh of a few dark cords.", "Die Basaltschale ist eine braunschwarze Farbe mit einem cremefarbenen Kamm liegender Rippen je Fläche, alle Flächen in einem Takt, sodass sich die Rippen an den Ecken treffen; jede Wandscheibe ist ein gestufter Schnitt über alle Geschosse; der Hang ist senfgelbe Grasnarbe über gebranntorangem Boden; das Netz ist ein weites Gitter aus wenigen dunklen Schnüren."),
        2: ("Against 1:50: fewer and higher ribs, frameless small windows, 18 garden steps instead of 36, two net cords per side instead of four, the ribs of the narrow loggia jambs, the mesh of the badminton net, the veranda furniture, board ruling and the lines of the garage door are gone.", "Gegenüber 1:50: weniger und höhere Rippen, kleine Fenster ohne Rahmen, 18 statt 36 Gartenstufen, zwei statt vier Netzschnüre je Seite, die Rippen der schmalen Loggialeibungen, die Maschen des Badmintonnetzes, die Verandamöbel, Dielenraster und die Linien des Garagentors entfallen."),
        1: ("Against 1:100: ribs higher again, frames and fins merge into the panes, ten garden steps, one net cord per side, the court with its border, service and centre lines only.", "Gegenüber 1:100: nochmals höhere Rippen, Rahmen und Pfosten gehen in den Scheiben auf, zehn Gartenstufen, eine Netzschnur je Seite, das Spielfeld nur mit Rand-, Aufschlag- und Mittellinien."),
        0: ("Against 1:200: a few broad ribs, all seven arches with three purlins, stairs as ramps, only the border of the court is painted.", "Gegenüber 1:200: wenige breite Rippen, alle sieben Bögen mit drei Pfetten, Treppen als Rampen, nur der Rand des Spielfelds ist gemalt."),
    }[L]
    omitted = {
        3: ("The furnished interior (behind every opening lies an empty room that ends on a burnt-orange, lamp-lit heart), layers of the walls, gravel strips, the fine mesh of the net, gate leaf of the roof, furniture of the loggias.", "Der möblierte Innenraum (hinter jeder Öffnung liegt ein leerer Raum, der auf einem gebranntorangen, erleuchteten Kern endet), Wandschichten, Kiesstreifen, die feinen Maschen des Netzes, der Torflügel des Dachs, Möbel der Loggien."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100, and the pillow, laundry and WC windows, the glass on the retaining walls, the handrails of the garden stair, the posts of the veranda, the street dashes, all glints.", "Wie 1:100, dazu Kopfkissen-, Waschküchen- und WC-Fenster, das Glas auf den Stützmauern, die Handläufe der Gartentreppe, die Pfosten der Veranda, die Strassenstriche, alle Glanzlichter."),
        0: ("As 1:200, and the bath windows, the hall window of the top storey, the loggia windows of the west side, the garden door, the glass of the two lower loggias, the net over the court and the badminton net, the paved strip of the roof, the glass guards of roof and stair, the heat pump, the ribs of the hill side.", "Wie 1:200, dazu die Badfenster, das Flurfenster des obersten Geschosses, die Loggiafenster der Westseite, die Gartentür, die Brüstungen der zwei unteren Loggien, das Netz über dem Feld und das Badmintonnetz, der Plattenstreifen des Dachs, die Glasbrüstungen von Dach und Treppe, die Wärmepumpe, die Rippen der Bergseite."),
    }[L]
    d = decisions(
        (f"Retro {en}: basalt-dark boxes with bold irregular lying ribs that step out of a 40 % hill one above the other, 3, 3 and 6 m over the valley, glazed loggias at their ends and a few small windows in the bridge walls, each placed for its room, the entrance deep between two retaining walls, a long garden stair beside the house, and on the roof a burnt-orange badminton court under seven equal petrol pipe arches.", f"Retro-{de}: basaltdunkle Kästen mit kräftigen unregelmässigen liegenden Rippen treten übereinander aus einem 40-%-Hang, 3, 3 und 6 m über das Tal, verglaste Loggien an ihren Enden und wenige kleine Fenster in den Wandscheiben, jedes für seinen Raum gesetzt, der Eingang tief zwischen zwei Stützmauern, eine lange Gartentreppe neben dem Haus und auf dem Dach ein gebranntoranges Badmintonfeld unter sieben gleichen petrolfarbenen Rohrbögen."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
