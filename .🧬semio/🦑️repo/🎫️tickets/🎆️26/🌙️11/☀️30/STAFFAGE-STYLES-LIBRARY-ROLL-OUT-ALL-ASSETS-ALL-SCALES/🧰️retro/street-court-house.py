"""🏀 Street court house in retro: three cream storeys barred from top to bottom with bold irregular burnt-orange larch timbers, the top one shifted 4 m over the forecourt, a burnt-orange basketball court on the roof under seven petrol pipe arches, teal glass, the larch veranda to the garden and the dark street in front."""
import sys

from retro_h_house import House, arc, band, decisions, rect

SLUG = "street-court-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the timber-barred house on the street, every wall, timber field, chosen window, the court with its seven arches and the outer stair set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des Hauses mit Lärchenstäben an der Strasse, jede Wand, jedes Stabfeld, jedes gewählte Fenster, das Spielfeld mit seinen sieben Bögen und die Aussentreppe je Massstab von Hand auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black"
    glass = {3: 0.02, 2: 0.03, 1: 0.05, 0: 0.08}[L]
    S, HO, C, F = "site", "house", "cantilever", "court-fence"
    seen = lambda *views: ("elevation", "front", "plan") if L == 3 else views
    skin = dict(sw="cream", mat="skin", role="detail")
    ground = dict(sw="cream", role="detail", role3="ground")
    guard = dict(sw="cream", mat="rail-glass", role="detail")

    # ── street plot: garden, side path, forecourt, street ──
    garden = [(-22, -8.5), (18, -8.5), (18, 8.5)] + arc(-19.6, 6.1, 2.4, 2.4, 90, 180, n=(2, 3, 4, 5)[L]) + arc(-19.6, -6.1, 2.4, 2.4, 180, 270, n=(2, 3, 4, 5)[L])
    garden = garden[1:]
    h.plate("soil", S, garden, -1.15, -0.25, dark, "soil", role3="ground")
    h.plate("lawn", S, garden, -0.25, 0.0, "mustard", "lawn", role3="ground")
    h.box("street", S, (14, 18), (0.0, 0.03), (-8.5, 8.5), dark, "asphalt", role3="ground", views=seen("plan"), layer=1)
    if L == 3:
        h.box("street-kerb", S, (14, 14.2), (0.0, 0.06), (-8.5, 8.5), mat="paving", layer=2, **ground)
        for i, z in enumerate((-6.8, -2.6, 1.6, 5.8)):
            h.mark("plan", f"street-dash-{i + 1}", S, rect(16.0, 16.12, z, z + 1.6), "cream", "street")
    h.plate("forecourt", S, [(-5.2, -6.3), (14, -6.3), (14, 4.9), (9.9, 4.9), (9.9, -4.4), (-5.2, -4.4)], 0.0, 0.03, mat="paving", views=seen("plan"), **ground)

    # ── larch veranda, one step over the lawn, turning to the dining room ──
    h.plate("veranda", S, [(-13, -6.3), (-5.2, -6.3), (-5.2, -4.5), (-9.95, -4.5), (-9.95, 4.5), (-13, 4.5)], 0.0, 0.15, "burnt-orange", "larch", **({"hatch": "rule"} if L == 3 else {}), views=("elevation", "front", "plan") if L else ("elevation", "plan"))

    # ── the body: two long bridge walls, each one cut over all storeys, and the walls between them ──
    long = [(-10, 0), (10, 0), (10, 5.75), (14, 5.75), (14, 9.8), (-6, 9.8), (-6, 6.55), (-10, 6.55)]
    h.side("wall-east", HO, long, -4.5, -4.1, layer={"front": 2}, **skin)
    h.side("wall-west", HO, long, 4.1, 4.5, views=("front", "plan"), layer={"front": 2}, **skin)
    h.box("wall-garden", HO, (-10, -9.6), (0.0, 6.55), (-4.1, 4.1), views=("plan",), **skin)
    h.box("wall-entrance", HO, (9.6, 10), (0.0, 5.95), (-4.1, 4.1), views=("front",), **skin)
    h.cross("wall-terrace", HO, [(-4.1, 6.4), (4.1, 6.4), (4.1, 9.8), (0.5, 9.8), (0.5, 9.5), (-0.5, 9.5), (-0.5, 9.8), (-4.1, 9.8)], -6, -5.6, views=("plan",), **skin)
    h.box("cantilever-floor", HO, (9.6, 14), (5.75, 6.35), (-4.1, 4.1), views=("front",), **skin)
    h.box("front-lintel", HO, (13.6, 14), (9.05, 9.8), (-4.1, 4.1), views=("front", "plan"), **skin)
    if L >= 1:
        h.box("soffit-shadow", HO, (10, 13.95), (5.65, 5.75), (-4.45, 4.45), dark, "skin", views=("elevation", "front"))
    h.box("terrace", HO, (-9.6, -6), (6.0, 6.4), (-4.1, 4.1), "cream", "paving", role="detail", views=("plan",))
    h.box("roof-deck", HO, (-5.6, -1), (9.05, 9.5), (-4.1, 4.1), "cream", "paving", role="detail", views=("plan",))
    h.box("court", HO, (-1, 13.6), (9.05, 9.5), (-4.1, 4.1), "burnt-orange-flat", "court-surface", views=("plan",))
    if L == 3:
        h.plate("coping", HO, [(-6, -4.5), (14, -4.5), (14, 4.5), (-6, 4.5)], 9.8, 9.85, dark, "coping", holes=[[(-5.88, -4.38), (13.88, -4.38), (13.88, 4.38), (-5.88, 4.38)]], layer={"plan": 1, "front": 3})
        h.plate("coping-terrace", HO, [(-6, -4.5), (-10, -4.5), (-10, 4.5), (-6, 4.5), (-6, 4.38), (-9.88, 4.38), (-9.88, -4.38), (-6, -4.38)], 6.55, 6.6, dark, "coping", layer={"plan": 1})

    # ── the one facade: irregular larch timbers cast into the concrete, over all storeys ──
    beat = {3: ((0.24, 0.16), (0.5, 0.28), (0.82, 0.14), (0.3, 0.2), (0.95, 0.3), (0.62, 0.16), (0.36, 0.24), (0.9, 0.2)),
            2: ((0.28, 0.24), (0.72, 0.36), (1.0, 0.2), (0.44, 0.3), (1.15, 0.4)),
            1: ((0.36, 0.4), (1.1, 0.56), (0.7, 0.36), (1.4, 0.5)),
            0: ((0.6, 0.7), (1.6, 0.9), (1.2, 0.7))}[L]
    larch = dict(beat=beat, sw="burnt-orange-flat", mat="larch", spine={3: 0.05, 2: 0.06, 1: 0.1, 0: 0.2}[L], t={3: 0.03, 2: 0.03, 1: 0.05, 0: 0.08}[L])
    opened = lambda low, *holes: lambda a0, a1: max([low] + [head for z0, z1, head in holes if a1 > z0 and a0 < z1])
    foot = lambda a0, a1: 5.75 if a1 > 9.95 else 0.0
    h.ribs("larch-east", HO, (-4.5, -1, "z"), (-5.95, 14), 9.78, foot, **larch)
    h.ribs("larch-east-low", HO, (-4.5, -1, "z"), (-10, -6.0), 6.52, 0.15, **larch)
    h.ribs("larch-west", HO, (4.5, 1, "z"), (-5.95, 14), 9.78, foot, **larch)
    h.ribs("larch-west-low", HO, (4.5, 1, "z"), (-10, -6.0), 6.52, 0.15, **larch)
    h.ribs("larch-garden", HO, (-10.0, -1, "x"), (-4.5, 4.5), 6.52, opened(0.15), **larch)
    h.ribs("larch-lintel", HO, (14.0, 1, "x"), (-4.5, 4.5), 9.78, lambda a0, a1: 9.05 if a1 > -4.1 and a0 < 4.1 else 5.75, **larch)
    if L >= 1:
        h.ribs("larch-entrance", HO, (10.0, 1, "x"), (-4.5, 4.5), 5.65, opened(0.1, (1.3, 3.9, 2.5), (-3.9, -1.3, 2.5)), **larch)
        h.ribs("larch-terrace", HO, (-6.0, -1, "x"), (-4.5, 4.5), 9.48, 6.45, **larch)

    # ── the lamp-lit rooms behind the openings: a mustard heart in the two lower storeys and one under the court, cream floors round them ──
    h.room("room-lower", HO, rect(-8.7, 8.7, -3.1, 3.1), 0.0, 6.0, "mustard-flat", "plasterboard", floor=(rect(-9.6, 9.6, -4.1, 4.1), 0.0, 0.12, "cream", "screed") if L == 3 else None, views=("elevation",), drawn=rect(-9.6, 9.6, -3.1, 3.1))
    h.room("room-top", HO, rect(-4.7, 11.4, -3.1, 3.1), 6.0, 9.05, "mustard-flat", "plasterboard", floor=([(-5.6, -4.1), (9.6, -4.1), (9.6, 4.1), (2.15, 4.1), (2.15, 3.0), (0.35, 3.0), (0.35, 4.1), (-5.6, 4.1)], 6.0, 6.35, "cream", "screed") if L == 3 else None)

    # ── the chosen windows of the four sides ──
    east, west, garden_face, street_face, terrace_face = (-4.5, -1, "z"), (4.5, 1, "z"), (-10.0, -1, "x"), (10.0, 1, "x"), (-6.0, -1, "x")
    grow = {3: 0.0, 2: 0.0, 1: 0.05, 0: 0.15}[L]
    keep = {3: 9, 2: 9, 1: 1, 0: 0}[L]
    openings = [
        ("dining", east, -8.3, -7.1, 0.15, 2.45, 0), ("kitchen", east, -3.5, -1.1, 1.25, 2.45, 0), ("garage", east, 6.45, 8.85, 1.55, 2.45, 0),
        ("child-1", east, -8.3, -5.9, 4.15, 5.55, 0), ("bath", east, -3.5, -1.1, 4.65, 5.55, 0), ("laundry", east, 0.85, 1.65, 4.65, 5.55, 1), ("shower", east, 3.9, 4.7, 4.65, 5.55, 1), ("family", east, 6.45, 8.85, 4.15, 5.55, 0),
        ("study", east, -3.3, -1.3, 7.25, 8.6, 0), ("top-shower", east, 0.85, 1.65, 7.7, 8.6, 0), ("tub", east, 3.45, 5.15, 7.45, 8.6, 0), ("bed-east", east, 8.25, 8.85, 7.25, 7.85, 0), ("loggia-east", east, 12.4, 13.0, 7.1, 7.7, 0),
        ("living-1", west, -8.3, -5.9, 0.15, 2.45, 0), ("living-2", west, -3.5, -1.1, 0.15, 2.45, 0), ("wc", west, 5.0, 5.8, 1.55, 2.45, 2), ("entrance", west, 6.7, 9.1, 1.05, 2.45, 0),
        ("stair-low", west, 0.85, 1.65, 2.6, 4.4, 0), ("stair-high", west, 0.85, 1.65, 5.7, 7.5, 0),
        ("child-2", west, -8.3, -5.9, 4.15, 5.55, 0), ("child-3", west, -3.5, -1.1, 4.15, 5.55, 0), ("child-4-small", west, 5.0, 5.8, 4.65, 5.55, 2), ("child-4", west, 6.7, 9.1, 4.15, 5.55, 0),
        ("guest", west, -3.3, -1.3, 7.25, 8.6, 0), ("dressing", west, 5.0, 5.8, 7.7, 8.6, 2), ("bed-west", west, 7.6, 8.2, 7.45, 8.05, 0), ("loggia-west", west, 12.4, 13.0, 7.1, 7.7, 1),
        ("garden-1", garden_face, -3.7, -0.7, 0.15, 2.45, 0), ("garden-2", garden_face, 0.7, 3.7, 0.15, 2.45, 0), ("garden-child-1", garden_face, -3.7, -0.7, 4.15, 5.55, 0), ("garden-child-2", garden_face, 0.7, 3.7, 4.15, 5.55, 0),
        ("street-family", street_face, -3.9, -1.3, 4.15, 5.55, 0), ("street-child-4", street_face, 1.3, 3.9, 4.15, 5.55, 0),
        ("terrace-hall", terrace_face, -0.45, 0.45, 6.4, 8.45, 1), ("terrace-guest", terrace_face, 1.75, 2.65, 6.4, 8.45, 1),
    ]
    twins = {"living-1": (4.8, 0, 0), "child-2": (4.8, 0, 0), "stair-low": (0, 3.1, 0), "garden-1": (0, 0, 4.4), "garden-child-1": (0, 0, 4.4)} if L == 0 else {}
    for id, face, a0, a1, y0, y1, rank in openings:
        if rank <= keep and not (L == 0 and id in ("living-2", "child-3", "stair-high", "garden-2", "garden-child-2", "top-shower")):
            g = grow if a1 - a0 < 0.7 else 0
            h.pane(f"window-{id}", HO, face, a0 - g, a1 + g, y0 - g, y1 + g, big=y0 < 0.2, frame=0.07 if a1 - a0 > 0.7 else 0.05)
            if id in twins:
                h.again(f"window-{id}", 2, twins[id])
    h.pane("glass-dining-slider", "sliding-door", east, -7.15, -5.9, 0.15, 2.45, big=True, slides=True)
    h.pane("garage-gate", HO, street_face, -3.9, -1.3, 0.15, 2.45, sw=dark, mat="frame", framed=False)
    h.pane("door-entrance", HO, street_face, 1.3, 2.4, 0.15, 2.45, sw="burnt-orange-flat", mat="door", framed=L >= 2)
    h.pane("window-sidelight", HO, street_face, 2.45, 3.9, 0.15, 2.45, big=True)
    if L == 3:
        for i, y in enumerate((0.72, 1.29, 1.86)):
            h.mark("front", f"gate-line-{i + 1}", HO, rect(-3.8, -1.4, y, y + 0.05), "cream", "garage-gate")

    # ── loggia at the street front ──
    h.box("loggia-glass", C, (11.9, 11.97 if L else 11.98), (6.35, 9.05), (-4.1, 4.1), "teal-flat", "glass", role="glazing", views=("front",))
    if L >= 2:
        for i, z in enumerate((-2.05, 0.0, 2.05)):
            h.box(f"loggia-fin-{i + 1}", C, (11.97, 12.03), (6.35, 9.05), (z - 0.03, z + 0.03), dark, "frame", views=("front",))
    h.box("loggia-railing", C, (13.72 - glass, 13.72), (6.35, 7.4), (-4.1, 4.1), "mustard-flat", "rail-glass", role="detail", views=("front",))

    # ── court: cream lines, hoop ──
    y = 9.5
    line = {3: 0.08, 2: 0.12, 1: 0.18, 0: 0.3}[L]
    paint = dict(sw="cream", mat="line-paint", views=("plan",), layer=1)
    ring = lambda x0, x1, z: dict(outline=rect(x0, x1, -z, z), holes=[rect(x0 + line, x1 - line, -z + line, z - line)])
    border = ring(-0.6, 13.2, 3.75)
    h.plate("line-border", HO, border["outline"], y, y + 0.02, holes=border["holes"], **paint)
    if L >= 1:
        key = ring(7.6, 13.2, 1.9)
        h.plate("line-key", HO, key["outline"], y, y + 0.02, holes=key["holes"], **paint)
        n = {3: 14, 2: 9, 1: 6}[L]
        bow = [(x, z) for x, z in arc(11.8, 0, 6.6, 6.6, 145.5, 214.5, n=n)]
        h.plate("line-three", HO, bow + arc(11.8, 0, 6.6 - line, 6.6 - line, 214.5, 145.5, n=n), y, y + 0.02, **paint)
    if L >= 2:
        n = {3: 14, 2: 8}[L]
        h.plate("line-throw", HO, arc(7.6, 0, 1.6, 1.6, 90, 270, n=n) + arc(7.6, 0, 1.6 - line, 1.6 - line, 270, 90, n=n), y, y + 0.02, **paint)
    k = {3: 0.06, 2: 0.07, 1: 0.08, 0: 0.14}[L]
    h.side("hoop-post", HO, [(13.57, 9.5), (13.57, 12.55), (12.24, 12.55), (12.24, 12.55 - 2 * k), (13.57 - 2 * k, 12.55 - 2 * k), (13.57 - 2 * k, 9.5)], -k, k, dark, "steel", views=("elevation", "front", "plan") if L else ("elevation", "front"))
    if L >= 1:
        h.box("hoop-board", HO, (12.24 - 2 * glass, 12.24), (12.25, 13.15), (-0.6, 0.6), "cream", "rail-glass", role="detail", views=seen("elevation", "front") if L < 2 else ("elevation", "front", "plan"))
    if L == 3:
        hoop = [(11.92 + 0.24 * a, 12.5, 0.24 * b) for a, b in arc(0, 0, 1, 1, n=14)]
        h.tube("hoop-ring", HO, hoop, 0.025, "burnt-orange-flat", "steel", closed=True)

    # ── the seven equal pipe arches with their purlins and the net ──
    r = {3: 0.08, 2: 0.09, 1: 0.11, 0: 0.15}[L]
    h.arches("arches", F, -0.75, 14.5 / 6, 7, 9.8, 4.3, 3.64, r, "teal-flat", "pipe-steel", n={3: 32, 2: 24, 1: 16, 0: 10}[L], layer=6)
    q = r * 0.5
    for id, y, z in (("ridge", 13.44, 0.0), ("east", 12.41, -3.0)) + ((("west", 12.41, 3.0),) if L else ()):
        h.box(f"purlin-{id}", F, (-0.75, 13.75), (y - q, y + q), (z - q, z + q), "teal-flat", "pipe-steel", views=("elevation", "plan") if id == "ridge" or (L and id == "east") else ("plan",) if L else (), layer=5)
    if L == 0:
        h.again("purlin-east", 2, (0, 0, 6.0))
    cord = {3: 0.012, 2: 0.015, 1: 0.022, 0: 0.045}[L]
    cords = {3: ((11.45, 3.83), (12.95, 2.1)), 2: ((11.45, 3.83), (12.95, 2.1)), 1: ((11.45, 3.83),), 0: ((11.45, 3.83),)}[L]
    for i, (y, z) in enumerate(cords):
        h.box(f"net-cord-{i + 1}", F, (-0.75, 13.75), (y - cord, y + cord), (-z - cord, -z + cord), dark, "net", views=seen("elevation"), layer=4)
        h.again(f"net-cord-{i + 1}", 2, (0, 0, 2 * z))
    gable = {3: (-3.2, -2.13, -1.07, 0.0, 1.07, 2.13, 3.2), 2: (-2.8, -1.4, 0.0, 1.4, 2.8), 1: (-2.4, 0.0, 2.4), 0: (0.0,)}[L]
    for i, z in enumerate(gable if L >= 1 else ()):
        top = 9.8 + 3.64 * (1 - (z / 4.3) ** 2) ** 0.5
        h.box(f"net-upright-{i + 1}", F, (13.75 - cord, 13.75 + cord), (9.8, top), (z - cord, z + cord), dark, "net", views=("front",), layer=4)
        h.again(f"net-upright-{i + 1}", 2, (-14.5, 0, 0))
    if L >= 2:
        for i, (y, z) in enumerate(((11.0, 4.0), (12.2, 3.2))):
            h.box(f"net-level-{i + 1}", F, (13.75 - cord, 13.75 + cord), (y - cord, y + cord), (-z, z), dark, "net", views=("front",), layer=4)
            h.again(f"net-level-{i + 1}", 2, (-14.5, 0, 0))

    # ── glass guards of the two roof terraces ──
    h.plate("terrace-guard", HO, band([(-6.05, -4.3), (-9.8, -4.3), (-9.8, 4.3), (-6.05, 4.3)], -glass), 6.55 if L < 3 else 6.6, 7.45, layer={"plan": 2}, views=("elevation", "front", "plan") if L else ("elevation", "front"), **guard)
    if L >= 1:
        h.plate("roof-guard-east", HO, band([(-0.9, -4.3), (-5.8, -4.3), (-5.8, -0.5)], -glass), 9.85, 10.55, layer={"plan": 2}, views=("elevation", "plan") if L >= 2 else ("elevation",), **guard)
        h.plate("roof-guard-west", HO, band([(-5.8, 0.5), (-5.8, 4.3), (-0.9, 4.3)], -glass), 9.85, 10.55, layer={"plan": 2}, views=("plan",) if L >= 2 else (), **guard)
        h.box("heat-pump", HO, (-4.6, -3.5), (9.5, 10.45), (2.9, 3.4), dark, "casing", views=seen("plan") if L >= 2 else ())

    # ── light steel stair from the terrace to the court ──
    n = {3: 8, 2: 4, 1: 3, 0: 0}[L]
    low = [q for k in range(n) for q in ((-0.5 - k * 2.24 / n, 6.4 + (k + 1) * 1.5 / n), (-0.5 - (k + 1) * 2.24 / n, 6.4 + (k + 1) * 1.5 / n))] if n else [(-0.5, 6.5), (-2.74, 7.95)]
    high = [q for k in range(n) for q in ((-2.74 + k * 2.24 / n, 7.95 + (k + 1) * 1.55 / n), (-2.74 + (k + 1) * 2.24 / n, 7.95 + (k + 1) * 1.55 / n))] if n else [(-2.74, 8.05), (-0.5, 9.5)]
    if L >= 1:
        h.cross("stair-low", HO, [(-0.8, 6.4), (-0.5, 6.4)] + low + [(-2.74, 7.6)], -8.2, -7.2, dark, "steel", views=("elevation", "plan"), layer=1)
        h.cross("stair-high", HO, [(-2.74, 7.7)] + high + [(0.5, 9.5), (0.5, 9.35), (-0.5, 9.2)], -7.1, -6.0, dark, "steel", views=("elevation", "plan"), layer=1)
        h.box("stair-landing", HO, (-8.2, -6.0), (7.85, 7.95), (-4.1, -2.74), dark, "steel", views=("elevation", "plan"), layer=1)
    else:
        h.cross("stair", HO, [(-0.5, 6.4), (-2.74, 7.8), (-4.1, 7.8), (-4.1, 8.0), (-2.74, 8.0), (-0.5, 9.5), (0.5, 9.5), (0.5, 9.2), (-0.5, 9.2)], -8.2, -6.0, dark, "steel", views=("elevation", "plan"), layer=1)
    if L >= 2:
        h.box("stair-post", HO, (-8.18, -8.1), (6.4, 7.85), (-4.06, -3.98), dark, "steel", views=("elevation",))
        h.cross("stair-guard-low", HO, [(-0.5, 6.47), (-2.74, 7.85), (-4.1, 7.85), (-4.1, 8.95), (-2.74, 8.95), (-0.5, 7.57)], -8.24, -8.21, views=seen("elevation"), **guard)
        h.cross("stair-guard-high", HO, [(-2.74, 8.95), (-0.5, 10.5), (0.5, 10.5), (0.5, 9.5), (-0.5, 9.5), (-2.74, 7.95)], -7.16, -7.12, views=seen("elevation"), **guard)
    if L >= 1:
        w = {3: 0.03, 2: 0.035, 1: 0.05}[L]
        h.tube("stair-rail", HO, [(-8.22, 7.0 if L == 3 else 7.4, -0.3), (-8.22, 7.5, -0.42), (-8.22, 8.99, -2.76), (-8.22, 8.99, -4.0), (-8.14, 8.99, -4.08), (-6.1, 8.99, -4.08)] if L == 3 else [(-8.22, 7.55, -0.5), (-8.22, 8.99, -2.76), (-8.22, 8.99, -4.08)], w, "teal-flat", "pipe-steel", views=("elevation", "plan") if L >= 2 else ("elevation",), layer=3)

    # ── glints of the print ──
    if L >= 2:
        h.mark("elevation", "glint-dining", HO, [(-7.9, 2.3), (-7.5, 2.3), (-8.15, 0.9), (-8.15, 1.7)], "cream", "window-dining")
        h.mark("front", "glint-loggia", C, [(2.6, 8.9), (3.2, 8.9), (2.3, 7.5), (2.3, 8.3)], "cream", "loggia-glass")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of the house; the garden corners of the plot are cut round with 2.4 m, the timbers are 140 to 300 mm wide, the arches drawn 160 mm thick.", "Wahre Masse des Hauses; die Gartenecken des Grundstücks sind mit 2,4 m rund geschnitten, die Stäbe sind 140 bis 300 mm breit, die Bögen 160 mm stark gezeichnet."),
        2: ("As 1:50; timbers 200 to 400 mm wide, arches 180 mm thick.", "Wie 1:50; Stäbe 200 bis 400 mm breit, Bögen 180 mm stark."),
        1: ("As 1:100; timbers 360 to 560 mm wide, arches 220 mm, court lines 180 mm, net cords 44 mm and rail glass 50 mm thick, small windows 0.7 m wide.", "Wie 1:100; Stäbe 360 bis 560 mm breit, Bögen 220 mm, Spielfeldlinien 180 mm, Netzschnüre 44 mm und Geländerglas 50 mm stark, kleine Fenster 0,7 m breit."),
        0: ("As 1:200; timbers 700 to 900 mm wide, arches 300 mm, panes and rail glass at least 80 mm thick, small windows 0.9 m wide.", "Wie 1:200; Stäbe 700 bis 900 mm breit, Bögen 300 mm, Scheiben und Geländerglas mindestens 80 mm stark, kleine Fenster 0,9 m breit."),
    }[L]
    simplified = {
        3: ("Each long wall is one cream cut over three storeys with one burnt-orange set of timbers pasted on in an irregular beat; the timbers stop at the windows, which stand back in cut openings in brown-black frames; the net is a few dark cords, the court a flat plate with its painted lines.", "Jede Längswand ist ein cremefarbener Schnitt über drei Geschosse mit einem gebranntorangen Satz Stäbe in unregelmässigem Takt; die Stäbe enden an den Fenstern, die zurückgesetzt in braunschwarzen Rahmen in geschnittenen Öffnungen stehen; das Netz sind wenige dunkle Schnüre, das Spielfeld eine flache Platte mit seinen gemalten Linien."),
        2: ("Against 1:50: fewer and wider timbers, only the glass doors keep their frames, five net uprights instead of seven, four treads per flight; board ruling, copings, hoop ring, street dashes and the lines of the garage door are gone.", "Gegenüber 1:50: weniger und breitere Stäbe, nur die Glastüren behalten ihre Rahmen, fünf statt sieben Netzstäbe, vier Stufen je Lauf; Dielenraster, Abdeckungen, Korbring, Strassenstriche und die Linien des Garagentors entfallen."),
        1: ("Against 1:100: timbers wider again, frames merge into their panes, one net cord per side and three uprights per gable, three treads per flight, the free-throw circle is gone.", "Gegenüber 1:100: nochmals breitere Stäbe, Rahmen gehen in den Scheiben auf, eine Netzschnur je Seite und drei Stäbe je Giebel, drei Stufen je Lauf, der Freiwurfkreis entfällt."),
        0: ("Against 1:200: a few broad timbers, all seven arches, one net cord per side, only the border of the court is painted, the outer stair is one folded ramp, the hoop is only its post and arm.", "Gegenüber 1:200: wenige breite Stäbe, alle sieben Bögen, eine Netzschnur je Seite, nur der Rand des Spielfelds ist gemalt, die Aussentreppe ist eine gefaltete Rampe, der Korb nur sein Mast mit Ausleger."),
    }[L]
    omitted = {
        3: ("The furnished interior (behind every opening lies an empty room that ends on a mustard, lamp-lit heart), layers of the walls, window sills, the fine mesh of the net, the gate in the net, joists of the veranda, terrace furniture.", "Der möblierte Innenraum (hinter jeder Öffnung liegt ein leerer Raum, der auf einem senfgelben, erleuchteten Kern endet), Wandschichten, Fensterbänke, die feinen Maschen des Netzes, die Tür im Netz, Balken der Veranda, Terrassenmöbel."),
        2: ("As 1:50, and the kerb.", "Wie 1:50, dazu der Randstein."),
        1: ("As 1:100, and three small windows of the west wall, the fins of the loggia glass, the glass of the outer stair, all glints.", "Wie 1:100, dazu drei kleine Fenster der Westwand, die Pfosten des Loggiaglases, das Glas der Aussentreppe, alle Glanzlichter."),
        0: ("As 1:200, and the laundry and both shower windows, the loggia window of the west side, the doors to the terrace, the timbers of the entrance and the terrace wall, the glass guard of the roof, the heat pump, the net gables, the inner court lines, the shadow under the flight.", "Wie 1:200, dazu Waschküchen- und beide Duschfenster, das Loggiafenster der Westseite, die Terrassentüren, die Stäbe an Eingang und Terrassenwand, die Glasbrüstung des Dachs, die Wärmepumpe, die Netzgiebel, die inneren Spielfeldlinien, der Schatten unter dem Flug."),
    }[L]
    d = decisions(
        (f"Retro {en}: three storeys of light concrete barred from top to bottom with thick irregular larch timbers, the top storey shifted 4 m over the forecourt as two bridge walls with a few windows, each placed for its room, a glazed loggia to the street, and on the roof a burnt-orange basketball court under seven equal petrol pipe arches.", f"Retro-{de}: drei Geschosse aus hellem Beton, von oben bis unten mit dicken unregelmässigen Lärchenstäben gestreift, das oberste 4 m über den Vorplatz geschoben, als zwei Wandscheiben mit wenigen Fenstern, jedes für seinen Raum gesetzt, eine verglaste Loggia zur Strasse und auf dem Dach ein gebranntoranges Basketballfeld unter sieben gleichen petrolfarbenen Rohrbögen."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
