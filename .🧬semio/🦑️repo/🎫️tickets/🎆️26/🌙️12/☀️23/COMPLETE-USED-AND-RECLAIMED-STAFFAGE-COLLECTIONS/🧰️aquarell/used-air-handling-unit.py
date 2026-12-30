"""🌬️ Used modular air handling unit in aquarell at 1:50, 1:100, 1:200 and 1:500: two paper-white boxes of unequal length on ochre timbers, the frame a pale neutral band round the panels, a neutral wash on the shadow half of every door, the zinc inside as pale ultramarine with the blue impeller as the one strong colour, the hand stacker behind it in quiet neutral tint. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import math
import board
from board import E_, F_, P_, K, ALL, text, soft
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-air-handling-unit", "bearers"
EF, EP, FP, NO = (E_, F_), (E_, P_), (F_, P_), ()
INK = {"wood": ("softwood", "yellow-ochre-pale", .9), "wood2": ("softwood", "yellow-ochre", .7), "wood3": ("softwood", "sepia", .5),
       "steel": ("coated-steel", "paper", .95), "shade": ("coated-steel", "neutral-tint-pale", .85), "steel2": ("coated-steel", "neutral-tint", .65), "cool": ("coated-steel", "shadow-blue", .75), "paper": ("coated-steel", "paper", .95),
       "ghost": ("label-ghost", "paper", .95), "zinc": ("galvanised-steel", "ultramarine-pale", .85), "zinc2": ("galvanised-steel", "neutral-tint", .6), "plate": ("galvanised-plate", "ultramarine-pale", .85),
       "alu": ("aluminium", "neutral-tint-pale", .8), "dark": ("polyamide", "neutral-tint", .55), "dark2": ("polyamide", "sepia", .5), "win": ("polyamide", "paper", .95),
       "media": ("filter-media", "neutral-tint-pale", .85), "dust": ("filter-media", "neutral-tint", .65),
       "fan": ("painted-steel", "ultramarine-pale", .85), "fan2": ("painted-steel", "ultramarine", .65), "motor": ("motor-casing", "neutral-tint-pale", .8), "motor2": ("motor-casing", "neutral-tint", .6),
       "fabric": ("connector-fabric", "neutral-tint", .6), "fabric2": ("connector-fabric", "sepia", .5),
       "stk": ("stacker-steel", "neutral-tint-pale", .8), "stk2": ("stacker-steel", "neutral-tint", .6), "chip": ("stacker-steel", "burnt-sienna", .65),
       "rubber": ("rubber", "neutral-tint", .45), "foam": ("sealing-foam", "sepia", .5), "cable": ("cable-sheath", "sepia", .5),
       "g": ("coated-steel", "graphite", .35), "gm": ("filter-media", "graphite", .35), "gw": ("softwood", "graphite", .35), "gf": ("painted-steel", "graphite", .35), "gz": ("galvanised-steel", "graphite", .35)}
NOTES = text("Used air handling unit in two sections on squared timbers, painted wet: the light grey panels are bare paper in the light with a pale neutral wash over the shadow half of doors and panels and a narrow touch of neutral tint low on the right, the aluminium frame is a pale neutral band without a line, base frames and inner sheets are pale ultramarine zinc; behind the doors hang the dust-grey bags and stands the impeller, the one full ultramarine of the sheet; the sawn connectors are ragged neutral strokes at both ends, the dent is an open pencil crease with a dark touch below, the stacker stays quiet neutral tint behind the fan section.",
             "Gebrauchtes Lüftungsgerät in zwei Teilen auf Kanthölzern, nass gemalt: die lichtgrauen Paneele sind im Licht blankes Papier mit einer hellen neutralen Lavierung über der Schattenhälfte von Türen und Paneelen und einem schmalen Tupfer Neutraltinte unten rechts, der Aluminiumrahmen ist ein helles neutrales Band ohne Linie, Grundrahmen und Innenbleche sind helles Ultramarin für Zink; hinter den Türen hängen die staubgrauen Taschen und steht das Laufrad, das einzige volle Ultramarin des Blatts; die abgesägten Stutzen sind ausgefranste neutrale Striche an beiden Enden, die Delle ist ein offener Bleistiftknick mit dunklem Tupfer darunter, der Hochhubwagen bleibt in stiller Neutraltinte hinter dem Ventilatorteil.")


def body(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body"):
    """☁️ A soft body through hand-placed world rings (x, y, z, half x, half z[, exponent]) stacked upward, in chosen views, as first wash or as touch."""
    material, swatch, tone = p.palette[ink]
    f = p.s.bones[bone]["frame"]
    q = orient([[f[a][0], -f[a][2], f[a][1]] for a in "uvw"])
    sections = [(*p.local(bone, r[:3]), *r[3:]) for r in rings]
    if views: p._loft(id, bone, sections, q, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=q, tone=tone, role=role))


def sway(rings, steps=3):
    """🌊 Hand-placed rings with `steps` rings laid between each pair by a spline, so an edge sways instead of breaking at every ring."""
    at = lambda i: rings[max(0, min(len(rings) - 1, i))]
    out = []
    for i in range(len(rings) - 1):
        a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        for step in range(steps + 1):
            t = step / (steps + 1)
            blend = lambda k: 0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3)
            out.append((blend(0), b[1] + (c[1] - b[1]) * t, blend(2), max(blend(3), .001), max(blend(4), .001), *b[5:]))
    return out + [rings[-1]]


def touch(p, id, bone, ink, z, *rings, **more):
    """💧 A second wash without a line, its edge swayed by the spline."""
    body(p, id, bone, ink, z, *sway(rings), role="texture", **more)


def drop(p, id, bone, ink, z, at, radii, role="texture", n=7, **more):
    """🫧 A round touch of the brush at a world point."""
    (x, y, h), (rx, ry, rh) = at, radii
    turns = [math.radians(-88 + 176 * i / (n - 1)) for i in range(n)]
    body(p, id, bone, ink, z, *[(x, y + ry * math.sin(a), h, max(.001, rx * math.cos(a)), max(.001, rh * math.cos(a))) for a in turns], role=role, **more)


def line(p, id, bone, ink, z, *points, views=ALL, solid=True, role="body"):
    """🖌️ One brush line through world points (x, y, z, half width)."""
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, [(*p.local(bone, q[:3]), q[3], q[3]) for q in points], swatch, material, tone, z, views=views, solid=solid, role=role, tips=False)


def pen(p, id, bone, ink, z, *points, r=.0025, **more):
    """✏️ A pencil stroke through world points that follows its bone in every view and in the model."""
    line(p, id, bone, ink, z, *[(*q, r) for q in points], role="detail", **more)


def under(p, id, bone, views, z, *rings):
    """📄 Two layers of bare paper under a wash that must hide what lies behind it."""
    for name in (id, id + "-2"):
        body(p, name, bone, "paper", z, *rings, views=views, solid=False, role="texture")


def block(p, id, bone, ink, z, xs, ys, zs, lean=(0.0, 0.0), exp=7, **more):
    """📦 A small pillow between hand-chosen world limits, its middle ring pushed aside by `lean` (x, z)."""
    (x0, x1), (y0, y1), (z0, z1) = xs, ys, zs
    cx, cz, hx, hz = (x0 + x1) / 2, (z0 + z1) / 2, (x1 - x0) / 2, (z1 - z0) / 2
    body(p, id, bone, ink, z, (cx, y0, cz, hx, hz, exp), (cx + lean[0], (y0 + y1) / 2, cz + lean[1], hx + abs(lean[0]) / 2, hz + abs(lean[1]) / 2, exp), (cx, y1, cz, hx, hz, exp), **more)


def wall(p, id, bone, ink, z, xs, ys, zs, lean=(0.0, 0.0), exp=9, views=ALL, **more):
    """🧱 A pillow with two layers of bare paper under it in the views that show it."""
    low = tuple(v - .05 for v in z) if isinstance(z, tuple) else z - .05
    (x0, x1), (y0, y1), (z0, z1) = xs, ys, zs
    under(p, id + "-paper", bone, views, low, ((x0 + x1) / 2, y0, (z0 + z1) / 2, (x1 - x0) / 2, (z1 - z0) / 2, exp), ((x0 + x1) / 2, y1, (z0 + z1) / 2, (x1 - x0) / 2, (z1 - z0) / 2, exp))
    block(p, id, bone, ink, z, xs, ys, zs, lean, exp, views=views, **more)


def face(p, id, bone, view, z, xs, ys, zs, exp=9, role="body"):
    """📄 The paper face of a mass in one view: two layers of paper and the contour above them, no solid."""
    (x0, x1), (y0, y1), (z0, z1) = xs, ys, zs
    rings = [((x0 + x1) / 2, y0, (z0 + z1) / 2, (x1 - x0) / 2, (z1 - z0) / 2, exp), ((x0 + x1) / 2 + .003, (y0 + y1) / 2, (z0 + z1) / 2 - .003, (x1 - x0) / 2 + .002, (z1 - z0) / 2 + .002, exp), ((x0 + x1) / 2, y1, (z0 + z1) / 2, (x1 - x0) / 2, (z1 - z0) / 2, exp)]
    under(p, id + "-paper", bone, (view,), z - .05, *rings)
    body(p, id, bone, "steel", z, *rings, views=(view,), solid=False, role=role)


def lid(p, id, bone, ink, z, y, *rings, t=.004, views=(P_,)):
    """🫓 A second wash lying flat on a horizontal face: hand-placed strips (x, z, half x) laid side by side along z, its edge swayed by the spline."""
    material, swatch, tone = p.palette[ink]
    f = p.s.bones[bone]["frame"]
    q = orient([[f[a][0], f[a][1], f[a][2]] for a in "uvw"])
    sections = [(*p.local(bone, (x, yy, zz)), hx, hy, e) for x, zz, yy, hx, hy, e in sway([(x, zz, y, hx, t, 2.5) for x, zz, hx in rings])]
    p._loft(id, bone, sections, q, swatch, tone, z, "texture", views)
    p.add(soft(id, bone, material, swatch, sections, rot=q, tone=tone, role="texture"))


def s50(p):
    s = p.s
    for i, (x, dx) in enumerate(((.23, .002), (.83, -.002), (1.48, .0015), (2.58, -.002))):
        if i == 3: under(p, "bearer-3-paper", "bearers", (F_,), 7.9, (x, 0, 0, .05, .6, 7), (x, .1, 0, .05, .6, 7))
        block(p, f"bearer-{i}", "bearers", "wood", (2, 8, 1), (x - .05, x + .05), (0, .1), (-.6, .6), (dx, 0), 7, views=ALL if i == 3 else EP)
        touch(p, f"bearer-shade-{i}", "bearers", "wood2", (2.1, 8.1, 1.1), (x + .018, .008, -.603, .03, .004, 2.5), (x + .028, .05, -.603, .02, .004, 2.5), (x + .04, .092, -.603, .007, .004, 2.5), views=(E_,))
        pen(p, f"bearer-ring-{i}", "bearers", "gw", (2.2, 8.2, 1.2), (x - .025, .03, -.602), (x - .005, .062, -.602), (x + .018, .04, -.602), views=(E_,))
    touch(p, "bearer-shade-front", "bearers", "wood2", 8.1, (2.633, .008, .22, .004, .37, 2.5), (2.633, .05, .34, .004, .25, 2.5), (2.633, .092, .5, .004, .09, 2.5), views=(F_,))
    pen(p, "bearer-grain", "bearers", "gw", 8.2, (2.632, .062, -.52), (2.632, .05, -.2), (2.632, .066, .12), views=(F_,))

    block(p, "s-chassis", "stacker", "stk", (1, 4, 2), (1.61, 2.45), (.03, .11), (.7, .9), (.002, 0), 7)
    touch(p, "s-chassis-shade", "stacker", "stk2", (1.1, 4.1, 2.1), (2.2, .036, .697, .23, .004, 2.5), (2.29, .07, .697, .14, .004, 2.5), (2.39, .104, .697, .04, .004, 2.5), views=(E_,))
    touch(p, "s-chassis-top", "stacker", "stk2", (1.1, 4.1, 2.1), (2.39, .112, .74, .05, .03, 2.5), (2.4, .114, .8, .04, .06, 2.5), (2.41, .116, .86, .02, .03, 2.5), views=(P_,))
    drop(p, "s-chip", "stacker", "chip", (1.2, 4.2, 2.2), (1.86, .072, .697), (.03, .014, .004), views=(E_,))
    for k, (xa, xb, v) in enumerate(((1.75, 1.8, EP), (2.26, 2.31, ALL))):
        block(p, f"s-post-{k}", "stacker", "stk2", (1, 4, 2.4), (xa, xb), (.11, 1.15), (.7, .78), (.003, 0), 6, views=v, role="texture")
    block(p, "s-top-bar", "stacker", "stk2", (1, 4, 2.5), (1.76, 2.3), (1.09, 1.15), (.7, .78), (0, 0), 6, views=EP, role="texture")
    for k, (xa, xb, v) in enumerate(((1.61, 1.69, EP), (2.37, 2.45, ALL))):
        block(p, f"s-leg-{k}", "stacker", "stk2", (1.5, 4, 1.2), (xa, xb), (.03, .075), (-.44, .7), (0, 0), 6, views=v, role="texture")
        drop(p, f"s-roller-{k}", "stacker", "dark2", (1.6, 4.1, 1.3), ((xa + xb) / 2, .036, -.4), (.03, .035, .035), views=(E_,))
        drop(p, f"s-castor-{k}", "stacker", "dark2", (.9, 4.1, 1.3), (1.8 + .46 * k, .05, .8), (.02, .05, .05), views=(E_,))
    line(p, "s-cylinder", "stacker", "stk", (.95, 3.9, 2.3), (2.03, .11, .74, .034), (2.032, .36, .74, .034), (2.03, .6, .74, .034), views=(E_,))
    drop(p, "s-pump", "stacker", "stk2", (.96, 3.9, 2.3), (2.03, .19, .76), (.08, .072, .05), views=(E_,))
    line(p, "s-drawbar", "stacker", "stk2", (.9, 3.8, 2.6), (2.03, .26, .835, .015), (2.034, .66, .835, .015), (2.03, 1.06, .835, .015), views=EF, role="texture")
    line(p, "s-grip", "stacker", "rubber", (.9, 3.8, 2.7), (1.88, 1.075, .835, .016), (2.03, 1.078, .835, .016), (2.18, 1.075, .835, .016), views=EP, role="texture")
    for k, (xa, xb, v) in enumerate(((1.75, 1.87, EP), (2.19, 2.31, ALL))):
        block(p, f"s-fork-{k}", "stacker-forks", "stk2", (1.5, 4, 1.2), (xa, xb), (.04, .1), (-.52, .65), (0, 0), 6, views=v, role="texture")
        block(p, f"s-shank-{k}", "stacker-forks", "stk2", (1.2, 4.2, 2.2), (xa, xb), (.1, .65), (.62, .7), (.002, 0), 6, views=v, role="texture")
    for k, ya in enumerate((.16, .57)):
        block(p, f"s-carriage-bar-{k}", "stacker-forks", "stk", (1.25, 4.25, 2.25), (1.75, 2.31), (ya, ya + .06), (.64, .7), (0, 0), 6, views=(E_,))

    def member(id, bone, xs, ys, zs, views, zf):
        block(p, id, bone, "alu", (5.2, zf, 5.2), xs, ys, zs, (.001, .001), 6, views=views, role="texture")

    def corners(tag, bone, xa, xb, zf):
        for k, (x, y, z) in enumerate(((xa, .225, -.475), (xa, 1.175, -.475), (xb, .225, -.475), (xb, 1.175, -.475), (xb, .225, .475), (xb, 1.175, .475), (xa, 1.175, .475), (xa, .225, .475))):
            v = tuple(view for view, on in ((E_, z < 0), (F_, x == xb), (P_, y > 1)) if on)
            drop(p, f"{tag}-corner-{k}", bone, "dark", (5.3, zf + .1, 5.3), (x, y, z), (.027, .027, .027), views=v)

    B = "filter-section"
    face(p, "f-face", B, E_, 3, (.08, .98), (.1, 1.2), (.45, .5))
    face(p, "f-top", B, P_, 4.8, (.08, .98), (1.19, 1.2), (-.5, .5))
    block(p, "f-back", B, "steel", 3, (.13, .93), (.2, 1.15), (.45, .5), (0, .002), 9, views=NO)
    block(p, "f-liner", B, "zinc", 3.2, (.13, .93), (.25, 1.15), (.44, .45), (0, 0), 9, views=NO)
    block(p, "f-liner-seen", B, "zinc", 3.2, (.13, .68), (.25, 1.15), (.44, .45), (.002, 0), 9, views=(E_,), solid=False, role="texture")
    block(p, "f-floor", B, "zinc", 3.2, (.08, .93), (.2, .25), (-.45, .45), (0, 0), 9, views=NO)
    block(p, "f-roof", B, "steel", 5, (.13, .93), (1.15, 1.2), (-.45, .45), (.002, -.002), 9, views=(P_,))
    block(p, "f-side", B, "steel", 5, (.73, .93), (.25, 1.15), (-.5, -.45), (.002, 0), 9, views=(E_,))
    for id, ys, zs in (("f-in-low", (.25, .35), (-.45, .45)), ("f-in-high", (1.05, 1.15), (-.45, .45)), ("f-in-near", (.35, 1.05), (-.45, -.35)), ("f-in-far", (.35, 1.05), (.35, .45))):
        block(p, id, B, "steel", 3, (.08, .13), ys, zs, (0, 0), 8, views=NO)
    for id, xs, zs, v in (("f-post-0", (.08, .13), (-.5, -.45), EP), ("f-post-1", (.68, .73), (-.5, -.45), (E_,)), ("f-post-2", (.93, .98), (-.5, -.45), ALL), ("f-post-3", (.93, .98), (.45, .5), FP), ("f-post-4", (.08, .13), (.45, .5), (P_,))):
        member(id, B, xs, (.2, 1.2), zs, v, 1.6)
    for id, xs, ys, zs, v in (("f-rail-top", (.13, .93), (1.15, 1.2), (-.5, -.45), EP), ("f-rail-low", (.13, .93), (.2, .25), (-.5, -.45), (E_,)), ("f-rail-far", (.13, .93), (1.15, 1.2), (.45, .5), (P_,)),
                              ("f-ring-top", (.93, .98), (1.15, 1.2), (-.45, .45), FP), ("f-ring-low", (.93, .98), (.2, .25), (-.45, .45), (F_,)), ("f-ring-in", (.08, .13), (1.15, 1.2), (-.45, .45), (P_,))):
        member(id, B, xs, ys, zs, v, 1.6)
    corners("f", B, .105, .955, 1.6)
    block(p, "f-base", B, "zinc", (5, 1.6, 1), (.08, .98), (.1, .2), (-.5, -.45), (0, 0), 8, views=(E_,))
    block(p, "f-base-far", B, "zinc", 3, (.08, .98), (.1, .2), (.45, .5), (0, 0), 8, views=NO)
    block(p, "f-base-cross", B, "zinc", (5, 1.6, 1), (.93, .98), (.1, .2), (-.45, .45), (0, 0), 8, views=(F_,))
    block(p, "f-base-in", B, "zinc", 3, (.08, .13), (.1, .2), (-.45, .45), (0, 0), 8, views=NO)
    touch(p, "f-base-shade", B, "zinc2", 5.1, (.62, .106, -.503, .34, .004, 2.5), (.74, .14, -.503, .22, .004, 2.5), (.88, .19, -.503, .08, .004, 2.5), views=(E_,))
    block(p, "f-filter-wall", B, "zinc", (3.4, 1.2, 1), (.18, .205), (.25, 1.15), (-.45, .45), (0, 0), 8, views=EF)
    for id, ys, zs, v in (("f-bag-low", (.277, .829), (-.431, .137), EF), ("f-bag-high", (.876, 1.123), (-.431, .137), EF), ("f-bag-low-far", (.277, .829), (.168, .431), (F_,)), ("f-bag-high-far", (.876, 1.123), (.168, .431), (F_,))):
        block(p, id, B, "media", (3.6, 1.4, 1), (.215, .675), ys, zs, (-.006, .004), 5, views=v)
    touch(p, "f-dust", B, "dust", (3.7, 1.5, 1), (.5, .29, -.434, .16, .004, 2.5), (.56, .42, -.434, .1, .004, 2.5), (.6, .6, -.434, .06, .004, 2.5), (.645, .78, -.434, .018, .004, 2.5), views=(E_,))
    touch(p, "f-dust-high", B, "dust", (3.7, 1.5, 1), (.54, .886, -.434, .12, .004, 2.5), (.6, .96, -.434, .06, .004, 2.5), (.65, 1.05, -.434, .012, .004, 2.5), views=(E_,))
    touch(p, "f-dust-end", B, "dust", (3.7, 1.5, 1), (.678, .29, -.05, .004, .17, 2.5), (.678, .45, .02, .004, .1, 2.5), (.678, .68, .09, .004, .035, 2.5), views=(F_,))
    touch(p, "f-dust-end-far", B, "dust", (3.7, 1.5, 1), (.678, .29, .33, .004, .09, 2.5), (.678, .5, .37, .004, .05, 2.5), (.678, .75, .41, .004, .012, 2.5), views=(F_,))
    for k, y in enumerate((.415, .553, .691, 1.0)):
        pen(p, f"f-seam-{k}", B, "gm", (3.8, 1.5, 1), (.24, y, -.433), (.45, y + .006, -.433), (.655, y - .003, -.433), views=(E_,))
    for k, z in enumerate((-.24, -.05, .3)):
        pen(p, f"f-pocket-{k}", B, "gm", (3.8, 1.55, 1), (.677, .3, z), (.677, .55, z + .005), (.677, .8, z - .003), views=(F_,))
    for k, (pts, v) in enumerate(((((.035, .35, -.365, .03), (.05, .55, -.37, .024), (.03, .8, -.365, .03), (.046, 1.05, -.37, .022)), (E_,)), (((.04, 1.065, -.36, .026), (.05, 1.06, -.1, .022), (.034, 1.065, .15, .028), (.044, 1.06, .36, .022)), (P_,)),
                              (((.04, .335, -.36, .024), (.048, .34, 0, .022), (.04, .335, .36, .024)), NO), (((.04, .35, .365, .026), (.05, .7, .37, .022), (.038, 1.05, .365, .026)), NO))):
        line(p, f"f-stub-{k}", B, "fabric", (4.5, 1, 4.5), *pts, views=v, role="texture")
    line(p, "f-stub-core", B, "fabric2", (4.6, 1, 4.6), (.062, .4, -.372, .008), (.066, .6, -.374, .012), (.064, .82, -.372, .008), views=(E_,), role="texture")
    touch(p, "f-side-shade", B, "shade", 5.4, (.84, .26, -.503, .085, .004, 2.5), (.855, .5, -.503, .07, .004, 2.5), (.875, .72, -.503, .05, .004, 2.5), (.9, .95, -.503, .025, .004, 2.5), (.92, 1.1, -.503, .006, .004, 2.5), views=(E_,))
    block(p, "f-manometer", B, "dark", 5.5, (.77, .89), (.78, .94), (-.53, -.5), (0, .001), 5, views=EP, role="texture")
    drop(p, "f-manometer-window", B, "win", 5.6, (.83, .862, -.532), (.03, .05, .003), views=(E_,))
    pen(p, "f-manometer-tube", B, "g", 5.7, (.815, .895, -.535), (.818, .83, -.535), (.842, .83, -.535), (.845, .88, -.535), views=(E_,))
    for k, (pts) in enumerate((((.982, .3, -.476), (.983, .5, -.474), (.982, .66, -.476)), ((.982, 1.176, -.3), (.983, 1.174, -.05), (.982, 1.176, .2)), ((.982, .86, .476), (.983, 1.0, .474), (.982, 1.1, .476)))):
        line(p, f"f-gasket-{k}", B, "foam", 1.9, *[(*q, .006) for q in pts], views=(F_,), role="texture")
    wall(p, "fd-leaf", "filter-door", "steel", (6, 1.7, 5.3), (.13, .68), (.25, 1.15), (-.5, -.45), (.002, 0), 9)
    touch(p, "fd-shade", "filter-door", "shade", 6.1, (.47, .262, -.503, .2, .004, 2.5), (.5, .42, -.503, .17, .004, 2.5), (.55, .62, -.503, .12, .004, 2.5), (.58, .8, -.503, .09, .004, 2.5), (.63, .98, -.503, .04, .004, 2.5), (.66, 1.1, -.503, .008, .004, 2.5), views=(E_,))
    touch(p, "fd-dark", "filter-door", "steel2", 6.2, (.6, .26, -.506, .07, .004, 2.5), (.625, .34, -.506, .045, .004, 2.5), (.648, .46, -.506, .022, .004, 2.5), (.664, .6, -.506, .006, .004, 2.5), views=(E_,))
    touch(p, "fd-cool", "filter-door", "cool", 6.15, (.664, .78, -.505, .006, .004, 2.5), (.655, .92, -.505, .016, .004, 2.5), (.66, 1.06, -.505, .012, .004, 2.5), (.668, 1.13, -.505, .004, .004, 2.5), views=(E_,))
    fittings(p, "fd", "filter-door", .18, .672)

    B = "fan-section"
    face(p, "n-face", B, E_, 3, (1.28, 2.78), (.1, 1.2), (.45, .5))
    face(p, "n-top", B, P_, 4.8, (1.28, 2.78), (1.19, 1.2), (-.5, .5))
    face(p, "n-end-face", B, F_, 5.9, (2.73, 2.78), (.2, 1.2), (-.5, .5))
    block(p, "n-back", B, "steel", 3, (1.33, 2.73), (.2, 1.15), (.45, .5), (0, .002), 9, views=NO)
    block(p, "n-liner", B, "zinc", 3.2, (1.33, 2.73), (.25, 1.15), (.44, .45), (0, 0), 9, views=NO)
    block(p, "n-liner-seen", B, "zinc", 3.2, (1.68, 2.38), (.25, 1.15), (.44, .45), (-.002, 0), 9, views=(E_,), solid=False, role="texture")
    block(p, "n-floor", B, "zinc", 3.2, (1.28, 2.73), (.2, .25), (-.45, .45), (0, 0), 9, views=NO)
    block(p, "n-roof", B, "steel", 5, (1.33, 2.73), (1.15, 1.2), (-.45, .45), (-.003, .002), 9, views=(P_,))
    block(p, "n-side-a", B, "steel", 5, (1.33, 1.63), (.25, 1.15), (-.5, -.45), (.002, 0), 9, views=(E_,))
    block(p, "n-side-b", B, "steel", 5, (2.43, 2.73), (.25, 1.15), (-.5, -.45), (-.002, 0), 9, views=(E_,))
    for id, ys, zs in (("n-end-low", (.25, .45), (-.45, .45)), ("n-end-high", (.95, 1.15), (-.45, .45)), ("n-end-near", (.45, .95), (-.45, -.35)), ("n-end-far", (.45, .95), (.35, .45))):
        block(p, id, B, "steel", 7, (2.73, 2.78), ys, zs, (0, .002), 8, views=(F_,))
    for id, xs, zs, v in (("n-post-0", (1.28, 1.33), (-.5, -.45), EP), ("n-post-1", (1.63, 1.68), (-.5, -.45), (E_,)), ("n-post-2", (2.38, 2.43), (-.5, -.45), (E_,)), ("n-post-3", (2.73, 2.78), (-.5, -.45), ALL), ("n-post-4", (2.73, 2.78), (.45, .5), FP), ("n-post-5", (1.28, 1.33), (.45, .5), (P_,))):
        member(id, B, xs, (.2, 1.2), zs, v, 7.2)
    for id, xs, ys, zs, v in (("n-rail-top", (1.33, 2.73), (1.15, 1.2), (-.5, -.45), EP), ("n-rail-low", (1.33, 2.73), (.2, .25), (-.5, -.45), (E_,)), ("n-rail-far", (1.33, 2.73), (1.15, 1.2), (.45, .5), (P_,)),
                              ("n-ring-top", (2.73, 2.78), (1.15, 1.2), (-.45, .45), FP), ("n-ring-low", (2.73, 2.78), (.2, .25), (-.45, .45), (F_,)), ("n-ring-in", (1.28, 1.33), (1.15, 1.2), (-.45, .45), (P_,))):
        member(id, B, xs, ys, zs, v, 7.2)
    corners("n", B, 1.305, 2.755, 7.2)
    block(p, "n-base", B, "zinc", (5, 7, 1), (1.28, 2.78), (.1, .2), (-.5, -.45), (0, 0), 8, views=(E_,))
    block(p, "n-base-far", B, "zinc", 3, (1.28, 2.78), (.1, .2), (.45, .5), (0, 0), 8, views=NO)
    wall(p, "n-base-cross", B, "zinc", (5, 7, 1), (2.73, 2.78), (.1, .2), (-.45, .45), (0, 0), 8, views=(F_,))
    block(p, "n-base-in", B, "zinc", 3, (1.28, 1.33), (.1, .2), (-.45, .45), (0, 0), 8, views=NO)
    touch(p, "n-base-shade", B, "zinc2", 5.1, (2.2, .106, -.503, .56, .004, 2.5), (2.4, .14, -.503, .36, .004, 2.5), (2.62, .19, -.503, .14, .004, 2.5), views=(E_,))
    touch(p, "n-cross-shade", B, "zinc2", 7.1, (2.783, .106, .15, .004, .29, 2.5), (2.783, .15, .26, .004, .18, 2.5), (2.783, .192, .38, .004, .06, 2.5), views=(F_,))
    for k, xa in enumerate((1.77, 2.26)):
        pen(p, f"fork-scratch-{k}", B, "gz", 5.3, (xa, .114, -.502), (xa + .06, .12, -.502), (xa + .12, .113, -.502), views=(E_,))
    block(p, "n-bulkhead", B, "plate", 6, (1.64, 1.67), (.25, 1.15), (-.45, .45), (0, 0), 9, views=NO)
    block(p, "n-bulkhead-seen", B, "plate", 6, (1.64, 1.67), (.45, .95), (-.35, .35), (0, .003), 8, views=(F_,), solid=False, role="texture")
    line(p, "n-cone", B, "zinc", 3.4, (1.685, .7, 0, .25), (1.73, .702, 0, .2), (1.775, .7, 0, .17), views=(E_,))
    line(p, "n-wheel", B, "fan", 3.6, (1.75, .7, 0, .25), (1.85, .702, 0, .252), (1.955, .7, 0, .25), views=(E_,))
    drop(p, "n-wheel-disc", B, "fan", 6.3, (1.953, .7, 0), (.004, .25, .25), role="body", n=11, views=(F_,), solid=False)
    line(p, "n-wheel-shade", B, "fan2", 3.7, (1.79, .52, -.17, .02), (1.86, .49, -.15, .045), (1.92, .5, -.16, .03), (1.945, .56, -.2, .012), views=(E_,), role="texture")
    line(p, "n-wheel-shade-end", B, "fan2", 6.4, (1.958, .5, .04, .012), (1.958, .54, .13, .03), (1.958, .64, .2, .032), (1.958, .78, .215, .012), views=(F_,), role="texture")
    for k, xa in enumerate((1.8, 1.84, 1.885, 1.925)):
        pen(p, f"n-blade-{k}", B, "gf", 3.8, (xa, .48, -.252), (xa + .012, .7, -.252), (xa, .92, -.252), views=(E_,), solid=False)
    block(p, "n-pedestal", B, "fan", (3.5, 6.5, 1), (1.94, 2.34), (.31, .6), (-.12, .12), (.004, .002), 6, views=EF)
    block(p, "n-skid", B, "fan2", (3.45, 6.45, 1), (1.9, 2.38), (.28, .31), (-.14, .14), (0, 0), 5, views=EF, role="texture")
    touch(p, "n-pedestal-shade", B, "fan2", 3.9, (2.2, .32, -.123, .13, .004, 2.5), (2.25, .42, -.123, .08, .004, 2.5), (2.3, .55, -.123, .03, .004, 2.5), views=(E_,))
    touch(p, "n-pedestal-shade-end", B, "fan2", 6.55, (2.343, .32, .05, .004, .065, 2.5), (2.343, .42, .075, .004, .04, 2.5), (2.343, .55, .1, .004, .015, 2.5), views=(F_,))
    line(p, "n-motor", B, "motor", 3.8, (1.97, .7, 0, .098), (2.15, .702, 0, .1), (2.28, .7, 0, .098), (2.34, .7, 0, .1), views=(E_,))
    drop(p, "n-motor-cowl", B, "motor", 6.6, (2.342, .7, 0), (.004, .1, .1), role="body", n=9, views=(F_,), solid=False)
    block(p, "n-terminal-box", B, "motor", (3.85, 6.65, 1), (2.08, 2.19), (.79, .858), (-.05, .05), (0, 0), 5, views=EF)
    line(p, "n-motor-shade", B, "motor2", 3.9, (2.02, .632, -.07, .012), (2.16, .618, -.062, .024), (2.3, .63, -.07, .014), views=(E_,), role="texture")
    line(p, "n-motor-shade-end", B, "motor2", 6.7, (2.345, .64, .02, .008), (2.345, .66, .06, .018), (2.345, .72, .08, .012), views=(F_,), role="texture")
    for k, y in enumerate((.66, .7, .74)):
        pen(p, f"n-fin-{k}", B, "g", 4, (2.0, y, -.1), (2.14, y + .004, -.1), (2.27, y, -.1), views=(E_,), solid=False)
    for k, (pts, v) in enumerate(((((2.824, .45, -.365, .028), (2.83, .6, -.37, .022), (2.815, .8, -.365, .03), (2.828, .95, -.37, .02)), (E_,)), (((2.82, .965, -.36, .026), (2.83, .96, -.1, .022), (2.815, .965, .15, .028), (2.826, .96, .36, .022)), FP),
                              (((2.82, .435, -.36, .024), (2.828, .44, 0, .022), (2.82, .435, .36, .024)), (F_,)), (((2.82, .45, .365, .026), (2.83, .7, .37, .022), (2.818, .95, .365, .026)), (F_,)), (((2.82, .45, -.365, .026), (2.83, .7, -.37, .022), (2.818, .95, -.365, .026)), (F_,)))):
        line(p, f"n-stub-{k}" if k < 4 else "n-stub-near", B, "fabric", (4.5, 7.5, 4.5), *pts, views=v, role="texture", solid=k < 4)
    line(p, "n-stub-core", B, "fabric2", (4.6, 7.6, 4.6), (2.796, .48, -.372, .008), (2.8, .7, -.374, .012), (2.797, .9, -.372, .008), views=(E_,), role="texture")
    touch(p, "n-end-shade", B, "shade", 7.4, (2.783, .26, .1, .004, .34, 2.5), (2.783, .36, .18, .004, .26, 2.5), (2.783, .5, .39, .004, .05, 2.5), (2.783, .8, .41, .004, .03, 2.5), (2.783, 1.05, .435, .004, .008, 2.5), views=(F_,))
    touch(p, "n-end-dark", B, "steel2", 7.45, (2.786, .26, .33, .004, .11, 2.5), (2.786, .32, .38, .004, .06, 2.5), (2.786, .42, .425, .004, .015, 2.5), views=(F_,))
    touch(p, "n-side-a-shade", B, "shade", 5.4, (1.52, .26, -.503, .1, .004, 2.5), (1.55, .42, -.503, .07, .004, 2.5), (1.585, .54, -.503, .035, .004, 2.5), views=(E_,))
    line(p, "n-dent-shade", B, "steel2", 5.5, (1.36, .6, -.5, .006), (1.45, .592, -.497, .017), (1.55, .598, -.497, .014), (1.61, .604, -.5, .006), views=(E_,), role="texture")
    pen(p, "n-dent-top", B, "g", 5.6, (1.342, .69, -.502), (1.42, .696, -.502), (1.54, .688, -.502), (1.618, .694, -.502), views=(E_,))
    pen(p, "n-dent-low", B, "g", 5.6, (1.35, .548, -.502), (1.47, .542, -.502), (1.61, .55, -.502), views=(E_,))
    for k, xa in enumerate((1.43, 1.5, 1.59)):
        pen(p, f"n-dent-buckle-{k}", B, "g", 5.6, (xa, .588, -.5), (xa + .012, .62, -.497), (xa + .004, .65, -.5), views=(E_,), solid=False)
    touch(p, "n-side-b-shade", B, "shade", 5.4, (2.58, .26, -.503, .14, .004, 2.5), (2.59, .5, -.503, .13, .004, 2.5), (2.6, .75, -.503, .12, .004, 2.5), (2.63, .95, -.503, .09, .004, 2.5), (2.69, 1.1, -.503, .03, .004, 2.5), views=(E_,))
    touch(p, "n-side-b-dark", B, "steel2", 5.45, (2.66, .26, -.506, .06, .004, 2.5), (2.685, .36, -.506, .035, .004, 2.5), (2.71, .5, -.506, .01, .004, 2.5), views=(E_,))
    block(p, "n-ghost", B, "ghost", 5.5, (2.46, 2.58), (.82, .9), (-.507, -.503), (0, 0), 6, views=(E_,), role="texture")
    block(p, "n-ghost-2", B, "ghost", 5.5, (2.46, 2.58), (.82, .9), (-.507, -.503), (0, 0), 6, views=(E_,), role="texture", solid=False)
    pen(p, "n-ghost-edge", B, "g", 5.6, (2.462, .822, -.508), (2.46, .9, -.508), (2.578, .902, -.508), views=(E_,))
    for k, xa in enumerate((2.472, 2.568)):
        drop(p, f"n-rivet-hole-{k}", B, "dark2", 5.65, (xa, .86, -.507), (.007, .007, .003), views=(E_,))
    block(p, "n-isolator", B, "dark", (5.5, 7.5, 5.5), (2.61, 2.71), (.84, .98), (-.57, -.5), (0, .001), 5, role="texture")
    drop(p, "n-isolator-knob", B, "dark2", (5.6, 7.6, 5.6), (2.66, .91, -.578), (.022, .022, .012), views=EF)
    line(p, "n-cable", B, "cable", 5.55, (2.66, .84, -.52, .009), (2.664, .79, -.522, .009), (2.657, .742, -.52, .009), views=(E_,), role="texture")
    wall(p, "nd-leaf", "fan-door", "steel", (6, 7.1, 5.3), (1.68, 2.38), (.25, 1.15), (-.5, -.45), (-.002, 0), 9)
    touch(p, "nd-shade", "fan-door", "shade", 6.1, (2.08, .262, -.503, .28, .004, 2.5), (2.12, .4, -.503, .24, .004, 2.5), (2.2, .58, -.503, .16, .004, 2.5), (2.22, .74, -.503, .14, .004, 2.5), (2.29, .92, -.503, .07, .004, 2.5), (2.35, 1.08, -.503, .012, .004, 2.5), views=(E_,))
    touch(p, "nd-dark", "fan-door", "steel2", 6.2, (2.27, .26, -.506, .09, .004, 2.5), (2.305, .36, -.506, .055, .004, 2.5), (2.335, .5, -.506, .026, .004, 2.5), (2.356, .66, -.506, .006, .004, 2.5), views=(E_,))
    touch(p, "nd-cool", "fan-door", "cool", 6.15, (2.362, .82, -.505, .006, .004, 2.5), (2.352, .95, -.505, .018, .004, 2.5), (2.358, 1.07, -.505, .012, .004, 2.5), (2.366, 1.13, -.505, .004, .004, 2.5), views=(E_,))
    fittings(p, "nd", "fan-door", 1.73, 2.372)
    pen(p, "n-roof-seam", "fan-section", "g", 5.5, (1.655, 1.203, -.42), (1.652, 1.203, 0), (1.656, 1.203, .42), views=(P_,))
    pen(p, "n-roof-seam-2", "fan-section", "g", 5.5, (2.405, 1.203, -.42), (2.408, 1.203, 0), (2.404, 1.203, .42), views=(P_,))
    pen(p, "f-roof-seam", "filter-section", "g", 5.5, (.705, 1.203, -.42), (.702, 1.203, 0), (.706, 1.203, .42), views=(P_,))
    lid(p, "f-roof-shade", "filter-section", "shade", 5.4, 1.203, (.915, .3, .006), (.9, .1, .022), (.875, -.1, .046), (.855, -.28, .066), (.83, -.4, .09), (.85, -.44, .07))
    lid(p, "f-roof-dark", "filter-section", "steel2", 5.45, 1.206, (.915, -.2, .005), (.9, -.32, .02), (.89, -.4, .03), (.9, -.435, .02))
    lid(p, "n-roof-shade", "fan-section", "shade", 5.4, 1.203, (2.71, .32, .008), (2.69, .12, .028), (2.655, -.08, .062), (2.62, -.26, .098), (2.57, -.4, .146), (2.6, -.44, .116))
    lid(p, "n-roof-dark", "fan-section", "steel2", 5.45, 1.206, (2.712, -.18, .005), (2.695, -.3, .022), (2.675, -.4, .042), (2.69, -.435, .026))
    s.ground(E_, "ground", ROOT, [(-.25, 0), (1.3, .012), (3.05, 0), (3.2, -.03), (1.5, -.06), (-.2, -.035)])
    s.ground(F_, "ground", ROOT, [(-.8, 0), (.1, .012), (1.05, 0), (1.18, -.03), (.2, -.06), (-.72, -.035)])
    s.ground(P_, "ground", ROOT, [(2.9, .45), (2.91, -.2), (2.9, -.64), (1.5, -.65), (.2, -.64), (.5, -.72), (2.0, -.74), (2.96, -.73), (3.02, -.6), (3.0, .1)])


def fittings(p, tag, bone, xh, xp):
    """🚪 Two hanging lever handles at the closing edge and two hinge halves at the post, on the leaf's own bone."""
    for k, y in enumerate((.38, .73)):
        line(p, f"{tag}-lever-{k}", bone, "dark", (6.5, 7.3, 5.6), (xh, y, -.528, .0125), (xh + .002, y + .07, -.53, .0125), (xh, y + .14, -.528, .0125), role="texture")
        drop(p, f"{tag}-handle-base-{k}", bone, "dark2", (6.6, 7.35, 5.65), (xh, y + .12, -.522), (.03, .024, .022), views=EP)
        drop(p, f"{tag}-hinge-{k}", bone, "dark", (6.5, 7.3, 5.6), (xp - .012, .37 + .66 * k, -.507), (.02, .035, .008), views=(E_,))


def s100(p):
    s = p.s
    for i, (x, dx) in enumerate(((.23, -.003), (.83, .003), (1.48, -.002), (2.58, .003))):
        if i == 3: under(p, "bearer-3-paper", "bearers", (F_,), 7.9, (x, 0, 0, .052, .6, 6), (x, .1, 0, .052, .6, 6))
        block(p, f"bearer-{i}", "bearers", "wood", (2, 8, 1), (x - .052, x + .052), (0, .102), (-.6, .6), (dx, 0), 6, views=ALL if i == 3 else EP)
    for k, x in enumerate((.86, 2.61)):
        touch(p, f"bearer-shade-{k}", "bearers", "wood2", 2.1, (x - .005, .01, -.606, .024, .006, 2.5), (x + .004, .05, -.606, .016, .006, 2.5), (x + .012, .09, -.606, .006, .006, 2.5), views=(E_,))
    touch(p, "bearer-shade-front", "bearers", "wood2", 8.1, (2.636, .01, .3, .006, .29, 2.5), (2.636, .05, .4, .006, .19, 2.5), (2.636, .09, .52, .006, .07, 2.5), views=(F_,))

    block(p, "s-chassis", "stacker", "stk2", (1, 4, 2), (1.61, 2.45), (.0, .12), (.7, .9), (.003, 0), 6, role="texture")
    for k, (xa, xb, v) in enumerate(((1.745, 1.805, EP), (2.255, 2.315, ALL))):
        block(p, f"s-post-{k}", "stacker", "stk2", (1, 4, 2.4), (xa, xb), (.12, 1.15), (.7, .78), (.004, 0), 5, views=v, role="texture")
    block(p, "s-top-bar", "stacker", "stk2", (1, 4, 2.5), (1.8, 2.26), (1.085, 1.15), (.7, .78), (0, 0), 5, views=EP, role="texture")
    line(p, "s-drawbar", "stacker", "stk2", (.9, 3.8, 2.6), (2.03, .12, .84, .016), (2.036, .6, .84, .016), (2.03, 1.07, .84, .016), views=EF, role="texture")
    line(p, "s-grip", "stacker", "rubber", (.9, 3.8, 2.7), (1.88, 1.075, .84, .018), (2.18, 1.075, .84, .018), views=EP, role="texture")
    for k, (xa, xb, v) in enumerate(((1.61, 1.69, EP), (2.37, 2.45, ALL))):
        block(p, f"s-leg-{k}", "stacker", "stk2", (1.5, 4, 1.2), (xa, xb), (.0, .075), (-.44, .7), (0, 0), 5, views=v, role="texture")
    for k, (xa, xb, v) in enumerate(((1.75, 1.87, EP), (2.19, 2.31, ALL))):
        block(p, f"s-fork-{k}", "stacker-forks", "stk2", (1.5, 4, 1.2), (xa, xb), (.04, .1), (-.52, .65), (0, 0), 5, views=v, role="texture")
    block(p, "s-carriage", "stacker-forks", "stk", (1.2, 4.2, 2.2), (1.75, 2.31), (.1, .65), (.62, .7), (.003, 0), 7)
    touch(p, "s-carriage-shade", "stacker-forks", "stk2", 1.3, (2.14, .11, .615, .16, .006, 2.5), (2.2, .3, .615, .1, .006, 2.5), (2.27, .55, .615, .03, .006, 2.5), views=(E_,))

    def frame(tag, bone, posts, xa, xb, zf):
        for k, (x, v) in enumerate(posts):
            block(p, f"{tag}-post-{k}", bone, "alu", (5.2, zf, 5.2), (x - .03, x + .03), (.2, 1.2), (-.5, -.44), (.002, 0), 5, views=v, role="texture")
        block(p, f"{tag}-post-far", bone, "alu", (5.2, zf, 5.2), (xb - .06, xb), (.2, 1.2), (.44, .5), (0, .002), 5, views=FP, role="texture")
        block(p, f"{tag}-post-back", bone, "alu", (5.2, zf, 5.2), (xa, xa + .06), (.2, 1.2), (.44, .5), (0, .002), 5, views=(P_,), role="texture")
        block(p, f"{tag}-rail-back", bone, "alu", (5.2, zf, 5.2), (xa + .06, xb - .06), (1.14, 1.2), (.44, .5), (0, 0), 5, views=(P_,), role="texture")
        block(p, f"{tag}-ring-in", bone, "alu", (5.2, zf, 5.2), (xa, xa + .06), (1.14, 1.2), (-.44, .44), (0, 0), 5, views=(P_,), role="texture")
        block(p, f"{tag}-rail-top", bone, "alu", (5.2, zf, 5.2), (xa + .06, xb - .06), (1.14, 1.2), (-.5, -.44), (0, 0), 5, views=EP, role="texture")
        block(p, f"{tag}-rail-low", bone, "alu", (5.2, zf, 5.2), (xa + .06, xb - .06), (.2, .26), (-.5, -.44), (0, 0), 5, views=(E_,), role="texture")
        block(p, f"{tag}-ring-top", bone, "alu", (5.2, zf, 5.2), (xb - .06, xb), (1.14, 1.2), (-.44, .44), (0, 0), 5, views=FP, role="texture")
        block(p, f"{tag}-ring-low", bone, "alu", (5.2, zf, 5.2), (xb - .06, xb), (.2, .26), (-.44, .44), (0, 0), 5, views=(F_,), role="texture")
        for k, (x, y, v) in enumerate(((xa + .03, .23, (E_,)), (xa + .03, 1.17, EP), (xb - .03, .23, EF), (xb - .03, 1.17, ALL))):
            drop(p, f"{tag}-corner-{k}", bone, "dark", (5.3, zf + .1, 5.3), (x, y, -.47), (.032, .032, .034), views=v)

    B = "filter-section"
    face(p, "f-face", B, E_, 3, (.08, .98), (.1, 1.2), (.44, .5), 8)
    face(p, "f-top", B, P_, 4.8, (.08, .98), (1.19, 1.2), (-.5, .5), 8)
    block(p, "f-back", B, "steel", 3, (.14, .92), (.2, 1.14), (.44, .5), (0, .003), 8, views=NO)
    block(p, "f-liner", B, "zinc", 3.2, (.14, .92), (.2, 1.14), (.425, .44), (0, 0), 8, views=NO)
    block(p, "f-liner-seen", B, "zinc", 3.2, (.14, .65), (.26, 1.14), (.425, .44), (.003, 0), 8, views=(E_,), solid=False, role="texture")
    block(p, "f-roof", B, "steel", 5, (.13, .93), (1.14, 1.198), (-.45, .45), (.003, -.003), 30, views=(P_,))
    block(p, "f-side", B, "steel", 5, (.71, .92), (.26, 1.14), (-.5, -.44), (.003, 0), 8, views=(E_,))
    for id, ys, zs in (("f-in-low", (.2, .36), (-.44, .44)), ("f-in-high", (1.04, 1.14), (-.44, .44)), ("f-in-near", (.36, 1.04), (-.44, -.35)), ("f-in-far", (.36, 1.04), (.35, .44))):
        block(p, id, B, "steel", 3, (.08, .14), ys, zs, (0, 0), 7, views=NO)
    frame("f", B, ((.11, EP), (.68, (E_,)), (.95, ALL)), .08, .98, 1.6)
    block(p, "f-base", B, "zinc", (5, 1.6, 1), (.08, .98), (.1, .2), (-.5, .5), (0, 0), 8, views=EF)
    touch(p, "f-base-shade", B, "zinc2", 5.1, (.7, .108, -.506, .26, .006, 2.5), (.82, .15, -.506, .14, .006, 2.5), (.93, .19, -.506, .04, .006, 2.5), views=(E_,))
    block(p, "f-filter-wall", B, "zinc", (3.4, 1.2, 1), (.17, .21), (.2, 1.14), (-.44, .44), (0, 0), 7, views=EF, role="texture")
    for id, ys in (("f-bag-low", (.28, .83)), ("f-bag-high", (.875, 1.12))):
        block(p, id, B, "media", (3.6, 1.4, 1), (.21, .64), ys, (-.43, .43), (-.008, 0), 5, views=EF)
    touch(p, "f-dust", B, "dust", (3.7, 1.5, 1), (.47, .3, -.436, .15, .006, 2.5), (.54, .5, -.436, .08, .006, 2.5), (.6, .76, -.436, .02, .006, 2.5), views=(E_,))
    touch(p, "f-dust-end", B, "dust", (3.7, 1.5, 1), (.646, .3, .12, .006, .29, 2.5), (.646, .5, .22, .006, .19, 2.5), (.646, .76, .36, .006, .05, 2.5), views=(F_,))
    pen(p, "f-seam", B, "gm", (3.8, 1.5, 1), (.24, .55, -.434), (.43, .558, -.434), (.62, .548, -.434), views=(E_,), r=.004)
    pen(p, "f-cell-joint", B, "gm", (3.8, 1.55, 1), (.645, .3, .15), (.645, .7, .156), (.645, 1.1, .15), views=(F_,), r=.004)
    line(p, "f-stub", B, "fabric", 4.5, (.04, .36, -.36, .034), (.052, .6, -.365, .026), (.034, .84, -.36, .034), (.05, 1.04, -.365, .026), views=(E_,), role="texture")
    line(p, "f-stub-top", B, "fabric", 4.5, (.042, 1.05, -.35, .03), (.052, 1.045, 0, .026), (.04, 1.05, .35, .03), views=(P_,), role="texture")
    line(p, "f-stub-low", B, "fabric", 4.5, (.042, .35, -.35, .03), (.042, .35, .35, .03), views=NO, role="texture")
    line(p, "f-stub-far", B, "fabric", 4.5, (.042, .36, .36, .03), (.042, 1.04, .36, .03), views=NO, role="texture")
    touch(p, "f-side-shade", B, "shade", 5.4, (.83, .27, -.506, .08, .006, 2.5), (.85, .6, -.506, .06, .006, 2.5), (.885, .95, -.506, .025, .006, 2.5), views=(E_,))
    block(p, "f-manometer", B, "dark", 5.5, (.77, .89), (.78, .94), (-.535, -.5), (0, 0), 4, views=EP, role="texture")
    wall(p, "fd-leaf", "filter-door", "steel", (6, 1.7, 5.3), (.14, .65), (.26, 1.14), (-.5, -.44), (.003, 0), 8)
    touch(p, "fd-shade", "filter-door", "shade", 6.1, (.47, .275, -.506, .17, .006, 2.5), (.52, .5, -.506, .12, .006, 2.5), (.56, .75, -.506, .08, .006, 2.5), (.615, 1.0, -.506, .025, .006, 2.5), views=(E_,))
    touch(p, "fd-dark", "filter-door", "steel2", 6.2, (.58, .275, -.511, .06, .006, 2.5), (.605, .38, -.511, .034, .006, 2.5), (.628, .52, -.511, .01, .006, 2.5), views=(E_,))
    for k, y in enumerate((.38, .73)):
        line(p, f"fd-lever-{k}", "filter-door", "dark", (6.5, 1.8, 5.6), (.185, y, -.53, .017), (.187, y + .15, -.53, .017), role="texture")

    B = "fan-section"
    face(p, "n-face", B, E_, 3, (1.28, 2.78), (.1, 1.2), (.44, .5), 8)
    face(p, "n-top", B, P_, 4.8, (1.28, 2.78), (1.19, 1.2), (-.5, .5), 8)
    face(p, "n-end-face", B, F_, 5.9, (2.72, 2.78), (.2, 1.2), (-.5, .5), 8)
    block(p, "n-back", B, "steel", 3, (1.34, 2.72), (.2, 1.14), (.44, .5), (0, .003), 8, views=NO)
    block(p, "n-liner", B, "zinc", 3.2, (1.3, 2.72), (.2, 1.14), (.425, .44), (0, 0), 8, views=NO)
    block(p, "n-liner-seen", B, "zinc", 3.2, (1.71, 2.35), (.26, 1.14), (.425, .44), (-.003, 0), 8, views=(E_,), solid=False, role="texture")
    block(p, "n-roof", B, "steel", 5, (1.33, 2.73), (1.14, 1.198), (-.45, .45), (-.004, .003), 30, views=(P_,))
    block(p, "n-side-a", B, "steel", 5, (1.34, 1.65), (.26, 1.14), (-.5, -.44), (.003, 0), 8, views=(E_,))
    block(p, "n-side-b", B, "steel", 5, (2.41, 2.72), (.26, 1.14), (-.5, -.44), (-.003, 0), 8, views=(E_,))
    for id, ys, zs in (("n-end-low", (.26, .45), (-.44, .44)), ("n-end-high", (.95, 1.14), (-.44, .44)), ("n-end-near", (.45, .95), (-.44, -.35)), ("n-end-far", (.45, .95), (.35, .44))):
        block(p, id, B, "steel", 7, (2.72, 2.78), ys, zs, (0, .003), 7, views=(F_,))
    frame("n", B, ((1.31, EP), (1.68, (E_,)), (2.38, (E_,)), (2.75, ALL)), 1.28, 2.78, 7.2)
    wall(p, "n-base", B, "zinc", (5, 7, 1), (1.28, 2.78), (.1, .2), (-.5, .5), (0, 0), 8, views=EF)
    touch(p, "n-base-shade", B, "zinc2", 5.1, (2.3, .108, -.506, .46, .006, 2.5), (2.5, .15, -.506, .26, .006, 2.5), (2.7, .19, -.506, .06, .006, 2.5), views=(E_,))
    touch(p, "n-base-shade-end", B, "zinc2", 7.1, (2.786, .108, .2, .006, .28, 2.5), (2.786, .15, .32, .006, .16, 2.5), (2.786, .19, .44, .006, .04, 2.5), views=(F_,))
    block(p, "n-bulkhead", B, "plate", 6, (1.63, 1.67), (.2, 1.14), (-.44, .44), (0, 0), 8, views=NO)
    block(p, "n-bulkhead-seen", B, "plate", 6, (1.63, 1.67), (.45, .95), (-.35, .35), (0, .004), 7, views=(F_,), solid=False, role="texture")
    line(p, "n-wheel", B, "fan", 3.6, (1.72, .7, 0, .2), (1.78, .7, 0, .25), (1.86, .703, 0, .253), (1.955, .7, 0, .25), views=(E_,))
    drop(p, "n-wheel-disc", B, "fan", 6.3, (1.953, .7, 0), (.006, .25, .25), role="body", n=9, views=(F_,), solid=False)
    line(p, "n-wheel-shade", B, "fan2", 3.7, (1.8, .51, -.16, .024), (1.87, .49, -.15, .05), (1.935, .52, -.17, .024), views=(E_,), role="texture")
    line(p, "n-wheel-shade-end", B, "fan2", 6.4, (1.96, .5, .05, .016), (1.96, .56, .15, .036), (1.96, .7, .21, .03), (1.96, .8, .2, .014), views=(F_,), role="texture")
    block(p, "n-pedestal", B, "fan2", (3.5, 6.5, 1), (1.95, 2.33), (.28, .6), (-.12, .12), (.005, 0), 5, views=EF, role="texture")
    line(p, "n-motor", B, "motor", 3.8, (1.97, .7, 0, .1), (2.16, .703, 0, .102), (2.34, .7, 0, .1), views=(E_,))
    drop(p, "n-motor-cowl", B, "motor", 6.6, (2.342, .7, 0), (.006, .1, .1), role="body", n=7, views=(F_,), solid=False)
    line(p, "n-motor-shade", B, "motor2", 3.9, (2.04, .63, -.07, .014), (2.18, .615, -.06, .028), (2.3, .63, -.07, .014), views=(E_,), role="texture")
    line(p, "n-stub", B, "fabric", (4.5, 7.5, 4.5), (2.822, .46, -.36, .032), (2.83, .62, -.365, .026), (2.816, .8, -.36, .034), (2.826, .94, -.365, .026), views=EF, role="texture")
    line(p, "n-stub-top", B, "fabric", (4.5, 7.5, 4.5), (2.82, .955, -.35, .03), (2.83, .95, 0, .026), (2.818, .955, .35, .03), views=FP, role="texture")
    line(p, "n-stub-low", B, "fabric", 7.5, (2.82, .445, -.35, .03), (2.828, .45, 0, .026), (2.82, .445, .35, .03), views=(F_,), role="texture")
    line(p, "n-stub-far", B, "fabric", 7.5, (2.82, .46, .36, .03), (2.83, .7, .365, .026), (2.82, .94, .36, .03), views=(F_,), role="texture")
    touch(p, "n-end-shade", B, "shade", 7.4, (2.786, .27, .16, .006, .28, 2.5), (2.786, .38, .25, .006, .19, 2.5), (2.786, .6, .405, .006, .035, 2.5), (2.786, 1.0, .43, .006, .01, 2.5), views=(F_,))
    touch(p, "n-end-dark", B, "steel2", 7.45, (2.791, .27, .35, .006, .09, 2.5), (2.791, .34, .39, .006, .05, 2.5), (2.791, .43, .425, .006, .015, 2.5), views=(F_,))
    line(p, "n-dent-shade", B, "steel2", 5.5, (1.37, .604, -.5, .008), (1.46, .594, -.495, .022), (1.56, .6, -.495, .018), (1.62, .606, -.5, .008), views=(E_,), role="texture")
    pen(p, "n-dent", B, "g", 5.6, (1.35, .686, -.503), (1.44, .694, -.503), (1.55, .684, -.503), (1.63, .692, -.503), views=(E_,), r=.004)
    touch(p, "n-side-b-shade", B, "shade", 5.4, (2.57, .27, -.506, .14, .006, 2.5), (2.585, .55, -.506, .125, .006, 2.5), (2.6, .8, -.506, .11, .006, 2.5), (2.66, 1.05, -.506, .05, .006, 2.5), views=(E_,))
    touch(p, "n-side-b-dark", B, "steel2", 5.45, (2.65, .27, -.511, .06, .006, 2.5), (2.68, .4, -.511, .03, .006, 2.5), (2.7, .52, -.511, .008, .006, 2.5), views=(E_,))
    block(p, "n-ghost", B, "ghost", 5.5, (2.455, 2.585), (.815, .905), (-.512, -.506), (0, 0), 5, views=(E_,), role="texture")
    pen(p, "n-ghost-edge", B, "g", 5.6, (2.457, .818, -.513), (2.455, .905, -.513), (2.583, .907, -.513), views=(E_,), r=.004)
    block(p, "n-isolator", B, "dark", (5.5, 7.5, 5.5), (2.605, 2.715), (.835, .985), (-.575, -.5), (0, 0), 4, role="texture")
    line(p, "n-cable", B, "cable", 5.55, (2.66, .835, -.52, .015), (2.664, .74, -.52, .015), views=(E_,), role="texture")
    wall(p, "nd-leaf", "fan-door", "steel", (6, 7.1, 5.3), (1.71, 2.35), (.26, 1.14), (-.5, -.44), (-.003, 0), 8)
    touch(p, "nd-shade", "fan-door", "shade", 6.1, (2.09, .275, -.506, .24, .006, 2.5), (2.15, .5, -.506, .18, .006, 2.5), (2.2, .7, -.506, .13, .006, 2.5), (2.28, .95, -.506, .05, .006, 2.5), (2.325, 1.1, -.506, .008, .006, 2.5), views=(E_,))
    touch(p, "nd-dark", "fan-door", "steel2", 6.2, (2.26, .275, -.511, .07, .006, 2.5), (2.29, .4, -.511, .04, .006, 2.5), (2.318, .56, -.511, .012, .006, 2.5), views=(E_,))
    touch(p, "nd-cool", "fan-door", "cool", 6.15, (2.325, .8, -.51, .008, .006, 2.5), (2.315, .95, -.51, .02, .006, 2.5), (2.328, 1.1, -.51, .006, .006, 2.5), views=(E_,))
    for k, y in enumerate((.38, .73)):
        line(p, f"nd-lever-{k}", "fan-door", "dark", (6.5, 7.3, 5.6), (1.755, y, -.53, .017), (1.757, y + .15, -.53, .017), role="texture")
    lid(p, "f-roof-shade", "filter-section", "shade", 5.4, 1.205, (.9, .2, .01), (.875, -.05, .036), (.84, -.28, .07), (.82, -.42, .09), t=.006)
    lid(p, "n-roof-shade", "fan-section", "shade", 5.4, 1.205, (2.69, .24, .012), (2.66, 0, .044), (2.61, -.24, .09), (2.57, -.42, .13), t=.006)
    lid(p, "n-roof-dark", "fan-section", "steel2", 5.45, 1.21, (2.7, -.2, .008), (2.68, -.33, .03), (2.665, -.42, .044), t=.006)
    s.ground(E_, "ground", ROOT, [(-.3, 0), (1.2, .018), (3.1, 0), (3.28, -.05), (1.6, -.1), (-.22, -.06)])
    s.ground(F_, "ground", ROOT, [(-.85, 0), (.05, .018), (1.1, 0), (1.25, -.05), (.3, -.1), (-.75, -.06)])
    s.ground(P_, "ground", ROOT, [(2.92, .4), (2.93, -.2), (2.91, -.65), (1.4, -.66), (.3, -.65), (.6, -.76), (2.1, -.79), (2.98, -.77), (3.06, -.62), (3.04, .05)])


def s200(p):
    s = p.s
    for i, (x, dx) in enumerate(((.23, .004), (.83, -.004), (1.48, .003), (2.58, -.004))):
        if i == 3: under(p, "bearer-3-paper", "bearers", (F_,), 7.9, (x, 0, 0, .055, .6, 5), (x, .1, 0, .055, .6, 5))
        block(p, f"bearer-{i}", "bearers", "wood2", (2, 8, 1), (x - .055, x + .055), (0, .104), (-.6, .6), (dx, 0), 5, views=ALL if i == 3 else EP, role="texture")
    block(p, "s-chassis", "stacker", "stk2", (1, 4, 2), (1.61, 2.45), (0, .12), (.7, .9), (.004, 0), 5, role="texture")
    for k, (xa, xb, v) in enumerate(((1.75, 1.81, EP), (2.25, 2.31, ALL))):
        block(p, f"s-post-{k}", "stacker", "stk2", (1, 4, 2.4), (xa, xb), (.12, 1.15), (.7, .78), (.005, 0), 4, views=v, role="texture")
    block(p, "s-top-bar", "stacker", "stk2", (1, 4, 2.5), (1.81, 2.25), (1.09, 1.15), (.7, .78), (0, 0), 4, views=EP, role="texture")
    for k, (xa, xb, v) in enumerate(((1.61, 1.69, EP), (2.37, 2.45, ALL))):
        block(p, f"s-leg-{k}", "stacker", "stk2", (1.5, 4, 1.2), (xa, xb), (0, .07), (-.44, .7), (0, 0), 4, views=v, role="texture")
    for k, (xa, xb, v) in enumerate(((1.75, 1.87, EP), (2.19, 2.31, ALL))):
        block(p, f"s-fork-{k}", "stacker-forks", "stk2", (1.5, 4, 1.2), (xa, xb), (.04, .1), (-.52, .65), (0, 0), 4, views=v, role="texture")
    block(p, "s-carriage", "stacker-forks", "stk", (1.2, 4.2, 2.2), (1.75, 2.31), (.1, .65), (.62, .7), (.004, 0), 6, role="texture")

    B = "filter-section"
    face(p, "f-face", B, E_, 3, (.08, .98), (.1, 1.2), (.44, .5), 7)
    face(p, "f-top", B, P_, 4.8, (.08, .98), (1.19, 1.2), (-.5, .5), 7)
    block(p, "f-base", B, "zinc", (5, 1.6, 1), (.08, .98), (.1, .25), (-.5, .5), (0, 0), 7, views=EF, role="texture")
    block(p, "f-back", B, "steel", 3, (.08, .98), (.25, 1.14), (.44, .5), (0, .004), 7, views=NO)
    block(p, "f-liner", B, "zinc", 3.2, (.14, .98), (.25, 1.14), (.42, .44), (0, 0), 7, views=NO)
    block(p, "f-liner-seen", B, "zinc", 3.2, (.14, .68), (.25, 1.14), (.42, .44), (.004, 0), 7, views=(E_,), solid=False, role="texture")
    block(p, "f-roof", B, "steel", 5, (.08, .98), (1.14, 1.2), (-.5, .5), (.004, -.004), 24, views=NO)
    block(p, "f-in", B, "steel", 3, (.08, .14), (.25, 1.14), (-.5, .44), (0, 0), 7, views=NO)
    block(p, "f-side", B, "steel", 5, (.68, .98), (.25, 1.14), (-.5, -.44), (.004, 0), 7, views=NO)
    block(p, "f-bags", B, "media", (3.6, 1.4, 1), (.2, .66), (.28, 1.12), (-.43, .43), (-.01, .006), 4, views=EF, role="texture")
    touch(p, "f-dust", B, "dust", (3.7, 1.5, 1), (.5, .3, -.44, .14, .01, 2.5), (.56, .6, -.44, .08, .01, 2.5), (.62, .95, -.44, .02, .01, 2.5), views=(E_,))
    touch(p, "f-dust-end", B, "dust", (3.7, 1.5, 1), (.67, .3, .1, .01, .3, 2.5), (.67, .6, .22, .01, .18, 2.5), (.67, .95, .37, .01, .04, 2.5), views=(F_,))
    line(p, "f-stub", B, "fabric", 4.5, (.04, .36, -.35, .04), (.05, .7, -.36, .032), (.04, 1.04, -.35, .04), views=(E_,), role="texture")
    line(p, "f-stub-top", B, "fabric", 4.5, (.04, 1.04, -.34, .036), (.05, 1.04, 0, .03), (.04, 1.04, .34, .036), views=(P_,), role="texture")
    wall(p, "fd-leaf", "filter-door", "steel", (6, 1.7, 5.3), (.14, .68), (.25, 1.14), (-.5, -.44), (.004, 0), 7)
    touch(p, "fd-shade", "filter-door", "shade", 6.1, (.5, .27, -.51, .16, .01, 2.5), (.55, .55, -.51, .11, .01, 2.5), (.6, .85, -.51, .06, .01, 2.5), (.645, 1.08, -.51, .012, .01, 2.5), views=(E_,))
    for k, y in enumerate((.38, .73)):
        line(p, f"fd-lever-{k}", "filter-door", "dark", (6.5, 1.8, 5.6), (.2, y, -.525, .03), (.203, y + .15, -.525, .03), role="texture")
    touch(p, "f-side-dark", B, "steel2", 5.4, (.86, .27, -.51, .1, .01, 2.5), (.9, .42, -.51, .06, .01, 2.5), (.945, .6, -.51, .018, .01, 2.5), views=(E_,))

    B = "fan-section"
    face(p, "n-face", B, E_, 3, (1.28, 2.78), (.1, 1.2), (.44, .5), 7)
    face(p, "n-top", B, P_, 4.8, (1.28, 2.78), (1.19, 1.2), (-.5, .5), 7)
    face(p, "n-end-face", B, F_, 5.9, (2.72, 2.78), (.1, 1.2), (-.5, .5), 7)
    block(p, "n-base", B, "zinc", (5, 7, 1), (1.28, 2.78), (.1, .25), (-.5, .5), (0, 0), 7, views=EF, role="texture")
    block(p, "n-back", B, "steel", 3, (1.28, 2.78), (.25, 1.14), (.44, .5), (0, .004), 7, views=NO)
    block(p, "n-liner", B, "zinc", 3.2, (1.28, 2.72), (.25, 1.14), (.42, .44), (0, 0), 7, views=NO)
    block(p, "n-liner-seen", B, "zinc", 3.2, (1.68, 2.38), (.25, 1.14), (.42, .44), (-.004, 0), 7, views=(E_,), solid=False, role="texture")
    block(p, "n-roof", B, "steel", 5, (1.28, 2.78), (1.14, 1.2), (-.5, .5), (-.005, .004), 24, views=NO)
    block(p, "n-side-a", B, "steel", 5, (1.28, 1.68), (.25, 1.14), (-.5, -.44), (.004, 0), 7, views=NO)
    block(p, "n-side-b", B, "steel", 5, (2.38, 2.78), (.25, 1.14), (-.5, -.44), (-.004, 0), 7, views=NO)
    for id, ys, zs in (("n-end-low", (.25, .45), (-.44, .44)), ("n-end-high", (.95, 1.14), (-.44, .44)), ("n-end-near", (.45, .95), (-.44, -.35)), ("n-end-far", (.45, .95), (.35, .44))):
        block(p, id, B, "steel", 7, (2.72, 2.78), ys, zs, (0, 0), 6, views=NO)
    block(p, "n-bulkhead", B, "plate", 6, (1.62, 1.68), (.25, 1.14), (-.44, .44), (0, 0), 7, views=NO)
    block(p, "n-bulkhead-seen", B, "plate", 6, (1.62, 1.68), (.45, .95), (-.35, .35), (0, .005), 6, views=(F_,), solid=False, role="texture")
    line(p, "n-wheel", B, "fan2", 3.6, (1.74, .7, 0, .25), (1.85, .705, 0, .254), (1.96, .7, 0, .25), views=(E_,), role="texture")
    drop(p, "n-wheel-disc", B, "fan2", 6.3, (1.955, .7, 0), (.008, .25, .25), n=7, views=(F_,), solid=False)
    line(p, "n-motor", B, "motor2", 3.8, (1.96, .7, 0, .1), (2.34, .7, 0, .1), views=(E_,), role="texture")
    drop(p, "n-motor-cowl", B, "motor2", 6.6, (2.342, .7, 0), (.008, .1, .1), n=5, views=(F_,), solid=False)
    block(p, "n-pedestal", B, "motor", (3.5, 6.5, 1), (1.98, 2.3), (.25, .6), (-.12, .12), (.006, 0), 4, views=EF, role="texture")
    line(p, "n-stub", B, "fabric", (4.5, 7.5, 4.5), (2.82, .46, -.35, .038), (2.826, .7, -.36, .03), (2.818, .94, -.35, .038), views=EF, role="texture")
    line(p, "n-stub-top", B, "fabric", (4.5, 7.5, 4.5), (2.82, .94, -.34, .036), (2.826, .94, 0, .03), (2.82, .94, .34, .036), views=FP, role="texture")
    line(p, "n-stub-low", B, "fabric", 7.5, (2.82, .46, -.34, .034), (2.82, .46, .34, .034), views=(F_,), role="texture")
    line(p, "n-stub-far", B, "fabric", 7.5, (2.82, .46, .35, .034), (2.82, .94, .35, .034), views=(F_,), role="texture")
    block(p, "n-isolator", B, "dark", (5.5, 7.5, 5.5), (2.6, 2.72), (.83, .99), (-.57, -.5), (0, 0), 4, role="texture")
    line(p, "n-dent-shade", B, "steel2", 5.5, (1.36, .61, -.5, .012), (1.48, .596, -.49, .034), (1.62, .61, -.5, .012), views=(E_,), role="texture")
    pen(p, "n-dent", B, "g", 5.6, (1.34, .69, -.505), (1.48, .7, -.505), (1.64, .688, -.505), views=(E_,), r=.006)
    touch(p, "n-side-b-shade", B, "shade", 5.4, (2.57, .27, -.51, .17, .01, 2.5), (2.6, .6, -.51, .14, .01, 2.5), (2.66, .9, -.51, .08, .01, 2.5), (2.74, 1.1, -.51, .014, .01, 2.5), views=(E_,))
    touch(p, "n-side-b-dark", B, "steel2", 5.45, (2.66, .27, -.52, .09, .01, 2.5), (2.7, .4, -.52, .05, .01, 2.5), (2.745, .56, -.52, .012, .01, 2.5), views=(E_,))
    touch(p, "n-end-shade", B, "shade", 7.4, (2.79, .27, .16, .01, .3, 2.5), (2.79, .5, .3, .01, .16, 2.5), (2.79, .8, .4, .01, .06, 2.5), (2.79, 1.08, .45, .01, .012, 2.5), views=(F_,))
    touch(p, "n-end-dark", B, "steel2", 7.45, (2.8, .27, .36, .01, .1, 2.5), (2.8, .38, .41, .01, .05, 2.5), (2.8, .5, .45, .01, .012, 2.5), views=(F_,))
    wall(p, "nd-leaf", "fan-door", "steel", (6, 7.1, 5.3), (1.68, 2.38), (.25, 1.14), (-.5, -.44), (-.004, 0), 7)
    touch(p, "nd-shade", "fan-door", "shade", 6.1, (2.12, .27, -.51, .24, .01, 2.5), (2.19, .55, -.51, .17, .01, 2.5), (2.26, .85, -.51, .1, .01, 2.5), (2.34, 1.08, -.51, .02, .01, 2.5), views=(E_,))
    for k, y in enumerate((.38, .73)):
        line(p, f"nd-lever-{k}", "fan-door", "dark", (6.5, 7.3, 5.6), (1.74, y, -.525, .03), (1.743, y + .15, -.525, .03), role="texture")
    lid(p, "f-roof-shade", "filter-section", "shade", 5.4, 1.21, (.93, .15, .014), (.89, -.12, .054), (.85, -.4, .09), t=.01)
    lid(p, "n-roof-shade", "fan-section", "shade", 5.4, 1.21, (2.72, .2, .016), (2.67, -.1, .066), (2.61, -.4, .12), t=.01)
    lid(p, "n-roof-dark", "fan-section", "steel2", 5.45, 1.22, (2.73, -.22, .012), (2.7, -.36, .04), (2.69, -.44, .05), t=.01)
    s.ground(E_, "ground", ROOT, [(-.35, 0), (1.3, .03), (3.15, 0), (3.36, -.1), (1.5, -.2), (-.25, -.12)])
    s.ground(F_, "ground", ROOT, [(-.9, 0), (.1, .03), (1.15, 0), (1.32, -.1), (.3, -.2), (-.8, -.12)])
    s.ground(P_, "ground", ROOT, [(2.95, .3), (2.96, -.2), (2.94, -.68), (1.4, -.69), (.4, -.68), (.8, -.85), (2.2, -.9), (3.04, -.86), (3.16, -.66), (3.14, 0)])


def s500(p):
    s = p.s
    for i, (x, dx) in enumerate(((.23, .005), (.83, -.005), (1.48, .004), (2.58, -.005))):
        if i == 3: under(p, "bearer-3-paper", "bearers", (F_,), 7.9, (x, 0, 0, .075, .6, 4), (x, .1, 0, .075, .6, 4))
        block(p, f"bearer-{i}", "bearers", "wood2", (2, 8, 1), (x - .075, x + .075), (0, .1), (-.6, .6), (dx, 0), 4, views=ALL if i == 3 else EP, role="texture")
    block(p, "s-mast", "stacker", "stk2", (1, 4, 2), (1.64, 2.42), (0, 1.15), (.7, .9), (.008, .004), 5, role="texture")
    block(p, "s-fork-table", "stacker-forks", "stk2", (1.5, 4, 1.2), (1.715, 2.345), (.025, .1), (-.52, .7), (0, 0), 4, role="texture")
    block(p, "s-carriage", "stacker-forks", "stk2", (1.2, 4.2, 2.2), (1.715, 2.345), (.1, .65), (.62, .7), (.006, 0), 4, views=EP, role="texture")
    f = sway([(.51, .1, 0, .47, .5, 6), (.516, .45, .004, .474, .503, 6), (.508, .85, -.004, .468, .498, 6), (.51, 1.2, 0, .47, .5, 6)], 2)
    n = sway([(2.05, .1, 0, .77, .5, 6), (2.043, .45, -.004, .774, .503, 6), (2.054, .85, .004, .768, .498, 6), (2.05, 1.2, 0, .77, .5, 6)], 2)
    under(p, "f-paper", "filter-section", EP, 2.9, *f)
    body(p, "f-casing", "filter-section", "steel", (3, 1.5, 3), *f, views=EP)
    body(p, "f-casing", "filter-section", "steel", 1.5, (.51, .1, 0, .47, .5, 6), (.51, 1.2, 0, .47, .5, 6), views=(F_,), solid=False, role="texture")
    under(p, "n-paper", "fan-section", ALL, (2.9, 5.9, 2.9), *n)
    body(p, "n-casing", "fan-section", "steel", (3, 6, 3), *n)
    block(p, "fd-leaf", "filter-door", "shade", (6, 1.7, 5.3), (.14, .68), (.25, 1.15), (-.53, -.47), (.006, 0), 5, role="texture")
    block(p, "nd-leaf", "fan-door", "shade", (6, 7.1, 5.3), (1.68, 2.38), (.25, 1.15), (-.53, -.47), (-.006, 0), 5, role="texture")
    touch(p, "f-dark", "filter-section", "steel2", 5.4, (.84, .14, -.515, .13, .015, 2.5), (.88, .4, -.515, .09, .015, 2.5), (.93, .7, -.515, .035, .015, 2.5), views=(E_,))
    touch(p, "n-dark", "fan-section", "steel2", 5.4, (2.6, .14, -.515, .2, .015, 2.5), (2.66, .4, -.515, .14, .015, 2.5), (2.74, .75, -.515, .06, .015, 2.5), views=(E_,))
    drop(p, "n-wheel", "fan-section", "fan2", 6.3, (2.826, .7, 0), (.012, .25, .25), n=7, views=(F_,))
    touch(p, "n-end-dark", "fan-section", "steel2", 6.4, (2.83, .14, .3, .012, .19, 2.5), (2.83, .28, .38, .012, .11, 2.5), (2.83, .44, .46, .012, .03, 2.5), views=(F_,))
    lid(p, "f-roof-dark", "filter-section", "steel2", 5.4, 1.212, (.93, -.1, .02), (.89, -.3, .06), (.86, -.44, .08), t=.012)
    lid(p, "n-roof-dark", "fan-section", "steel2", 5.4, 1.212, (2.76, 0, .02), (2.7, -.24, .08), (2.66, -.44, .12), t=.012)
    s.ground(E_, "ground", ROOT, [(-.4, 0), (1.4, .05), (3.25, 0), (2.8, -.2), (.2, -.17)])
    s.ground(F_, "ground", ROOT, [(-.95, 0), (.1, .05), (1.25, 0), (.9, -.2), (-.6, -.17)])
    s.ground(P_, "ground", ROOT, [(3.0, .2), (3.0, -.7), (1.2, -.72), (1.8, -1.0), (3.3, -.95)])


SHEETS = [
    (50, s50,
     [("Two paper-white boxes of 0.9 and 1.5 m with a gap on four ochre timbers, painted wet: every panel and door an outlined paper wash with a pale neutral wash on its shadow half, a narrow neutral tint touch low on the right and a blue glaze at the hinge edge; the frame is a pale neutral band with dark corner pieces, base frames pale ultramarine; behind the leaves the zinc back, the grey bags and the blue impeller with motor and pedestal.",
       "Zwei papierweisse Kästen von 0,9 und 1,5 m mit Fuge auf vier ockerfarbenen Kanthölzern, nass gemalt: jedes Paneel und jede Tür eine umrissene Papierlavierung mit heller neutraler Lavierung auf der Schattenhälfte, schmalem Tupfer Neutraltinte unten rechts und blauer Lasur an der Bandkante; der Rahmen ist ein helles neutrales Band mit dunklen Eckstücken, die Grundrahmen helles Ultramarin; hinter den Flügeln die Zinkrückwand, die grauen Taschen und das blaue Laufrad mit Motor und Konsole."),
      ("Envelope 2.86 x 1.52 x 1.2 m. Frame members 50 mm, panels 50 mm, lever handles 25 mm, pencil 5 mm, fabric stubs 45 to 60 mm wide, bags 460 mm long instead of 500 mm so that they stay behind the door opening.",
       "Hülle 2,86 x 1,52 x 1,2 m. Rahmenprofile 50 mm, Paneele 50 mm, Hebelgriffe 25 mm, Bleistift 5 mm, Stoffstümpfe 45 bis 60 mm breit, Taschen 460 mm statt 500 mm lang, damit sie hinter der Türöffnung bleiben."),
      ("The six pockets of a bag are one grey wash with pencil seams; the impeller is one blue drum with four pencil blades, the motor one tube with three fins; flange and fabric stub are one ragged stroke; the stacker is painted in neutral tint without lines except chassis, cylinder and carriage bars.",
       "Die sechs Taschen eines Filters sind eine graue Lavierung mit Bleistiftnähten; das Laufrad ist eine blaue Trommel mit vier Bleistiftschaufeln, der Motor ein Rohr mit drei Rippen; Flansch und Stoffstumpf sind ein ausgefranster Strich; der Hochhubwagen ist ohne Linien in Neutraltinte gemalt, ausser Fahrgestell, Zylinder und Schlittenriegeln."),
      ("Mineral wool core, rubber mounts, base bolts, flange bolts, frame grooves, hinge pins, piston rod, castor yokes, rod head.",
       "Mineralwollkern, Gummipuffer, Grundrahmenschrauben, Flanschschrauben, Rahmennuten, Scharnierbolzen, Kolbenstange, Rollengabeln, Stangenkopf.")],
     [("Two hollow casings built from twelve frame members, roof, floor, back with zinc liner, side panels and end strips round the real openings, each door a slab on its bone with handles and hinges; inside the filter wall with four bags, the bulkhead, cone, impeller drum, motor and pedestal; the stacker with legs, mast, forks and carriage; every shade is a thin lens of its own swatch 3 to 6 mm proud.",
       "Zwei hohle Gehäuse aus zwölf Rahmenprofilen, Dach, Boden, Rückwand mit Zinkfutter, Seitenpaneelen und Streifen um die echten Öffnungen, jede Tür eine Scheibe an ihrem Knochen mit Griffen und Bändern; innen die Filterwand mit vier Taschen, Trennwand, Düse, Laufradtrommel, Motor und Konsole; der Hochhubwagen mit Radarmen, Mast, Gabel und Schlitten; jeder Schatten ist eine dünne Linse im eigenen Farbton, 3 bis 6 mm vorstehend."),
      ("As the 1:50 drawing; corner pieces are balls of 54 mm, pencil creases tubes of 5 mm.", "Wie die Zeichnung 1:50; Eckstücke sind Kugeln von 54 mm, Bleistiftknicke Röhren von 5 mm."),
      ("Bags are pillows, the impeller a plain drum without blades, the base frame four rails.", "Taschen sind Kissen, das Laufrad eine glatte Trommel ohne Schaufeln, der Grundrahmen vier Holme."),
      ("Ground wash, blade and fin strokes, buckles of the dent (paint on the paper).", "Bodenlavierung, Schaufel- und Rippenstriche, Beulen der Delle (Farbe auf dem Papier).")]),
    (100, s100,
     [("The two boxes with their frame as a pale neutral band round outlined panels and doors, one pale wash and one dark touch on each shadow half, the zinc base frames as blue strips; behind the leaves two rows of grey bags and the blue impeller drum with the motor; dent, plate ghost and cut cable stay.",
       "Die zwei Kästen mit ihrem Rahmen als hellem neutralem Band um umrissene Paneele und Türen, eine helle Lavierung und ein dunkler Tupfer auf jeder Schattenhälfte, die Zinkgrundrahmen als blaue Streifen; hinter den Flügeln zwei Reihen grauer Taschen und die blaue Laufradtrommel mit dem Motor; Delle, Schildschatten und gekapptes Kabel bleiben."),
      ("Envelope 2.86 x 1.52 x 1.2 m. Frame and panels are painted 60 mm (0.6 mm on paper), lever handles 34 mm, cable 30 mm, fabric stubs 52 to 68 mm, pencil 8 mm.",
       "Hülle 2,86 x 1,52 x 1,2 m. Rahmen und Paneele sind 60 mm gemalt (0,6 mm auf dem Papier), Hebelgriffe 34 mm, Kabel 30 mm, Stoffstümpfe 52 bis 68 mm, Bleistift 8 mm."),
      ("Each row of bags is one wash, both cells divided by one pencil stroke; handle base and lever are one stroke; the base frame is one block; shanks and carriage bars of the stacker are one plate; cone merged into the drum.",
       "Jede Taschenreihe ist eine Lavierung, beide Zellen trennt ein Bleistiftstrich; Griffsockel und Hebel sind ein Strich; der Grundrahmen ist ein Block; Gabelrücken und Schlittenriegel des Hochhubwagens sind eine Platte; die Düse geht in der Trommel auf."),
      ("Hinges, pressure gauge window, rivet holes, gasket remnants, fork scratches, blades, fins, terminal box, skids, pump, cylinder, castors, rollers, timber rings.",
       "Scharniere, Fenster des Druckmessers, Nietlöcher, Dichtungsreste, Gabelkratzer, Schaufeln, Rippen, Klemmenkasten, Kufen, Pumpe, Zylinder, Lenkrollen, Lastrollen, Jahrringe.")],
     [("Two hollow casings: base block, back with zinc liner, roof, side panels, four strips round each end opening, the frame of the operating side and the open end as members of 60 mm; doors as slabs on their bones with two lever strokes; bags in two rows, bulkhead, drum, motor, pedestal; the stacker of nine bodies.",
       "Zwei hohle Gehäuse: Grundblock, Rückwand mit Zinkfutter, Dach, Seitenpaneele, vier Streifen um jede Endöffnung, der Rahmen der Bedienseite und des offenen Endes als Profile von 60 mm; Türen als Scheiben an ihren Knochen mit zwei Hebelstrichen; Taschen in zwei Reihen, Trennwand, Trommel, Motor, Konsole; der Hochhubwagen aus neun Körpern."),
      ("As the 1:100 drawing; shades stand 6 to 11 mm proud.", "Wie die Zeichnung 1:100; die Schatten stehen 6 bis 11 mm vor."),
      ("No frame on the back and no floor panel: the base block is the floor.", "Kein Rahmen an der Rückseite und kein Bodenpaneel: der Grundblock ist der Boden."),
      ("Ground wash (paint on the paper).", "Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One paper wash per casing with the door leaf as second outline, a pale wash across the shadow half of each door and a dark touch on the last panel, ochre timbers, the base a blue strip; inside one grey block of bags and the dark blue drum; the dent is one crease with a touch.",
       "Eine Papierlavierung je Gehäuse mit dem Türflügel als zweitem Umriss, eine helle Lavierung über der Schattenhälfte jeder Tür und ein dunkler Tupfer auf dem letzten Paneel, ockerfarbene Kanthölzer, der Grundrahmen ein blauer Streifen; innen ein grauer Taschenblock und die dunkelblaue Trommel; die Delle ist ein Knick mit Tupfer."),
      ("Envelope 2.86 x 1.52 x 1.2 m. Walls are painted 60 mm, the base 150 mm high, handles 60 mm wide (0.3 mm on paper), stubs 60 to 80 mm, timbers 110 mm.",
       "Hülle 2,86 x 1,52 x 1,2 m. Wände sind 60 mm gemalt, der Grundrahmen 150 mm hoch, Griffe 60 mm breit (0,3 mm auf dem Papier), Stümpfe 60 bis 80 mm, Kanthölzer 110 mm."),
      ("No frame: panels and frame are the paper of the casing; four bags are one block; the stacker is seven dark strokes and a carriage plate.",
       "Kein Rahmen: Paneele und Rahmen sind das Papier des Gehäuses; vier Taschen sind ein Block; der Hochhubwagen besteht aus sieben dunklen Strichen und einer Schlittenplatte."),
      ("Frame, corner pieces, pressure gauge, plate ghost, cable, drawbar, every pencil line but the dent.",
       "Rahmen, Eckstücke, Druckmesser, Schildschatten, Kabel, Deichsel, jede Bleistiftlinie ausser der Delle.")],
     [("Two hollow casings of base, back with zinc liner, roof, intake wall, side panels and four strips round the discharge opening, the joint faces open; doors as slabs on their bones; bag block, bulkhead, drum, motor, pedestal; the stacker of eight bodies.",
       "Zwei hohle Gehäuse aus Grundrahmen, Rückwand mit Zinkfutter, Dach, Ansaugwand, Seitenpaneelen und vier Streifen um die Ausblasöffnung, die Trennflächen offen; Türen als Scheiben an ihren Knochen; Taschenblock, Trennwand, Trommel, Motor, Konsole; der Hochhubwagen aus acht Körpern."),
      ("As the 1:200 drawing; shades stand 10 to 20 mm proud.", "Wie die Zeichnung 1:200; die Schatten stehen 10 bis 20 mm vor."),
      ("The intake end is a closed wall behind the stub.", "Das Ansaugende ist eine geschlossene Wand hinter dem Stumpf."),
      ("Ground wash (paint on the paper).", "Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("Two pale boxes with a gap, each with one dark drop low on the right, the doors a pale neutral patch, four ochre dashes below, the blue wheel on the discharge end as the sign of the unit, the stacker a neutral blot behind.",
       "Zwei helle Kästen mit Fuge, jeder mit einem dunklen Tropfen unten rechts, die Türen ein heller neutraler Fleck, vier ockerfarbene Striche darunter, das blaue Rad am Ausblasende als Zeichen des Geräts, der Hochhubwagen ein neutraler Fleck dahinter."),
      ("Envelope 2.86 x 1.52 x 1.2 m. Timbers are painted 150 mm wide (0.3 mm on paper), the doors 60 mm thick, the stubs are part of the casings.",
       "Hülle 2,86 x 1,52 x 1,2 m. Kanthölzer sind 150 mm breit gemalt (0,3 mm auf dem Papier), die Türen 60 mm dick, die Stümpfe sind Teil der Gehäuse."),
      ("Each casing with base and stub is one wash; mast, chassis and drawbar are one blot; forks and legs one table.",
       "Jedes Gehäuse mit Grundrahmen und Stumpf ist eine Lavierung; Mast, Fahrgestell und Deichsel sind ein Fleck; Gabel und Radarme ein Tisch."),
      ("Interior, handles, isolator, every trace of use, every pencil line but the two contours.",
       "Inneres, Griffe, Reparaturschalter, jede Gebrauchsspur, jede Bleistiftlinie ausser den zwei Konturen.")],
     [("Seventeen bodies: four timbers, mast, fork table and carriage, two casing blocks, two door slabs on their bones, the wheel disc and five dark touches of their own.",
       "Siebzehn Körper: vier Kanthölzer, Mast, Gabeltisch und Schlitten, zwei Gehäuseblöcke, zwei Türscheiben an ihren Knochen, die Radscheibe und fünf eigene dunkle Tupfer."),
      ("As the 1:500 drawing; doors and touches stand 30 mm proud.", "Wie die Zeichnung 1:500; Türen und Tupfer stehen 30 mm vor."),
      ("Everything is solid.", "Alles ist massiv."),
      ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
