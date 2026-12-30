"""🔥️ Reclaimed cast-iron stove strapped on a Euro pallet in aquarell at 1:50, 1:100, 1:200 and 1:500: a pale neutral column of three drums with one dark touch down its right side, rust running from the belts, the doors two dark blots, the loose flue elbow an ultramarine hook, the straps a tent of sap-green brush lines over the warm hearth plate and the ochre pallet. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, stroke, blob, cut, lathe, turn
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT, V, PL, EL, HP = "🧱️components/reclaimed-cast-iron-stove", "yard", "stove", "pallet", "elbow", "hearth-plate"
CI, BK, SO, FC, SB, SP, ZN, SW, NW, PO, BO = "cast-iron-rusted", "cast-iron-blacked", "cast-iron-sooted", "furnace-cement", "sheet-steel-blued", "sheet-steel-plate", "steel-zinc", "spruce-weathered", "spruce-new", "polyester-webbing", "steel-bolt"
INK = {"iron": (CI, "neutral-tint-pale", .88), "iron2": (CI, "neutral-tint", .62), "core": (CI, "sepia", .5), "rust": (CI, "burnt-sienna", .62),
       "black": (BK, "neutral-tint", .66), "black2": (BK, "sepia", .5), "rub": (BK, "paper", .95), "soot": (SO, "neutral-tint", .66), "bore": (SO, "sepia", .5), "crust": (FC, "paper", .95),
       "blued": (SB, "ultramarine-pale", .9), "blued2": (SB, "ultramarine", .62), "heat": (SB, "burnt-sienna", .6), "mouth": (SB, "sepia", .5),
       "plate": (SP, "burnt-sienna-pale", .85), "plate2": (SP, "burnt-sienna", .6), "scorch": (SP, "neutral-tint", .6), "ember": (SP, "sepia", .5),
       "zinc": (ZN, "neutral-tint", .62), "lever": (ZN, "shadow-blue", .8), "bolt": (BO, "shadow-blue", .85),
       "wood": (SW, "yellow-ochre-pale", .9), "wood2": (SW, "yellow-ochre", .66), "new": (NW, "yellow-ochre", .5), "strap": (PO, "sap-green", .7)}
NOTES = text("Reclaimed cylindrical cast-iron stove strapped upright on its hearth plate on a Euro pallet, painted wet: three drums in pale neutral tint with bare light at the upper left and a neutral touch down the shadow side, sepia pooled at the foot, sienna rust under the belts, dark doors with rubbed bright edges, the loose blued flue elbow in ultramarine, two sap-green straps as a tent over it, the sheet-steel plate a warm sienna wash with its scorch, the pallet pale ochre.",
             "Gebrauchter zylindrischer Gusseisenofen, aufrecht auf seinem Ofenblech auf einer Europalette verzurrt, nass gemalt: drei Trommeln in hellem Neutralton mit blankem Licht oben links"
             " und einem neutralen Zug auf der Schattenseite, Sepia am Fuss gesammelt, Rost in Siena unter den Reifen, dunkle Türen mit blank geriebenen Kanten, der lose gebläute Rauchrohrbogen in Ultramarin,"
             " zwei saftgrüne Gurte als Zelt darüber, das Ofenblech eine warme Lavierung in Siena mit seinem Brandfleck, die Palette in hellem Ocker.")


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers them completely in every pose."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def under(p, *ids):
    """📄 One layer of paper under translucent washes, so that what lies behind them does not show through, also in the poses."""
    for view, shapes in p.s.views.items():
        for shape in list(shapes):
            if shape["id"] in ids: p.s._add(view, dict(shape, id=shape["id"] + "-paper", swatch="paper", tone=.95, role="texture", z=shape["z"] - .05))


def shell(p, id, bone, ink, *rings, role=None):
    """🧱 A soft body that only the model has: its views are drawn flat by hand instead."""
    drawn, p.s.views = p.s.views, {view: [] for view in ALL}
    p.cloud(id, bone, ink, 0, *rings)
    p.s.views = drawn
    if role: p.solids[-1]["role"] = role


def flat(p, view, id, bone, ink, z, points, role="texture", holes=()):
    """🖌️ A wash drawn flat in one view."""
    p.s.wash(view, id, bone, points, INK[ink][1], INK[ink][2], z, role=role, holes=holes)


def lens(p, id, ink, *rows):
    """🌘 A drag of the brush on a drum: a slim soft body off the stove axis, broad and proud of the casting where the brush is set down and sinking into it where it is lifted; rows (height, degrees from ahead to the left, offset, radius)."""
    shell(p, id, V, ink, *[(d * math.cos(math.radians(a)), y, d * math.sin(math.radians(a)), r, r) for y, a, d, r in rows], role="texture")


def bloom(p, id, ink, deg, y, r, size, role="texture"):
    """🌸 A small touch that lies on the round casting at radius `r`: size = half extents (out, up, along)."""
    a = math.radians(deg)
    material, swatch, tone = INK[ink]
    p.add(blob(id, V, material, swatch, p.local(V, (r * math.cos(a), y, r * math.sin(a))), size, role=role, tone=tone, q=turn("v", -deg)))


def door(p, id, ink, r0, r1, half, y0, y1, steps):
    """🚪 The curved plate of a door as a ring sector on the stove axis."""
    material, swatch, tone = INK[ink]
    angles = [math.radians(-half + 2 * half * k / steps) for k in range(steps + 1)]
    p.add(cut(id, V, material, swatch, [(r1 * math.sin(a), r1 * math.cos(a)) for a in angles] + [(r0 * math.sin(a), r0 * math.cos(a)) for a in reversed(angles)], "zx", y0 - .146, y1 - .146, role="texture", tone=tone))


def swept(outline, steps=5):
    """🪢 The outline of a glaze as the brush draws it: points on the curve through the placed points, corners marked `K` stay corners."""
    count, out = len(outline), []
    pull = lambda i, sign, length: (0.0, 0.0) if len(outline[i % count]) > 2 else tuple(sign * (outline[(i + 1) % count][k] - outline[(i - 1) % count][k]) / (math.dist(outline[(i + 1) % count][:2], outline[(i - 1) % count][:2]) or 1) * length / 3 for k in (0, 1))
    for i in range(count):
        a, b = outline[i][:2], outline[(i + 1) % count][:2]
        length = math.dist(a, b)
        c, d = pull(i, 1, length), pull(i + 1, -1, length)
        for step in range(steps):
            q = step / steps
            out.append(tuple(a[k] * (1 - q) ** 3 + 3 * (a[k] + c[k]) * q * (1 - q) ** 2 + 3 * (b[k] + d[k]) * q * q * (1 - q) + b[k] * q ** 3 for k in (0, 1)))
    return out


def sheet(p, id, bone, ink, outline, lo, hi):
    """💧 The model body of a second wash on a level face: the outline of the glaze in plan, a little proud."""
    o = p.s.bones[bone]["frame"]["o"]
    material, swatch, tone = INK[ink]
    p.add(cut(id, bone, material, swatch, [(z - o[2], x - o[0]) for x, z in swept(outline)], "zx", lo - o[1], hi - o[1], role="texture", tone=tone))


def pipe(p, id, bone, ink, axis, origin, a0, a1, outer, inner):
    """🛢️ An open pipe end with a real bore, from a0 to a1 along world x (0) or y (1)."""
    o = p.s.bones[bone]["frame"]["o"]
    material, swatch, tone = INK[ink]
    lo, hi = a0 - o[axis], a1 - o[axis]
    at = [origin[k] - o[k] for k in range(3)]
    at[axis] = 0.0
    p.add(lathe(id, bone, material, swatch, [[lo, outer], [hi, outer], [hi, inner], [lo, inner], [lo, outer]], [1, 0, 0] if axis == 0 else [0, 1, 0], at, role="body", tone=tone))


def bend(p, id, bone, ink, z, points, views=ALL, solid=True, role="body"):
    """↪️ One brush line of constant direction through world points (x, y, z, radius) with cut ends."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, [(*p.local(bone, q[:3]), q[3], q[3]) for q in points], swatch, material, tone, z, views=views, solid=solid, role=role, tips=False)


def leg(y):
    """📐 Distance of the outer face of a strap from the stove axis at height y."""
    return .6 - .39474 * (y - .144)


def strap(p, side, end, thick, half, z, orders, stops, heel, out=.003):
    """🎗️ One strap leg as two brush lines on their bones, the short end at the hook and the long run: it is painted thicker inwards only, so that the opened strap lies on the floor; stops = (height, sway). The body of the short end is cut square to the strap at the knee, its inner edge ending at the height `heel`, so that it stands on the floor when it hangs from the hook."""
    q = 1 if end == "front" else -1
    rows = [(q * (leg(y) + out - thick / 2 + sway), y, z, thick / 2, half, 6) for y, sway in stops]
    p.cloud(f"strap-{side}-{end}-end", f"strap-{side}-{end}", "strap", orders, rows[0], rows[1])
    p.solids.pop()
    shell(p, f"strap-{side}-{end}-end", f"strap-{side}-{end}", "strap", rows[0], (q * (leg(heel) + out - thick / 2), heel, z, thick / 2, half, 6), (q * (leg(.276) + out - .004), .276, z, .004, half, 6))
    p.cloud(f"strap-{side}-{end}-leg", f"strap-{side}-{end}-run", "strap", orders, *rows[1:])


def straps(p, thick, half, z, orders, stops, heel, out=.003):
    """⛺ The tent of the two straps; a leg hidden exactly behind its twin is left out of that view."""
    names = []
    for side, at in (("l", z), ("r", -z)):
        for end in ("front", "back"):
            strap(p, side, end, thick, half, at, orders, stops, heel, out)
            names += [f"strap-{side}-{end}-end", f"strap-{side}-{end}-leg"]
    pool(p, set(names))
    hide(p, E_, *[name for name in names if name.startswith("strap-l")])
    hide(p, F_, *[name for name in names if "-back-" in name])
    under(p, *names)


def s50(p):
    s = p.s
    print(s.ruler[str(s.scale)])
    s.ground(E_, "ground", ROOT, [(-.66, 0.0), (-.3, .008), (.2, 0.0), (.62, .006), (.72, -.02), (.1, -.03), (-.62, -.026)])
    s.ground(F_, "ground", ROOT, [(-.45, 0.0), (-.1, .008), (.3, 0.0), (.45, .006), (.52, -.02), (.1, -.03), (-.43, -.026)])
    s.ground(P_, "ground", ROOT, [(-.48, -.408), (.1, -.418), (.606, -.41), (.616, 0.0), (.61, .3), (.662, .1), (.676, -.43), (.55, -.475), (-.3, -.462)])

    for j, z, h in ((1, -.35, .05), (2, 0.0, .0725), (3, .35, .05)):
        p.cloud(f"bottom-board-{j}", PL, "wood2", (1, 1, 0), (0, 0.0, z, .6, h, 10), (.002, .011, z + .001, .6, h + .001, 10), (0, .022, z, .6, h, 10))
        for i, x in ((1, -.5275), (2, 0.0), (3, .5275)):
            p.cloud(f"block-{i}-{j}", PL, "wood", (2, 2, 0), (x, .022, z, .0725, h, 6), (x + .002, .06, z - .001, .0735, h + .001, 6), (x, .1, z, .0725, h, 6))
    for i, x in ((1, -.5275), (2, 0.0), (3, .5275)):
        p.cloud(f"stringer-{i}", PL, "wood2", (2.5, 3, 1), (x, .1, 0, .0725, .4, 10), (x + .001, .111, .002, .073, .4, 10), (x, .122, 0, .0725, .4, 10))
    for j, z, h, bow in ((1, -.3275, .0725, .002), (2, -.1637, .05, -.002), (3, 0.0, .0725, .001), (4, .1637, .05, .002), (5, .3275, .0725, -.002)):
        p.cloud(f"deck-board-{j}", PL, "new" if j == 2 else "wood", (3, 4, 2), (0, .122, z, .6, h, 12), (bow, .133, z + bow, .6, h, 12), (0, .144, z, .6, h, 12))
    pool(p, {"bottom-board-1", "bottom-board-2", "bottom-board-3", "stringer-1", "stringer-2", "stringer-3"})
    hide(p, E_, "bottom-board-2", "bottom-board-3", "deck-board-2", "deck-board-3", "deck-board-4", "deck-board-5", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (2, 3)])
    hide(p, F_, "stringer-1", "stringer-2", *[f"block-{i}-{j}" for i in (1, 2) for j in (1, 2, 3)])
    hide(p, P_, "bottom-board-1", "bottom-board-2", "bottom-board-3", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)])
    under(p, "deck-board-1", "deck-board-2", "deck-board-3", "deck-board-4", "deck-board-5", "block-3-1", "block-3-2", "block-3-3")
    for k, outline in enumerate(([(.594, -.394, K), (.595, -.262, K), (.53, -.27), (.47, -.32), (.3, -.352), (0.0, -.368), (-.35, -.38), (-.55, -.394, K), (0, -.397)],
                                 [(.594, -.068, K), (.595, .066, K), (.55, .058), (.52, .0), (.42, -.04), (.25, -.068, K)],
                                 [(.594, .26, K), (.595, .392, K), (.56, .38), (.54, .32), (.44, .286), (.2, .26, K)])):
        flat(p, P_, f"deck-shade-{k}", PL, "wood2", 2.1, outline)
        sheet(p, f"deck-shade-{k}", PL, "wood2", outline, .142, .1455)
    for k, (z, x0, x1) in enumerate(((-.3, -.52, .06), (.018, -.3, .2), (.165, -.5, -.02), (.34, -.4, .12))):
        s.pencil(P_, f"grain-{k}", PL, [(x0, z), ((x0 + x1) / 2, z + .005), (x1, z - .002)], 2.2)
        p.add(stroke(f"grain-{k}", PL, SW, "graphite", p.local(PL, (x0, .1445, z)), p.local(PL, (x1, .1445, z)), .0025, .0025, role="detail", tone=.35))
    for k, outline in enumerate(([(.532, .026), (.592, .024, K), (.594, .096, K), (.57, .09), (.556, .05)], [(.004, .026), (.066, .024, K), (.068, .096, K), (.046, .088), (.034, .05)], [(-.524, .026), (-.462, .024, K), (-.46, .096, K), (-.482, .09), (-.494, .052)])):
        flat(p, E_, f"block-shade-{k}", PL, "wood2", 2.1, outline)

    p.cloud("plate", HP, "plate", (3.5, 3.8, 3.5), (.05, .144, 0, .5, .4, 40), (.052, .15, .001, .5, .4, 40), (.05, .157, 0, .5, .4, 40))
    hide(p, P_, "plate")
    flat(p, P_, "plate", HP, "plate", 3.5, [(-.448, -.398, K), (-.45, -.1), (-.446, .2), (-.449, .398, K), (0.0, .4), (.3, .396), (.549, .399, K), (.55, .1), (.546, -.2), (.549, -.398, K), (.2, -.4), (-.15, -.396)], role="body")
    under(p, "plate")
    rim = [(.54, -.388, K), (.541, -.1), (.537, .24), (.525, .1), (.52, -.15), (.49, -.3), (.36, -.352), (.1, -.366), (-.2, -.388, K), (.2, -.391)]
    fan = [(.205, .05), (.235, .1), (.3, .102), (.345, .176), (.4, .19), (.392, .128), (.47, .096), (.5, .05), (.44, -.02), (.36, -.075), (.31, -.092), (.25, -.06), (.21, -.02)]
    ember = [(.24, .062), (.29, .085), (.345, .094), (.38, .072), (.36, .03), (.3, -.03), (.25, -.02)]
    for id, ink, z, outline, hi in (("plate-rim", "plate2", 3.6, rim, .16), ("scorch", "scorch", 3.7, fan, .1605), ("scorch-core", "ember", 3.8, ember, .163)):
        flat(p, P_, id, HP, ink, z, outline)
        sheet(p, id, HP, ink, outline, .1555, hi)
    s.pencil(P_, "plate-scratch", HP, [(-.36, .27), (-.31, .305), (-.24, .318)], 3.9)
    s.pencil(P_, "plate-dent", HP, [(-.4, -.26), (-.36, -.3), (-.3, -.31)], 3.9)

    for id, x, z in (("fl", .115, .115), ("fr", .116, -.115), ("bl", -.115, .115), ("br", -.114, -.115)):
        p.cloud(f"foot-{id}", V, "iron2", (4, 4, 0), (x * 1.04, .15, z * 1.04, .029, .029), (x * 1.03, .164, z * 1.03, .03, .03), (x, .185, z, .0195, .0195), (x, .206, z, .0205, .0205), (x * .97, .23, z * .97, .033, .033))
    pool(p, {"foot-fl", "foot-fr", "foot-bl", "foot-br"})
    p.cloud("skirt", V, "iron", (5.1, 5.1, 0), (0, .226, 0, .205, .205), (.002, .233, 0, .215, .215), (.001, .252, .001, .2155, .2155), (0, .263, 0, .198, .198))
    p.cloud("ash-shell", V, "iron", (5, 5, 0), (0, .258, 0, .19, .19), (.002, .32, .001, .1915, .1915), (0, .4, -.002, .189, .189), (0, .446, 0, .19, .19), (.001, .451, 0, .2005, .2005), (0, .472, 0, .2, .2), (0, .477, 0, .188, .188))
    p.cloud("fire-shell", V, "iron", (5, 5, 0), (0, .474, 0, .18, .18), (.002, .56, -.001, .1815, .1815), (-.0015, .7, .002, .1785, .1785), (.001, .84, -.001, .1812, .1812), (0, .948, 0, .18, .18))
    p.cloud("upper-shell", V, "iron", (5, 5, 0), (0, .944, 0, .18, .18), (0, .95, 0, .192, .192), (-.001, .972, 0, .1928, .1928), (0, .977, 0, .1805, .1805), (.002, 1.08, -.0015, .182, .182), (0, 1.176, 0, .18, .18), (0, 1.196, 0, .186, .186), (.001, 1.216, 0, .197, .197), (0, 1.232, 0, .207, .207), (0, 1.246, .001, .21, .21))
    hide(p, P_, "foot-fl", "foot-fr", "foot-bl", "foot-br", "skirt", "ash-shell", "fire-shell", "upper-shell")
    under(p, "skirt", "ash-shell", "fire-shell", "upper-shell")

    flat(p, E_, "ash-shade", V, "iron2", 5.2, [(.181, .27, K), (.184, .35), (.181, .441, K), (.13, .438), (.095, .41), (.108, .35), (.07, .3), (-.01, .268, K), (.09, .264)])
    flat(p, E_, "fire-shade", V, "iron2", 5.2, [(.171, .482, K), (.173, .6), (.169, .75), (.172, .938, K), (.128, .93), (.108, .85), (.118, .72), (.09, .6), (.082, .53), (.03, .484, K), (.1, .479)])
    flat(p, E_, "upper-shade", V, "iron2", 5.2, [(.172, .984, K), (.174, 1.08), (.172, 1.17), (.196, 1.228, K), (.14, 1.222), (.112, 1.16), (.12, 1.08), (.07, .985, K)])
    flat(p, E_, "fire-core", V, "core", 5.3, [(.17, .484, K), (.171, .6), (.166, .69), (.154, .62), (.143, .55), (.11, .484, K)])
    flat(p, E_, "ash-core", V, "core", 5.3, [(.18, .27, K), (.182, .345), (.166, .33), (.13, .271, K)])
    flat(p, E_, "skirt-shade", V, "iron2", 5.25, [(.205, .232, K), (.21, .25), (.198, .257), (.12, .248), (.0, .236), (.1, .23)])
    flat(p, E_, "belt-shadow", V, "iron2", 5.25, [(.172, .943, K), (.05, .944), (-.12, .942), (-.03, .934), (.09, .926), (.172, .918, K)])
    flat(p, E_, "rust-belt", V, "rust", 5.4, [(-.168, .938), (-.1, .943), (-.03, .934), (-.05, .912), (-.082, .9), (-.09, .83), (-.098, .72), (-.108, .69), (-.114, .74), (-.116, .84), (-.126, .89), (-.142, .87), (-.15, .85), (-.158, .89)])
    flat(p, E_, "rust-ash", V, "rust", 5.4, [(-.03, .442), (.03, .443), (.052, .43), (.03, .416), (-.012, .42)])
    flat(p, E_, "rust-cornice", V, "rust", 5.4, [(.0, 1.12), (.022, 1.142), (.05, 1.13), (.047, 1.1), (.03, 1.085), (.022, 1.05), (.01, 1.082)])
    flat(p, E_, "rust-foot", V, "rust", 5.45, [(-.184, .266), (-.18, .33), (-.165, .352), (-.148, .31), (-.11, .3), (-.06, .284), (-.01, .266), (-.09, .262)])
    s.pencil(E_, "seam", V, [(-.12, .73), (-.128, .66), (-.122, .57)], 5.6)
    s.pencil(E_, "cornice-line", V, [(-.17, 1.178), (-.06, 1.174), (.06, 1.177)], 5.6)
    lens(p, "ash-shade", "iron2", (.264, -56, .11, .078), (.29, -53, .105, .095), (.35, -47, .122, .077), (.41, -43, .135, .061), (.445, -41, .145, .04))
    lens(p, "fire-shade", "iron2", (.482, -56, .1, .077), (.51, -53, .095, .095), (.58, -47, .108, .082), (.7, -45, .118, .071), (.83, -41, .126, .063), (.91, -37, .137, .048), (.942, -35, .14, .035))
    lens(p, "upper-shade", "iron2", (.98, -54, .1, .077), (1.005, -50, .098, .092), (1.06, -43, .112, .078), (1.125, -39, .124, .064), (1.178, -34, .137, .04))
    lens(p, "fire-core", "core", (.483, -48, .13, .048), (.51, -46, .128, .066), (.57, -43, .14, .052), (.63, -41, .15, .03))
    lens(p, "ash-shade-front", "iron2", (.264, 60, .11, .078), (.29, 63, .108, .092), (.36, 70, .125, .074), (.41, 73, .137, .058), (.445, 75, .145, .04))
    lens(p, "fire-shade-front", "iron2", (.482, 56, .1, .077), (.51, 60, .098, .092), (.6, 67, .114, .076), (.72, 69, .121, .067), (.85, 73, .13, .058), (.94, 77, .14, .036))
    lens(p, "upper-shade-front", "iron2", (.98, 54, .1, .077), (1.005, 58, .1, .09), (1.07, 65, .114, .076), (1.13, 69, .126, .062), (1.178, 74, .137, .04))
    bloom(p, "rust-belt", "rust", -119, .921, .176, (.012, .026, .066))
    bloom(p, "rust-belt-run", "rust", -125, .82, .175, (.011, .125, .014))
    bloom(p, "rust-belt-drip", "rust", -146, .885, .175, (.011, .04, .013))
    bloom(p, "rust-ash", "rust", -87, .43, .186, (.012, .015, .04))
    bloom(p, "rust-chip", "rust", -81, 1.115, .177, (.012, .028, .026))
    bloom(p, "rust-chip-run", "rust", -84, 1.078, .177, (.011, .028, .012))
    bloom(p, "rust-foot", "rust", -120, .282, .186, (.012, .02, .075))
    bloom(p, "rust-foot-high", "rust", -152, .312, .186, (.012, .04, .03))
    bloom(p, "rust-front", "rust", 6, .912, .176, (.012, .028, .05))
    bloom(p, "rust-front-run", "rust", 10, .866, .175, (.011, .035, .013))
    bloom(p, "rust-front-high", "rust", -14, 1.16, .177, (.012, .024, .042))

    flat(p, F_, "ash-shade", V, "iron2", 5.2, [(.181, .27, K), (.184, .35), (.181, .441, K), (.14, .438), (.106, .4), (.112, .33), (.06, .268, K)])
    flat(p, F_, "fire-shade", V, "iron2", 5.2, [(.171, .482, K), (.173, .62), (.169, .76), (.172, .938, K), (.12, .932), (.086, .89), (.112, .84), (.11, .56), (.07, .52), (.02, .484, K), (.1, .479)])
    flat(p, F_, "upper-shade", V, "iron2", 5.2, [(.172, .984, K), (.174, 1.08), (.172, 1.17), (.196, 1.228, K), (.1, 1.222), (.062, 1.16), (.078, 1.08), (.05, 1.02), (.02, .985, K)])
    flat(p, F_, "skirt-shade", V, "iron2", 5.25, [(.205, .232, K), (.21, .25), (.198, .257), (.12, .248), (.0, .236), (.1, .23)])
    flat(p, F_, "rust-front", V, "rust", 5.4, [(-.03, .938), (.03, .942), (.062, .93), (.045, .905), (.036, .85), (.026, .836), (.02, .895), (-.01, .91)])
    flat(p, F_, "rust-front-high", V, "rust", 5.4, [(-.092, 1.17), (-.05, 1.182), (-.012, 1.172), (-.02, 1.14), (-.05, 1.128), (-.08, 1.142)])
    s.pencil(F_, "cornice-line", V, [(-.09, 1.176), (-.02, 1.173), (.05, 1.176)], 5.6)

    door(p, "fire-door", "black", .172, .2, 33, .566, .826, 12)
    door(p, "ash-door", "black", .182, .2085, 27, .296, .426, 10)
    flat(p, F_, "fire-door", V, "black", 6, [(-.103, .567, K), (-.105, .69), (-.102, .824, K), (-.02, .829), (.103, .825, K), (.105, .7), (.103, .566, K), (.01, .563)], role="body")
    flat(p, F_, "ash-door", V, "black", 6, [(-.09, .297, K), (-.092, .36), (-.089, .425, K), (0.0, .428), (.09, .425, K), (.091, .36), (.09, .296, K), (0.0, .294)], role="body")
    under(p, "fire-door", "ash-door")
    flat(p, E_, "fire-door", V, "black", 6, [(.165, .567, K), (.198, .566, K), (.201, .69), (.199, .826, K), (.166, .824, K), (.168, .7)])
    flat(p, E_, "ash-door", V, "black", 6, [(.184, .297, K), (.207, .296, K), (.209, .36), (.207, .426, K), (.185, .425, K)])
    flat(p, F_, "fire-door-core", V, "black2", 6.2, [(.098, .572, K), (.1, .68), (.096, .8), (.08, .73), (.066, .65), (.02, .6), (-.04, .573, K), (.03, .57)])
    flat(p, F_, "fire-door-rub", V, "rub", 6.3, [(-.099, .6), (-.1, .7), (-.098, .81), (-.082, .817), (-.03, .819), (-.04, .806), (-.08, .8), (-.084, .7), (-.088, .61)])
    flat(p, F_, "ash-door-core", V, "black2", 6.2, [(.086, .3, K), (.087, .4), (.072, .37), (.05, .32), (.01, .3, K)])
    flat(p, F_, "ash-door-rub", V, "rub", 6.3, [(-.086, .33), (-.086, .415), (-.03, .42), (-.032, .407), (-.071, .402), (-.073, .335)])
    s.pencil(F_, "door-panel", V, [(-.062, .61), (-.065, .7), (-.062, .782), (.0, .786), (.06, .782)], 6.4)
    lens(p, "fire-door-core", "black2", (.57, 8, .15, .048), (.59, 11, .138, .068), (.65, 17, .155, .051), (.73, 21, .168, .037), (.8, 24, .176, .02))
    lens(p, "ash-door-core", "black2", (.299, 5, .16, .046), (.315, 7, .15, .064), (.36, 12, .168, .046), (.41, 16, .182, .024))
    for id, r, deg, y0, y1 in (("fire-door-rub", .2, -30, .61, .81), ("ash-door-rub", .2085, -24.5, .33, .412)):
        c, q = r * math.cos(math.radians(deg)), r * math.sin(math.radians(deg))
        p.add(stroke(id, V, BK, "paper", p.local(V, (c, y0, q)), p.local(V, (c, y1, q)), .0065, .0075, role="texture", tone=.95))
    p.add(stroke("fire-door-rub-head", V, BK, "paper", p.local(V, (.177, .817, -.092)), p.local(V, (.197, .819, -.032)), .0065, .005, role="texture", tone=.95))
    for id, y0, y1 in (("hinge-1", .6, .642), ("hinge-2", .75, .792)):
        p.cloud(id, V, "black2", (6.1, 6.1, 0), (.156, y0, .108, .009, .009), (.157, (y0 + y1) / 2, .109, .0095, .0095), (.156, y1, .108, .009, .009))
    hide(p, E_, "hinge-1", "hinge-2")
    p.branch("fire-latch", V, "bolt", (6.6, 6.6, 0), (.176, .696, -.085, .0085), (.188, .697, -.091, .0085), (.2, .696, -.0965, .0135), (.21, .696, -.1, .012))
    p.branch("ash-latch", V, "black2", (6.6, 6.6, 0), (.19, .3635, -.073, .008), (.203, .364, -.077, .008), (.214, .3635, -.081, .0125), (.221, .3635, -.083, .011))
    p.branch("rosette", V, "iron", (5.9, 6.5, 0), (.2, .3635, 0, .036), (.212, .3635, 0, .037), (.216, .3635, 0, .03))
    p.branch("rosette-boss", V, "black2", (5.95, 6.6, 0), (.212, .3635, 0, .0125), (.224, .3635, 0, .0095))
    pool(p, {"hinge-1", "hinge-2", "fire-latch", "ash-latch", "rosette-boss"})
    hide(p, P_, "hinge-1", "hinge-2", "fire-latch", "ash-latch", "rosette", "rosette-boss")

    p.cloud("crust", V, "crust", (5.4, 5.4, 0), (-.11, 1.244, 0, .078, .076), (-.112, 1.254, .002, .0735, .073), (-.109, 1.264, 0, .063, .063))
    pipe(p, "collar", V, "soot", 1, (-.11, 0, 0), 1.25, 1.306, .0595, .0485)
    shell(p, "collar-bore", V, "bore", (-.11, 1.258, 0, .05, .05), (-.11, 1.269, 0, .05, .05), role="texture")
    for view, c in ((E_, -.11), (F_, 0.0)):
        flat(p, view, "collar", V, "soot", 5.3, [(c - .058, 1.256, K), (c - .06, 1.28), (c - .058, 1.305, K), (c, 1.3065), (c + .059, 1.304, K), (c + .06, 1.28), (c + .058, 1.256, K), (c, 1.254)], role="body")
        flat(p, view, "collar-core", V, "bore", 5.35, [(c + .054, 1.262, K), (c + .055, 1.301, K), (c + .036, 1.298), (c + .024, 1.262, K)])
    under(p, "collar", "crust")
    p.cloud("lid", V, "black", (5.6, 5.8, 0), (.07, 1.243, 0, .08, .08), (.071, 1.252, 0, .081, .081), (.07, 1.259, 0, .074, .074))
    p.cloud("knob", V, "black2", (5.7, 5.9, 7.6), (.07, 1.256, 0, .012, .012), (.07, 1.267, 0, .0095, .0095), (.071, 1.274, 0, .017, .017), (.07, 1.282, 0, .0165, .0165), (.07, 1.287, 0, .009, .009))
    pool(p, {"lid", "knob"})
    hide(p, P_, "crust", "lid")
    flat(p, P_, "top", V, "iron", 7, ring(0, 0, [.211, .213, .2095, .212, .2105, .213, .21, .2125, .211, .2095]), role="body")
    under(p, "top")
    flat(p, P_, "top-shade", V, "iron2", 7.1, [(.202, .05), (.204, -.03), (.176, -.105), (.11, -.172), (.02, -.203), (-.08, -.186), (0.0, -.172), (.08, -.134), (.13, -.09), (.163, -.03), (.186, .02)])
    sheet(p, "top-shade", V, "iron2", [(.202, .05), (.204, -.03), (.176, -.105), (.11, -.172), (.02, -.203), (-.08, -.186), (0.0, -.172), (.08, -.134), (.13, -.09), (.163, -.03), (.186, .02)], 1.24, 1.2505)
    flat(p, P_, "top-rust", V, "rust", 7.15, [(-.196, .02), (-.186, .07), (-.14, .098), (-.09, .09), (-.12, .072), (-.17, .04), (-.185, -.02)])
    flat(p, P_, "crust", V, "crust", 7.2, ring(-.11, 0, [.079, .074, .08, .073, .077, .072, .08, .075, .0785]), role="body")
    flat(p, P_, "collar", V, "soot", 7.3, ring(-.11, 0, [.06, .0585, .0605, .059, .06, .0585, .0605, .0595]))
    flat(p, P_, "bore", V, "bore", 7.4, ring(-.108, -.002, [.044, .046, .0445, .047, .0455, .044, .046, .045]))
    flat(p, P_, "lid", V, "black", 7.2, ring(.07, 0, [.081, .0795, .082, .08, .081, .0795, .0815, .08]), role="body")
    flat(p, P_, "lid-rub", V, "rub", 7.3, [(-.003, -.01), (.004, .036), (.03, .064), (.068, .074), (.062, .062), (.034, .05), (.018, .026), (.013, -.008)])
    flat(p, P_, "lid-core", V, "black2", 7.3, [(.143, .01), (.142, -.026), (.115, -.06), (.074, -.074), (.1, -.05), (.124, -.02)])
    shell(p, "lid-rub", V, "rub", (.052, 1.254, .02, .058, .056), (.054, 1.2615, .018, .048, .047), role="texture")
    shell(p, "lid-face", V, "black", (.074, 1.254, -.004, .062, .062), (.074, 1.2645, -.004, .053, .053), role="texture")

    arcs = [(.34 + .12 * math.cos(math.radians(a)), .246 + .12 * math.sin(math.radians(a))) for a in (0, 22, 45, 68, 90)]
    line = [(.46, .146), (.461, .2), *arcs, (.29, .3665), (.24, .366)]
    bend(p, "flue-elbow", EL, "blued", (7, 7, 5), [(x, y, 0, r) for (x, y), r in zip(line, (.062, .0615, .062, .0635, .062, .0635, .062, .0615, .062))], solid=False)
    under(p, "flue-elbow")
    bend(p, "elbow-bend", EL, "blued", 0, [(x, y, 0, r) for (x, y), r in zip([(.46, .18), *arcs, (.3, .366)], (.062, .062, .0635, .062, .0635, .062, .062))], views=())
    pipe(p, "elbow-socket", EL, "blued", 1, (.46, 0, 0), .146, .184, .0635, .053)
    pipe(p, "elbow-arm", EL, "blued", 0, (0, .366, 0), .24, .304, .062, .052)
    p.add(stroke("elbow-mouth", EL, SB, "sepia", p.local(EL, (.291, .366, 0)), p.local(EL, (.3, .366, 0)), .046, .046, role="texture", tone=.5))
    outer = [(.34 + .137 * math.cos(math.radians(a)), .246 + .137 * math.sin(math.radians(a))) for a in (2, 22, 45, 62)]
    bend(p, "elbow-shade", EL, "blued2", 0, [(x, y, -.018, r) for (x, y), r in zip([(.473, .16), (.477, .2), *outer], (.038, .046, .047, .046, .044, .034))], views=(), role="texture")
    bend(p, "elbow-shade-front", EL, "blued2", 0, [(x, y, .021, r) for (x, y), r in zip([(.472, .16), (.474, .2), (.473, .26), (.462, .31)], (.038, .045, .045, .034))], views=(), role="texture")
    bend(p, "elbow-heat", EL, "heat", 0, [(.268, .372, -.01, .04), (.283, .374, -.013, .0535), (.3, .373, -.012, .051), (.318, .37, -.008, .04)], views=(), role="texture")
    flat(p, E_, "elbow-shade", EL, "blued2", 7.1, [(.514, .152, K), (.516, .24), (.504, .315), (.47, .372), (.42, .408), (.444, .36), (.468, .31), (.478, .25), (.468, .2), (.44, .152, K)])
    flat(p, F_, "elbow-shade", EL, "blued2", 7.1, [(.054, .152, K), (.056, .25), (.055, .36), (.036, .408), (.032, .34), (.022, .25), (-.004, .152, K)])
    flat(p, P_, "elbow-shade", EL, "blued2", 5.1, [(.25, -.055, K), (.36, -.057), (.46, -.056), (.505, -.03), (.514, .01), (.488, -.008), (.44, -.028), (.34, -.03), (.25, -.04, K)])
    flat(p, E_, "elbow-heat", EL, "heat", 7.2, [(.262, .42), (.298, .422), (.325, .41), (.312, .38), (.318, .345), (.294, .33), (.282, .352), (.268, .376)])
    flat(p, P_, "elbow-heat", EL, "heat", 5.2, [(.26, .03), (.29, .05), (.32, .036), (.312, .0), (.32, -.03), (.29, -.04), (.27, -.01)])
    for k, a in enumerate((15, 45, 75)):
        c, q = math.cos(math.radians(a)), math.sin(math.radians(a))
        s.pencil(E_, f"elbow-seam-{k}", EL, [(.34 + .062 * c, .246 + .062 * q), (.342 + .12 * c, .248 + .12 * q), (.34 + .182 * c, .246 + .182 * q)], 7.3)

    straps(p, .016, .025, .13, (8, 8, 6), ((.144, 0), (.276, 0), (.5, -.002), (.8, .0015), (1.05, -.001), (1.248, 0)), .2705)
    tops = []
    for side, z in (("l", .13), ("r", -.13)):
        for end, q in (("front", 1), ("back", -1)):
            p.cloud(f"strap-{side}-{end}-top", f"strap-{side}-{end}-top", "strap", (8, 8, 7.6), (q * .0835, 1.242, z, .0835, .025, 8), (q * .0835, 1.248, z + .001, .0835, .025, 8), (q * .0835, 1.2535, z, .0835, .025, 8))
            p.solids.pop()
            shell(p, f"strap-{side}-{end}-top", f"strap-{side}-{end}-top", "strap", (q * .0835, 1.2405, z, .0835, .025, 8), (q * .0835, 1.2465, z + .001, .0835, .025, 8), (q * .0835, 1.252, z, .0835, .025, 8))
            p.cloud(f"hook-{side}-{end}", PL, "zinc", (8.2, 8.2, 6.2), (q * .601, .096, z, .0085, .025, 6), (q * .602, .12, z, .0085, .026, 6), (q * .601, .149, z, .0085, .025, 6))
            tops += [f"strap-{side}-{end}-top", f"hook-{side}-{end}"]
        p.cloud(f"ratchet-{side}", f"strap-{side}-ratchet", "zinc", (8.4, 8.5, 6.5), *[(leg(y) + .018, y, z, h, .03, 6) for y, h in ((.516, .015), (.545, .0175), (.6, .017), (.628, .014))])
        p.cloud(f"lever-{side}", f"strap-{side}-ratchet", "lever", (8.5, 8.6, 6.6), *[(leg(y) + .037, y, z - .002, .006, w, 5) for y, w in ((.548, .017), (.58, .02), (.618, .018))])
        tops += [f"ratchet-{side}", f"lever-{side}"]
    pool(p, set(tops))
    hide(p, E_, *[name for name in tops if name.startswith(("strap-l", "hook-l")) or name in ("ratchet-l", "lever-l")])
    hide(p, F_, "hook-l-back", "hook-r-back", "strap-l-back-top", "strap-r-back-top")
    under(p, "ratchet-l", "ratchet-r")


def s100(p):
    s = p.s
    print(s.ruler[str(s.scale)])
    s.ground(E_, "ground", ROOT, [(-.68, 0.0), (-.1, .012), (.6, 0.0), (.76, -.035), (.1, -.05), (-.64, -.04)])
    s.ground(F_, "ground", ROOT, [(-.46, 0.0), (0.0, .012), (.44, 0.0), (.54, -.035), (.05, -.05), (-.44, -.04)])
    s.ground(P_, "ground", ROOT, [(-.4, -.41), (.2, -.424), (.61, -.41), (.62, .15), (.68, -.05), (.69, -.44), (.5, -.5), (-.2, -.48)])
    for j, z, h in ((1, -.35, .05), (2, 0.0, .0725), (3, .35, .05)):
        p.cloud(f"runner-{j}", PL, "wood2", (1, 1, 0), (0, 0.0, z, .6, h, 8), (.003, .015, z, .6, h + .001, 8), (0, .03, z, .6, h, 8))
        for i, x in ((1, -.5275), (2, 0.0), (3, .5275)):
            p.cloud(f"block-{i}-{j}", PL, "wood2", (2, 2, 0), (x, .03, z, .0725, h, 5), (x - .003, .065, z + .002, .074, h + .001, 5), (x, .106, z, .0725, h, 5))
    for i, x in ((1, -.5275), (2, 0.0), (3, .5275)):
        p.cloud(f"stringer-{i}", PL, "wood2", (2.4, 2.5, 1), (x, .098, 0, .0725, .395, 8), (x + .002, .112, .003, .074, .395, 8), (x, .126, 0, .0725, .395, 8))
    for j, z, h, bow in ((1, -.3225, .0775, .003), (2, -.16, .054, -.003), (3, 0.0, .0775, .002), (4, .16, .054, -.002), (5, .3225, .0775, .003)):
        p.cloud(f"deck-board-{j}", PL, "wood", (3, 4, 2), (0, .112, z, .6, h, 10), (bow, .128, z + bow, .6, h, 10), (0, .144, z, .6, h, 10))
    pool(p, {"runner-1", "runner-2", "runner-3", "stringer-1", "stringer-2", "stringer-3", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)]})
    hide(p, E_, "runner-2", "runner-3", "stringer-1", "stringer-2", "stringer-3", "deck-board-2", "deck-board-3", "deck-board-4", "deck-board-5", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (2, 3)])
    hide(p, F_, "stringer-1", "stringer-2", *[f"block-{i}-{j}" for i in (1, 2) for j in (1, 2, 3)])
    hide(p, P_, "runner-1", "runner-2", "runner-3", *[f"block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)])
    under(p, "deck-board-1", "deck-board-2", "deck-board-3", "deck-board-4", "deck-board-5", "block-3-1", "block-3-2", "block-3-3")
    for k, outline in enumerate(([(.59, -.392, K), (.592, -.254, K), (.52, -.28), (.44, -.33), (.1, -.352), (-.3, -.366), (-.52, -.392, K)], [(.59, -.07, K), (.592, .07, K), (.54, .04), (.48, -.03), (.36, -.07, K)])):
        flat(p, P_, f"deck-shade-{k}", PL, "wood2", 2.1, outline)
        sheet(p, f"deck-shade-{k}", PL, "wood2", outline, .142, .149)

    p.cloud("plate", HP, "plate", (3.5, 3.8, 3.5), (.05, .144, 0, .5, .4, 32), (.053, .154, .002, .5, .4, 32), (.05, .164, 0, .5, .4, 32))
    hide(p, P_, "plate")
    flat(p, P_, "plate", HP, "plate", 3.5, [(-.447, -.397, K), (-.451, .05), (-.446, .398, K), (.1, .394), (.548, .399, K), (.544, .0), (.549, -.397, K), (.05, -.401)], role="body")
    under(p, "plate")
    rim = [(.535, -.38, K), (.531, .2), (.505, .0), (.49, -.24), (.36, -.33), (0.0, -.35), (-.25, -.38, K)]
    scorch = [(.21, .05), (.25, .115), (.34, .13), (.4, .195), (.44, .125), (.5, .07), (.42, -.04), (.3, -.095), (.22, -.04)]
    for id, ink, z, outline, hi in (("plate-rim", "plate2", 3.6, rim, .17), ("scorch", "scorch", 3.7, scorch, .172)):
        flat(p, P_, id, HP, ink, z, outline)
        sheet(p, id, HP, ink, outline, .162, hi)

    for id, x, z in (("fl", .115, .115), ("fr", .117, -.115), ("bl", -.115, .115), ("br", -.113, -.115)):
        p.cloud(f"foot-{id}", V, "iron2", (4, 4, 0), (x * 1.05, .15, z * 1.05, .031, .031), (x, .188, z, .022, .022), (x * .97, .235, z * .97, .034, .034))
    pool(p, {"foot-fl", "foot-fr", "foot-bl", "foot-br"})
    p.cloud("plinth", V, "iron", (5, 5, 0), (0, .226, 0, .211, .211), (.003, .243, 0, .217, .217), (0, .262, 0, .191, .191), (-.002, .35, .002, .193, .193), (0, .444, 0, .19, .19), (0, .452, 0, .203, .203), (.002, .478, 0, .202, .202))
    p.cloud("fire-shell", V, "iron", (5, 5, 0), (0, .476, 0, .18, .18), (.003, .62, -.002, .1825, .1825), (-.002, .8, .002, .178, .178), (0, .946, 0, .181, .181))
    p.cloud("upper-shell", V, "iron", (5, 5, 0), (0, .944, 0, .194, .194), (.002, .978, 0, .195, .195), (0, .986, 0, .18, .18), (.003, 1.08, -.002, .1825, .1825), (0, 1.178, 0, .181, .181), (-.001, 1.215, 0, .2, .2), (0, 1.232, 0, .211, .211), (0, 1.246, 0, .209, .209))
    hide(p, P_, "foot-fl", "foot-fr", "foot-bl", "foot-br", "plinth", "fire-shell", "upper-shell")
    under(p, "plinth", "fire-shell", "upper-shell")
    flat(p, E_, "plinth-shade", V, "iron2", 5.2, [(.18, .27, K), (.183, .36), (.178, .438, K), (.11, .425), (.088, .36), (.03, .27, K)])
    flat(p, E_, "fire-shade", V, "iron2", 5.2, [(.17, .49, K), (.174, .64), (.169, .932, K), (.115, .915), (.094, .78), (.108, .66), (.066, .56), (.01, .49, K)])
    flat(p, E_, "upper-shade", V, "iron2", 5.2, [(.17, .995, K), (.173, 1.09), (.196, 1.226, K), (.12, 1.21), (.094, 1.12), (.05, .995, K)])
    flat(p, E_, "fire-core", V, "core", 5.3, [(.169, .492, K), (.17, .68), (.143, .6), (.1, .492, K)])
    flat(p, E_, "rust-belt", V, "rust", 5.4, [(-.13, .935), (-.05, .938), (-.01, .915), (-.045, .88), (-.06, .78), (-.082, .87), (-.12, .895)])
    flat(p, E_, "rust-foot", V, "rust", 5.4, [(-.178, .27), (-.165, .32), (-.11, .315), (-.06, .272), (-.12, .264)])
    flat(p, F_, "plinth-shade", V, "iron2", 5.2, [(.18, .27, K), (.183, .36), (.178, .438, K), (.12, .43), (.104, .35), (.05, .27, K)])
    flat(p, F_, "fire-shade", V, "iron2", 5.2, [(.17, .49, K), (.174, .66), (.169, .932, K), (.09, .92), (.07, .86), (.11, .82), (.108, .55), (.03, .49, K)])
    flat(p, F_, "upper-shade", V, "iron2", 5.2, [(.17, .995, K), (.173, 1.09), (.196, 1.226, K), (.08, 1.21), (.048, 1.12), (.0, .995, K)])
    flat(p, F_, "rust-front", V, "rust", 5.4, [(-.045, .932), (.03, .938), (.055, .912), (.024, .885), (.01, .846), (-.006, .888)])
    lens(p, "plinth-shade", "iron2", (.268, -57, .108, .08), (.3, -53, .1, .106), (.37, -46, .12, .086), (.42, -42, .138, .064), (.444, -40, .146, .04))
    lens(p, "fire-shade", "iron2", (.486, -57, .096, .08), (.525, -53, .09, .105), (.62, -46, .108, .087), (.78, -43, .12, .074), (.9, -38, .136, .052), (.94, -36, .142, .034))
    lens(p, "upper-shade", "iron2", (.99, -55, .096, .08), (1.02, -50, .092, .102), (1.09, -42, .112, .083), (1.15, -37, .13, .06), (1.18, -34, .14, .036))
    lens(p, "fire-core", "core", (.488, -48, .13, .046), (.525, -45, .126, .074), (.6, -42, .142, .055), (.66, -40, .152, .024))
    lens(p, "plinth-shade-front", "iron2", (.268, 58, .108, .08), (.3, 62, .104, .102), (.38, 70, .124, .081), (.42, 73, .138, .062), (.444, 75, .146, .04))
    lens(p, "fire-shade-front", "iron2", (.486, 55, .096, .08), (.53, 60, .094, .101), (.68, 68, .114, .08), (.84, 73, .128, .063), (.94, 78, .142, .034))
    lens(p, "upper-shade-front", "iron2", (.99, 53, .096, .08), (1.025, 58, .096, .098), (1.1, 67, .116, .078), (1.18, 74, .14, .036))
    bloom(p, "rust-belt", "rust", -111, .905, .175, (.018, .032, .056))
    bloom(p, "rust-belt-run", "rust", -110, .84, .173, (.017, .066, .02))
    bloom(p, "rust-foot", "rust", -128, .292, .186, (.018, .028, .058))
    bloom(p, "rust-front", "rust", 2, .905, .175, (.018, .03, .048))
    door(p, "fire-door", "black", .168, .202, 33, .566, .826, 9)
    door(p, "ash-door", "black", .178, .21, 27, .296, .426, 7)
    flat(p, F_, "fire-door", V, "black", 6, [(-.105, .566, K), (-.107, .7), (-.104, .826, K), (0.0, .83), (.106, .825, K), (.108, .69), (.105, .565, K), (0.0, .562)], role="body")
    flat(p, F_, "ash-door", V, "black", 6, [(-.093, .296, K), (-.092, .426, K), (0.0, .43), (.093, .425, K), (.094, .295, K), (0.0, .293)])
    under(p, "fire-door", "ash-door")
    flat(p, E_, "fire-door", V, "black", 6, [(.168, .566, K), (.2, .565, K), (.203, .7), (.2, .827, K), (.169, .825, K)])
    flat(p, E_, "ash-door", V, "black", 6, [(.178, .296, K), (.208, .295, K), (.21, .426, K), (.179, .426, K)])
    flat(p, F_, "fire-door-core", V, "black2", 6.2, [(.099, .572, K), (.1, .78), (.07, .69), (.02, .61), (-.04, .572, K)])
    flat(p, F_, "fire-door-rub", V, "rub", 6.3, [(-.1, .62), (-.1, .815), (-.03, .82), (-.036, .797), (-.074, .788), (-.077, .63)])
    lens(p, "fire-door-core", "black2", (.57, 11, .15, .048), (.6, 15, .13, .083), (.68, 21, .152, .061), (.78, 26, .174, .024))
    c, q = .202 * math.cos(math.radians(29)), -.202 * math.sin(math.radians(29))
    p.add(stroke("fire-door-rub", V, BK, "paper", p.local(V, (c, .62, q)), p.local(V, (c, .81, q)), .011, .012, role="texture", tone=.95))
    p.branch("fire-latch", V, "bolt", (6.6, 6.6, 0), (.182, .696, -.086, .012), (.2, .697, -.095, .0165), (.213, .696, -.1, .0165))
    p.branch("ash-latch", V, "black2", (6.6, 6.6, 0), (.192, .3635, -.074, .011), (.21, .364, -.08, .014), (.22, .3635, -.083, .0135))
    pool(p, {"fire-latch", "ash-latch"})
    hide(p, P_, "fire-latch", "ash-latch")
    pipe(p, "collar", V, "soot", 1, (-.11, 0, 0), 1.24, 1.306, .061, .045)
    shell(p, "collar-bore", V, "bore", (-.11, 1.244, 0, .047, .047), (-.11, 1.26, 0, .047, .047), role="texture")
    for view, c in ((E_, -.11), (F_, 0.0)):
        flat(p, view, "collar", V, "soot", 4.9, [(c - .06, 1.242, K), (c - .061, 1.305, K), (c, 1.308), (c + .061, 1.304, K), (c + .06, 1.242, K)], role="body")
    under(p, "collar")
    p.cloud("knob", V, "black2", (5.7, 5.9, 7.6), (.07, 1.243, 0, .017, .017), (.071, 1.262, 0, .017, .017), (.07, 1.275, 0, .021, .021), (.07, 1.284, 0, .016, .016))
    pool(p, {"knob"})
    flat(p, P_, "top", V, "iron", 7, ring(0, 0, [.211, .214, .209, .213, .2095, .2135, .21, .2125]), role="body")
    under(p, "top")
    flat(p, P_, "top-shade", V, "iron2", 7.1, [(.198, .04), (.19, -.06), (.12, -.16), (0.0, -.198), (.05, -.15), (.12, -.09), (.155, -.02)])
    sheet(p, "top-shade", V, "iron2", [(.198, .04), (.19, -.06), (.12, -.16), (0.0, -.198), (.05, -.15), (.12, -.09), (.155, -.02)], 1.24, 1.254)
    flat(p, P_, "collar", V, "soot", 7.3, ring(-.11, 0, [.062, .06, .063, .0605, .062, .0595, .0625]))
    flat(p, P_, "bore", V, "bore", 7.4, ring(-.107, -.003, [.042, .045, .043, .046, .0435, .045]))

    arcs = [(.34 + .12 * math.cos(math.radians(a)), .246 + .12 * math.sin(math.radians(a))) for a in (0, 30, 60, 90)]
    bend(p, "flue-elbow", EL, "blued", (7, 7, 5), [(x, y, 0, r) for (x, y), r in zip([(.46, .146), *arcs, (.24, .366)], (.062, .063, .0615, .064, .062, .062))], solid=False)
    under(p, "flue-elbow")
    bend(p, "elbow-bend", EL, "blued", 0, [(x, y, 0, r) for (x, y), r in zip([(.46, .185), *arcs, (.305, .366)], (.062, .063, .0615, .064, .062, .062))], views=())
    pipe(p, "elbow-socket", EL, "blued", 1, (.46, 0, 0), .146, .19, .064, .046)
    pipe(p, "elbow-arm", EL, "blued", 0, (0, .366, 0), .24, .31, .0625, .046)
    p.add(stroke("elbow-mouth", EL, SB, "sepia", p.local(EL, (.288, .366, 0)), p.local(EL, (.305, .366, 0)), .04, .04, role="texture", tone=.5))
    bend(p, "elbow-shade", EL, "blued2", 0, [(.472, .165, -.02, .04), (.478, .22, -.02, .05), (.474, .29, -.02, .05), (.444, .345, -.018, .048), (.41, .372, -.014, .036)], views=(), role="texture")
    bend(p, "elbow-shade-front", EL, "blued2", 0, [(.47, .165, .024, .038), (.474, .22, .025, .049), (.47, .29, .022, .046), (.458, .325, .016, .036)], views=(), role="texture")
    flat(p, E_, "elbow-shade", EL, "blued2", 7.1, [(.513, .155, K), (.514, .26), (.485, .35), (.41, .41), (.445, .34), (.47, .26), (.44, .155, K)])
    flat(p, F_, "elbow-shade", EL, "blued2", 7.1, [(.053, .155, K), (.055, .34), (.03, .408), (.026, .3), (-.01, .155, K)])
    flat(p, P_, "elbow-shade", EL, "blued2", 5.1, [(.25, -.054, K), (.45, -.056), (.51, -.02), (.48, -.006), (.42, -.024), (.25, -.026, K)])
    s.pencil(E_, "elbow-seam", EL, [(.384, .29), (.427, .336), (.468, .374)], 7.3)

    straps(p, .028, .028, .13, (8, 8, 6), ((.144, 0), (.276, 0), (.6, -.003), (.95, .003), (1.248, 0)), .2665)
    tops = []
    for side, z in (("l", .13), ("r", -.13)):
        for end, q in (("front", 1), ("back", -1)):
            p.cloud(f"strap-{side}-{end}-top", f"strap-{side}-{end}-top", "strap", (8, 8, 7.6), (q * .0835, 1.238, z, .0835, .028, 8), (q * .0835, 1.248, z + .001, .0835, .028, 8), (q * .0835, 1.258, z, .0835, .028, 8))
            p.solids.pop()
            shell(p, f"strap-{side}-{end}-top", f"strap-{side}-{end}-top", "strap", (q * .0835, 1.232, z, .0835, .028, 8), (q * .0835, 1.242, z + .001, .0835, .028, 8), (q * .0835, 1.252, z, .0835, .028, 8))
            tops.append(f"strap-{side}-{end}-top")
        p.cloud(f"ratchet-{side}", f"strap-{side}-ratchet", "zinc", (8.4, 8.5, 6.5), *[(leg(y) + .02, y, z, h, w, 5) for y, h, w in ((.51, .016, .03), (.57, .02, .034), (.634, .016, .031))])
        tops.append(f"ratchet-{side}")
    pool(p, set(tops))
    hide(p, E_, "strap-l-front-top", "strap-l-back-top", "ratchet-l")
    hide(p, F_, "strap-l-back-top", "strap-r-back-top")
    under(p, "ratchet-l", "ratchet-r")


def s200(p):
    s = p.s
    print(s.ruler[str(s.scale)])
    s.ground(E_, "ground", ROOT, [(-.7, 0.0), (-.1, .02), (.6, 0.0), (.8, -.07), (.1, -.1), (-.65, -.08)])
    s.ground(F_, "ground", ROOT, [(-.48, 0.0), (0.0, .02), (.44, 0.0), (.58, -.07), (.05, -.1), (-.45, -.08)])
    s.ground(P_, "ground", ROOT, [(-.3, -.41), (.3, -.43), (.61, -.4), (.62, .1), (.71, -.1), (.73, -.46), (.5, -.54), (-.1, -.52)])
    for i, x in ((1, -.5275), (2, 0.0), (3, .5275)):
        for j, z, h in ((1, -.35, .05), (2, 0.0, .0725), (3, .35, .05)):
            p.cloud(f"foot-block-{i}-{j}", PL, "wood2", (1, 1, 0), (x, 0.0, z, .0725, h, 5), (x + .004, .05, z, .075, h + .002, 5), (x, .104, z, .0725, h, 5))
    p.cloud("deck", PL, "wood", (3, 4, 2), (0, .092, 0, .6, .4, 10), (.004, .118, .003, .6, .4, 10), (0, .144, 0, .6, .4, 10))
    pool(p, {f"foot-block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)})
    hide(p, E_, *[f"foot-block-{i}-{j}" for i in (1, 2, 3) for j in (2, 3)])
    hide(p, F_, *[f"foot-block-{i}-{j}" for i in (1, 2) for j in (1, 2, 3)])
    hide(p, P_, "deck", *[f"foot-block-{i}-{j}" for i in (1, 2, 3) for j in (1, 2, 3)])
    flat(p, P_, "deck", PL, "wood", 2, [(-.598, -.397, K), (-.602, 0.0), (-.597, .398, K), (0.0, .395), (.599, .398, K), (.602, .0), (.597, -.398, K), (0.0, -.402)], role="body")
    under(p, "deck", "foot-block-3-1", "foot-block-3-2", "foot-block-3-3")
    shade = [(.58, -.38, K), (.582, .1), (.5, -.2), (.2, -.32), (-.35, -.38, K)]
    flat(p, P_, "deck-shade", PL, "wood2", 2.1, shade)
    sheet(p, "deck-shade", PL, "wood2", shade, .14, .15)

    p.cloud("plate", HP, "plate", (3.5, 4.2, 3.5), (.05, .144, 0, .5, .398, 10), (.055, .16, .003, .5, .398, 10), (.05, .176, 0, .5, .398, 10))
    hide(p, P_, "plate")
    flat(p, P_, "plate", HP, "plate", 3.5, [(-.445, -.39, K), (-.452, .0), (-.446, .394, K), (.1, .388), (.546, .396, K), (.55, .0), (.545, -.39, K), (.05, -.396)])
    under(p, "plate")
    scorch = [(.2, .05), (.26, .13), (.38, .2), (.5, .12), (.44, -.05), (.28, -.1)]
    flat(p, P_, "scorch", HP, "plate2", 3.6, scorch)
    sheet(p, "scorch", HP, "plate2", scorch, .172, .19)

    for id, x, z in (("fl", .12, .12), ("fr", .122, -.12), ("bl", -.12, .12), ("br", -.118, -.12)):
        p.cloud(f"foot-{id}", V, "iron2", (4, 4.3, 0), (x, .152, z, .033, .033), (x * .98, .19, z * .98, .03, .03), (x * .96, .24, z * .96, .036, .036))
    pool(p, {"foot-fl", "foot-fr", "foot-bl", "foot-br"})
    p.cloud("stove", V, "iron", (5, 5, 0), (0, .226, 0, .212, .212), (.004, .256, 0, .215, .215), (0, .272, 0, .191, .191), (-.003, .37, .003, .194, .194), (0, .448, 0, .202, .202), (0, .478, 0, .2, .2), (.004, .5, 0, .18, .18), (.003, .7, -.004, .183, .183), (-.003, .92, .003, .179, .179), (0, .945, 0, .195, .195), (0, .978, 0, .194, .194), (.003, 1.0, 0, .181, .181), (0, 1.17, .003, .183, .183), (0, 1.212, 0, .209, .209), (0, 1.246, 0, .21, .21))
    pipe(p, "collar", V, "soot", 1, (-.11, 0, 0), 1.235, 1.306, .066, .038)
    shell(p, "collar-bore", V, "bore", (-.11, 1.236, 0, .042, .042), (-.11, 1.262, 0, .042, .042), role="texture")
    for view, c in ((E_, -.11), (F_, 0.0)): flat(p, view, "collar", V, "soot", 4.9, [(c - .065, 1.236, K), (c - .066, 1.304, K), (c, 1.308), (c + .066, 1.303, K), (c + .065, 1.236, K)])
    hide(p, P_, "foot-fl", "foot-fr", "foot-bl", "foot-br", "stove")
    flat(p, P_, "top", V, "iron", 7, ring(0, 0, [.212, .208, .215, .209, .213, .208, .214]), role="body")
    flat(p, P_, "top-shade", V, "iron2", 7.1, [(.195, .03), (.17, -.09), (.05, -.19), (-.05, -.185), (.06, -.12), (.13, -.03)])
    sheet(p, "top-shade", V, "iron2", [(.195, .03), (.17, -.09), (.05, -.19), (-.05, -.185), (.06, -.12), (.13, -.03)], 1.24, 1.268)
    flat(p, P_, "collar", V, "bore", 7.3, ring(-.105, 0, [.064, .068, .062, .067, .063, .066]))
    under(p, "stove", "top", "collar")
    flat(p, E_, "shade", V, "iron2", 5.2, [(.184, .27, K), (.178, .47), (.165, .52), (.17, .92), (.18, 1.16), (.196, 1.225, K), (.09, 1.2), (.062, 1.04), (.09, .86), (.05, .66), (.074, .5), (-.03, .27, K)])
    flat(p, E_, "rust", V, "rust", 5.3, [(-.15, .93), (-.03, .93), (-.01, .88), (-.055, .82), (-.08, .72), (-.11, .85)])
    flat(p, F_, "shade", V, "iron2", 5.2, [(.184, .27, K), (.178, .47), (.165, .52), (.17, .92), (.18, 1.16), (.196, 1.225, K), (.07, 1.2), (.03, 1.06), (.07, .9), (.1, .8), (.1, .5), (.0, .27, K)])
    lens(p, "shade-low", "iron2", (.272, -56, .1, .088), (.31, -52, .09, .122), (.4, -44, .118, .094), (.45, -40, .14, .056))
    lens(p, "shade-mid", "iron2", (.5, -56, .09, .086), (.55, -52, .08, .122), (.7, -45, .104, .098), (.86, -41, .122, .076), (.95, -37, .146, .036))
    lens(p, "shade-high", "iron2", (1.0, -54, .09, .088), (1.04, -49, .084, .118), (1.12, -41, .112, .088), (1.18, -36, .138, .044))
    lens(p, "shade-mid-front", "iron2", (.5, 54, .09, .086), (.56, 60, .084, .117), (.74, 69, .11, .091), (.95, 77, .146, .036))
    lens(p, "shade-high-front", "iron2", (1.0, 53, .09, .088), (1.045, 58, .088, .113), (1.18, 72, .138, .044))
    bloom(p, "rust", "rust", -110, .885, .172, (.028, .05, .06))
    bloom(p, "rust-run", "rust", -108, .81, .17, (.026, .08, .03))
    door(p, "fire-door", "black", .15, .205, 33, .566, .826, 6)
    door(p, "ash-door", "black", .16, .213, 28, .296, .42, 5)
    flat(p, F_, "fire-door", V, "black", 6, [(-.107, .562, K), (-.112, .7), (-.106, .828, K), (0.0, .834), (.108, .827, K), (.112, .69), (.107, .561, K), (0.0, .556)])
    flat(p, F_, "ash-door", V, "black", 6, [(-.098, .294, K), (-.097, .422, K), (.0, .427), (.098, .421, K), (.099, .293, K)])
    under(p, "fire-door", "ash-door")

    bend(p, "flue-elbow", EL, "blued", (7, 7, 5), [(.46, .15, 0, .063), (.462, .24, 0, .064), (.428, .33, 0, .066), (.34, .367, 0, .064), (.24, .366, 0, .063)], solid=False)
    under(p, "flue-elbow")
    bend(p, "elbow-bend", EL, "blued", 0, [(.46, .15, 0, .063), (.462, .24, 0, .064), (.428, .33, 0, .066), (.36, .364, 0, .064), (.3, .367, 0, .063)], views=())
    pipe(p, "elbow-arm", EL, "blued", 0, (0, .366, 0), .24, .325, .064, .038)
    p.add(stroke("elbow-mouth", EL, SB, "sepia", p.local(EL, (.29, .366, 0)), p.local(EL, (.32, .366, 0)), .034, .034, role="texture", tone=.5))
    bend(p, "elbow-shade", EL, "blued2", 0, [(.476, .18, -.018, .038), (.484, .24, -.018, .052), (.466, .31, -.018, .053), (.42, .36, -.014, .038)], views=(), role="texture")
    flat(p, E_, "elbow-shade", EL, "blued2", 7.1, [(.514, .17, K), (.512, .29), (.44, .395), (.4, .4), (.455, .3), (.445, .17, K)])
    flat(p, F_, "elbow-shade", EL, "blued2", 7.1, [(.054, .17, K), (.056, .35), (.02, .41), (.014, .28), (-.01, .17, K)])
    flat(p, P_, "elbow-shade", EL, "blued2", 5.1, [(.26, -.055, K), (.46, -.056), (.512, -.01), (.46, .004), (.4, -.015), (.26, -.01, K)])

    straps(p, .046, .03, .135, (8, 8, 6), ((.144, 0), (.276, 0), (.7, -.005), (1.246, 0)), .26)


def s500(p):
    s = p.s
    print(s.ruler[str(s.scale)])
    s.ground(E_, "ground", ROOT, [(-.75, 0.0), (0.0, .03), (.75, -.02), (.9, -.15), (-.5, -.19)])
    s.ground(F_, "ground", ROOT, [(-.5, 0.0), (0.0, .03), (.5, -.02), (.7, -.15), (-.35, -.19)])
    s.ground(P_, "ground", ROOT, [(-.2, -.4), (.62, -.38), (.64, .1), (.82, -.2), (.76, -.58), (.1, -.59)])
    p.cloud("pallet", PL, "wood", (1, 4.5, 1), (0, 0.0, 0, .59, .39, 8), (.008, .07, .004, .6, .4, 8), (0, .144, 0, .59, .39, 8))
    p.cloud("plate", HP, "plate", (3, 4, 3), (.05, .144, 0, .49, .385, 8), (.056, .18, .004, .5, .395, 8), (.05, .219, 0, .485, .38, 8))
    pool(p, {"pallet", "plate"})
    under(p, "pallet", "plate")
    p.cloud("stove", V, "iron", (5, 5, 7), (0, .2, 0, .205, .205), (.006, .3, 0, .213, .213), (0, .48, .004, .19, .19), (-.006, .74, -.005, .184, .184), (.004, 1.08, .003, .188, .188), (0, 1.18, 0, .212, .212), (0, 1.25, 0, .206, .206))
    under(p, "stove")
    p.cloud("collar", V, "soot", (4.9, 4.9, 7.3), (-.11, 1.235, 0, .073, .073), (-.107, 1.28, 0, .075, .075), (-.11, 1.312, 0, .068, .068))
    pool(p, {"collar"})
    flat(p, E_, "drop", V, "iron2", 5.2, [(.18, .25, K), (.16, .6), (.17, 1.1), (.09, 1.17), (.03, .8), (.05, .5), (-.05, .25, K)])
    flat(p, F_, "drop", V, "black", 6, [(-.1, .57), (-.095, .81), (.02, .84), (.115, .8), (.11, .56), (.0, .53)])
    flat(p, P_, "drop", V, "iron2", 7.1, [(.19, .04), (.15, -.12), (.0, -.195), (.03, -.09), (.1, .0)])
    sheet(p, "top-shade", V, "iron2", [(.19, .04), (.15, -.12), (.0, -.195), (.03, -.09), (.1, .0)], 1.24, 1.285)
    lens(p, "drop", "iron2", (.222, -52, .09, .11), (.3, -50, .105, .148), (.55, -45, .12, .106), (.86, -39, .134, .084), (1.08, -34, .15, .046), (1.17, -32, .15, .028))
    door(p, "fire-door", "black", .1, .222, 32, .55, .82, 4)
    p.cloud("elbow-foot", EL, "blued2", (7, 7, 5), (.455, .2, 0, .072, .072), (.462, .29, 0, .076, .076), (.45, .4, 0, .078, .074), (.445, .43, 0, .058, .06))
    bend(p, "elbow-arm", EL, "blued2", (6.9, 6.9, 4.9), [(.24, .358, 0, .07), (.33, .362, 0, .073), (.44, .358, 0, .07)])
    pool(p, {"elbow-foot", "elbow-arm"})
    straps(p, .09, .042, .158, (8, 8, 6), ((.144, 0), (.276, 0), (.7, -.006), (1.246, 0)), .245, out=.0)


SHEETS = [
    (50, s50,
     [("Three pale drums with bare light on the left, a swayed neutral touch down the right of each and sepia pooled at the foot; under the belts the rust runs down in sienna, the doors stand dark with rubbed bright edges, the elbow is an ultramarine hook with a sienna heat bloom and the straps a green tent.", "Drei helle Trommeln mit blankem Licht links, je einem geschwungenen neutralen Zug rechts und Sepia am Fuss; unter den Reifen läuft der Rost in Siena herab, die Türen stehen dunkel mit blank geriebenen Kanten, der Bogen ist ein Haken in Ultramarin mit einer Anlassblüte in Siena, die Gurte sind ein grünes Zelt."),
      ("Straps painted 16 mm thick instead of 2 mm, thickened inwards only; hearth plate 13 mm instead of 2 mm; door edges and latches a few millimetres stronger; everything else in true size.", "Gurte 16 mm dick statt 2 mm gemalt, nur nach innen verstärkt; Ofenblech 13 mm statt 2 mm; Türkanten und Riegel wenige Millimeter kräftiger; alles andere in wahrer Grösse."),
      ("Belts, cornice and top plate are part of the contour of their drum; the pits of the rust are six blooms with runs; the seams of the elbow are three pencil strokes.", "Reifen, Gesims und Deckplatte gehören zum Umriss ihrer Trommel; die Rostnarben sind sechs Blüten mit Läufen; die Nähte des Bogens sind drei Bleistiftstriche."),
      ("Hinge of the ash door, claw shape of the hooks, webbing pattern, far straps where the near ones cover them.", "Scharnier der Aschentür, Krallenform der Haken, Gewebemuster, ferne Gurte, wo die nahen sie verdecken.")],
     [("Turned soft drums on four paw feet with a crescent of the second pigment proud on the shadow side, seen from the right and from ahead; collar and elbow are open pipes with a dark bore, the pallet is built of boards and blocks.", "Gedrehte weiche Trommeln auf vier Pfotenfüssen mit einer vorstehenden Sichel des zweiten Pigments auf der Schattenseite, von rechts und von vorn gesehen; Stutzen und Bogen sind offene Rohre mit dunkler Bohrung, die Palette ist aus Brettern und Klötzen gebaut."),
      ("Second touches 8 to 12 mm proud, rust blooms 10 mm, scorch 3 to 6 mm; straps 16 mm, plate 13 mm.", "Zweite Lavierungen 8 bis 12 mm vorstehend, Rostblüten 10 mm, Brandfleck 3 bis 6 mm; Gurte 16 mm, Blech 13 mm."),
      ("The body of the stove is closed: lining, grate and ash pan are not modelled; blooms are lenses that follow the drum.", "Der Ofenkörper ist geschlossen: Ausmauerung, Rost und Aschenlade sind nicht modelliert; Blüten sind Linsen, die der Trommel folgen."),
      ("Ground wash, elbow seams, plate scratches, shade on the pallet blocks (paint on the paper).", "Bodenlavierung, Nähte des Bogens, Kratzer im Blech, Schatten an den Palettenklötzen (Farbe auf dem Papier).")]),
    (100, s100,
     [("Plinth, fire chamber and upper body are one wash each with one broad touch on the right, one sepia corner, one rust run under the belt and one bloom at the foot; dark fire door with one rubbed corner and the bright bolt, blue elbow, green tent.", "Sockel, Feuerraum und Oberteil sind je eine Lavierung mit einem breiten Zug rechts, einer Sepiaecke, einem Rostlauf unter dem Reifen und einer Blüte am Fuss; dunkle Feuertür mit einer blank geriebenen Ecke und dem hellen Riegel, blauer Bogen, grünes Zelt."),
      ("Straps 28 mm thick and 56 mm wide, hearth plate 20 mm, doors 22 mm proud, latches and knob about 33 to 42 mm thick.", "Gurte 28 mm dick und 56 mm breit, Ofenblech 20 mm, Türen 22 mm vorstehend, Riegel und Knopf etwa 33 bis 42 mm dick."),
      ("Skirt and ash pit are one plinth, the elbow has one seam, the scorch is one cloud, deck boards are drawn closer together.", "Sockelring und Aschenraum sind ein Sockel, der Bogen hat eine Naht, der Brandfleck ist eine Wolke, die Deckbretter liegen enger."),
      ("Lid, cement crust, hinges, rosette, hooks, replaced board, heat bloom, grain.", "Deckel, Kittkruste, Scharniere, Rosette, Haken, ersetztes Brett, Anlassblüte, Maserung.")],
     [("Three turned drums with crescents of the second pigment, open collar and elbow, curved doors, five deck boards on blocks and runners.", "Drei gedrehte Trommeln mit Sicheln des zweiten Pigments, offener Stutzen und Bogen, gewölbte Türen, fünf Deckbretter auf Klötzen und Kufen."),
      ("Second touches 13 to 22 mm proud, rust 17 mm, pipe walls 16 mm.", "Zweite Lavierungen 13 bis 22 mm vorstehend, Rost 17 mm, Rohrwände 16 mm."),
      ("Feet are three rings each, the ratchets one block each, the scorch one raised cloud.", "Füsse aus je drei Ringen, Ratschen je ein Block, der Brandfleck eine erhabene Wolke."),
      ("Ground wash and elbow seam (paint on the paper), ratchet levers.", "Bodenlavierung und Naht des Bogens (Farbe auf dem Papier), Ratschenhebel.")]),
    (200, s200,
     [("The stove is one wash from skirt to cornice with one long swaying touch and one rust run; two dark door blots in front, a blue hook for the elbow, four green lines for the straps, the plate a warm wash on the ochre deck.", "Der Ofen ist eine Lavierung vom Sockelring bis zum Gesims mit einem langen geschwungenen Zug und einem Rostlauf; vorn zwei dunkle Türflecken, ein blauer Haken für den Bogen, vier grüne Linien für die Gurte, das Blech eine warme Lavierung auf dem ockerfarbenen Deck."),
      ("Straps 46 mm thick and 60 mm wide, plate 32 mm, deck 52 mm, feet 60 to 72 mm, collar 132 mm.", "Gurte 46 mm dick und 60 mm breit, Blech 32 mm, Deck 52 mm, Füsse 60 bis 72 mm, Stutzen 132 mm."),
      ("Three drums merge into one contour that keeps skirt, two belts and cornice; the deck is one board.", "Drei Trommeln gehen in einem Umriss auf, der Sockelring, zwei Reifen und Gesims behält; das Deck ist ein Brett."),
      ("Latches, knob, ratchets, straps over the top plate, rubbed edges, pencil details.", "Riegel, Knopf, Ratschen, Gurte über der Deckplatte, geriebene Kanten, Bleistiftdetails.")],
     [("One turned column with crescents of the second pigment per drum, collar and elbow arm open, the deck on nine feet.", "Eine gedrehte Säule mit je Trommel einer Sichel des zweiten Pigments, Stutzen und Bogenarm offen, das Deck auf neun Klötzen."),
      ("Second touches 15 to 25 mm proud, rust 26 mm, scorch 14 mm; pipe walls 26 to 28 mm.", "Zweite Lavierungen 15 bis 25 mm vorstehend, Rost 26 mm, Brandfleck 14 mm; Rohrwände 26 bis 28 mm."),
      ("Doors are plain curved plates, the elbow is one bent line.", "Türen sind schlichte gewölbte Platten, der Bogen ist eine gebogene Linie."),
      ("Ground wash (paint on the paper), socket bore under the elbow.", "Bodenlavierung (Farbe auf dem Papier), Muffenbohrung unter dem Bogen.")]),
    (500, s500,
     [("A pale blot of a column with one dark drop, tied down by green lines on an ochre dash; in front the drop is the fire door.", "Ein heller Säulenfleck mit einem dunklen Tropfen, von grünen Linien auf einem ockerfarbenen Strich gehalten; vorn ist der Tropfen die Feuertür."),
      ("Straps 90 mm thick and 84 mm wide and set 28 mm further out, plate 75 mm, elbow 150 mm, collar 150 mm.", "Gurte 90 mm dick und 84 mm breit und 28 mm weiter aussen, Blech 75 mm, Bogen 150 mm, Stutzen 150 mm."),
      ("Feet, skirt and drums are one contour with a drawn-in waist; pallet and plate are two bare strokes; only the stove carries the pencil.", "Füsse, Sockelring und Trommeln sind ein Umriss mit eingezogener Taille; Palette und Blech sind zwei Striche ohne Linie; nur der Ofen trägt den Bleistift."),
      ("Ash door, belts, rust, scorch, blocks of the pallet, every pencil detail.", "Aschentür, Reifen, Rost, Brandfleck, Klötze der Palette, jedes Bleistiftdetail.")],
     [("One turned column with a long crescent of the second pigment, the elbow two blue strokes, four strap bars, plate and pallet as soft slabs.", "Eine gedrehte Säule mit einer langen Sichel des zweiten Pigments, der Bogen zwei blaue Striche, vier Gurtbalken, Blech und Palette als weiche Platten."),
      ("Crescent 35 to 45 mm proud, door 35 mm.", "Sichel 35 bis 45 mm vorstehend, Tür 35 mm."),
      ("Collar and elbow are closed.", "Stutzen und Bogen sind geschlossen."),
      ("Ground wash (paint on the paper), ash door.", "Bodenlavierung (Farbe auf dem Papier), Aschentür.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
