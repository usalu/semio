"""🔊 Used PA system (two speakers on tripods, powered mixer, cables) in aquarell at 1:50, 1:100, 1:200 and 1:500: the black cabinets as pale neutral washes with the neutral-tint second wash on the shadow half and a small sepia core in the woofer, the black tripods as dark brush lines round a pale zinc pole, the mixer with its panel reserved as paper and the channel strips as brush strokes. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, blob, slab, lathe, cut, turn
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🔌️appliances/used-pa-system", "floor"
PLY, GRI, COR, BLK, STA, POL, NYL, RUB, VIN, PAN, KNO, STR, CAB, PLU, TAP = "painted-plywood", "grille-steel", "corner-plastic", "black-steel", "stand-steel", "pole-steel", "collar-nylon", "rubber", "case-vinyl", "panel-steel", "knob-plastic", "handle-rubber", "cable-rubber", "plug-metal", "gaffer-tape"
EP, FP = (E_, P_), (F_, P_)
INK = {"cab": (PLY, "neutral-tint-pale", .85), "cab2": (PLY, "neutral-tint", .62), "paper": (PLY, "paper", .95), "grille2": (GRI, "neutral-tint", .62), "grille3": (GRI, "sepia", .5), "scratch": (GRI, "paper", .95), "corner": (COR, "paper", .95),
       "dish": (BLK, "neutral-tint", .55), "dish3": (BLK, "sepia", .5), "tape": (TAP, "yellow-ochre-pale", .9), "label": (TAP, "paper", .95), "steel": (STA, "neutral-tint", .6), "chip": (STA, "paper", .95), "nylon": (NYL, "sepia", .5), "cap": (RUB, "sepia", .5),
       "pole": (POL, "ultramarine-pale", .85), "cable": (CAB, "neutral-tint", .55), "plug": (PLU, "neutral-tint-pale", .8), "case": (VIN, "neutral-tint-pale", .85), "case2": (VIN, "neutral-tint", .62), "panel": (PAN, "paper", .95), "panel2": (PAN, "shadow-blue", .75),
       "knob": (KNO, "neutral-tint", .55), "knob3": (KNO, "sepia", .5), "strap": (STR, "sepia", .5), "g": (GRI, "graphite", .35), "gs": (STA, "graphite", .35), "gp": (PAN, "graphite", .35)}
NOTES = text("Used PA system, two full-range speakers on tripods beside their powered mixer, painted wet: the black cabinets are pale neutral washes, the neutral-tint second wash covers the shadow half with a swayed edge and a small sepia core pools in the woofer; the black tripods are dark brush lines round a pale ultramarine zinc pole, the mixer keeps its panel as bare paper with the channel strips as neutral strokes over the ochre scribble strip, and the cables are loose dark lines on the floor.",
             "Gebrauchte Beschallungsanlage, zwei Fullrange-Boxen auf Stativen neben ihrem Powermixer, nass gemalt: die schwarzen Gehäuse sind helle Neutraltinte, die zweite Lavierung in voller Neutraltinte deckt die Schattenhälfte mit schwankendem Rand, und ein kleiner Sepiakern sammelt sich im Tieftöner; die schwarzen Stative sind dunkle Pinsellinien um ein helles Zinkrohr in Ultramarin, der Mixer behält sein Bedienfeld als blankes Papier mit den Kanalzügen als neutrale Striche über dem ockerfarbenen Beschriftungsstreifen, und die Kabel sind lose dunkle Linien am Boden.")
SIDES = (("l", -0.85, 1), ("r", 0.85, -1))
Y0 = 1.06
NORMAL = {E_: (0, 0, 1), F_: (1, 0, 0), P_: (0, 1, 0)}


def line(p, id, bone, ink, z, r, *points, role="texture", views=ALL, tips=True):
    """🖌️ One brush line through world points, `r` half as wide."""
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, [(*p.local(bone, q), r, r) for q in points], swatch, material, tone, z, views=views, role=role, tips=tips)


def dab(p, id, bone, ink, z, at, r, views=ALL):
    """⚫ A touch of the brush tip at a world point."""
    material, swatch, tone = p.palette[ink]
    p.dot(id, bone, tuple(p.local(bone, at)), r, swatch, material, tone, z, views=views)


def flat(p, view, id, bone, points, ink, z, at=(0, 0), role="texture", holes=(), under=False):
    """💧 A flat hand-drawn wash in one view, its points shifted to `at`; `under` lays two layers of paper below it."""
    material, swatch, tone = p.palette[ink]
    move_ = lambda ring_: [(q[0] + at[0], q[1] + at[1], *q[2:]) for q in ring_]
    if under:
        for name in (id + "-paper", id + "-paper-2"): p.s.glaze(view, name, bone, move_(points), "paper", .95, z - 0.05)
    p.s.wash(view, id, bone, move_(points), swatch, tone, z, role=role, holes=[move_(h) for h in holes])


def pencil(p, view, id, bone, points, z, at=(0, 0), closed=False):
    """✏️ A graphite stroke in one view."""
    p.s.pencil(view, id, bone, [(q[0] + at[0], q[1] + at[1]) for q in points], z, closed=closed)


def rounded(outline, steps=3):
    """🪢 The curve of the brush laid through the placed points, lifted corners kept."""
    out, count = [], len(outline)
    for i in range(count):
        a, b, c, d = (outline[(i + j) % count] for j in (-1, 0, 1, 2))
        for step in range(steps):
            t = step / steps
            hard = len(b) > 2 or len(c) > 2
            out.append(tuple(b[m] + (c[m] - b[m]) * t if hard else 0.5 * (2 * b[m] + (c[m] - a[m]) * t + (2 * a[m] - 5 * b[m] + 4 * c[m] - d[m]) * t * t + (3 * b[m] - a[m] - 3 * c[m] + d[m]) * t ** 3) for m in (0, 1)))
    return out


def press(p, id, bone, ink, view, points, at, lo, hi, role="texture", smooth=True):
    """🫓 The plate of a wash: its outline in one view pushed from `lo` to `hi` along the axis of the bone that looks at that view."""
    material, swatch, tone = p.palette[ink]
    world = {E_: lambda q: (q[0] + at[0], q[1] + at[1], 0), F_: lambda q: (0, q[1] + at[1], q[0] + at[0]), P_: lambda q: (q[0] + at[0], 0, q[1] + at[1])}[view]
    placed = [p.local(bone, world(q)) for q in (rounded(points) if smooth else points)]
    f = p.s.bones[bone]["frame"]
    k = max(range(3), key=lambda i: abs(sum(a * b for a, b in zip(f["uvw"[i]], NORMAL[view]))))
    plane, i, j = (("yz", 1, 2), ("zx", 2, 0), ("xy", 0, 1))[k]
    p.add(cut(id, bone, material, swatch, [(q[i], q[j]) for q in placed], plane, lo, hi, role=role, tone=tone - (.1 if role == "texture" else .15)))


def wash3(p, view, id, bone, points, ink, z, at, lo, hi, role="texture", **more):
    """🎨 A wash and its plate at once."""
    flat(p, view, id, bone, points, ink, z, at, role=role, **more)
    press(p, id, bone, ink, view, points, at, lo, hi, role=role, smooth=role == "texture")


def loop(cx, y, cz, radii, start=0.0):
    """⭕ A freehand closed ring lying on the floor: one hand-chosen radius per point."""
    points = [(cx + q * math.cos(math.radians(start + 360 * i / len(radii))), y, cz + q * math.sin(math.radians(start + 360 * i / len(radii)))) for i, q in enumerate(radii)]
    return points + [points[0]]


def tripod(p, k, cx, mast, leg, reach, hub, top, collars=(), braces=0.0, caps=0.0, chips=(), front=True):
    """🦵 A tripod: mast, three splayed legs with one to the front, collars, braces and foot caps, each a brush line on the stand bone."""
    bone, views = f"stand-{k}", ALL if k == "r" else EP
    line(p, f"stand-{k}-mast", bone, "steel", (2, 4.2, 1.5), mast, (cx, 0.12, 0.0), (cx + 0.004, 0.55, 0.002), (cx - 0.003, 0.8, -0.002), (cx, top, 0.0), views=views)
    feet = {"1": (cx, -reach), "2": (cx + reach * 0.866, reach * 0.5), "3": (cx - reach * 0.866, reach * 0.5)}
    for n, (x, z) in feet.items():
        seen = views if n != "3" else EP
        if n == "1" and not front: seen = FP if k == "r" else (P_,)
        mid = ((cx + x) / 2 + 0.004, hub / 2 + leg + 0.006, z / 2)
        line(p, f"stand-{k}-leg-{n}", bone, "steel", (2.2, 4.3, 1), leg, (cx + (x - cx) * 0.04, hub, z * 0.04), mid, (x, leg + 0.004, z), views=seen)
        if braces: line(p, f"stand-{k}-brace-{n}", bone, "gs", (2.4, 4.4, 1.1), braces, (cx, 0.3, 0.0), (cx + (x - cx) * 0.25, 0.308, z * 0.25), (cx + (x - cx) * 0.485, 0.31, z * 0.485), role="detail", views=seen, tips=False)
        if caps: dab(p, f"stand-{k}-cap-{n}", bone, "cap", (2.6, 4.6, 1.2), (x + (x - cx) * 0.02, caps, z * 1.02), caps, views=seen)
    for name, lo, hi, r in collars:
        line(p, f"stand-{k}-{name}", bone, "nylon", (2.5, 4.5, 1.6), r, (cx, lo, 0.0), (cx, hi, 0.0), views=views, tips=False)
    for i, (y, long) in enumerate(chips):
        line(p, f"stand-{k}-chip-{i + 1}", bone, "chip", (2.8, 4.7, 1.7), 0.007, (cx - 0.012, y, -0.014), (cx - 0.012, y + long, -0.014), views=views)


def grounds(s, e, f, pl):
    s.ground(E_, "ground", ROOT, e)
    s.ground(F_, "ground", ROOT, f)
    s.ground(P_, "ground", ROOT, pl)


TRAPEZE = [(0.1225, 0.1675), (-0.1225, 0.1675), (-0.1925, -0.1675), (-0.1, -0.179), (0.0, -0.1825), (0.1, -0.179), (0.1925, -0.1675)]


def s50(p):
    s = p.s
    shades = {"l": [(-0.13, 0.03), (0.0, 0.025), (0.172, 0.03, K), (0.175, 0.3), (0.17, 0.56, K), (0.13, 0.5), (0.1, 0.36), (0.03, 0.27), (-0.06, 0.17), (-0.12, 0.1)], "r": [(-0.16, 0.028), (0.02, 0.03), (0.173, 0.026, K), (0.176, 0.25), (0.168, 0.47, K), (0.14, 0.4), (0.12, 0.26), (0.04, 0.2), (-0.05, 0.14), (-0.13, 0.11)]}
    dents = {"l": (-0.1, 0.34), "r": (0.07, 0.55)}
    for k, cx, sg in SIDES:
        spk, pole, cable, at = f"spk-{k}", f"pole-{k}", f"cable-{k}", (cx, Y0)
        views = ALL if k == "r" else EP
        line(p, f"pole-{k}", pole, "pole", (1, 4, 1.4), 0.0175, (cx, 0.16, 0.0), (cx + 0.002, 0.65, 0.0), (cx, 1.14, 0.0), role="body", views=views, tips=False)
        tripod(p, k, cx, 0.019, 0.0125, 0.55, 0.6, 1.02, collars=(("hinge", 0.575, 0.625, 0.036), ("slider", 0.28, 0.32, 0.032), ("clamp", 1.0, 1.04, 0.027)), braces=0.004, caps=0.018, chips=((0.78, 0.07), (0.42, 0.04)))
        line(p, f"stand-{k}-knob", f"stand-{k}", "nylon", (2.5, 4.5, 1.6), 0.012, (cx - 0.024, 1.02, 0.0), (cx - 0.066, 1.02, 0.0), views=views, tips=False)
        line(p, f"cable-{k}-drop", cable, "cable", (0.8, 4.1, 0.8), 0.0075, (cx, 0.008, 0.2125), (cx + 0.004, 0.6, 0.214), (cx, 1.2, 0.2125), views=FP if k == "r" else (P_,))
        line(p, f"spk-{k}-cable-end", spk, "cable", (0.8, 4.1, 0.8), 0.0075, (cx, 1.26, 0.2125), (cx - 0.003, 1.0, 0.214), (cx, 0.76, 0.2125), views=FP if k == "r" else (P_,))
        line(p, f"spk-{k}-plug", spk, "plug", (0.9, 6.4, 0.9), 0.0075, (cx, 1.26, 0.17), (cx, 1.26, 0.214), views=FP if k == "r" else (P_,), tips=False)
        line(p, f"cable-{k}-coil", cable, "cable", (1.5, 4.1, 0.8), 0.0075, *loop(cx, 0.008, 0.2125, (0.12, 0.124, 0.116, 0.122, 0.118, 0.125, 0.117, 0.121, 0.119, 0.123), 20 if k == "l" else 75), views=views, tips=False)
        line(p, f"cable-{k}-run", cable, "cable", (1.5, 3.2, 0.8), 0.0075, (cx + sg * 0.12, 0.008, 0.2125), (cx + sg * 0.25, 0.008, 0.3), (cx + sg * 0.42, 0.008, 0.33), (cx + sg * 0.56, 0.008, 0.27), (cx + sg * 0.645, 0.03, 0.2), (cx + sg * 0.65, 0.15, 0.185), views=views)
        line(p, f"cable-{k}-mixer-plug", cable, "plug", (1.5, 3.3, 0.9), 0.0075, (cx + sg * 0.65, 0.15, 0.185), (cx + sg * 0.65, 0.15, 0.14), views=views, tips=False)
        p.add(cut(f"spk-{k}-cabinet", spk, PLY, "neutral-tint-pale", TRAPEZE, "yz", 0.0, 0.615, tone=.7))
        flat(p, E_, f"spk-{k}-cabinet", spk, [(-0.19, 0.004, K), (-0.194, 0.3), (-0.191, 0.612, K), (0.0, 0.618), (0.192, 0.613, K), (0.195, 0.32), (0.191, 0.003, K), (0.0, -0.002)], "cab", 5, at, role="body", under=True)
        wash3(p, E_, f"spk-{k}-shade", spk, shades[k], "grille2", 5.2, at, -0.189, -0.165)
        pencil(p, E_, f"spk-{k}-woofer", spk, ring(0.0, 0.2, [0.125, 0.129, 0.122, 0.127, 0.124, 0.128, 0.123]), 5.6, at, closed=True)
        p.add(lathe(f"spk-{k}-woofer", spk, GRI, "graphite", [[0, 0.12], [0, 0.128], [0.006, 0.128], [0.006, 0.12], [0, 0.12]], [0, 0, -1], (0.2, 0.0, -0.184), role="detail", tone=.35))
        wash3(p, E_, f"spk-{k}-woofer-core", spk, [(0.01, 0.1), (0.07, 0.11), (0.105, 0.16), (0.11, 0.22), (0.08, 0.18), (0.05, 0.14)], "grille3", 5.4, at, -0.192, -0.165)
        wash3(p, E_, f"spk-{k}-horn-mouth", spk, [(-0.1, 0.42, K), (0.0, 0.414), (0.1, 0.42, K), (0.104, 0.5, K), (0.0, 0.507), (-0.102, 0.5, K)], "grille2", 5.3, at, -0.187, -0.165)
        for i, (a, b) in enumerate(((-0.176, 0.016), (0.177, 0.015), (-0.177, 0.6), (0.176, 0.601))):
            flat(p, E_, f"spk-{k}-corner-{i + 1}", spk, ring(a, b, [0.02, 0.021, 0.019, 0.021, 0.02]), "corner", 5.7, at, role="body")
            p.add(blob(f"spk-{k}-corner-{i + 1}", spk, COR, "paper", (b, -a, -0.156), (0.021, 0.021, 0.021), tone=.9), blob(f"spk-{k}-corner-rear-{i + 1}", spk, COR, "paper", (b, -a * 0.63, 0.156), (0.021, 0.021, 0.021), tone=.9))
        da, db = dents[k]
        pencil(p, E_, f"spk-{k}-dent", spk, [(da - 0.03, db + 0.02), (da, db + 0.034), (da + 0.032, db + 0.016)], 5.8, at)
        wash3(p, E_, f"spk-{k}-dent-drop", spk, [(da - 0.02, db + 0.012), (da + 0.02, db + 0.01), (da + 0.012, db - 0.016), (da - 0.012, db - 0.012)], "grille3", 5.5, at, -0.19, -0.165)
        flat(p, E_, f"spk-{k}-scratch", spk, [(0.05, 0.07), (0.1, 0.092), (0.15, 0.125), (0.146, 0.134), (0.096, 0.104), (0.048, 0.082)] if k == "l" else [(-0.02, 0.07), (0.05, 0.062), (0.12, 0.075), (0.119, 0.086), (0.05, 0.074), (-0.02, 0.082)], "scratch", 5.6, at)
        flat(p, F_, f"spk-{k}-cabinet", spk, [(-0.168, 0.003, K), (-0.184, 0.3), (-0.169, 0.612, K), (0.0, 0.618), (0.167, 0.613, K), (0.17, 0.3), (0.166, 0.002, K), (0.0, -0.002)], "cab", 6 if k == "r" else 1, (0, Y0), role="body", under=k == "r")
        flat(p, P_, f"spk-{k}-cabinet", spk, [(-0.19, -0.166, K), (-0.1, -0.178), (0.0, -0.183), (0.1, -0.178), (0.19, -0.167, K), (0.158, 0.0), (0.124, 0.166, K), (0.0, 0.17), (-0.123, 0.167, K), (-0.157, 0.0)], "cab", 5, (cx, 0), role="body", under=True)
        wash3(p, P_, f"spk-{k}-top-shade", spk, [(0.0, -0.165), (0.1, -0.162), (0.172, -0.152, K), (0.15, -0.05), (0.135, 0.03), (0.11, -0.06), (0.06, -0.12)], "cab2", 5.2, (cx, 0), 0.612, 0.621)
        wash3(p, P_, f"spk-{k}-tape", spk, [(-0.07, -0.137, K), (0.03, -0.139, K), (0.031, -0.09, K), (-0.069, -0.088, K)] if k == "l" else [(-0.02, -0.13, K), (0.08, -0.126, K), (0.078, -0.078, K), (-0.022, -0.082, K)], "tape", 5.3, (cx, 0), 0.613, 0.618)
        p.add(cut(f"spk-{k}-rear-shade", spk, PLY, "neutral-tint", rounded([(0.02, 0.1), (0.02, -0.1, K), (0.3, -0.105), (0.5, -0.1), (0.36, -0.07), (0.18, -0.02), (0.08, 0.05)]), "xy", 0.16, 0.1735, role="texture", tone=.5),
              slab(f"spk-{k}-connector-plate", spk, BLK, "sepia", (0.14, 0.1, 0.008), (0.2, 0.0, 0.1745), role="texture", tone=.45, round=0.003))
        for name, sign in (("a", 1), ("b", -1)):
            p.add(slab(f"spk-{k}-handle-{name}", spk, BLK, "neutral-tint", (0.16, 0.014, 0.14), (0.44, sign * 0.158, 0.004), role="texture", tone=.5, round=0.005, q=turn("u", sign * 11.3)))
    flat(p, F_, "spk-r-side-shade", "spk-r", [(-0.05, 0.02), (0.15, 0.018, K), (0.152, 0.24), (0.146, 0.34), (0.12, 0.19), (0.05, 0.07)], "cab2", 6.2, (0, Y0))
    flat(p, F_, "spk-r-handle", "spk-r", [(-0.066, 0.36, K), (0.0, 0.355), (0.074, 0.362, K), (0.076, 0.52, K), (0.0, 0.525), (-0.068, 0.518, K)], "dish", 6.3, (0, Y0))
    flat(p, F_, "spk-r-handle-core", "spk-r", [(-0.03, 0.375), (0.06, 0.374), (0.062, 0.45), (0.03, 0.41)], "dish3", 6.4, (0, Y0))
    flat(p, F_, "spk-r-label", "spk-r", [(-0.13, 0.19, K), (-0.04, 0.186, K), (-0.038, 0.24, K), (-0.132, 0.244, K)], "label", 6.3, (0, Y0))
    pencil(p, F_, "spk-r-scrape", "spk-r", [(-0.14, 0.13), (-0.06, 0.11), (0.03, 0.125)], 6.5, (0, Y0))
    pencil(p, F_, "spk-r-grille-seam", "spk-r", [(-0.164, 0.03), (-0.167, 0.3), (-0.163, 0.585)], 6.5, (0, Y0))
    p.add(slab("spk-r-label", "spk-r", TAP, "paper", (0.055, 0.004, 0.09), (0.215, -0.176, -0.085), role="texture", tone=.9, q=turn("u", -11.3)))

    mix, at = "mixer", (0, 0)
    p.add(slab("mixer-case", mix, VIN, "neutral-tint-pale", (0.48, 0.288, 0.28), (0.24, 0.156, 0.0), tone=.7, round=0.012), slab("mixer-panel", mix, PAN, "paper", (0.45, 0.255, 0.006), (0.24, 0.1595, -0.141), role="texture", tone=.9, round=0.002))
    panel = [(-0.222, 0.036, K), (-0.225, 0.16), (-0.223, 0.283, K), (0.0, 0.288), (0.223, 0.284, K), (0.226, 0.16), (0.224, 0.034, K), (0.0, 0.03)]
    flat(p, E_, "mixer-case", mix, [(-0.238, 0.014, K), (-0.243, 0.16), (-0.239, 0.298, K), (0.0, 0.303), (0.238, 0.299, K), (0.242, 0.15), (0.239, 0.013, K), (0.0, 0.01)], "case", 5, at, role="body", holes=[panel])
    flat(p, E_, "mixer-rim-shade", mix, [(-0.1, 0.016), (0.1, 0.014), (0.236, 0.016, K), (0.238, 0.22), (0.229, 0.21), (0.228, 0.03, K), (0.1, 0.027), (-0.1, 0.029)], "case2", 5.1, at)
    wash3(p, E_, "mixer-panel-cool", mix, [(0.03, 0.04), (0.215, 0.042, K), (0.217, 0.23), (0.2, 0.15), (0.16, 0.08), (0.1, 0.055)], "panel2", 5.2, at, -0.148, -0.142)
    wash3(p, E_, "mixer-scribble-strip", mix, [(-0.214, 0.062, K), (-0.07, 0.059), (0.07, 0.063, K), (0.071, 0.088, K), (-0.07, 0.091), (-0.215, 0.087, K)], "tape", 5.3, at, -0.147, -0.142)
    pencil(p, E_, "mixer-scribble", mix, [(-0.2, 0.07), (-0.17, 0.082), (-0.14, 0.068), (-0.1, 0.08), (-0.06, 0.07), (-0.02, 0.081), (0.03, 0.072)], 5.8, at)
    sway = (0.0, 0.002, -0.002, 0.001, -0.001, 0.002, 0.0, -0.002)
    for i in range(8):
        x, lo, hi = -0.2 + 0.036 * i + sway[i], 0.103 + sway[(i + 3) % 8], 0.262 + sway[(i + 5) % 8]
        flat(p, E_, f"mixer-strip-{i + 1}", mix, [(x - 0.007, lo), (x + 0.007, lo + 0.002), (x + 0.008, (lo + hi) / 2), (x + 0.006, hi), (x - 0.006, hi - 0.002), (x - 0.008, (lo + hi) / 2 + 0.01)], "knob", 5.4, at)
        p.add(blob(f"mixer-strip-{i + 1}", mix, KNO, "neutral-tint", (x + 0.24, (lo + hi) / 2, -0.15), (0.008, (hi - lo) / 2, 0.008), role="texture", tone=.5))
    wash3(p, E_, "mixer-master-worn", mix, [(0.1, 0.095), (0.16, 0.088), (0.218, 0.096), (0.216, 0.128), (0.16, 0.136), (0.104, 0.13)], "panel2", 5.3, at, -0.149, -0.142)
    for i, x in enumerate((0.125, 0.161, 0.197)):
        flat(p, E_, f"mixer-master-{i + 1}", mix, ring(x, 0.112, [0.011, 0.012, 0.0105, 0.0115, 0.011]), "knob3", 5.5, at)
        p.add(blob(f"mixer-master-{i + 1}", mix, KNO, "sepia", (x + 0.24, 0.112, -0.15), (0.011, 0.011, 0.01), role="texture", tone=.45))
    line(p, "mixer-handle", mix, "strap", (5.6, 3.6, 5.6), 0.012, (-0.08, 0.302, 0.0), (-0.03, 0.32, 0.002), (0.03, 0.321, -0.002), (0.08, 0.302, 0.0))
    for i, (x, z) in enumerate(((-0.19, -0.1), (0.19, -0.1), (-0.19, 0.1), (0.19, 0.1))):
        dab(p, f"mixer-foot-{i + 1}", mix, "cap", (4.8, 2.2, 0.5), (x, 0.009, z), 0.012, views=ALL if i % 2 else EP)
    line(p, "mixer-mains", mix, "cable", (4, 3, 4), 0.0075, (0.17, 0.06, 0.15), (0.172, 0.012, 0.25), (0.17, 0.008, 0.33), (0.3, 0.008, 0.37), (0.42, 0.008, 0.39), (0.52, 0.012, 0.401))
    line(p, "mixer-mains-plug", mix, "knob3", (4.1, 3.1, 4.1), 0.018, (0.515, 0.018, 0.403), (0.562, 0.018, 0.403), tips=False)
    flat(p, F_, "mixer-case", mix, [(-0.139, 0.014, K), (-0.143, 0.16), (-0.14, 0.298, K), (0.0, 0.303), (0.139, 0.299, K), (0.142, 0.16), (0.14, 0.013, K), (0.0, 0.01)], "case", 2, at, role="body")
    wash3(p, F_, "mixer-end-shade", mix, [(-0.06, 0.022), (0.05, 0.02), (0.132, 0.022, K), (0.134, 0.15), (0.128, 0.26), (0.118, 0.14), (0.1, 0.06), (0.03, 0.04)], "case2", 2.2, at, 0.476, 0.486)
    wash3(p, F_, "mixer-fan-grille", mix, [(-0.05, 0.1, K), (0.02, 0.096), (0.09, 0.101, K), (0.092, 0.24, K), (0.02, 0.244), (-0.052, 0.239, K)], "panel2", 2.3, at, 0.478, 0.484)
    for i, y in enumerate((0.13, 0.17, 0.21)):
        pencil(p, F_, f"mixer-fan-slot-{i + 1}", mix, [(-0.035, y), (0.02, y + 0.003), (0.076, y - 0.001)], 2.5, at)
    flat(p, P_, "mixer-case", mix, [(-0.238, -0.139, K), (0.0, -0.143), (0.239, -0.14, K), (0.242, 0.0), (0.238, 0.139, K), (0.0, 0.142), (-0.239, 0.14, K), (-0.242, 0.0)], "case", 5, at, role="body")
    wash3(p, P_, "mixer-top-shade", mix, [(0.02, -0.128), (0.13, -0.13), (0.226, -0.126, K), (0.228, -0.04), (0.222, 0.04), (0.2, -0.06), (0.12, -0.1)], "case2", 5.2, at, 0.296, 0.305)
    wash3(p, P_, "mixer-sticker", mix, [(-0.2, 0.03, K), (-0.11, 0.032, K), (-0.112, 0.09, K), (-0.202, 0.088, K)], "label", 5.3, at, 0.297, 0.303)
    pencil(p, P_, "mixer-sticker-mark", mix, [(-0.19, 0.05), (-0.16, 0.066), (-0.13, 0.052)], 5.8, at)
    flat(p, P_, "mixer-knob-edge", mix, [(-0.21, -0.155), (-0.07, -0.158), (0.06, -0.155), (0.21, -0.156), (0.21, -0.144), (0.0, -0.145), (-0.21, -0.144)], "knob", 4.8, at)
    grounds(s, [(-1.5, 0.0), (-0.8, 0.008), (0.0, 0.003), (0.8, 0.008), (1.5, 0.0), (1.56, -0.016), (0.6, -0.032), (-0.5, -0.028), (-1.46, -0.02)],
            [(-0.66, 0.0), (-0.1, 0.006), (0.5, 0.0), (0.56, -0.016), (0.0, -0.03), (-0.62, -0.02)],
            [(1.4, 0.3), (1.41, -0.2), (1.4, -0.6), (0.9, -0.61), (0.0, -0.6), (0.4, -0.66), (1.1, -0.68), (1.47, -0.64), (1.49, -0.2), (1.46, 0.2)])


def s100(p):
    s = p.s
    shades = {"l": [(-0.06, 0.03), (0.166, 0.034, K), (0.17, 0.3), (0.162, 0.52, K), (0.12, 0.38), (0.06, 0.24), (-0.02, 0.12)], "r": [(-0.14, 0.032), (0.168, 0.03, K), (0.17, 0.26), (0.16, 0.4, K), (0.1, 0.24), (0.0, 0.16), (-0.1, 0.11)]}
    dents = {"l": (-0.1, 0.34), "r": (0.07, 0.55)}
    for k, cx, sg in SIDES:
        spk, pole, cable, at = f"spk-{k}", f"pole-{k}", f"cable-{k}", (cx, Y0)
        views = ALL if k == "r" else EP
        line(p, f"pole-{k}", pole, "pole", (1, 4, 1.4), 0.0185, (cx, 0.16, 0.0), (cx + 0.003, 0.65, 0.0), (cx, 1.14, 0.0), role="body", views=views, tips=False)
        tripod(p, k, cx, 0.021, 0.015, 0.545, 0.6, 1.03, collars=(("hinge", 0.57, 0.63, 0.038), ("clamp", 0.995, 1.04, 0.03)), braces=0.005, caps=0.02)
        line(p, f"cable-{k}-drop", cable, "cable", (0.8, 4.1, 0.8), 0.012, (cx, 0.012, 0.2125), (cx + 0.006, 0.6, 0.216), (cx, 1.2, 0.2125), views=FP if k == "r" else (P_,))
        line(p, f"spk-{k}-cable-end", spk, "cable", (0.8, 4.1, 0.8), 0.012, (cx, 1.26, 0.2), (cx, 1.0, 0.214), (cx, 0.76, 0.2125), views=FP if k == "r" else (P_,))
        line(p, f"cable-{k}-coil", cable, "cable", (1.5, 4.1, 0.8), 0.012, *loop(cx, 0.012, 0.2125, (0.118, 0.126, 0.114, 0.124, 0.117, 0.125, 0.116), 30 if k == "l" else 80), views=views, tips=False)
        line(p, f"cable-{k}-run", cable, "cable", (1.5, 3.2, 0.8), 0.012, (cx + sg * 0.12, 0.012, 0.2125), (cx + sg * 0.3, 0.012, 0.31), (cx + sg * 0.5, 0.012, 0.3), (cx + sg * 0.64, 0.04, 0.2), (cx + sg * 0.65, 0.15, 0.15), views=views)
        p.add(cut(f"spk-{k}-cabinet", spk, PLY, "neutral-tint-pale", TRAPEZE, "yz", 0.0, 0.615, tone=.7))
        flat(p, E_, f"spk-{k}-cabinet", spk, [(-0.188, 0.005, K), (-0.196, 0.31), (-0.19, 0.611, K), (0.01, 0.62), (0.191, 0.612, K), (0.197, 0.3), (0.19, 0.004, K), (-0.01, -0.003)], "cab", 5, at, role="body", under=True)
        wash3(p, E_, f"spk-{k}-shade", spk, shades[k], "grille2", 5.2, at, -0.195, -0.165)
        pencil(p, E_, f"spk-{k}-woofer", spk, ring(0.0, 0.2, [0.125, 0.13, 0.121, 0.128, 0.123, 0.127]), 5.6, at, closed=True)
        p.add(lathe(f"spk-{k}-woofer", spk, GRI, "graphite", [[0, 0.118], [0, 0.13], [0.01, 0.13], [0.01, 0.118], [0, 0.118]], [0, 0, -1], (0.2, 0.0, -0.186), role="detail", tone=.35))
        wash3(p, E_, f"spk-{k}-woofer-core", spk, [(0.0, 0.11), (0.07, 0.115), (0.105, 0.2), (0.06, 0.17)], "grille3", 5.4, at, -0.2, -0.165)
        wash3(p, E_, f"spk-{k}-horn-mouth", spk, [(-0.1, 0.42, K), (0.1, 0.416, K), (0.104, 0.502, K), (0.0, 0.51), (-0.102, 0.5, K)], "grille2", 5.3, at, -0.19, -0.165)
        da, db = dents[k]
        wash3(p, E_, f"spk-{k}-dent-drop", spk, [(da - 0.028, db + 0.014), (da + 0.026, db + 0.016), (da + 0.016, db - 0.02), (da - 0.016, db - 0.016)], "grille3", 5.5, at, -0.198, -0.165)
        flat(p, F_, f"spk-{k}-cabinet", spk, [(-0.167, 0.004, K), (-0.185, 0.31), (-0.168, 0.611, K), (0.0, 0.62), (0.166, 0.612, K), (0.172, 0.3), (0.165, 0.003, K), (0.0, -0.003)], "cab", 6 if k == "r" else 1, (0, Y0), role="body", under=k == "r")
        flat(p, P_, f"spk-{k}-cabinet", spk, [(-0.189, -0.165, K), (0.0, -0.185), (0.19, -0.166, K), (0.16, 0.0), (0.125, 0.165, K), (0.0, 0.172), (-0.124, 0.166, K), (-0.159, 0.0)], "cab", 5, (cx, 0), role="body", under=True)
        wash3(p, P_, f"spk-{k}-top-shade", spk, [(0.05, -0.16), (0.168, -0.148, K), (0.14, -0.02), (0.126, 0.08), (0.1, -0.06)], "cab2", 5.2, (cx, 0), 0.61, 0.627)
        wash3(p, P_, f"spk-{k}-tape", spk, [(-0.08, -0.14, K), (0.03, -0.142, K), (0.032, -0.085, K), (-0.079, -0.083, K)] if k == "l" else [(-0.02, -0.132, K), (0.09, -0.128, K), (0.088, -0.074, K), (-0.022, -0.078, K)], "tape", 5.3, (cx, 0), 0.613, 0.622)
        p.add(cut(f"spk-{k}-rear-shade", spk, PLY, "neutral-tint", rounded([(0.03, 0.09), (0.03, -0.1, K), (0.42, -0.1), (0.24, -0.05), (0.1, 0.03)]), "xy", 0.16, 0.18, role="texture", tone=.5))
    flat(p, F_, "spk-r-side-shade", "spk-r", [(0.0, 0.025), (0.148, 0.022, K), (0.15, 0.2), (0.14, 0.32), (0.1, 0.12)], "cab2", 6.2, (0, Y0))
    flat(p, F_, "spk-r-handle", "spk-r", [(-0.066, 0.36, K), (0.074, 0.356, K), (0.078, 0.52, K), (0.0, 0.528), (-0.07, 0.518, K)], "dish", 6.3, (0, Y0))
    flat(p, F_, "spk-r-label", "spk-r", [(-0.14, 0.18, K), (-0.04, 0.176, K), (-0.038, 0.24, K), (-0.142, 0.246, K)], "label", 6.3, (0, Y0))
    for name, sign in (("l-handle-a", 1), ("l-handle-b", -1), ("r-handle-a", 1), ("r-handle-b", -1)):
        p.add(slab(f"spk-{name}", f"spk-{name[0]}", BLK, "neutral-tint", (0.16, 0.02, 0.14), (0.44, sign * 0.158, 0.004), role="texture", tone=.5, round=0.008, q=turn("u", sign * 11.3)))

    mix, at = "mixer", (0, 0)
    p.add(slab("mixer-case", mix, VIN, "neutral-tint-pale", (0.48, 0.294, 0.28), (0.24, 0.153, 0.0), tone=.7, round=0.015), slab("mixer-panel", mix, PAN, "paper", (0.44, 0.25, 0.008), (0.24, 0.16, -0.141), role="texture", tone=.9, round=0.003))
    panel = [(-0.218, 0.036, K), (-0.221, 0.283, K), (0.0, 0.29), (0.219, 0.284, K), (0.222, 0.034, K), (0.0, 0.028)]
    flat(p, E_, "mixer-case", mix, [(-0.237, 0.008, K), (-0.245, 0.16), (-0.238, 0.297, K), (0.0, 0.305), (0.237, 0.298, K), (0.244, 0.15), (0.238, 0.007, K), (0.0, 0.003)], "case", 5, at, role="body", holes=[panel])
    wash3(p, E_, "mixer-panel-cool", mix, [(0.06, 0.044), (0.212, 0.046, K), (0.214, 0.2), (0.18, 0.1)], "panel2", 5.2, at, -0.155, -0.142)
    wash3(p, E_, "mixer-scribble-strip", mix, [(-0.21, 0.056, K), (0.07, 0.058, K), (0.071, 0.09, K), (-0.07, 0.094), (-0.211, 0.089, K)], "tape", 5.3, at, -0.152, -0.142)
    for i, (x, lo, hi) in enumerate(((-0.186, 0.106, 0.262), (-0.118, 0.102, 0.266), (-0.046, 0.108, 0.26), (0.03, 0.104, 0.264))):
        flat(p, E_, f"mixer-strip-{i + 1}", mix, [(x - 0.014, lo), (x + 0.015, lo + 0.003), (x + 0.016, (lo + hi) / 2), (x + 0.013, hi), (x - 0.013, hi - 0.003), (x - 0.016, (lo + hi) / 2 + 0.01)], "knob", 5.4, at)
        p.add(blob(f"mixer-strip-{i + 1}", mix, KNO, "neutral-tint", (x + 0.24, (lo + hi) / 2, -0.152), (0.015, (hi - lo) / 2, 0.012), role="texture", tone=.5))
    wash3(p, E_, "mixer-master", mix, [(0.11, 0.1), (0.16, 0.094), (0.21, 0.1), (0.212, 0.126), (0.16, 0.132), (0.108, 0.126)], "knob3", 5.5, at, -0.16, -0.142)
    line(p, "mixer-handle", mix, "strap", (5.6, 3.6, 5.6), 0.015, (-0.08, 0.3, 0.0), (0.0, 0.318, 0.002), (0.08, 0.3, 0.0))
    line(p, "mixer-mains", mix, "cable", (4, 3, 4), 0.012, (0.17, 0.06, 0.15), (0.172, 0.014, 0.28), (0.3, 0.012, 0.37), (0.52, 0.014, 0.405))
    flat(p, F_, "mixer-case", mix, [(-0.138, 0.008, K), (-0.144, 0.16), (-0.139, 0.297, K), (0.0, 0.305), (0.138, 0.298, K), (0.143, 0.16), (0.139, 0.007, K), (0.0, 0.003)], "case", 2, at, role="body")
    wash3(p, F_, "mixer-end-shade", mix, [(0.0, 0.02), (0.13, 0.022, K), (0.132, 0.2), (0.11, 0.09)], "case2", 2.2, at, 0.47, 0.492)
    wash3(p, F_, "mixer-fan-grille", mix, [(-0.05, 0.1, K), (0.09, 0.098, K), (0.093, 0.24, K), (-0.053, 0.242, K)], "panel2", 2.3, at, 0.474, 0.488)
    flat(p, P_, "mixer-case", mix, [(-0.237, -0.138, K), (0.0, -0.145), (0.238, -0.139, K), (0.244, 0.0), (0.237, 0.138, K), (0.0, 0.144), (-0.238, 0.139, K), (-0.244, 0.0)], "case", 5, at, role="body")
    wash3(p, P_, "mixer-top-shade", mix, [(0.06, -0.124), (0.222, -0.122, K), (0.224, 0.0), (0.19, -0.07)], "case2", 5.2, at, 0.292, 0.312)
    pencil(p, E_, "mixer-section-line", mix, [(0.085, 0.05), (0.088, 0.16), (0.084, 0.27)], 5.8, at)
    grounds(s, [(-1.52, 0.0), (0.0, 0.012), (1.52, 0.0), (1.6, -0.026), (0.3, -0.05), (-1.46, -0.036)],
            [(-0.68, 0.0), (0.0, 0.01), (0.52, 0.0), (0.6, -0.026), (0.0, -0.05), (-0.63, -0.036)],
            [(1.42, 0.3), (1.43, -0.3), (1.42, -0.62), (0.4, -0.63), (0.8, -0.7), (1.5, -0.68), (1.53, -0.2), (1.49, 0.2)])


def s200(p):
    s = p.s
    shades = {"l": [(0.0, 0.04), (0.158, 0.044, K), (0.162, 0.3), (0.15, 0.5), (0.1, 0.3), (0.05, 0.14)], "r": [(-0.12, 0.042), (0.16, 0.04, K), (0.162, 0.2), (0.14, 0.33), (0.06, 0.17), (-0.06, 0.1)]}
    for k, cx, sg in SIDES:
        spk, pole, cable, at = f"spk-{k}", f"pole-{k}", f"cable-{k}", (cx, Y0)
        views = ALL if k == "r" else EP
        line(p, f"pole-{k}", pole, "pole", (1, 4, 1.4), 0.03, (cx, 0.16, 0.0), (cx + 0.004, 0.65, 0.0), (cx, 1.14, 0.0), role="texture", views=views, tips=False)
        tripod(p, k, cx, 0.03, 0.028, 0.535, 0.6, 1.03, collars=(("hinge", 0.56, 0.64, 0.045),))
        line(p, f"cable-{k}-drop", cable, "cable", (0.8, 4.1, 0.8), 0.02, (cx, 0.02, 0.2125), (cx + 0.01, 0.6, 0.22), (cx, 1.2, 0.2125), views=FP if k == "r" else (P_,))
        line(p, f"spk-{k}-cable-end", spk, "cable", (0.8, 4.1, 0.8), 0.02, (cx, 1.25, 0.2), (cx - 0.008, 1.0, 0.22), (cx, 0.76, 0.2125), views=FP if k == "r" else (P_,))
        p.add(cut(f"spk-{k}-cabinet", spk, PLY, "neutral-tint-pale", TRAPEZE, "yz", 0.0, 0.615, tone=.7))
        flat(p, E_, f"spk-{k}-cabinet", spk, [(-0.186, 0.006, K), (-0.198, 0.32), (-0.188, 0.61, K), (0.02, 0.622), (0.19, 0.611, K), (0.199, 0.29), (0.188, 0.005, K), (-0.02, -0.004)], "cab", 5, at, role="body", under=True)
        wash3(p, E_, f"spk-{k}-shade", spk, shades[k], "grille2", 5.2, at, -0.212, -0.165)
        wash3(p, E_, f"spk-{k}-woofer-core", spk, [(-0.04, 0.12), (0.06, 0.11), (0.09, 0.2), (0.04, 0.27), (-0.03, 0.22)], "grille3", 5.4, at, -0.224, -0.165)
        flat(p, F_, f"spk-{k}-cabinet", spk, [(-0.165, 0.005, K), (-0.186, 0.32), (-0.166, 0.61, K), (0.0, 0.622), (0.165, 0.611, K), (0.174, 0.29), (0.164, 0.004, K), (0.0, -0.004)], "cab", 6 if k == "r" else 1, (0, Y0), role="body", under=k == "r")
        flat(p, P_, f"spk-{k}-cabinet", spk, [(-0.188, -0.164, K), (0.0, -0.187), (0.189, -0.165, K), (0.126, 0.164, K), (0.0, 0.174), (-0.125, 0.165, K)], "cab", 5, (cx, 0), role="body", under=True)
        wash3(p, P_, f"spk-{k}-top-shade", spk, [(0.04, -0.15), (0.16, -0.14, K), (0.13, 0.0), (0.116, 0.1), (0.09, -0.04)], "cab2", 5.2, (cx, 0), 0.61, 0.632)
        p.add(cut(f"spk-{k}-rear-shade", spk, PLY, "neutral-tint", rounded([(0.04, 0.08), (0.04, -0.095, K), (0.36, -0.095), (0.16, -0.03)]), "xy", 0.16, 0.19, role="texture", tone=.5))
    flat(p, F_, "spk-r-side-shade", "spk-r", [(0.02, 0.03), (0.146, 0.028, K), (0.15, 0.24), (0.13, 0.4), (0.1, 0.16)], "cab2", 6.2, (0, Y0))

    mix, at = "mixer", (0, 0)
    p.add(slab("mixer-case", mix, VIN, "neutral-tint-pale", (0.48, 0.3, 0.28), (0.24, 0.15, 0.0), tone=.7, round=0.02), slab("mixer-panel", mix, PAN, "paper", (0.42, 0.23, 0.012), (0.24, 0.16, -0.141), role="texture", tone=.9, round=0.004))
    panel = [(-0.208, 0.044, K), (-0.212, 0.274, K), (0.21, 0.276, K), (0.213, 0.042, K)]
    flat(p, E_, "mixer-case", mix, [(-0.236, 0.004, K), (-0.247, 0.16), (-0.237, 0.297, K), (0.0, 0.307), (0.236, 0.298, K), (0.246, 0.15), (0.237, 0.003, K), (0.0, -0.003)], "case", 5, at, role="body", holes=[panel])
    wash3(p, E_, "mixer-knob-field", mix, [(-0.18, 0.1), (-0.04, 0.092), (0.07, 0.11), (0.075, 0.22), (0.02, 0.262), (-0.1, 0.255), (-0.185, 0.24)], "knob", 5.4, at, -0.17, -0.142)
    wash3(p, E_, "mixer-panel-cool", mix, [(0.1, 0.05), (0.204, 0.052, K), (0.206, 0.2), (0.17, 0.12)], "panel2", 5.2, at, -0.162, -0.142)
    line(p, "mixer-mains", mix, "cable", (4, 3, 4), 0.02, (0.17, 0.05, 0.14), (0.2, 0.022, 0.28), (0.36, 0.022, 0.37), (0.5, 0.022, 0.4))
    flat(p, F_, "mixer-case", mix, [(-0.137, 0.004, K), (-0.146, 0.16), (-0.138, 0.297, K), (0.0, 0.307), (0.137, 0.298, K), (0.145, 0.16), (0.138, 0.003, K), (0.0, -0.003)], "case", 2, at, role="body")
    wash3(p, F_, "mixer-end-shade", mix, [(-0.02, 0.03), (0.124, 0.032, K), (0.127, 0.22), (0.09, 0.12)], "case2", 2.2, at, 0.47, 0.505)
    flat(p, P_, "mixer-case", mix, [(-0.236, -0.137, K), (0.0, -0.147), (0.237, -0.138, K), (0.246, 0.0), (0.236, 0.137, K), (0.0, 0.146), (-0.237, 0.138, K), (-0.246, 0.0)], "case", 5, at, role="body")
    wash3(p, P_, "mixer-top-shade", mix, [(0.04, -0.12), (0.218, -0.118, K), (0.222, 0.03), (0.17, -0.06)], "case2", 5.2, at, 0.29, 0.325)
    grounds(s, [(-1.55, 0.0), (0.0, 0.02), (1.55, 0.0), (1.68, -0.05), (0.3, -0.1), (-1.48, -0.07)],
            [(-0.7, 0.0), (0.0, 0.02), (0.54, 0.0), (0.66, -0.05), (0.0, -0.1), (-0.64, -0.07)],
            [(1.44, 0.3), (1.46, -0.3), (1.44, -0.64), (0.4, -0.65), (0.8, -0.78), (1.56, -0.74), (1.6, -0.2), (1.54, 0.2)])


def s500(p):
    s = p.s
    for k, cx, sg in SIDES:
        spk, pole, at = f"spk-{k}", f"pole-{k}", (cx, Y0)
        views = ALL if k == "r" else EP
        line(p, f"pole-{k}", pole, "pole", (1, 4, 1.4), 0.032, (cx, 0.2, 0.0), (cx, 1.12, 0.0), role="texture", views=views, tips=False)
        tripod(p, k, cx, 0.036, 0.036, 0.525, 0.62, 1.04)
        p.add(cut(f"spk-{k}-cabinet", spk, PLY, "neutral-tint-pale", TRAPEZE, "yz", 0.0, 0.615, tone=.7))
        flat(p, E_, f"spk-{k}-cabinet", spk, [(-0.184, 0.008, K), (-0.2, 0.33), (-0.186, 0.609, K), (0.188, 0.611, K), (0.2, 0.28), (0.186, 0.006, K)], "cab", 5, at, role="body", under=True)
        wash3(p, E_, f"spk-{k}-drop", spk, [(-0.02, 0.06), (0.15, 0.064, K), (0.154, 0.3), (0.08, 0.2)] if k == "l" else [(-0.08, 0.062), (0.15, 0.06, K), (0.152, 0.22), (0.04, 0.16)], "grille2", 5.2, at, -0.25, -0.165)
        flat(p, F_, f"spk-{k}-cabinet", spk, [(-0.163, 0.006, K), (-0.186, 0.33), (-0.164, 0.609, K), (0.164, 0.611, K), (0.176, 0.28), (0.163, 0.005, K)], "cab", 6 if k == "r" else 1, (0, Y0), role="body" if k == "r" else "texture", under=k == "r")
        flat(p, P_, f"spk-{k}-cabinet", spk, [(-0.186, -0.162, K), (0.0, -0.188), (0.188, -0.163, K), (0.128, 0.163, K), (0.0, 0.176), (-0.127, 0.164, K)], "cab", 5, (cx, 0), role="body", under=True)
        wash3(p, P_, f"spk-{k}-top-drop", spk, [(0.02, -0.14), (0.15, -0.13, K), (0.118, 0.04), (0.07, -0.04)], "cab2", 5.2, (cx, 0), 0.61, 0.645)
    flat(p, F_, "spk-r-side-drop", "spk-r", [(0.0, 0.05), (0.14, 0.046, K), (0.146, 0.3), (0.08, 0.16)], "cab2", 6.2, (0, Y0))
    mix, at = "mixer", (0, 0)
    p.add(slab("mixer-case", mix, VIN, "neutral-tint-pale", (0.48, 0.3, 0.28), (0.24, 0.15, 0.0), tone=.7, round=0.03))
    flat(p, E_, "mixer-case", mix, [(-0.234, 0.004, K), (-0.25, 0.16), (-0.235, 0.296, K), (0.236, 0.298, K), (0.25, 0.15), (0.235, 0.003, K)], "case", 5, at, role="body")
    wash3(p, E_, "mixer-drop", mix, [(-0.06, 0.05), (0.19, 0.054, K), (0.194, 0.22), (0.08, 0.15)], "knob", 5.2, at, -0.21, -0.138)
    line(p, "mixer-mains", mix, "cable", (4, 3, 4), 0.035, (0.2, 0.04, 0.16), (0.34, 0.038, 0.3), (0.48, 0.038, 0.385))
    flat(p, F_, "mixer-case", mix, [(-0.135, 0.004, K), (-0.148, 0.16), (-0.136, 0.296, K), (0.136, 0.298, K), (0.148, 0.16), (0.136, 0.003, K)], "case", 2, at)
    flat(p, P_, "mixer-case", mix, [(-0.234, -0.135, K), (0.235, -0.137, K), (0.25, 0.0), (0.234, 0.136, K), (-0.235, 0.137, K), (-0.25, 0.0)], "case", 5, at, role="body")
    wash3(p, P_, "mixer-top-drop", mix, [(0.02, -0.11), (0.2, -0.106, K), (0.206, 0.04), (0.12, -0.04)], "case2", 5.2, at, 0.29, 0.33)
    grounds(s, [(-1.6, 0.0), (0.0, 0.04), (1.6, 0.0), (1.85, -0.1), (0.3, -0.2), (-1.5, -0.13)],
            [(-0.74, 0.0), (0.0, 0.04), (0.58, 0.0), (0.76, -0.1), (0.0, -0.2), (-0.66, -0.13)],
            [(1.5, 0.3), (1.54, -0.68), (0.5, -0.7), (0.9, -0.92), (1.76, -0.84), (1.74, 0.1)])


SHEETS = [
    (50, s50,
     [("The set form by form: each cabinet a pale neutral wash with the neutral-tint second wash over its shadow half, the woofer as a pencil ring with a sepia core, the horn mouth, four paper ball corners, a dent (pencil arc and sepia drop, placed differently left and right) and a paper scratch; each tripod a dark mast with three legs, three sepia collars, braces in pencil, foot caps and two paper chips round the pale zinc pole; the mixer with its panel as bare paper, eight channel strips, three master knobs on a cool worn patch, the ochre scribble strip, strap handle, feet and mains cord; cables with coil and run to the mixer.", "Die Anlage Form für Form: jedes Gehäuse eine helle Neutraltinte mit der zweiten Lavierung über seiner Schattenhälfte, der Tieftöner als Bleistiftring mit Sepiakern, die Hornöffnung, vier Kugelecken in Papier, eine Delle (Bleistiftbogen und Sepiatropfen, links und rechts verschieden gesetzt) und ein Papierkratzer; jedes Stativ ein dunkler Mast mit drei Beinen, drei Sepiamanschetten, Streben in Bleistift, Fusskappen und zwei Papierabplatzern um das helle Zinkrohr; der Mixer mit dem Bedienfeld als blankes Papier, acht Kanalzügen, drei Masterreglern auf einem kühlen abgegriffenen Fleck, dem ockerfarbenen Beschriftungsstreifen, Tragriemen, Füssen und Netzkabel; Kabel mit Ring und Lauf zum Mixer."),
      ("True sizes; cables painted 15 mm wide instead of 8 mm, braces 8 mm; each channel strip stands for its five knobs.", "Wahre Masse; Kabel 15 mm breit gemalt statt 8 mm, Streben 8 mm; jeder Kanalzug steht für seine fünf Regler."),
      ("Grille and cabinet are one wash; the five knob rows are eight vertical strokes; the left stand is left out of the front view, which the right one covers.", "Gitter und Gehäuse sind eine Lavierung; die fünf Reglerreihen sind acht senkrechte Striche; das linke Stativ fehlt in der Vorderansicht, die das rechte verdeckt."),
      ("Cabinet feet, socket flange, perforation of the grille, lettering, fan slots but three.", "Gehäusefüsse, Flansch, Lochung des Gitters, Beschriftung, Lüfterschlitze bis auf drei.")],
     [("Trapezoid cabinets with the shadow wash as a plate cut from the outline of the glaze, 6 mm proud of the bulged grille, woofer ring and core, horn mouth, eight ball corners, a rear shade plate, top shade and tape; tripods, poles and cables as brush lines on their bones; the mixer as a soft box with a paper panel, eight strip beads, three knobs and its shade plates.", "Trapezförmige Gehäuse mit der Schattenlavierung als Platte nach dem Umriss der Lasur, 6 mm vor dem gewölbten Gitter, Tieftönerring und Kern, Hornöffnung, acht Kugelecken, eine Schattenplatte hinten, Deckelschatten und Klebeband; Stative, Rohre und Kabel als Pinsellinien an ihren Knochen; der Mixer als weicher Kasten mit Papierfeld, acht Zugperlen, drei Reglern und seinen Schattenplatten."),
      ("Mast 38 mm, legs 25 mm, pole 35 mm, cables 15 mm.", "Mast 38 mm, Beine 25 mm, Rohr 35 mm, Kabel 15 mm."),
      ("The dent is only painted; handle dishes are dark plates on the slanted sides.", "Die Delle ist nur gemalt; die Griffschalen sind dunkle Platten auf den schrägen Seiten."),
      ("Ground wash, scribble and scrape (pencil on the paper).", "Bodenlavierung, Gekritzel und Schramme (Bleistift auf dem Papier).")]),
    (100, s100,
     [("Small forms merged: cabinets with shadow wash, woofer ring and core, horn mouth and the dent as a sepia drop; tripods with two collars and braces; the mixer with four wide channel strips, the master as one sepia touch, the scribble strip and one section line in pencil; cables with coil.", "Kleine Formen vereint: Gehäuse mit Schattenlavierung, Tieftönerring und Kern, Hornöffnung und der Delle als Sepiatropfen; Stative mit zwei Manschetten und Streben; der Mixer mit vier breiten Kanalzügen, dem Master als einem Sepiatupfer, dem Beschriftungsstreifen und einer Trennlinie in Bleistift; Kabel mit Ring."),
      ("Legs painted 30 mm, cables 24 mm, strips 30 mm (four for eight).", "Beine 30 mm gemalt, Kabel 24 mm, Züge 30 mm (vier für acht)."),
      ("Ball corners, slider and knob merge into cabinet and mast.", "Kugelecken, Schieber und Knauf gehen in Gehäuse und Mast auf."),
      ("Scratches, chips, plugs, feet, fan slots.", "Kratzer, Abplatzer, Stecker, Füsse, Lüfterschlitze.")],
     [("Trapezoid cabinets with a 12 mm proud shadow plate, woofer ring, core, horn mouth, rear and top shade, tape and handle plates; tripods, poles, cables; the mixer box with paper panel, four strip beads and the master plate.", "Trapezförmige Gehäuse mit 12 mm vorstehender Schattenplatte, Tieftönerring, Kern, Hornöffnung, Schatten hinten und oben, Klebeband und Griffplatten; Stative, Rohre, Kabel; der Mixerkasten mit Papierfeld, vier Zugperlen und der Masterplatte."),
      ("Mast 42 mm, legs 30 mm, cables 24 mm.", "Mast 42 mm, Beine 30 mm, Kabel 24 mm."),
      ("The cable end at the cabinet is one short line.", "Das Kabelende am Gehäuse ist eine kurze Linie."),
      ("Ground wash, pencil.", "Bodenlavierung, Bleistift.")]),
    (200, s200,
     [("One wash per mass: two cabinets with a loose neutral touch and a sepia core where the woofer sits, two tripods as three dark lines each with one collar, the pale pole, the mixer with its panel as the one paper light and one neutral touch for the knob field, the mains cord.", "Eine Lavierung je Masse: zwei Gehäuse mit einem lockeren neutralen Tupfer und einem Sepiakern am Ort des Tieftöners, zwei Stative als je drei dunkle Linien mit einer Manschette, das helle Rohr, der Mixer mit dem Bedienfeld als einzigem Papierlicht und einem neutralen Tupfer für das Reglerfeld, das Netzkabel."),
      ("Mast, legs and pole painted 60 mm wide (0.3 mm on paper), cables 40 mm.", "Mast, Beine und Rohr 60 mm breit gemalt (0,3 mm auf dem Papier), Kabel 40 mm."),
      ("Horn mouth and dent merge into the shadow touch; clamp merges into the mast.", "Hornöffnung und Delle gehen im Schattentupfer auf; die Klemme geht im Mast auf."),
      ("Coil and floor run, braces, foot caps, handle, tape, pencil.", "Kabelring und Bodenlauf, Streben, Fusskappen, Griff, Klebeband, Bleistift.")],
     [("Trapezoid cabinets with a 45 mm proud shadow plate and the core, rear and top shade plates; tripods, poles, cable drops; the mixer box with paper panel, knob field plate and shade plates.", "Trapezförmige Gehäuse mit 45 mm vorstehender Schattenplatte und dem Kern, Schattenplatten hinten und oben; Stative, Rohre, Kabelfall; der Mixerkasten mit Papierfeld, Reglerfeldplatte und Schattenplatten."),
      ("Tubes 56 to 60 mm, cables 40 mm.", "Rohre 56 bis 60 mm, Kabel 40 mm."),
      ("The legs end 15 mm inside the true feet so the fat lines keep the envelope.", "Die Beine enden 15 mm innerhalb der wahren Füsse, damit die dicken Linien die Hülle halten."),
      ("Ground wash.", "Bodenlavierung.")]),
    (500, s500,
     [("The sign of the set: two pale cabinets in pencil with a neutral drop low on the shadow side on three dark tripod lines, the mixer between them as a third small wash with its drop, the mains cord as one touch.", "Das Zeichen der Anlage: zwei helle Gehäuse in Bleistift mit einem neutralen Tropfen unten auf der Schattenseite auf drei dunklen Stativlinien, der Mixer dazwischen als dritte kleine Lavierung mit seinem Tropfen, das Netzkabel als ein Tupfer."),
      ("Tripod lines 72 mm wide, pole 64 mm, cord 70 mm.", "Stativlinien 72 mm breit, Rohr 64 mm, Kabel 70 mm."),
      ("Grille, woofer and panel merge into the drops; the pole hides in the mast until it is extended.", "Gitter, Tieftöner und Bedienfeld gehen in den Tropfen auf; das Rohr steckt im Mast, bis es ausgezogen wird."),
      ("Speaker cables, collars, every pencil detail.", "Lautsprecherkabel, Manschetten, jedes Bleistiftdetail.")],
     [("Two trapezoid cabinets with drop plates on grille and top, two tripods of four lines each, two poles, the mixer box with its drop plates, the cord.", "Zwei trapezförmige Gehäuse mit Tropfenplatten auf Gitter und Deckel, zwei Stative aus je vier Linien, zwei Rohre, der Mixerkasten mit seinen Tropfenplatten, das Kabel."),
      ("Drop plates 35 to 85 mm proud, tripod lines 72 mm.", "Tropfenplatten 35 bis 85 mm vorstehend, Stativlinien 72 mm."),
      ("The legs are 25 mm shorter than true so the fat lines keep the envelope.", "Die Beine sind 25 mm kürzer als wahr, damit die dicken Linien die Hülle halten."),
      ("Ground wash.", "Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
