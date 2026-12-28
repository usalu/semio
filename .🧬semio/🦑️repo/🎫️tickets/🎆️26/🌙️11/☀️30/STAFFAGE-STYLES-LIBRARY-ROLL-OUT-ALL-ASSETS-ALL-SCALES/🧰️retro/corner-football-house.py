"""⚽ Corner football house in retro: a terracotta tube pressed all over with bold cream roundels, cut to the 75 degree street corner and flying 8 m over forecourt and entrance, glazed loggias at both ends, a few chosen windows, a mustard football pitch on the whole roof under seven petrol pipe arches, the terrace with its plunge pool and the dark streets round the corner."""
import math
import sys

from retro_h_house import House, bent, decisions, lattice, rect, roundel

SLUG = "corner-football-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the terracotta house on the corner, every wall, roundel field, chosen window, the pitch with its seven arches, the swing and the pool set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des terrakottafarbenen Eckhauses, jede Wand, jedes Kreisfeld, jedes gewählte Fenster, das Spielfeld mit seinen sieben Bögen, die Schaukel und das Becken je Massstab von Hand auf das Rig des Hauses gesetzt."}
LEAN = 4.07 / 15.2


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black"
    glass = {3: 0.02, 2: 0.03, 1: 0.05, 0: 0.08}[L]
    S, HO = "site", "house"
    seen = lambda *views: ("elevation", "front", "plan") if L == 3 else views
    skin = dict(sw="burnt-orange-flat", mat="skin", role="detail")
    ground = dict(sw="cream", role="detail", role3="ground")
    guard = dict(sw="cream", mat="safety-glass", role="detail")
    door = lambda z: 20.4 - (z + 7.6) * LEAN
    nose = lambda z: 28.4 - (z + 7.6) * LEAN
    slant = lambda line, z0, z1, off, t: [(round(line(z0) + off, 4), z0), (round(line(z0) + off + t, 4), z0), (round(line(z1) + off + t, 4), z1), (round(line(z1) + off, 4), z1)]

    # ── the corner plot: lawn, two dark streets with their kerb, forecourt, play surface ──
    plot = [(-6, -15.6), (40.17, -15.6), (31, 18.6), (-6, 18.6)]
    h.plate("soil", S, plot, -2.15, -0.3, dark, "soil", role3="ground")
    h.plate("lawn", S, plot, -0.3, 0.0, "mustard", "lawn", role3="ground")
    h.plate("street", S, [(-6, -15.6), (40.17, -15.6), (31, 18.6), (27.38, 18.6), (35.61, -12.1), (-6, -12.1)], 0.0, 0.02, dark, "asphalt", role3="ground", views=seen("plan"), layer=1)
    if L >= 2:
        h.plate("kerb", S, [(-6, -12.1), (35.61, -12.1), (27.38, 18.6), (27.18, 18.6), (35.35, -11.9), (-6, -11.9)], 0.0, 0.06, mat="stone", views=seen("plan"), layer=2, **ground)
    if L == 3:
        for i, x in enumerate((-2.5, 4.5, 11.5, 18.5, 25.5)):
            h.mark("plan", f"street-dash-{i + 1}", S, rect(x, x + 2.4, -13.92, -13.78), "cream", "street")
    h.plate("forecourt", S, [(20.4, -7.6), (34.24, -7.6), (32.18, 0.1), (26.2, 0.1), (26.2, 7.6), (16.33, 7.6)], 0.0, 0.03, mat="paving", views=seen("plan"), **ground)
    if L >= 1:
        h.box("play-surface", S, (20.4, 25.6), (0.03, 0.05), (2.4, 6.0), "burnt-orange-flat", "epdm", role3="ground", views=seen("plan"), layer=1)
        h.plate("entrance-step", S, slant(door, -2.4, 0.1, 0, 1.4), 0.0, 0.13, "cream", "stone", role="detail", views=seen("front", "plan"))

    # ── raised terrace with the plunge pool ──
    h.plate("terrace", S, [(0, -7.6), (5, -7.6), (5, 7.6), (16.33, 7.6), (16.33, 13.6), (0, 13.6)], 0.0, 0.13, mat="paving", views=("elevation", "front", "plan") if L else ("elevation", "plan"), **ground)
    h.box("pool-shell", S, (8.6, 13.0), (-1.65, 0.18), (9.9, 12.7), dark, "concrete", views=("plan",) if L >= 2 else (), layer=1)
    h.box("pool-water", "pool-water", (8.8, 12.8), (0.13, 0.22), (10.1, 12.5), "teal-flat", "water", role="glazing", role3="ground", views=seen("plan"), layer=2)
    if L >= 2:
        h.mark("plan", "pool-wave-1", "pool-water", [(9.9, 11.5), (10.8, 11.72), (11.7, 11.5), (10.8, 11.59)], "cream", "pool-water")
        h.box("lounger", S, (13.9, 15.8), (0.13, 0.5), (9.9, 10.6), "burnt-orange-flat", "oak", views=seen("plan"), layer=1)
        h.again("lounger", 2, (0, 0, 1.3))

    # ── ground floor between its two cross walls ──
    h.box("wall-ground-east", HO, (5, 5.4), (0.0, 2.75), (-7.2, 7.2), views=(), **skin)
    h.plate("wall-ground-west", HO, slant(door, -7.2, 7.2, -0.42, 0.42), 0.0, 2.75, views=("front",), d3=False, **skin)

    # ── the tube: two long bridge walls, each one cut, floor, high tail parapet, low nose ──
    h.side("wall-north", HO, [(0, 2.75), (5, 2.75), (5, 0), (20.4, 0), (20.4, 2.75), (28.35, 2.75), (28.35, 7.85), (0, 7.85)], -7.6, -7.2, **skin)
    h.side("wall-south", HO, [(0, 2.75), (5, 2.75), (5, 0), (16.33, 0), (16.33, 2.75), (24.4, 2.75), (24.4, 7.85), (0, 7.85)], 7.2, 7.6, views=("front", "plan"), **skin)
    h.plate("floor-upper", HO, [(0, -7.2), (28.29, -7.2), (24.43, 7.2), (0, 7.2)], 2.75, 3.4, views=("front",), **skin)
    if L >= 1:
        h.plate("soffit-shadow", HO, [(20.3, -7.55), (28.25, -7.55), (24.25, 7.55), (16.3, 7.55)], 2.65, 2.75, dark, "skin", views=("elevation", "front"))
    pitch = [(0.4, -7.2), (22.83, -7.2), (22.83, -6.2), (26.61, -6.2), (26.61, -7.2), (27.9, -7.2), (24.04, 7.2), (0.4, 7.2)] if L >= 1 else [(0.4, -7.2), (27.9, -7.2), (24.04, 7.2), (0.4, 7.2)]
    h.plate("pitch", HO, pitch, 6.2, 6.75, "mustard-flat", "roof-turf", views=("plan",))
    h.box("parapet-tail", HO, (0, 0.4), (6.2, 7.85), (-7.2, 7.2), views=("plan",), **skin)
    h.plate("parapet-nose", HO, slant(nose, -7.2, 7.2, -0.42, 0.42), 6.2, 6.78, views=("front", "plan"), **skin)
    h.plate("guard-roof", HO, slant(nose, -7.2, 7.2, -0.1 - glass, glass), 6.78, 7.85, views=("elevation", "front", "plan") if L >= 2 else ("front",), **guard)
    if L == 3:
        h.box("coping-north", HO, (0, 28.35), (7.85, 7.9), (-7.6, -7.48), dark, "aluminium", layer=1)
        h.box("coping-south", HO, (0, 24.4), (7.85, 7.9), (7.48, 7.6), dark, "aluminium", layer=1)
        h.box("coping-tail", HO, (0, 0.12), (7.85, 7.9), (-7.48, 7.48), dark, "aluminium", views=("plan",), layer=1)

    # ── the one facade: roundels in staggered rows round the whole house, whole figures only ──
    r, pitch_a, rows = {3: (0.33, 0.98, (0.6, 1.45, 2.3, 3.15, 4.0, 4.85, 5.7, 6.55, 7.4)), 2: (0.45, 1.36, (1.1, 2.24, 3.38, 4.52, 5.66, 6.8)), 1: (0.62, 1.84, (1.85, 3.45, 5.05, 6.65)), 0: (0.95, 2.8, (4.1, 6.5))}[L]
    grow = {3: 0.0, 2: 0.0, 1: 0.05, 0: 0.15}[L]
    disc = roundel(r, n=(14, 14, 16, 20)[L])
    t = {3: 0.02, 2: 0.02, 1: 0.05, 0: 0.08}[L]
    north, south, tail, east = (-7.6, -1, "z"), (7.6, 1, "z"), (0.0, -1, "x"), (5.0, -1, "x")
    upper_north = [("bed-1", 3.1, 3.7, 4.34, 4.94, 0), ("bath", 8.3, 9.7, 4.34, 5.6, 0), ("laundry", 12.7, 13.3, 4.34, 4.94, 1), ("wc-upper", 13.9, 14.5, 5.0, 5.6, 2), ("play", 17.1, 18.5, 4.34, 5.6, 0), ("terrace-seat", 22.7, 23.3, 5.0, 5.6, 0), ("shower", 9.5, 10.9, 1.7, 2.3, 0), ("wc", 13.9, 14.5, 1.7, 2.3, 1), ("office", 17.1, 18.5, 1.1, 2.3, 0)]
    upper_south = [("loggia", 0.6, 1.2, 4.34, 4.94, 1), ("child-3", 3.0, 3.6, 4.34, 4.94, 0), ("corridor", 7.0, 7.6, 4.34, 4.94, 1), ("dining-high", 9.8, 12.0, 3.68, 5.6, 0), ("master-bath", 14.5, 15.3, 4.34, 5.6, 0), ("master", 19.0, 19.6, 4.34, 4.94, 0), ("master-loggia", 22.2, 22.8, 4.34, 4.94, 1), ("kitchen", 6.6, 8.0, 0.15, 2.55, 0), ("dining", 9.0, 12.8, 0.15, 2.55, 0), ("living", 13.8, 15.2, 0.15, 2.55, 0)]
    keep = lambda windows, west: [(a0, a1, y0, y1) for _, a0, a1, y0, y1, rank in windows if rank <= L] + [(-1, 5, 0, 2.75), (west, 30, 0, 2.75)]
    for id, face, axis, span, blocked in (
        ("north", north, 14.9, (0.05, 28.3), keep(upper_north, 20.4)),
        ("south", south, 10.9, (0.05, 24.35), keep(upper_south, 16.33)),
        ("tail", tail, 0.0, (-7.55, 7.55), [(-7.2, 7.2, 0, 6.2), (-8, 8, 0, 2.75)]),
    ) + ((("east", east, 0.0, (-7.5, 7.5), [(-8, 8, 2.75, 9), (4.9, 6.3, 0, 2.55), (1.3, 3.5, 1.1, 2.55), (-2.45, -1.55, 0, 2.55), (-5.5, -4.1, 1.1, 2.55)]),) if L >= 2 else ()):
        centres = lattice(disc, axis, pitch_a, rows, span, blocked, gap=0.05 + grow)
        if centres:
            h.ornament(f"roundels-{id}", HO, face, disc, centres, "cream", t=t)

    # ── the lamp-lit rooms behind the openings: a mustard heart per storey, cream floors round them ──
    h.room("room-ground", HO, [(6.4, -7.0), (18.4, -7.0), (15.0, 6.6), (6.4, 6.6)], 0.0, 2.75, "mustard-flat", "partition", floor=([(5.4, -7.2), (19.85, -7.2), (16.0, 7.2), (5.4, 7.2)], 0.0, 0.12, "cream", "screed") if L == 3 else None)
    h.room("room-upper", HO, [(2.8, -6.6), (18.9, -6.6), (18.9, 0.3), (22.2, 0.3), (20.6, 6.6), (2.8, 6.6)], 3.4, 6.2, "mustard-flat", "partition", floor=([(2.1, -7.2), (19.6, -7.2), (19.6, 0.12), (23.0, 0.12), (21.1, 7.2), (2.1, 7.2)], 3.4, 3.43, "cream", "screed") if L == 3 else None)

    # ── the chosen windows ──
    for face, windows in ((north, upper_north), (south, upper_south)):
        for id, a0, a1, y0, y1, rank in windows:
            if rank <= L:
                g = grow if a1 - a0 < 0.7 else 0
                for part, b0, b1 in (("", 9.0, 10.93), ("-end", 11.82, 12.8)) if id == "dining" else (("", a0 - g, a1 + g),):
                    h.pane(f"window-{id}{part}", HO, face, b0, b1, y0 - g, y1 + g, big=a1 - a0 > 1, frame=0.06, framed=L == 3 or (L == 2 and y0 < 0.2))
    h.pane("glass-dining-leaf", "sliding-door", south, 10.87, 11.88, 0.15, 2.55, slides=True, framed=L >= 2)
    if L >= 1:
        for id, a0, a1, y0 in (("kitchen-east", 1.3, 3.5, 1.1), ("kitchen-door", 4.9, 6.3, 0.15), ("corridor-door", -2.45, -1.55, 0.15), ("guest", -5.5, -4.1, 1.1)):
            h.pane(f"window-{id}", HO, east, a0, a1, y0, 2.55, framed=L == 3)
    entrance = ((door(-7.2), -7.2), (door(7.2), 7.2))
    for id, z0, z1, colour, mat in (("office-west", -6.52, -5.17, "teal-flat", "glass"), ("hall", -3.82, -2.47, "teal-flat", "glass"), ("door", -1.74, -0.68, "teal-flat", "door"), ("living-west", 1.98, 4.87, "teal-flat", "glass")):
        stretch = math.hypot(1, LEAN)
        h.turned_pane(f"entry-{id}", HO, entrance, (z0 + 7.2) * stretch, (z1 + 7.2) * stretch, 0.15, 2.55, "cream" if id == "door" else colour, mat, role="body" if id == "door" else "glazing", frame=0.07 if L == 3 else None)
        if L == 3:
            h.plate(f"entry-{id}-frame", HO, slant(door, z0, z1, 0, 0.03), 0.15, 2.55, dark, "frame", views=("front",), d3=False, layer=2)
            h.plate(f"entry-{id}", HO, slant(door, z0 + 0.07, z1 - 0.07, 0.03, 0.03), 0.22, 2.48, "cream" if id == "door" else colour, mat, role="body" if id == "door" else "glazing", views=("front",), d3=False, layer=3)
        else:
            h.plate(f"entry-{id}", HO, slant(door, z0, z1, 0, 0.03 if L else 0.08), 0.15, 2.55, "cream" if id == "door" else colour, mat, role="body" if id == "door" else "glazing", views=("front",), d3=False, layer=3)

    h.turned_wall("wall-ground-west", HO, entrance, 0, 14.4 * math.hypot(1, LEAN), 0.0, 2.75, "burnt-orange-flat", "skin")

    # ── the two open ends of the tube: loggia of the children, corner terrace and loggia of the parents ──
    p = 0.05 if L >= 1 else 0.08
    h.box("glass-children", HO, (2.04 - p, 2.04), (3.4, 6.2), (-7.2, 7.2), "teal-flat", "glass", role="glazing", views=())
    h.box("guard-children", HO, (0.07, 0.07 + glass), (3.4, 4.5), (-7.2, 7.2), "mustard-flat", "safety-glass", role="detail", views=())
    if L >= 2:
        h.box("fin-children", HO, (1.93, 1.99), (3.4, 6.2), (-4.89, -4.81), dark, "frame", views=())
        h.again("fin-children", 3, (0, 0, 4.85))
    h.box("glass-play", HO, (19.61, 19.61 + p), (3.4, 6.2), (-7.2, -0.12), "teal-flat", "glass", role="glazing", views=("front",))
    master = lambda z: 23.12 - z * LEAN
    h.plate("glass-master", HO, slant(master, 0.12, 7.2, 0, p), 3.4, 6.2, "teal-flat", "glass", role="glazing", views=("front",))
    h.side("spine-fin", HO, [(19.5, 3.4), (26.26, 3.4), (26.26, 6.2), (19.5, 6.2)], -0.12, 0.12, dark if L >= 1 else "burnt-orange-flat", "concrete", views=("front",))
    h.plate("guard-terrace", HO, slant(nose, -7.2, 7.2, -0.1 - glass, glass), 3.4, 4.5, "mustard-flat", "safety-glass", role="detail", views=("front",))
    if L >= 2:
        for i, z in enumerate((-4.5, -1.68)):
            h.box(f"fin-play-{i + 1}", HO, (19.66, 19.72), (3.4, 6.2), (z - 0.04, z + 0.04), dark, "frame", views=("front",), layer=1)
        h.plate("fin-master", HO, slant(master, 3.56, 3.64, p, 0.06), 3.4, 6.2, dark, "frame", views=("front",), layer=1)
    n = {3: 18, 2: 9, 1: 6}.get(L, 0)
    if n:
        climb = [q for i in range(n) for q in ((21.75 + i * 4.86 / n, 3.4 + (i + 1) * 3.35 / n), (21.75 + (i + 1) * 4.86 / n, 3.4 + (i + 1) * 3.35 / n))]
        h.side("pitch-stair", HO, [(21.75, 3.4)] + climb + [(26.61, 6.3), (22.2, 3.4)], -7.2, -6.2, "cream", "concrete", role="detail", views=("front", "plan"))

    # ── the pitch: cream lines and two goals ──
    y, w = 6.75, {3: 0.09, 2: 0.13, 1: 0.2, 0: 0.32}[L]
    paint = dict(sw="cream", mat="line-paint", views=("plan",), layer=1)
    ring = lambda x0, x1, z: dict(outline=rect(x0, x1, -z, z), holes=[rect(x0 + w, x1 - w, -z + w, z - w)])
    border = ring(1.6, 21.0, 5.7)
    h.plate("line-border", HO, border["outline"], y, y + 0.02, holes=border["holes"], **paint)
    h.box("line-middle", HO, (11.3 - w / 2, 11.3 + w / 2), (y, y + 0.02), (-5.7 + w, 5.7 - w), **paint)
    if L >= 1:
        box = ring(1.6, 4.8, 2.9)
        h.plate("line-box", HO, box["outline"], y, y + 0.02, holes=box["holes"], sw="cream", mat="line-paint", views=(), layer=1)
        h.again("line-box", 2, (16.2, 0, 0))
        frame = lambda x0, x1: [rect(x0, x1, -2.9, -2.9 + w), rect(x0, x1, 2.9 - w, 2.9)]
        h.stripes("plan", "line-boxes", HO, frame(1.6, 4.8) + frame(17.8, 21.0) + [rect(4.8 - w, 4.8, -2.9 + w, 2.9 - w), rect(17.8, 17.8 + w, -2.9 + w, 2.9 - w)], "cream", (y, y + 0.02), layer=1)
    k = {3: 0.05, 2: 0.06, 1: 0.08, 0: 0.13}[L]
    goal = [(-1.5 - k, y), (-1.5 - k, y + 2), (1.5 + k, y + 2), (1.5 + k, y), (1.5 - k, y), (1.5 - k, y + 2 - 2 * k), (-1.5 + k, y + 2 - 2 * k), (-1.5 + k, y)]
    h.cross("goal", HO, goal, 21.0 - k, 21.0 + k, "cream", "steel-white", role="detail", views=("front",) if L < 3 else ("front", "plan", "elevation"))
    h.again("goal", 2, (-19.4, 0, 0))
    if L >= 2:
        h.side("goal-stay", HO, [(21.0, y + 1.9), (21.0, y + 2), (22.0, y + 0.08), (22.0, y), (21.9, y)], 1.5 - k * 0.7, 1.5 + k * 0.7, "cream", "steel-white", role="detail", views=seen("elevation"))
        h.again("goal-stay", 2, (0, 0, -3.0))

    # ── the seven equal pipe arches, purlins and net ──
    a = {3: 0.085, 2: 0.1, 1: 0.13, 0: 0.18}[L]
    pipe = dict(sw="teal-flat", mat="steel-turquoise")
    h.arches("arches", HO, 0.2, 3.7, 7, 7.85, 7.4, 2.84, a, n={3: 36, 2: 26, 1: 18, 0: 12}[L], layer=6, **pipe)
    q = a * 0.55
    h.box("purlin-ridge", HO, (0.2, 22.4), (10.69 - q, 10.69 + q), (-q, q), views=("elevation", "plan"), layer=5, **pipe)
    h.box("purlin-side", HO, (0.2, 22.4), (10.19 - q, 10.19 + q), (-4.18 - q, -4.18 + q), views=("elevation",) if L >= 1 else (), layer=5, **pipe)
    h.again("purlin-side", 2, (0, 0, 8.36))
    if L >= 1:
        h.stripes("plan", "purlins-plan", HO, [rect(0.2, 22.4, z - q, z + q) for z in (-4.18, 4.18)], "teal-flat", (10.1, 10.3), layer=5)
    c = {3: 0.013, 2: 0.018, 1: 0.028, 0: 0.055}[L]
    for i, (cy, cz) in enumerate({3: ((8.75, 7.02), (9.39, 6.06), (10.5, 2.08)), 2: ((9.39, 6.06), (10.5, 2.08)), 1: ((9.39, 6.06),)}.get(L, ())):
        h.box(f"net-line-{i + 1}", HO, (0.2, 22.4), (cy - c, cy + c), (-cz - c, -cz + c), dark, "net", views=("elevation",), layer=4)
        h.again(f"net-line-{i + 1}", 2, (0, 0, 2 * cz))
    for i, z in enumerate({3: (-5.6, -3.7, -1.85, 0.0, 1.85, 3.7, 5.6), 2: (-4.6, -2.3, 0.0, 2.3, 4.6), 1: (-3.7, 0.0, 3.7)}.get(L, ())):
        top = 7.85 + 2.84 * math.sqrt(1 - (z / 7.4) ** 2)
        h.box(f"net-upright-{i + 1}", HO, (22.4 - c, 22.4 + c), (6.75, top), (z - c, z + c), dark, "net", views=("front",), layer=4)
        h.again(f"net-upright-{i + 1}", 2, (-22.2, 0, 0))
    if L >= 2:
        h.box("net-level", HO, (22.4 - c, 22.4 + c), (8.85 - c, 8.85 + c), (-6.8, 6.8), dark, "net", views=("front",), layer=4)
        h.again("net-level", 2, (-22.2, 0, 0))
        mid = [(2.05, 7.85 + 2.78 * math.sin(math.pi * i / 24), 7.3 * math.cos(math.pi * i / 24)) for i in range(25)]
        h.tube("net-hoop", HO, mid, c, dark, "net", views=())
        h.again("net-hoop", 6, (3.7, 0, 0))
        h.stripes("elevation", "net-hoops", HO, [rect(2.05 + 3.7 * i - c, 2.05 + 3.7 * i + c, 7.85, 10.63) for i in range(6)], dark, (-7.3, 7.3), layer=4)
        h.tube("stair-guard", HO, bent([(22.77, 7.7, -7.2), (22.77, 7.7, -6.14), (26.61, 7.7, -6.14), (26.61, 6.75, -6.14)], 0.3, 6), 0.04, views=("front", "plan"), layer=3, **pipe)

    # ── swing under the flight (frame of its bone: along the ropes, across the swing, lateral) ──
    rope, seat = (0.08, 0.05, 0.03, 0.03)[L], (0.1, 0.07, 0.05, 0.05)[L]
    if L >= 1:
        for id, z in (("north", -0.22), ("south", 0.22)):
            h.box(f"swing-rope-{id}", "swing-seat", (0.0, 2.33 - seat), (-rope / 2, rope / 2), (z - rope / 2, z + rope / 2), dark, "rope", local=True, views=seen("elevation", "front"))
    else:
        h.box("swing-ropes", "swing-seat", (0.0, 2.23), (-0.04, 0.04), (-0.12, 0.12), dark, "rope", local=True, views=("elevation", "front"))
    h.box("swing-seat", "swing-seat", (2.33 - seat, 2.33), (-0.12, 0.12), (-0.28, 0.28), "burnt-orange-flat", "timber", local=True, views=seen("elevation", "front"))

    # ── glints of the print ──
    if L >= 2:
        h.mark("front", "glint-play", HO, [(-3.6, 6.05), (-2.9, 6.05), (-4.3, 4.65), (-4.3, 5.35)], "cream", "glass-play")
        h.mark("front", "glint-master", HO, [(1.4, 6.05), (2.2, 6.05), (0.5, 4.65), (0.5, 5.4)], "cream", "glass-master")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of the house and of its 75 degree corner; the roundels are 660 mm wide, about one and a half times their true size, the arches drawn 170 mm thick.", "Wahre Masse des Hauses und seiner 75-Grad-Ecke; die Kreise sind 660 mm gross, etwa eineinhalbmal so gross wie wahr, die Bögen 170 mm stark gezeichnet."),
        2: ("As 1:50; roundels 900 mm wide, arches 200 mm thick.", "Wie 1:50; Kreise 900 mm gross, Bögen 200 mm stark."),
        1: ("As 1:100; roundels 1.24 m wide, arches 260 mm, pitch lines 200 mm, guard glass and swing ropes 50 mm thick, small windows 0.7 m wide.", "Wie 1:100; Kreise 1,24 m gross, Bögen 260 mm, Spielfeldlinien 200 mm, Brüstungsglas und Schaukelseile 50 mm stark, kleine Fenster 0,7 m breit."),
        0: ("As 1:200; roundels 1.9 m wide, arches 360 mm, pitch lines 320 mm, thin parts at least 80 mm thick, small windows 0.9 m wide.", "Wie 1:200; Kreise 1,9 m gross, Bögen 360 mm, Spielfeldlinien 320 mm, dünne Teile mindestens 80 mm stark, kleine Fenster 0,9 m breit."),
    }[L]
    simplified = {
        3: ("The roundels pressed into the terracotta skin are cream discs pasted on in staggered rows, whole discs only; each long wall is one burnt-orange cut from the ground floor to the parapet; the soffit prints dark as the shadow under the flight; the net is a wide mesh of a few dark cords.", "Die in die Terrakottaschale gedrückten Kreise sind cremefarbene Scheiben, in versetzten Reihen aufgeklebt, nur ganze Scheiben; jede Längswand ist ein gebranntoranger Schnitt vom Erdgeschoss bis zur Brüstung; die Untersicht druckt dunkel als Schatten unter dem Flug; das Netz ist ein weites Gitter aus wenigen dunklen Schnüren."),
        2: ("Against 1:50: six rows of larger roundels instead of nine, only the garden doors keep their frames, five net uprights instead of seven, nine stair steps, the copings and street dashes are gone.", "Gegenüber 1:50: sechs Reihen grösserer Kreise statt neun, nur die Gartentüren behalten ihre Rahmen, fünf statt sieben Netzstäbe, neun Treppenstufen, Abdeckungen und Strassenstriche entfallen."),
        1: ("Against 1:100: four rows of roundels, frames and fins merge into the panes, one net cord per side and three uprights per gable, six stair steps.", "Gegenüber 1:100: vier Reihen Kreise, Rahmen und Pfosten gehen in den Scheiben auf, eine Netzschnur je Seite und drei Stäbe je Giebel, sechs Treppenstufen."),
        0: ("Against 1:200: two rows of big roundels on the storey above, all seven arches with three purlins, the pitch with border and middle line, the swing on one broad band.", "Gegenüber 1:200: zwei Reihen grosser Kreise am Obergeschoss, alle sieben Bögen mit drei Pfetten, das Spielfeld mit Rand und Mittellinie, die Schaukel an einem breiten Band."),
    }[L]
    omitted = {
        3: ("The furnished interior (behind every opening lies an empty room that ends on a mustard, lamp-lit heart), layers of the walls, the fine mesh of the net and its gate, corner flags, gravel strips, light channel of the entrance, pump and heat pump in the plant room.", "Der möblierte Innenraum (hinter jeder Öffnung liegt ein leerer Raum, der auf einem senfgelben, erleuchteten Kern endet), Wandschichten, die feinen Maschen des Netzes und seine Tür, Eckfahnen, Kiesstreifen, Lichtkanal am Eingang, Pumpe und Wärmepumpe im Technikraum."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100, and the upper WC window, the kerb, the pool rim, the loungers, the stays of the goals, the rail round the stair opening, the roundels of the garden-side cross wall, all glints.", "Wie 1:100, dazu das obere WC-Fenster, der Randstein, der Beckenrand, die Liegen, die Stützen der Tore, das Geländer der Treppenöffnung, die Kreise der Querwand zur Terrasse, alle Glanzlichter."),
        0: ("As 1:200, and four small windows, the openings of the east cross wall, the stair to the pitch, the penalty boxes, the net, the entrance step, the play surface, the shadow under the flight.", "Wie 1:200, dazu vier kleine Fenster, die Öffnungen der östlichen Querwand, die Treppe zum Spielfeld, die Strafräume, das Netz, die Eingangsstufe, die Spielfläche, der Schatten unter dem Flug."),
    }[L]
    d = decisions(
        (f"Retro {en}: a pale-terracotta tube pressed all over with roundels, its end cut to the 75 degree street corner, flying 8 m over forecourt and entrance and 5 m over the terrace as two bridge walls with a few windows, each placed for its room, both ends glazed behind loggias, a swing in the shade under the flight, a plunge pool on the raised terrace, and the whole roof a football pitch under seven equal petrol pipe arches.", f"Retro-{de}: eine blass terrakottafarbene Röhre, ganz mit Kreisen geprägt, ihr Ende auf die 75-Grad-Strassenecke geschnitten, fliegt 8 m über Vorplatz und Eingang und 5 m über die Terrasse, als zwei Wandscheiben mit wenigen Fenstern, jedes für seinen Raum gesetzt, beide Enden hinter Loggien verglast, eine Schaukel im Schatten unter dem Flug, ein Tauchbecken auf der erhöhten Terrasse und das ganze Dach ein Fussballfeld unter sieben gleichen petrolfarbenen Rohrbögen."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
