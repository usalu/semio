"""🛢️ Used hot water storage cylinder on a pallet in aquarell at 1:50, 1:100, 1:200 and 1:500: a tall column of bare paper that turns away in one grey veil, a wet dark cap, the open rusty flange with its lid beside it, one blue strap, an ochre pallet and a red hand truck behind. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text, ring, blob, soft, slab, stroke, lathe, cut
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-dhw-cylinder", "yard"
CS, CP, FS, ZN, WB, MG, PI, TI, TS, RU = "casing-sheet", "cover-plastic", "flange-steel", "zinc-steel", "webbing", "magnesium", "pallet-pine", "tank-inside", "truck-steel", "tyre-rubber"
PA, NP, NT, SB, UP, UM, OP, YO, BP, BS, AP, AZ, SE, GR = "paper", "neutral-tint-pale", "neutral-tint", "shadow-blue", "ultramarine-pale", "ultramarine", "yellow-ochre-pale", "yellow-ochre", "burnt-sienna-pale", "burnt-sienna", "alizarin-pale", "alizarin", "sepia", "graphite"
INK = {"bare": (CS, PA, .95), "casing": (CS, PA, .95), "veil": (CS, NP, .8), "deep": (CS, NT, .55), "cool": (CS, SB, .8), "age": (CS, OP, .7), "line": (CS, GR, .35),
       "cover": (CP, NP, .85), "cover2": (CP, NT, .62), "core": (CP, SE, .5), "flange": (FS, BP, .9), "rust": (FS, BS, .66), "pit": (FS, SE, .5), "bore": (TI, SE, .45), "lime": (TI, PA, .95), "run": (FS, BP, .85), "drip": (ZN, OP, .85),
       "cap": (ZN, UP, .88), "cap2": (ZN, NT, .58), "face": (ZN, PA, .95), "strap": (WB, UM, .72), "rod": (MG, NP, .85), "rod2": (MG, NT, .55),
       "red": (TS, AP, .9), "red2": (TS, AZ, .68), "tyre": (RU, NT, .5), "tyre2": (RU, SE, .45), "hub": (ZN, PA, .95)}
NOTES = text("Used 300 l hot water cylinder strapped on a pallet, painted wet: the yellowed white casing is reserved paper in a swaying pencil contour with one grey veil on the side away from the light, cover and standing ring a pale neutral with a dark touch, the opened flange and its lid rusty sienna round a sepia bore, lime runs below flange and caps, the strap one ultramarine brush line, the pallet ochre. The realistic model names no hue for the hand truck; the alizarin is a choice of the style.", "Gebrauchter 300-l-Trinkwasserspeicher, auf einer Palette verzurrt, nass gemalt: der vergilbte weiße Mantel ist ausgespartes Papier in einer schwankenden Bleistiftkontur mit einem grauen Schleier auf der lichtabgewandten Seite, Abdeckung und Standring ein helles Neutral mit dunklem Tupfer, der geöffnete Flansch und sein Deckel rostiges Siena um eine Bohrung in Sepia, Kalkläufer unter Flansch und Kappen, der Gurt eine Pinsellinie in Ultramarin, die Palette Ocker. Für die Sackkarre nennt das realistische Modell keinen Farbton; das Alizarin wählt der Stil.")


def veil(p, views, id, bone, ink, z, rings, line=False):
    """🌫️ A wash of level world rings (x, y, z, half ahead, half left) that is only drawn, in the named views, and tips with its bone."""
    _, swatch, tone = p.palette[ink]
    frame = p.s.bones[bone]["frame"]
    p._loft(id, bone, [(*p.local(bone, q[:3]), *q[3:]) for q in rings], orient([[frame[a][0], -frame[a][2], frame[a][1]] for a in "uvw"]), swatch, tone, z, "body" if line else "texture", views)


def way(p, views, id, bone, ink, z, *points, line=False):
    """🖌️ One brush line through world points (x, y, z, half width) that is only drawn, in the named views; flange and dial are fixed to the tank and drawn in its frame, so the casing never slips over them when it is tipped."""
    bone = "tank" if bone in ("flange", "dial") else bone
    _, swatch, tone = p.palette[ink]
    p.tube(id, bone, [(*p.local(bone, q[:3]), q[3], q[3]) for q in points], swatch, None, tone, z, line=line, views=views, solid=False, tips=False)


def bar(p, views, id, bone, ink, z, *points, line=True):
    """📏 A straight or stepped part along its bone (u, v, w, half, half) that is only drawn, in the named views; flange and dial are carried into the frame of the tank."""
    if bone in ("flange", "dial"): bone, points = "tank", [(*p.local("tank", p.world(bone, q[:3])), *q[3:]) for q in points]
    _, swatch, tone = p.palette[ink]
    p.tube(id, bone, list(points), swatch, None, tone, z, line=line, views=views, solid=False, tips=False)


def moon(p, id, ink, azimuth, *rows, bone="tank"):
    """🌘 The second touch of the round casing: a smaller round body pushed out of it toward an azimuth (degrees from ahead to left), rows (height above the deck, push, radius)."""
    material, swatch, tone = p.palette[ink]
    c, s = math.cos(math.radians(azimuth)), math.sin(math.radians(azimuth))
    p.add(soft(id, bone, material, swatch, [(u, -d * c, d * s, q, q) for u, d, q in rows], flow=2, role="texture", tone=tone))


def spun(p, id, bone, ink, profile, axis=(1, 0, 0), origin=(0, 0, 0), role="body"):
    """🏺 A turned body in the frame of its bone."""
    material, swatch, tone = p.palette[ink]
    p.add(lathe(id, bone, material, swatch, [list(q) for q in profile], list(axis), list(origin), role=role, tone=tone))


def block(p, id, bone, ink, size, at, role="body", round=0.0):
    """🧱 A softened box in the frame of its bone."""
    material, swatch, tone = p.palette[ink]
    p.add(slab(id, bone, material, swatch, size, at, role=role, tone=tone, round=round))


def pen(p, mm):
    """✏️ One pen in paper millimetres for every pencil line of the page."""
    for shapes in p.s.views.values():
        for shape in shapes:
            if shape["role"] in ("body", "detail"): shape["penMm"] = mm


def wood(p, id, size, at, swatch=OP, tone=.88, role="body", round=.004):
    p.add(slab(id, "pallet", PI, swatch, size, (at[0] + .6, at[1], at[2]), role=role, tone=tone, round=round))


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.2, 0), (-.8, .006), (-.3, 0), (.3, .006), (.72, -.002), (.8, -.016), (.3, -.032), (-.3, -.024), (-.9, -.03), (-1.17, -.018)])
    s.ground(F_, "ground", ROOT, [(-.44, 0), (0, .006), (.42, 0), (.56, -.008), (.5, -.026), (.1, -.033), (-.38, -.022)])
    s.ground(P_, "ground", ROOT, [(-.4, -.38), (.2, -.392), (.58, -.388), (.592, 0), (.6, .3), (.64, .1), (.655, -.3), (.62, -.45), (.2, -.462), (-.25, -.43)])
    s.ground(P_, "ground-truck", ROOT, [(-1.12, -.25), (-.95, -.258), (-.7, -.22), (-.672, -.05), (-.655, -.2), (-.7, -.28), (-.95, -.31), (-1.1, -.295)])

    bar(p, (E_,), "leg-l", "strap-leg-l", "strap", .5, (0, 0, 0, .025, .0075), (.55, -.002, 0, .025, .0085), (1.08, 0, 0, .025, .0075), line=False)
    s.wash(E_, "pallet", "pallet", [(-.6, .001, K), (-.603, .07), (-.6, .143, K), (-.2, .146), (.2, .143), (.6, .145, K), (.602, .07), (.6, 0, K), (.1, .003), (-.3, 0)], OP, .88, 1, holes=[[(-.455, .024, K), (-.457, .06), (-.454, .1, K), (-.26, .102), (-.073, .1, K), (-.071, .06), (-.073, .023, K), (-.27, .021)], [(.073, .023, K), (.071, .062), (.073, .101, K), (.25, .099), (.455, .101, K), (.457, .06), (.455, .023, K), (.28, .025)]])
    s.glaze(E_, "pallet-shade", "pallet", [(-.5, .103), (-.3, .105), (.1, .103), (.4, .104), (.59, .105), (.588, .119), (.3, .113), (-.1, .116), (-.4, .111)], YO, .68, 1.1)
    for k, block_ in enumerate(([(-.515, .008), (-.462, .007), (-.461, .1), (-.488, .09), (-.49, .04)], [(.0, .008), (.066, .007), (.067, .1), (.03, .092), (.034, .05)], [(.5, .007), (.592, .008), (.593, .1), (.56, .096), (.556, .05)])):
        s.glaze(E_, f"block-shade-{k}", "pallet", block_, (YO, YO, BS)[k], (.7, .7, .55)[k], 1.15)
    s.pencil(E_, "deck-line", "pallet", [(-.595, .121), (-.2, .123), (.25, .12), (.594, .122)], 1.3)
    s.pencil(E_, "bottom-line", "pallet", [(-.45, .034), (-.52, .028), (-.597, .031)], 1.3)
    s.pencil(E_, "block-grain", "pallet", [(-.055, .085), (-.03, .062), (-.04, .035)], 1.3)

    way(p, (E_,), "anode", "anode", "rod", 1.5, (.47, .164, -.2, .021), (.47, .164, -.17, .021), line=True)
    s.wash(E_, "ring", "tank", [(-.221, .144, K), (-.219, .198, K), (0, .2), (.22, .198, K), (.222, .144, K), (0, .146)], NP, .85, 2)
    s.glaze(E_, "ring-shade", "tank", [(-.06, .15), (.214, .149), (.214, .19), (.08, .188), (.0, .175)], NT, .62, 2.1)
    bar(p, (E_, F_, P_), "dial", "dial", "cap", (2.3, 3.6, 3.2), (0, 0, 0, .04, .04), (.02, 0, 0, .04, .04))
    bar(p, (E_, P_), "neck", "flange", "flange", (2.4, 3.7, 3.2), (-.02, 0, 0, .07, .07), (.074, 0, 0, .07, .07), (.0745, 0, 0, .09, .091), (.09, 0, 0, .09, .09))
    bar(p, (E_, P_), "neck-shade", "flange", "rust", (2.45, 3.71, 3.22), (.034, -.043, -.03, .017, .02), (.07, -.045, -.03, .018, .022), (.077, -.052, -.035, .028, .035), (.086, -.052, -.035, .026, .032), line=False)
    bar(p, (E_, F_, P_), "lid", "cover", "flange", (2.5, 3.9, 3.25), (0, 0, .075, .09, .089), (.015, 0, .075, .089, .09))
    CASE_E = [(-.3, .194, K), (-.303, .55), (-.298, 1.0), (-.302, 1.45), (-.3, 1.804, K), (0, 1.807), (.3, 1.804, K), (.302, 1.42), (.298, .95), (.303, .5), (.3, .194, K), (0, .191)]
    for k in "ab": s.glaze(E_, f"casing-paper-{k}", "tank", CASE_E, PA, .95, 2.8)
    s.wash(E_, "casing", "tank", CASE_E, PA, .95, 3)
    s.glaze(E_, "casing-veil", "tank", [(-.02, .2), (.15, .199), (.291, .202), (.294, .6), (.29, 1.2), (.292, 1.794), (.235, 1.79), (.16, 1.62), (.12, 1.3), (.135, .98), (.085, .7), (.05, .42)], NP, .82, 3.1)
    s.glaze(E_, "casing-deep", "tank", [(.13, .204), (.289, .206), (.294, .55), (.29, .95), (.291, 1.42), (.27, 1.2), (.262, .85), (.225, .55), (.2, .35)], NT, .6, 3.2)
    s.glaze(E_, "casing-cool", "tank", [(.13, .5), (.19, .66), (.215, .95), (.225, 1.3), (.24, 1.6), (.195, 1.35), (.165, 1.0), (.15, .72)], SB, .75, 3.2)
    s.glaze(E_, "casing-age", "tank", [(-.288, 1.5), (-.262, 1.62), (-.2, 1.7), (-.08, 1.77), (-.1, 1.793), (-.288, 1.795), (-.292, 1.65)], OP, .7, 3.15)
    s.pencil(E_, "seam", "tank", [(-.133, .2), (-.137, .6), (-.131, 1.1), (-.136, 1.5), (-.133, 1.8)], 3.4)
    s.pencil(E_, "scratch-1", "tank", [(-.05, 1.595), (-.01, 1.62), (.05, 1.645)], 3.4)
    s.pencil(E_, "scratch-2", "tank", [(-.225, 1.12), (-.2, 1.18), (-.168, 1.24)], 3.4)
    s.pencil(E_, "scratch-3", "tank", [(-.24, .4), (-.2, .43), (-.16, .437)], 3.4)
    s.wash(E_, "plate", "tank", [(.072, 1.43, K), (.07, 1.545, K), (.14, 1.548), (.211, 1.544, K), (.212, 1.431, K), (.14, 1.428)], PA, .95, 3.4)
    s.glaze(E_, "plate-torn", "tank", [(.165, 1.436), (.204, 1.437), (.205, 1.49), (.186, 1.465)], OP, .85, 3.42)
    s.pencil(E_, "plate-line-1", "tank", [(.085, 1.518), (.14, 1.521), (.196, 1.517)], 3.45)
    s.pencil(E_, "plate-line-2", "tank", [(.085, 1.488), (.12, 1.486), (.165, 1.489)], 3.45)
    for name, y, run in (("cold", .264, .058), ("return", .444, .13), ("flow", .944, .11), ("circulation", 1.244, .125)):
        s.glaze(E_, f"run-{name}", "tank", [(-.018, y - .004), (.02, y - .006), (.015, y - .4 * run), (.008, y - run), (-.004, y - run - .004), (-.009, y - .55 * run)], BP if name in ("return", "cold") else OP, .85, 3.5)
        bar(p, (E_, F_, P_), f"cap-{name}", "tank", "cap", (4, 1.6, 3.2), (y - .144, 0, -.285, .017, .017), (y - .144, 0, -.334, .017, .017), (y - .144, 0, -.335, .025, .025), (y - .144, 0, -.36, .025, .024))
        s.glaze(E_, f"cap-{name}-shade", "tank", [(-.003, y - .021), (.012, y - .019), (.021, y - .004), (.017, y + .012), (.008, y - .002)], NT, .62, 4.1)
    COVER_E = [(-.3, 1.804, K), (-.303, 1.82), (-.292, 1.84), (-.265, 1.857), (-.236, 1.864), (-.028, 1.866, K), (-.026, 1.893, K), (.025, 1.894, K), (.027, 1.866, K), (.238, 1.864), (.268, 1.856), (.294, 1.838), (.303, 1.82), (.3, 1.804, K), (0, 1.807)]
    s.glaze(E_, "cover-paper", "tank", COVER_E, PA, .95, 3.6)
    s.wash(E_, "cover", "tank", COVER_E, NP, .85, 3.7)
    s.glaze(E_, "cover-shade", "tank", [(-.12, 1.811), (.1, 1.813), (.29, 1.811), (.291, 1.824), (.262, 1.845), (.228, 1.855), (.1, 1.853), (.06, 1.835), (-.04, 1.826)], NT, .64, 3.8)
    s.glaze(E_, "cover-core", "tank", [(.18, 1.812), (.287, 1.811), (.283, 1.83), (.252, 1.843), (.24, 1.826)], SE, .5, 3.85)
    s.glaze(E_, "hoop-rub", "tank", [(-.29, 1.02), (-.1, 1.026), (.12, 1.022), (.12, 1.043), (-.29, 1.043)], NP, .8, 3.5)
    s.glaze(E_, "hoop", "strap-hoop", [(-.306, 1.044, K), (-.305, 1.094, K), (0, 1.09), (.305, 1.094, K), (.306, 1.045, K), (0, 1.04)], UP, .92, 5)
    s.glaze(E_, "hoop-shade", "strap-hoop", [(-.05, 1.047), (.302, 1.049), (.302, 1.088), (.16, 1.081), (.05, 1.066)], UM, .72, 5.1)
    bar(p, (E_,), "leg-r", "strap-leg-r", "strap", 6, (0, 0, 0, .025, .0075), (.5, .002, 0, .025, .0085), (1.0817, 0, 0, .025, .0075), line=False)
    bar(p, (E_,), "ratchet", "strap-leg-r", "cap", 6.1, (.3, .017, 0, .03, .015), (.36, .019, 0, .03, .018), (.42, .017, 0, .03, .015))
    bar(p, (E_,), "ratchet-shade", "strap-leg-r", "cap2", 6.2, (.305, .009, 0, .02, .008), (.375, .011, 0, .02, .009), line=False)

    s.wash(E_, "truck-rail", "truck", [(-1.026, .002, K), (-1.028, .5), (-1.024, .85), (-1.028, 1.15), (-1.035, 1.166), (-1.02, 1.176), (-1.0, 1.168), (-.994, 1.13), (-.997, .75), (-.993, .35), (-.995, .002, K)], AP, .9, 7)
    s.glaze(E_, "truck-rail-shade", "truck", [(-1.01, .14), (-.999, .14), (-1.0, .5), (-1.002, .95), (-1.01, .7), (-1.013, .35)], AZ, .68, 7.1)
    s.wash(E_, "truck-toe", "truck", [(-1.02, 0, K), (-1.02, .016, K), (-.85, .013), (-.68, .012, K), (-.679, .001, K), (-.85, .001)], AZ, .68, 6.9, role="texture")
    for k, y in enumerate((.278, .648, 1.028)): s.glaze(E_, f"truck-bar-{k}", "truck", [(-.997, y - .02), (-.981, y - .02), (-.98, y + .02), (-.996, y + .021)], AZ, .68, 6.95, curve=False)
    s.wash(E_, "truck-grip", "truck", [(-1.15, 1.161), (-1.151, 1.183), (-1.1, 1.189), (-1.035, 1.187), (-1.03, 1.17), (-1.04, 1.158), (-1.1, 1.157)], NT, .5, 7.2, role="texture")
    s.wash(E_, "wheel", "truck", ring(-1.02, .108, [.108, .106, .109, .107, .108, .107, .108, .106]), NT, .5, 8)
    s.glaze(E_, "wheel-shade", "truck", [(-1.05, .014), (-1.0, .009), (-.945, .04), (-.921, .1), (-.935, .15), (-.946, .1), (-.975, .05), (-1.01, .03)], SE, .45, 8.1)
    s.glaze(E_, "wheel-hub", "truck", ring(-1.021, .11, [.044, .041, .046, .042, .045]), PA, .95, 8.2)
    s.glaze(E_, "wheel-axle", "truck", ring(-1.018, .107, [.015, .014, .016, .014]), NT, .55, 8.3)
    s.glaze(E_, "truck-chip", "truck", [(-1.024, .79), (-1.006, .8), (-1.004, .85), (-1.014, .88), (-1.025, .84)], BS, .6, 7.2)

    for side, z in (("r", -.17), ("l", .17)):
        way(p, (F_, P_), f"truck-rail-{side}", "truck", "red", (0, .4, 2), (-1.01, .0, z, .015), (-1.012, .6, z * 1.01, .0155), (-1.01, 1.158, z, .015), line=True)
        way(p, (P_,), f"truck-grip-{side}", "truck", "tyre", (0, 0, 2.05), (-1.15, 1.173, z, .015), (-1.07, 1.173, z * 1.01, .0165), (-.996, 1.17, z, .015))
        way(p, (F_, P_), f"wheel-{side}", "truck", "tyre", (0, .5, 1.9), (-1.02, .108, z * 1.265, .108), (-1.02, .108, z * 1.42, .11), (-1.02, .108, z * 1.558, .107), line=True)
    way(p, (P_,), "truck-axle", "truck", "cap", (0, 0, 1.8), (-1.02, .108, -.21, .012), (-1.02, .108, .21, .012))
    s.wash(P_, "truck-toe", "truck", [(-.995, -.185, K), (-.993, 0), (-.995, .184, K), (-.84, .187), (-.682, .184, K), (-.68, 0), (-.681, -.186, K), (-.84, -.183)], AP, .9, 1.7)
    s.glaze(P_, "truck-toe-shade", "truck", [(-.9, -.17), (-.79, -.174), (-.69, -.173, K), (-.692, -.04), (-.694, .09), (-.72, -.02), (-.765, -.11)], AZ, .68, 1.75)
    way(p, (P_,), "truck-bars", "truck", "red2", (0, 0, 1.85), (-.988, 1.028, -.185, .0095), (-.987, 1.028, 0, .011), (-.988, 1.028, .185, .0095))

    s.wash(F_, "pallet", "pallet", [(-.4, 0, K), (-.402, .07), (-.4, .144, K), (-.256, .143, K), (-.255, .122, K), (-.215, .122, K), (-.213, .144, K), (-.114, .143, K), (-.113, .123, K), (-.073, .122, K), (-.072, .144, K), (.072, .143, K), (.073, .122, K), (.114, .123, K), (.115, .144, K), (.213, .143, K), (.215, .122, K), (.255, .122, K), (.256, .144, K), (.4, .143, K), (.402, .07), (.4, 0, K), (.3, .001, K), (.299, .1, K), (.18, .102), (.073, .1, K), (.072, 0, K), (-.073, .001, K), (-.072, .1, K), (-.19, .098), (-.3, .1, K), (-.299, 0, K)], OP, .88, 3.4)
    s.glaze(F_, "pallet-shade", "pallet", [(-.29, .104), (0, .105), (.392, .103), (.39, .117), (.2, .113), (-.1, .117)], YO, .68, 3.42)
    for k, block_ in enumerate(([(-.345, .006), (-.306, .006), (-.306, .098), (-.33, .09), (-.332, .04)], [(.01, .006), (.066, .007), (.066, .098), (.035, .092), (.038, .04)], [(.34, .006), (.393, .007), (.393, .098), (.366, .09), (.368, .04)])):
        s.glaze(F_, f"block-shade-{k}", "pallet", block_, (BS, YO, YO)[k], (.55, .7, .7)[k], 3.44)
    s.pencil(F_, "block-rings", "pallet", [(-.05, .03), (-.03, .062), (.0, .07), (.025, .055)], 3.46)
    bar(p, (F_,), "leg-r", "strap-leg-r", "strap", .8, (0, 0, 0, .025, .004), (.5, 0, .001, .0245, .004), (1.0817, 0, 0, .025, .004), line=False)
    bar(p, (F_,), "ratchet", "strap-leg-r", "cap", .9, (.3, .017, 0, .03, .015), (.42, .017, 0, .031, .015))
    veil(p, (F_, P_), "ring", "tank", "cover", (0, 3.25, 2.1), [(0, .144, 0, .22, .22), (0, .196, 0, .22, .221)], line=True)
    veil(p, (F_,), "ring-shade", "tank", "cover2", 3.27, [(.05, .15, .12, .15, .092), (.05, .19, .14, .15, .07)])
    CASE = [(0, .194, 0, .3, .3), (0, .5, .0015, .3, .3025), (0, .9, -.0015, .3, .2985), (0, 1.35, .001, .3, .302), (0, 1.804, 0, .3, .3)]
    for k in "ab": veil(p, (F_, P_), f"casing-paper-{k}", "tank", "bare", 2.9, CASE)
    veil(p, (F_, P_), "casing", "tank", "casing", 3, CASE, line=True)
    veil(p, (F_,), "casing-veil", "tank", "veil", 3.1, [(.15, .2, .15, .14, .14), (.15, .45, .175, .14, .117), (.15, .8, .205, .14, .088), (.15, 1.2, .2, .14, .09), (.15, 1.55, .222, .14, .068), (.15, 1.795, .255, .14, .034)])
    veil(p, (F_,), "casing-deep", "tank", "deep", 3.2, [(.16, .205, .215, .13, .072), (.16, .4, .245, .13, .046), (.16, .8, .262, .13, .029), (.16, 1.2, .272, .13, .018), (.16, 1.42, .284, .13, .004)])
    veil(p, (F_,), "casing-cool", "tank", "cool", 3.2, [(.155, .52, .15, .13, .004), (.155, .75, .19, .13, .026), (.155, 1.1, .205, .13, .03), (.155, 1.45, .215, .13, .018), (.155, 1.62, .232, .13, .004)])
    veil(p, (F_,), "casing-age", "tank", "age", 3.15, [(.15, 1.5, -.284, .1, .006), (.15, 1.62, -.268, .1, .022), (.15, 1.73, -.24, .1, .05), (.15, 1.794, -.2, .1, .09)])
    way(p, (F_,), "scratch-1", "tank", "line", 3.4, (.28, 1.62, .07, .003), (.28, 1.655, .11, .004), (.28, 1.675, .16, .003))
    way(p, (F_,), "scratch-2", "tank", "line", 3.4, (.28, .76, -.21, .003), (.28, .82, -.185, .004), (.28, .875, -.145, .003))
    way(p, (F_,), "hem", "tank", "line", 3.4, (.29, .214, -.294, .003), (.29, .212, 0, .0035), (.29, .215, .294, .003))
    way(p, (F_,), "rub", "tank", "veil", 3.4, (.29, 1.03, -.288, .012), (.29, 1.026, -.1, .014), (.29, 1.031, .1, .01))
    for name, z, low in (("a", -.02, .225), ("b", .035, .285)): way(p, (F_,), f"flange-run-{name}", "tank", "run", 3.5, (.3, .37, z, .019), (.3, .33, z + .002, .013), (.3, low + .03, z - .003, .01), (.3, low, z, .007))
    bar(p, (F_,), "neck", "flange", "flange", 3.7, (.03, 0, 0, .09, .09), (.09, 0, 0, .09, .0905))
    way(p, (F_,), "neck-shade", "flange", "rust", 3.72, (.36, .373, -.03, .006), (.36, .371, .02, .014), (.36, .392, .055, .016), (.36, .43, .074, .012), (.36, .465, .073, .005))
    bar(p, (F_,), "bore", "flange", "bore", 3.75, (.05, 0, 0, .061, .061), (.091, .001, 0, .062, .0605), line=False)
    way(p, (F_,), "bore-lime", "flange", "lime", 3.8, (.362, .415, -.042, .005), (.362, .397, -.015, .011), (.362, .396, .02, .01), (.362, .408, .04, .004))
    for k, a in enumerate((22, 74, 128, 177, 231, 283, 334)): way(p, (F_,), f"flange-hole-{k}", "flange", "pit", 3.82, (.355, .444 + .0755 * math.sin(math.radians(a)), .0755 * math.cos(math.radians(a)), .0075), (.362, .444 + .0755 * math.sin(math.radians(a)), .0755 * math.cos(math.radians(a)), .0075))
    bar(p, (F_,), "lid-shade", "cover", "rust", 3.95, (.016, -.03, .095, .052, .06), (.018, -.034, .1, .046, .054), line=False)
    bar(p, (F_,), "lid-light", "cover", "flange", 3.96, (.018, -.012, .078, .04, .05), (.019, -.012, .078, .038, .048), line=False)
    for k, (v, w) in enumerate(((.072, .092), (.055, .132), (-.068, .056), (.02, .0055))): bar(p, (F_,), f"lid-hole-{k}", "cover", "pit" if k < 3 else "cap2", 3.98, (.018, v, w, .0075, .0075), (.021, v, w, .0075, .0075), line=False)
    way(p, (F_,), "anode", "anode", "rod", 4, (.47, .164, -.2, .021), (.47, .164, -.176, .021), (.47, .164, -.175, .0145), (.47, .163, .05, .013), (.47, .164, .055, .0095), (.47, .164, .18, .009), (.47, .164, .185, .0055), (.47, .164, .3, .005), line=True)
    way(p, (F_,), "anode-shade", "anode", "rod2", 4.1, (.474, .157, -.14, .004), (.474, .156, 0, .0075), (.474, .158, .12, .005), (.474, .16, .29, .004))
    bar(p, (F_,), "dial-face", "dial", "face", 3.62, (.02, 0, 0, .029, .03), (.022, 0, 0, .029, .03), line=False)
    way(p, (F_,), "dial-needle", "dial", "rust", 3.64, (.318, 1.34, .003, .005), (.318, 1.36, -.015, .004))
    veil(p, (F_, P_), "cover-paper", "tank", "bare", (0, 2.3, 3.95), [(0, 1.804, 0, .3, .3), (0, 1.834, 0, .295, .295), (0, 1.864, 0, .24, .24)])
    veil(p, (F_, P_), "cover", "tank", "cover", (0, 2.35, 4), [(0, 1.804, 0, .3, .3), (0, 1.82, .001, .3, .302), (.001, 1.838, 0, .292, .293), (0, 1.855, -.001, .268, .268), (0, 1.864, 0, .24, .239)], line=True)
    veil(p, (F_, P_), "outlet", "tank", "cap", (0, 2.2, 5), [(0, 1.862, 0, .017, .017), (0, 1.8715, 0, .018, .017), (0, 1.872, 0, .025, .025), (0, 1.894, 0, .025, .025)], line=True)
    veil(p, (F_,), "cover-shade", "tank", "cover2", 2.4, [(.04, 1.81, .08, .18, .208), (.04, 1.827, .13, .17, .158), (.04, 1.846, .16, .14, .108), (.04, 1.856, .16, .12, .07)])
    veil(p, (F_,), "cover-core", "tank", "core", 2.45, [(.03, 1.811, .23, .07, .057), (.03, 1.828, .255, .06, .03), (.03, 1.84, .262, .04, .008)])
    bar(p, (F_, P_), "leg-l", "strap-leg-l", "strap", (0, 3.35, 2.5), (0, 0, 0, .025, .004), (.5, 0, .0015, .0245, .004), (1.0817, 0, 0, .025, .004), line=False)
    s.glaze(F_, "hoop", "strap-hoop", [(-.306, 1.045, K), (-.305, 1.093, K), (0, 1.09), (.305, 1.094, K), (.306, 1.044, K), (0, 1.04)], UP, .92, 3.3)
    s.glaze(F_, "hoop-shade", "strap-hoop", [(0, 1.046), (.301, 1.048), (.301, 1.088), (.18, 1.08), (.08, 1.062)], UM, .72, 3.32)

    boards = ((-.3275, .0725, [(-.6, -.4, K), (-.602, -.33), (-.6, -.256, K), (0, -.252), (.6, -.255, K), (.603, -.33), (.6, -.4, K), (.1, -.402)]), (-.16375, .05, [(-.6, -.213, K), (-.6, -.114, K), (-.1, -.117), (.6, -.114, K), (.601, -.214, K), (.1, -.21)]), (0, .0725, [(-.6, -.073, K), (-.603, 0), (-.6, .072, K), (0, .075), (.6, .072, K), (.602, 0), (.6, -.072, K), (.1, -.07)]), (.16375, .05, [(-.6, .114, K), (-.601, .213, K), (0, .21), (.6, .214, K), (.6, .114, K), (0, .117)]), (.3275, .0725, [(-.6, .255, K), (-.602, .33), (-.6, .4, K), (0, .403), (.6, .4, K), (.603, .33), (.6, .255, K), (0, .258)]))
    for k, x in enumerate((-.5275, 0, .5275)):
        s.glaze(P_, f"cross-{k}", "pallet", [(x - .072, -.39, K), (x - .073, .39, K), (x + .072, .39, K), (x + .073, -.39, K)], YO, .75, 1, curve=False)
    for k, (_, _, board_) in enumerate(boards): s.wash(P_, f"deck-{k}", "pallet", board_, OP, .9, 1.2)
    s.glaze(P_, "deck-shade-0", "pallet", [(.05, -.388), (.35, -.391), (.589, -.389, K), (.588, -.275), (.53, -.33), (.35, -.365), (.18, -.375)], YO, .68, 1.3)
    s.glaze(P_, "deck-shade-2", "pallet", [(.33, -.06), (.47, -.063), (.588, -.062, K), (.586, .045), (.55, -.015), (.45, -.042)], YO, .68, 1.3)
    s.glaze(P_, "deck-shade-4", "pallet", [(.3, .265), (.5, .263), (.589, .265, K), (.587, .375), (.555, .31), (.45, .285)], BS, .5, 1.3)
    s.glaze(P_, "deck-shade-1", "pallet", [(-.5, -.206), (-.31, -.207), (-.27, -.185), (-.36, -.188)], YO, .68, 1.3)
    s.pencil(P_, "grain-0", "pallet", [(-.56, -.31), (-.44, -.318), (-.32, -.3)], 1.4)
    s.pencil(P_, "grain-2", "pallet", [(-.57, .02), (-.48, .01), (-.4, .026), (-.33, .018)], 1.4)
    s.pencil(P_, "grain-4", "pallet", [(-.55, .34), (-.4, .333), (-.2, .345)], 1.4)
    way(p, (P_,), "anode", "anode", "rod", 2, (.47, .164, -.2, .021), (.47, .164, -.176, .021), (.47, .164, -.175, .0145), (.472, .164, .05, .013), (.47, .164, .055, .0095), (.469, .164, .18, .009), (.47, .164, .185, .0055), (.47, .164, .3, .005), line=True)
    way(p, (P_,), "anode-shade", "anode", "rod2", 2.1, (.477, .164, -.17, .007), (.478, .164, -.05, .0075), (.476, .164, .1, .005))
    s.wash(P_, "hoop", "strap-hoop", ring(0, 0, [.309, .307, .31, .308, .309, .307, .31, .308]), UM, .72, 2.55, role="texture", holes=[ring(0, 0, [.294, .295, .293, .295, .294, .296, .293, .295])])
    bar(p, (P_,), "leg-r", "strap-leg-r", "strap", 2.5, (0, 0, 0, .025, .004), (.5, 0, .0015, .0245, .004), (1.0817, 0, 0, .025, .004), line=False)
    bar(p, (P_,), "ratchet", "strap-leg-r", "cap", 2.6, (.3, .017, 0, .03, .015), (.36, .017, .001, .031, .015), (.42, .017, 0, .03, .015))
    bar(p, (P_,), "ratchet-shade", "strap-leg-r", "cap2", 2.65, (.32, .034, -.014, .011, .004), (.41, .034, -.015, .012, .004), line=False)
    way(p, (P_,), "cover-shade", "tank", "cover2", 4.1, (-.12, 1.864, -.25, .005), (-.02, 1.864, -.225, .032), (.1, 1.864, -.18, .058), (.18, 1.864, -.09, .068), (.215, 1.864, .02, .052), (.245, 1.864, .12, .008))
    way(p, (P_,), "cover-core", "tank", "core", 4.2, (.05, 1.865, -.262, .004), (.14, 1.865, -.222, .016), (.21, 1.865, -.153, .02), (.258, 1.865, -.06, .005))
    for k, (a, b) in enumerate((((-.07, .07), (-.16, .165)), ((.075, .07), (.15, .16)), ((-.07, -.075), (-.155, -.165)), ((.07, -.07), (.14, -.15)))): way(p, (P_,), f"cover-rib-{k}", "tank", "line", 4.3, (a[0], 1.866, a[1], .003), (.5 * (a[0] + b[0]) + .004, 1.866, .5 * (a[1] + b[1]), .004), (b[0], 1.866, b[1], .003))
    pen(p, .13)

    for k, (z, half) in enumerate(((-.3275, .1445), (-.16375, .1), (0, .145), (.16375, .1), (.3275, .1445))): wood(p, f"deck-{k}", (1.2, .022, half), (0, .133, z))
    for k, x in enumerate((-.5275, 0, .5275)):
        wood(p, f"cross-{k}", (.145, .022, .796), (x, .111, 0), YO, .7, "texture")
        for j, (z, half) in enumerate(((-.35, .1), (0, .145), (.35, .1))): wood(p, f"block-{k}{j}", (.143, .08, half - .004), (x, .061, z), YO if (k + j) % 2 else OP, .72 if (k + j) % 2 else .88)
    for k, (z, half) in enumerate(((-.35, .1), (0, .145), (.35, .1))): wood(p, f"bottom-{k}", (1.198, .022, half), (0, .011, z))
    p.add(cut("deck-touch-0", "pallet", PI, YO, [(-.392, .7), (-.394, 1.0), (-.391, 1.192), (-.27, 1.193), (-.33, 1.13), (-.365, .95)], "zx", .142, .1475, role="texture", tone=.68), cut("deck-touch-4", "pallet", PI, BS, [(.262, .9), (.264, 1.192), (.38, 1.192), (.31, 1.155), (.285, 1.05)], "zx", .142, .1475, role="texture", tone=.5))
    spun(p, "ring", "tank", "cover2", [[0, .205], [0, .22], [.052, .221], [.052, .205], [0, .205]], role="texture")
    spun(p, "casing", "tank", "casing", [[.05, 0], [.05, .3], [.4, .3015], [.8, .2995], [1.25, .301], [1.66, .3], [1.66, 0]])
    moon(p, "casing-veil", "veil", 72, (.056, .035, .272), (.35, .045, .263), (.8, .06, .247), (1.2, .055, .252), (1.5, .08, .227), (1.652, .12, .186))
    moon(p, "casing-deep", "deep", 88, (.058, .1, .212), (.35, .13, .182), (.7, .17, .141), (1.05, .2, .11), (1.28, .24, .066))
    moon(p, "casing-cool", "cool", 22, (.056, .1, .209), (.25, .12, .187), (.6, .15, .156), (1.0, .17, .136), (1.4, .2, .104), (1.6, .24, .06))
    moon(p, "casing-age", "age", 215, (1.3, .24, .064), (1.42, .19, .114), (1.55, .14, .165), (1.655, .1, .205))
    spun(p, "cover", "tank", "cover", [[1.655, 0], [1.655, .301], [1.676, .302], [1.695, .292], [1.711, .268], [1.72, .238], [1.7215, 0]])
    moon(p, "cover-shade", "cover2", -42, (1.662, .13, .1785), (1.69, .135, .168), (1.706, .14, .146))
    p.add(cut("cover-pool", "tank", CP, NT, [(.07, -.222), (-.03, -.226), (-.13, -.188), (-.205, -.1), (-.224, .02), (-.196, .115), (-.176, .03), (-.13, -.06), (-.05, -.142)], "yz", 1.712, 1.728, role="texture", tone=.62))
    spun(p, "outlet", "tank", "cap", [[1.715, 0], [1.715, .017], [1.728, .017], [1.728, .025], [1.75, .024], [1.75, 0]])
    spun(p, "neck", "flange", "rust", [[-.02, .061], [-.02, .07], [.076, .07], [.076, .061], [-.02, .061]], role="texture")
    spun(p, "neck-rim", "flange", "flange", [[.074, .061], [.074, .09], [.089, .0905], [.09, .061], [.074, .061]])
    spun(p, "bore", "flange", "bore", [[.03, 0], [.03, .0625], [.052, .0625], [.052, 0]])
    p.add(blob("bore-lime", "flange", TI, PA, (.066, -.054, .004), (.018, .008, .034), role="texture", tone=.9))
    p.add(cut("neck-bloom", "flange", FS, BS, [(-.071, -.03), (-.086, 0), (-.074, .046), (-.045, .074), (-.0, .086), (.02, .078), (-.012, .068), (-.05, .045), (-.066, .01)], "yz", .088, .093, role="texture", tone=.66))
    for k, a in enumerate((22, 74, 128, 177, 231, 283, 334)): p.add(blob(f"flange-hole-{k}", "flange", TI, SE, (.09, .0755 * math.sin(math.radians(a)), .0755 * math.cos(math.radians(a))), (.004, .008, .008), role="detail", tone=.45))
    spun(p, "lid", "cover", "flange", [[0, 0], [0, .09], [.012, .0895], [.012, 0]], origin=(0, 0, .075))
    p.add(cut("lid-bloom", "cover", FS, BS, [(-.078, .06), (-.075, .11), (-.04, .148), (.012, .157), (.03, .143), (-.005, .125), (-.03, .095), (-.055, .075)], "yz", .011, .0165, role="texture", tone=.66), blob("lid-bolt", "cover", ZN, NT, (.013, 0, 0), (.008, .009, .009), role="detail", tone=.55))
    for k, (v, w) in enumerate(((.072, .092), (.055, .132), (-.068, .056), (.066, .04))): p.add(blob(f"lid-hole-{k}", "cover", TI, SE, (.0125, v, w), (.004, .008, .008), role="detail", tone=.45))
    for k, (w, low) in enumerate(((-.02, .082), (.035, .14))): p.add(stroke(f"flange-run-{k}", "tank", FS, BP, (.225, -.298, w), (low, -.3, w), .013, .006, role="texture", tone=.85))
    spun(p, "dial", "dial", "cap", [[0, 0], [0, .04], [.018, .0405], [.018, 0]])
    spun(p, "dial-face", "dial", "face", [[.015, 0], [.015, .03], [.021, .03], [.021, 0]], role="texture")
    p.add(stroke("dial-needle", "dial", FS, BS, (.022, -.004, .003), (.022, .016, -.015), .004, .003, role="detail", tone=.6))
    for name, u, low in (("cold", .12, .064), ("return", .3, .17), ("flow", .8, .69), ("circulation", 1.1, .975)):
        spun(p, f"cap-{name}", "tank", "cap", [[-.36, 0], [-.36, .025], [-.335, .025], [-.335, .0175], [-.285, .0175], [-.285, 0]], axis=(0, 0, 1), origin=(u, 0, 0))
        p.add(stroke(f"run-{name}", "tank", FS, BP, (u - .02, 0, -.3), (low, .002, -.301), .013, .006, role="texture", tone=.85))
        p.add(blob(f"cap-{name}-shade", "tank", ZN, NT, (u - .006, -.009, -.3485), (.019, .017, .013), role="texture", tone=.58))
    moon(p, "plate", "age", -62, (1.286, .1, .2045), (1.34, .1, .205), (1.402, .1, .2045))
    spun(p, "hoop", "strap-hoop", "strap", [[.9, .3], [.9, .3065], [.95, .3065], [.95, .3], [.9, .3]])
    for side in "lr": block(p, f"leg-{side}", f"strap-leg-{side}", "strap", (1.081, .006, .05), (.5408, 0, 0))
    block(p, "ratchet", "strap-leg-r", "cap", (.12, .03, .06), (.36, .018, 0), round=.006)
    block(p, "ratchet-lever", "strap-leg-r", "cap2", (.085, .012, .042), (.375, .036, 0), role="texture", round=.004)
    spun(p, "anode", "anode", "rod", [[-.2, 0], [-.2, .02], [-.178, .02], [-.176, .014], [.05, .012], [.056, .009], [.18, .009], [.186, .0045], [.3, .0045], [.3, 0]], axis=(0, 0, 1), origin=(0, .02, 0))
    p.add(stroke("anode-shade", "anode", MG, NT, (.006, .0165, -.15), (.005, .018, .13), .011, .006, role="texture", tone=.55))
    for side, z in (("r", -.17), ("l", .17)):
        block(p, f"truck-rail-{side}", "truck", "red", (1.158, .03, .03), (.471, -.01, z), round=.005)
        p.add(stroke(f"truck-rail-{side}-shade", "truck", TS, AZ, (.08, -.017, z + .008), (.72, -.018, z + .009), .012, .007, role="texture", tone=.68))
        block(p, f"truck-grip-{side}", "truck", "tyre", (.03, .155, .031), (1.065, .0525, z), round=.01)
        q = 1 if z > 0 else -1
        spun(p, f"wheel-{side}", "truck", "tyre", [[q * .215, .04], [q * .215, .1], [q * .223, .108], [q * .257, .108], [q * .265, .1], [q * .265, .04], [q * .215, .04]][::q], axis=(0, 0, 1))
        spun(p, f"wheel-{side}-hub", "truck", "hub", [[q * .206, 0], [q * .206, .043], [q * .26, .043], [q * .26, 0]][::q], axis=(0, 0, 1), role="texture")
        p.add(blob(f"wheel-{side}-shade", "truck", RU, SE, (-.052, -.045, q * .24), (.044, .05, .0285), role="texture", tone=.45))
    p.add(blob("truck-chip", "truck", TS, BS, (.72, -.01, -.17), (.05, .0165, .0165), role="texture", tone=.6))
    for k, u in enumerate((.17, .54, .92)): block(p, f"truck-bar-{k}", "truck", "red2", (.04, .015, .37), (u, -.0325, 0), role="texture", round=.004)
    block(p, "truck-toe", "truck", "red", (.01, .315, .37), (-.103, -.1825, 0))
    block(p, "truck-toe-shade", "truck", "red2", (.006, .16, .24), (-.0965, -.255, -.05), role="texture")
    spun(p, "truck-axle", "truck", "cap", [[-.206, 0], [-.206, .012], [.206, .012], [.206, 0]], axis=(0, 0, 1))


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.2, 0), (-.6, .008), (.1, 0), (.75, .004), (.86, -.02), (.3, -.05), (-.5, -.042), (-1.14, -.03)])
    s.ground(F_, "ground", ROOT, [(-.45, 0), (.1, .008), (.5, 0), (.62, -.018), (.2, -.052), (-.38, -.036)])
    s.ground(P_, "ground", ROOT, [(-.35, -.38), (.3, -.39), (.59, -.36), (.6, .22), (.66, -.05), (.68, -.42), (.3, -.48), (-.2, -.45)])
    s.ground(P_, "ground-truck", ROOT, [(-1.1, -.255), (-.8, -.25), (-.68, -.12), (-.64, -.24), (-.8, -.32), (-1.05, -.315)])
    bar(p, (E_,), "leg-l", "strap-leg-l", "strap", .5, (0, 0, 0, .025, .014), (1.075, 0, 0, .025, .015), line=False)
    s.wash(E_, "pallet", "pallet", [(-.6, 0, K), (-.604, .08), (-.6, .144, K), (0, .148), (.6, .144, K), (.603, .06), (.6, 0, K), (0, .004)], OP, .88, 1, holes=[[(-.455, .025, K), (-.457, .1, K), (-.26, .1), (-.073, .098, K), (-.072, .024, K)], [(.073, .024, K), (.072, .1, K), (.27, .098), (.456, .1, K), (.455, .025, K)]])
    s.glaze(E_, "pallet-shade", "pallet", [(-.2, .108), (.2, .106), (.47, .1), (.505, .015, K), (.586, .013, K), (.588, .124, K), (.3, .13), (.0, .122)], YO, .68, 1.1)
    s.glaze(E_, "block-shade", "pallet", [(-.01, .012), (.062, .012), (.062, .1), (.02, .092)], YO, .7, 1.15)
    way(p, (E_,), "anode", "anode", "rod2", 1.5, (.47, .166, -.2, .022), (.47, .166, -.16, .022))
    s.wash(E_, "ring", "tank", [(-.22, .144, K), (-.221, .2, K), (.221, .2, K), (.22, .144, K)], NT, .55, 2, role="texture", curve=False)
    bar(p, (E_, P_), "dial", "dial", "cap2", (2.3, 0, 3.2), (0, 0, 0, .04, .04), (.022, 0, 0, .04, .04), line=False)
    bar(p, (E_, P_), "neck", "flange", "flange", (2.4, 0, 3.2), (-.01, 0, 0, .088, .088), (.045, 0, 0, .09, .091), (.09, 0, 0, .09, .09))
    bar(p, (E_, P_), "neck-shade", "flange", "rust", (2.45, 0, 3.22), (.036, -.04, -.03, .034, .045), (.084, -.045, -.03, .036, .045), line=False)
    bar(p, (E_, P_), "lid", "cover", "rust", (2.5, 0, 3.25), (0, 0, .075, .088, .089), (.024, 0, .075, .09, .09), line=False)
    CASE_E = [(-.3, .194, K), (-.304, .7), (-.297, 1.25), (-.3, 1.804, K), (0, 1.808), (.3, 1.804, K), (.303, 1.2), (.297, .65), (.3, .194, K), (0, .19)]
    for k in "ab": s.glaze(E_, f"casing-paper-{k}", "tank", CASE_E, PA, .95, 2.8)
    s.wash(E_, "casing", "tank", CASE_E, PA, .95, 3)
    s.glaze(E_, "casing-veil", "tank", [(.0, .212), (.14, .209), (.284, .211, K), (.288, .65), (.286, 1.3), (.284, 1.785), (.22, 1.7), (.155, 1.35), (.12, .9), (.06, .5)], NP, .84, 3.1)
    s.glaze(E_, "casing-deep", "tank", [(.13, .215), (.2, .214), (.281, .215, K), (.285, .6), (.285, 1.0), (.279, 1.4, K), (.255, 1.0), (.222, .6), (.18, .35)], NT, .6, 3.2)
    s.glaze(E_, "casing-age", "tank", [(-.282, 1.54), (-.23, 1.68), (-.09, 1.783), (-.19, 1.787), (-.285, 1.786, K), (-.286, 1.66)], OP, .75, 3.15)
    s.pencil(E_, "seam", "tank", [(-.135, .205), (-.14, .7), (-.133, 1.25), (-.137, 1.79)], 3.4)
    s.pencil(E_, "scratch", "tank", [(-.23, 1.16), (-.2, 1.23), (-.155, 1.29)], 3.4)
    s.glaze(E_, "plate", "tank", [(.05, 1.44), (.052, 1.56), (.2, 1.555), (.195, 1.438)], OP, .9, 3.4, curve=False)
    for name, y, run in (("cold", .264, .05), ("return", .444, .14), ("flow", .944, .13), ("circulation", 1.244, .13)):
        if name != "cold": s.glaze(E_, f"run-{name}", "tank", [(-.018, y - .01), (.021, y - .01), (.012, y - run), (-.012, y - run - .006)], BP if name == "return" else OP, .88, 3.5)
        bar(p, (E_, F_, P_), f"cap-{name}", "tank", "cap2", (4, 1.6, 3.2), (y - .144, 0, -.285, .026, .026), (y - .144, 0, -.36, .027, .026), line=False)
    COVER_E = [(-.3, 1.804, K), (-.297, 1.838), (-.235, 1.864), (-.03, 1.867, K), (-.028, 1.893, K), (.029, 1.893, K), (.03, 1.866, K), (.24, 1.864), (.3, 1.836), (.3, 1.804, K), (0, 1.808)]
    s.glaze(E_, "cover-paper", "tank", COVER_E, PA, .95, 3.6)
    s.wash(E_, "cover", "tank", COVER_E, NP, .85, 3.7)
    s.glaze(E_, "cover-shade", "tank", [(-.08, 1.815), (.285, 1.814), (.27, 1.842), (.21, 1.853), (.07, 1.846)], NT, .64, 3.8)
    s.glaze(E_, "hoop", "strap-hoop", [(-.307, 1.043, K), (-.306, 1.095, K), (0, 1.091), (.306, 1.095, K), (.307, 1.044, K), (0, 1.039)], UM, .72, 5)
    bar(p, (E_,), "leg-r", "strap-leg-r", "strap", 6, (0, 0, 0, .025, .014), (1.075, 0, 0, .025, .015), line=False)
    bar(p, (E_,), "ratchet", "strap-leg-r", "cap2", 6.1, (.295, .02, 0, .03, .02), (.36, .024, 0, .03, .025), (.425, .02, 0, .03, .02), line=False)
    s.glaze(E_, "truck-rail", "truck", [(-1.028, .01, K), (-1.03, .6), (-1.026, 1.165, K), (-.992, 1.165, K), (-.996, .55), (-.991, .01, K)], AP, .95, 7)
    s.glaze(E_, "truck-rail-shade", "truck", [(-1.018, .2), (-.99, .2), (-.993, .62), (-.997, 1.02), (-1.012, .7)], AZ, .68, 7.1)
    s.glaze(E_, "truck-toe", "truck", [(-1.0, 0, K), (-1.0, .028, K), (-.68, .024, K), (-.68, 0, K)], AZ, .68, 6.9)
    s.glaze(E_, "truck-grip", "truck", [(-1.15, 1.158, K), (-1.15, 1.19, K), (-1.0, 1.188, K), (-1.0, 1.157, K)], NT, .5, 7.2)
    s.wash(E_, "wheel", "truck", ring(-1.02, .108, [.108, .106, .109, .107, .108, .106, .108]), NT, .5, 8)
    s.glaze(E_, "wheel-shade", "truck", [(-1.04, .016), (-.97, .02), (-.924, .09), (-.94, .14), (-.96, .08), (-1.0, .045)], SE, .45, 8.1)
    s.glaze(E_, "wheel-hub", "truck", ring(-1.022, .111, [.04, .036, .041, .037, .039]), PA, .95, 8.2)

    for side, z in (("r", -.17), ("l", .17)):
        way(p, (F_, P_), f"truck-rail-{side}", "truck", "red2", (0, .4, 2), (-1.01, .0, z, .017), (-1.01, 1.158, z, .017))
        way(p, (P_,), f"truck-grip-{side}", "truck", "tyre", 2.05, (-1.15, 1.173, z, .018), (-.99, 1.173, z, .018))
        way(p, (F_, P_), f"wheel-{side}", "truck", "tyre", (0, .5, 1.9), (-1.02, .108, z * 1.27, .107), (-1.02, .108, z * 1.55, .107), line=True)
    s.wash(P_, "truck-toe", "truck", [(-.995, -.185, K), (-.995, .185, K), (-.682, .183, K), (-.68, -.185, K)], AP, .9, 1.7, curve=False)
    s.glaze(P_, "truck-toe-shade", "truck", [(-.88, -.164), (-.78, -.168), (-.698, -.167, K), (-.7, -.03), (-.704, .08), (-.745, -.06), (-.8, -.13)], AZ, .68, 1.75)
    way(p, (P_,), "truck-bars", "truck", "red2", 1.85, (-.988, 1.028, -.185, .015), (-.988, 1.028, .185, .015))
    s.wash(F_, "pallet", "pallet", [(-.4, 0, K), (-.402, .144, K), (0, .148), (.402, .144, K), (.4, 0, K), (.3, 0, K), (.298, .098, K), (.073, .1, K), (.072, 0, K), (-.072, 0, K), (-.074, .1, K), (-.298, .098, K), (-.3, 0, K)], OP, .88, 3.4)
    s.glaze(F_, "pallet-shade", "pallet", [(-.05, .104), (.388, .1), (.388, .126), (.2, .126), (.05, .12)], YO, .68, 3.42)
    s.glaze(F_, "block-shade", "pallet", [(.34, .012), (.389, .012), (.389, .1), (.355, .09)], YO, .7, 3.44)
    bar(p, (F_, P_), "leg-r", "strap-leg-r", "strap", (0, .8, 2.5), (0, 0, 0, .025, .004), (1.0817, 0, 0, .025, .004), line=False)
    bar(p, (F_, P_), "ratchet", "strap-leg-r", "cap2", (0, .9, 2.6), (.295, .02, 0, .032, .02), (.425, .02, 0, .032, .02), line=False)
    veil(p, (F_, P_), "ring", "tank", "cover2", (0, 3.25, 2.1), [(0, .144, 0, .22, .22), (0, .198, 0, .22, .22)])
    CASE = [(0, .194, 0, .3, .3), (0, .7, .002, .3, .303), (0, 1.25, -.002, .3, .299), (0, 1.804, 0, .3, .3)]
    for k in "ab": veil(p, (F_, P_), f"casing-paper-{k}", "tank", "bare", 2.9, CASE)
    veil(p, (F_, P_), "casing", "tank", "casing", 3, CASE, line=True)
    veil(p, (F_,), "casing-veil", "tank", "veil", 3.1, [(.15, .21, .16, .14, .124), (.15, .6, .2, .14, .086), (.15, 1.15, .205, .14, .079), (.15, 1.6, .235, .14, .05), (.15, 1.785, .258, .14, .026)])
    veil(p, (F_,), "casing-deep", "tank", "deep", 3.2, [(.16, .215, .22, .13, .062), (.16, .55, .25, .13, .036), (.16, 1.0, .262, .13, .023), (.16, 1.4, .279, .13, .005)])
    veil(p, (F_,), "casing-age", "tank", "age", 3.15, [(.15, 1.54, -.279, .1, .005), (.15, 1.68, -.254, .1, .03), (.15, 1.785, -.19, .1, .09)])
    way(p, (F_,), "scratch", "tank", "line", 3.4, (.28, .78, -.21, .005), (.28, .84, -.185, .006), (.28, .895, -.14, .005))
    way(p, (F_,), "flange-run", "tank", "run", 3.5, (.3, .37, .0, .028), (.3, .3, .004, .019), (.3, .23, -.002, .015))
    bar(p, (F_,), "neck", "flange", "flange", 3.7, (.03, 0, 0, .09, .09), (.09, 0, 0, .09, .0905))
    bar(p, (F_,), "bore", "flange", "bore", 3.75, (.05, 0, 0, .06, .06), (.091, .001, 0, .061, .06), line=False)
    way(p, (F_,), "bore-lime", "flange", "lime", 3.8, (.362, .413, -.035, .008), (.362, .402, 0, .015), (.362, .412, .033, .008))
    bar(p, (F_,), "lid", "cover", "flange", 3.9, (0, 0, .075, .09, .09), (.015, 0, .075, .089, .09))
    bar(p, (F_,), "lid-shade", "cover", "rust", 3.95, (.016, -.026, .094, .05, .056), (.018, -.028, .096, .048, .054), line=False)
    way(p, (F_,), "anode", "anode", "rod2", 4, (.47, .166, -.2, .022), (.47, .165, -.17, .022), (.47, .164, -.165, .016), (.47, .163, .3, .0125))
    bar(p, (F_,), "dial", "dial", "cap2", 3.6, (0, 0, 0, .04, .04), (.02, 0, 0, .04, .041), line=False)
    bar(p, (F_,), "dial-face", "dial", "face", 3.62, (.02, 0, 0, .025, .025), (.022, 0, 0, .025, .025), line=False)
    veil(p, (F_, P_), "cover-paper", "tank", "bare", (0, 2.3, 3.95), [(0, 1.804, 0, .3, .3), (0, 1.834, 0, .295, .295), (0, 1.864, 0, .24, .24)])
    veil(p, (F_, P_), "cover", "tank", "cover", (0, 2.35, 4), [(0, 1.804, 0, .3, .3), (0, 1.836, .001, .297, .298), (0, 1.864, 0, .24, .239)], line=True)
    veil(p, (F_, P_), "outlet", "tank", "cap2", (0, 2.2, 5), [(0, 1.862, 0, .029, .029), (0, 1.893, 0, .029, .029)])
    veil(p, (F_,), "cover-shade", "tank", "cover2", 2.4, [(.02, 1.814, .11, .27, .175), (.02, 1.835, .16, .25, .12), (.02, 1.852, .16, .22, .07)])
    s.glaze(F_, "hoop", "strap-hoop", [(-.307, 1.043, K), (-.306, 1.095, K), (0, 1.091), (.306, 1.095, K), (.307, 1.044, K), (0, 1.039)], UM, .72, 3.3)
    bar(p, (F_, P_), "leg-l", "strap-leg-l", "strap", (0, 3.35, 2.5), (0, 0, 0, .025, .004), (1.0817, 0, 0, .025, .004), line=False)

    s.glaze(P_, "cross", "pallet", [(-.59, -.39, K), (-.592, .39, K), (.59, .39, K), (.591, -.39, K)], YO, .8, 1, curve=False)
    for k, board_ in enumerate(([(-.6, -.4, K), (-.603, -.25, K), (0, -.247), (.6, -.25, K), (.602, -.4, K), (0, -.403)], [(-.6, -.215, K), (-.6, .073, K), (0, .077), (.6, .073, K), (.601, -.215, K), (0, -.21)], [(-.6, .108, K), (-.602, .4, K), (0, .403), (.6, .4, K), (.6, .108, K), (0, .111)])): s.wash(P_, f"deck-{k}", "pallet", board_, OP, .9, 1.2)
    s.glaze(P_, "deck-shade", "pallet", [(.1, -.382), (.35, -.385), (.583, -.383, K), (.581, -.27), (.5, -.33), (.32, -.355)], YO, .68, 1.3)
    s.glaze(P_, "deck-bloom", "pallet", [(.36, .124), (.48, .121), (.583, .123, K), (.58, .27), (.53, .185), (.45, .145)], YO, .68, 1.3)
    s.pencil(P_, "grain-0", "pallet", [(-.56, -.06), (-.45, -.075), (-.33, -.06)], 1.4)
    s.pencil(P_, "grain-1", "pallet", [(-.55, .27), (-.4, .262), (-.22, .275)], 1.4)
    way(p, (P_,), "anode", "anode", "rod2", 2, (.47, .166, -.2, .022), (.47, .165, -.17, .022), (.47, .164, -.165, .016), (.472, .163, .3, .0125))
    s.wash(P_, "hoop", "strap-hoop", ring(0, 0, [.314, .311, .315, .312, .314, .311, .315]), UM, .72, 2.55, role="texture", holes=[ring(0, 0, [.283, .285, .282, .286, .283, .285, .282])])
    way(p, (P_,), "cover-shade", "tank", "cover2", 4.1, (-.08, 1.864, -.24, .012), (.05, 1.864, -.2, .055), (.165, 1.864, -.1, .078), (.21, 1.864, .02, .05), (.235, 1.864, .11, .012))
    pen(p, .13)

    for k, (z, half) in enumerate(((-.3275, .145), (-.16375, .1), (0, .145), (.16375, .1), (.3275, .145))): wood(p, f"deck-{k}", (1.2, .024, half), (0, .132, z))
    for k, x in enumerate((-.5275, 0, .5275)):
        wood(p, f"cross-{k}", (.145, .024, .794), (x, .11, 0), YO, .7, "texture")
        for j, (z, half) in enumerate(((-.35, .098), (0, .143), (.35, .098))): wood(p, f"block-{k}{j}", (.143, .082, half), (x, .06, z), YO if j != 1 else OP, .72 if j != 1 else .88)
    for k, (z, half) in enumerate(((-.35, .1), (0, .145), (.35, .1))): wood(p, f"bottom-{k}", (1.198, .024, half), (0, .012, z))
    p.add(cut("deck-touch", "pallet", PI, YO, [(-.385, .7), (-.386, 1.185), (-.265, 1.186), (-.33, 1.1), (-.355, .92)], "zx", .14, .151, role="texture", tone=.68))
    spun(p, "ring", "tank", "cover2", [[0, 0], [0, .22], [.052, .22], [.052, 0]], role="texture")
    spun(p, "casing", "tank", "casing", [[.05, 0], [.05, .3], [.55, .302], [1.1, .2985], [1.66, .3], [1.66, 0]])
    moon(p, "casing-veil", "veil", 72, (.058, .045, .266), (.45, .06, .253), (.95, .07, .241), (1.4, .1, .212), (1.65, .16, .15))
    moon(p, "casing-deep", "deep", 88, (.06, .12, .197), (.45, .16, .157), (.9, .19, .126), (1.25, .25, .061))
    moon(p, "casing-cool", "cool", 22, (.058, .1, .213), (.5, .14, .172), (1.0, .17, .141), (1.5, .24, .07))
    moon(p, "casing-age", "age", 215, (1.38, .24, .067), (1.55, .15, .158), (1.655, .12, .188))
    spun(p, "cover", "tank", "cover", [[1.655, 0], [1.655, .3015], [1.69, .298], [1.72, .24], [1.722, 0]])
    moon(p, "cover-shade", "cover2", -42, (1.662, .13, .1825), (1.692, .135, .172), (1.706, .14, .15))
    p.add(cut("cover-pool", "tank", CP, NT, [(.06, -.214), (-.05, -.22), (-.165, -.152), (-.222, -.03), (-.2, .1), (-.165, .015), (-.1, -.085)], "yz", 1.71, 1.734, role="texture", tone=.62))
    spun(p, "outlet", "tank", "cap2", [[1.715, 0], [1.715, .029], [1.75, .028], [1.75, 0]], role="texture")
    spun(p, "neck", "flange", "flange", [[-.02, .06], [-.02, .09], [.09, .0905], [.09, .06], [-.02, .06]])
    spun(p, "bore", "flange", "bore", [[.03, 0], [.03, .062], [.05, .062], [.05, 0]])
    p.add(cut("neck-bloom", "flange", FS, BS, [(-.07, -.03), (-.087, .004), (-.072, .05), (-.035, .08), (.015, .086), (.022, .068), (-.03, .056), (-.062, .012)], "yz", .086, .098, role="texture", tone=.66))
    p.add(blob("bore-lime", "flange", TI, PA, (.066, -.05, .004), (.02, .013, .036), role="texture", tone=.9))
    spun(p, "lid", "cover", "flange", [[0, 0], [0, .09], [.015, .0895], [.015, 0]], origin=(0, 0, .075))
    p.add(cut("lid-bloom", "cover", FS, BS, [(-.078, .055), (-.074, .115), (-.035, .152), (.02, .157), (.0, .125), (-.035, .09)], "yz", .013, .023, role="texture", tone=.66))
    p.add(stroke("flange-run", "tank", FS, BP, (.22, -.297, 0), (.095, -.299, 0), .02, .012, role="texture", tone=.85))
    spun(p, "dial", "dial", "cap2", [[0, 0], [0, .04], [.018, .04], [.018, 0]], role="texture")
    spun(p, "dial-face", "dial", "face", [[.015, 0], [.015, .026], [.022, .026], [.022, 0]], role="texture")
    for name, u, low in (("cold", .12, .07), ("return", .3, .165), ("flow", .8, .68), ("circulation", 1.1, .98)):
        spun(p, f"cap-{name}", "tank", "cap" if name in ("return", "circulation") else "cap2", [[-.36, 0], [-.36, .0265], [-.285, .0265], [-.285, 0]], axis=(0, 0, 1), origin=(u, 0, 0))
        if name != "cold": p.add(stroke(f"run-{name}", "tank", FS, BP, (u - .02, 0, -.298), (low, .002, -.299), .019, .01, role="texture", tone=.85))
    moon(p, "plate", "age", -65, (1.294, .11, .197), (1.36, .11, .198), (1.414, .11, .197))
    spun(p, "hoop", "strap-hoop", "strap", [[.898, .299], [.898, .31], [.951, .31], [.951, .299], [.898, .299]])
    for side in "lr": block(p, f"leg-{side}", f"strap-leg-{side}", "strap", (1.081, .014, .05), (.5408, 0, 0))
    block(p, "ratchet", "strap-leg-r", "cap2", (.13, .042, .064), (.36, .021, 0), role="texture", round=.008)
    spun(p, "anode", "anode", "rod", [[-.2, 0], [-.2, .022], [-.168, .022], [-.165, .016], [.3, .0125], [.3, 0]], axis=(0, 0, 1), origin=(0, .022, 0))
    p.add(stroke("anode-shade", "anode", MG, NT, (.008, .018, -.13), (.006, .02, .15), .014, .01, role="texture", tone=.55))
    for side, z in (("r", -.17), ("l", .17)):
        q = 1 if z > 0 else -1
        block(p, f"truck-rail-{side}", "truck", "red", (1.158, .034, .034), (.471, -.01, z))
        p.add(stroke(f"truck-rail-{side}-shade", "truck", TS, AZ, (.1, -.018, z + .009), (.82, -.018, z + .009), .017, .011, role="texture", tone=.68))
        block(p, f"truck-grip-{side}", "truck", "tyre", (.034, .156, .036), (1.065, .052, z), round=.01)
        spun(p, f"wheel-{side}", "truck", "tyre", [[q * .207, 0], [q * .207, .1], [q * .218, .108], [q * .255, .108], [q * .265, .1], [q * .265, 0]][::q], axis=(0, 0, 1))
        spun(p, f"wheel-{side}-hub", "truck", "hub", [[q * .255, 0], [q * .255, .038], [q * .273, .038], [q * .273, 0]][::q], axis=(0, 0, 1), role="texture")
        p.add(blob(f"wheel-{side}-shade", "truck", RU, SE, (-.052, -.045, q * .238), (.043, .052, .034), role="texture", tone=.45))
    for k, u in enumerate((.17, .92)): block(p, f"truck-bar-{k}", "truck", "red2", (.045, .02, .37), (u, -.03, 0), role="texture")
    block(p, "truck-toe", "truck", "red", (.02, .315, .37), (-.098, -.1825, 0))
    block(p, "truck-toe-shade", "truck", "red2", (.012, .15, .22), (-.086, -.25, -.06), role="texture")


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.16, 0), (-.3, .012), (.72, 0), (.95, -.045), (.2, -.105), (-1.0, -.075)])
    s.ground(F_, "ground", ROOT, [(-.45, 0), (.2, .012), (.6, -.005), (.72, -.05), (.1, -.105), (-.36, -.07)])
    s.ground(P_, "ground", ROOT, [(-.3, -.37), (.58, -.37), (.59, .2), (.7, 0), (.74, -.42), (.3, -.52), (-.15, -.47)])
    s.wash(E_, "pallet", "pallet", [(-.6, 0, K), (-.606, .07), (-.6, .144, K), (0, .15), (.6, .143, K), (.605, .06), (.6, 0, K), (0, .006)], OP, .9, 1)
    s.glaze(E_, "pallet-shade", "pallet", [(-.25, .036), (.2, .034), (.565, .035, K), (.566, .115, K), (.3, .1), (.05, .072)], YO, .7, 1.1)
    s.glaze(E_, "ring", "tank", [(-.225, .144, K), (-.225, .2, K), (.225, .2, K), (.225, .144, K)], NT, .55, 2)
    bar(p, (E_, P_), "neck", "flange", "rust", (2.4, 0, 3.2), (-.01, 0, 0, .09, .09), (.09, 0, 0, .09, .091), line=False)
    bar(p, (E_, P_), "lid", "cover", "rust", (2.5, 0, 3.25), (0, 0, .075, .088, .09), (.034, 0, .075, .088, .09), line=False)
    CASE_E = [(-.3, .194, K), (-.306, .9), (-.299, 1.804, K), (.3, 1.804, K), (.304, 1.0), (.3, .194, K)]
    for k in "ab": s.glaze(E_, f"casing-paper-{k}", "tank", CASE_E, PA, .95, 2.8)
    s.wash(E_, "casing", "tank", CASE_E, PA, .95, 3)
    s.glaze(E_, "casing-veil", "tank", [(.02, .228), (.15, .224), (.266, .226, K), (.27, .75), (.268, 1.3), (.262, 1.755), (.185, 1.45), (.13, .85)], NP, .88, 3.1)
    s.glaze(E_, "casing-deep", "tank", [(.14, .234), (.262, .234, K), (.265, .6), (.264, 1.0), (.258, 1.35), (.218, .8)], NT, .62, 3.2)
    for name, y in (("cold", .264), ("return", .444), ("flow", .944), ("circulation", 1.244)): bar(p, (E_, F_, P_), f"cap-{name}", "tank", "cap2", (4, 1.6, 3.2), (y - .144, 0, -.285, .031, .031), (y - .144, 0, -.362, .031, .031), line=False)
    COVER_E = [(-.3, 1.8, K), (-.302, 1.828), (-.25, 1.868), (-.035, 1.87, K), (-.032, 1.894, K), (.034, 1.894, K), (.036, 1.87, K), (.25, 1.868), (.304, 1.828), (.3, 1.8, K)]
    s.glaze(E_, "cover", "tank", COVER_E, NT, .6, 3.7)
    s.glaze(E_, "truck-rail", "truck", [(-1.034, .01, K), (-1.03, .6), (-1.034, 1.19, K), (-.976, 1.19, K), (-.982, .6), (-.976, .01, K)], AZ, .68, 7)
    s.glaze(E_, "truck-toe", "truck", [(-1.0, 0, K), (-1.0, .05, K), (-.68, .044, K), (-.68, 0, K)], AZ, .68, 6.9)
    s.glaze(E_, "truck-grip", "truck", [(-1.15, 1.14, K), (-1.15, 1.194, K), (-1.0, 1.194, K), (-1.0, 1.14, K)], NT, .5, 7.2)
    s.glaze(E_, "wheel", "truck", ring(-1.02, .109, [.109, .106, .109, .107, .108, .106]), NT, .48, 8)
    s.glaze(E_, "wheel-shade", "truck", [(-1.05, .03), (-.97, .03), (-.935, .1), (-.96, .15), (-.99, .09)], SE, .45, 8.1)

    for side, z in (("r", -.1875), ("l", .1875)):
        way(p, (F_, P_), f"truck-rail-{side}", "truck", "red2", (0, .4, 2), (-1.0, .0, z, .028), (-1.0, 1.18, z, .028))
        way(p, (P_,), f"truck-grip-{side}", "truck", "tyre", 2.05, (-1.15, 1.168, z, .029), (-.99, 1.168, z, .029))
        way(p, (F_, P_), f"wheel-{side}", "truck", "tyre", (0, .5, 1.9), (-1.02, .108, z * 1.13, .106), (-1.02, .108, z * 1.415, .106))
    s.glaze(P_, "truck-toe", "truck", [(-.98, -.21, K), (-.985, .21, K), (-.68, .208, K), (-.678, -.21, K)], AP, .95, 1.7)
    s.glaze(P_, "truck-toe-shade", "truck", [(-.86, -.176), (-.71, -.178, K), (-.712, -.04), (-.716, .09), (-.775, -.07)], AZ, .68, 1.75)
    way(p, (P_,), "truck-bar", "truck", "red2", 1.85, (-1.0, .998, -.18, .03), (-1.0, .998, .18, .03))
    s.wash(F_, "pallet", "pallet", [(-.4, 0, K), (-.405, .144, K), (0, .15), (.404, .144, K), (.4, 0, K), (.3, 0, K), (.298, .095, K), (.075, .097, K), (.074, 0, K), (-.074, 0, K), (-.075, .096, K), (-.298, .095, K), (-.3, 0, K)], OP, .9, 3.4)
    s.glaze(F_, "pallet-shade", "pallet", [(-.02, .1), (.365, .03), (.37, .115), (.2, .12)], YO, .7, 3.42)
    veil(p, (F_, P_), "ring", "tank", "cover2", (0, 3.25, 2.1), [(0, .144, 0, .222, .222), (0, .2, 0, .222, .222)])
    CASE = [(0, .194, 0, .3, .3), (0, .95, .002, .3, .305), (0, 1.804, 0, .3, .3)]
    for k in "ab": veil(p, (F_, P_), f"casing-paper-{k}", "tank", "bare", 2.9, CASE)
    veil(p, (F_, P_), "casing", "tank", "casing", 3, CASE, line=True)
    veil(p, (F_,), "casing-veil", "tank", "veil", 3.1, [(.15, .225, .155, .14, .112), (.15, .8, .2, .14, .07), (.15, 1.4, .222, .14, .045), (.15, 1.75, .252, .14, .013)])
    veil(p, (F_,), "casing-deep", "tank", "deep", 3.2, [(.16, .23, .21, .13, .056), (.16, .7, .24, .13, .029), (.16, 1.3, .258, .13, .008)])
    bar(p, (F_,), "neck", "flange", "rust", 3.7, (.03, 0, 0, .092, .092), (.09, 0, 0, .092, .092), line=False)
    bar(p, (F_,), "bore", "flange", "bore", 3.75, (.05, 0, 0, .062, .06), (.092, 0, 0, .062, .061), line=False)
    bar(p, (F_,), "lid", "cover", "flange", 3.9, (0, 0, .075, .09, .09), (.03, 0, .075, .09, .09), line=False)
    bar(p, (F_,), "lid-shade", "cover", "rust", 3.95, (.031, -.022, .094, .05, .054), (.034, -.024, .096, .048, .052), line=False)
    way(p, (F_,), "flange-run", "tank", "run", 3.5, (.3, .37, .0, .036), (.3, .25, 0, .03))
    veil(p, (F_,), "cover", "tank", "cover2", 2.35, [(0, 1.8, 0, .3, .3), (0, 1.83, 0, .3, .302), (0, 1.869, 0, .25, .25), (0, 1.87, 0, .034, .034), (0, 1.894, 0, .034, .034)])
    veil(p, (P_,), "cover-paper", "tank", "bare", 3.95, [(0, 1.804, 0, .3, .3), (0, 1.864, 0, .25, .25)])
    veil(p, (P_,), "cover", "tank", "cover", 4, [(0, 1.804, 0, .3, .3), (0, 1.83, 0, .3, .302), (0, 1.866, 0, .25, .25)], line=True)
    way(p, (P_,), "cover-shade", "tank", "cover2", 4.1, (-.06, 1.866, -.21, .035), (.08, 1.866, -.15, .085), (.165, 1.866, -.03, .085), (.18, 1.866, .09, .035))
    s.wash(P_, "pallet", "pallet", [(-.6, -.4, K), (-.606, 0), (-.6, .4, K), (0, .406), (.6, .4, K), (.605, 0), (.6, -.4, K), (0, -.405)], OP, .9, 1)
    s.glaze(P_, "pallet-shade", "pallet", [(.03, -.35), (.3, -.362), (.562, -.36, K), (.565, -.1), (.558, .15), (.5, -.12), (.36, -.27)], YO, .7, 1.1)
    pen(p, .13)

    wood(p, "deck", (1.2, .046, .8), (0, .121, 0), round=.008)
    for k, (z, half) in enumerate(((-.35, .1), (0, .145), (.35, .1))): wood(p, f"runner-{k}", (1.196, .102, half), (0, .051, z), YO if k != 1 else OP, .72 if k != 1 else .88, round=.008)
    p.add(cut("deck-shade", "pallet", PI, YO, [(-.375, .65), (-.378, 1.175), (.1, 1.178), (-.14, 1.12), (-.29, .97)], "zx", .138, .16, role="texture", tone=.7))
    spun(p, "ring", "tank", "cover2", [[0, 0], [0, .222], [.056, .222], [.056, 0]], role="texture")
    spun(p, "casing", "tank", "casing", [[.05, 0], [.05, .3], [.8, .303], [1.66, .3], [1.66, 0]])
    moon(p, "casing-veil", "veil", 72, (.07, .06, .257), (.7, .08, .238), (1.25, .11, .205), (1.62, .18, .13))
    moon(p, "casing-deep", "deep", 88, (.07, .13, .195), (.6, .17, .155), (1.15, .25, .07))
    moon(p, "casing-cool", "cool", 22, (.065, .12, .2), (.7, .17, .15), (1.4, .25, .065))
    spun(p, "cover", "tank", "cover", [[1.655, 0], [1.655, .3], [1.69, .3], [1.724, .25], [1.725, .034], [1.75, .034], [1.75, 0]])
    moon(p, "cover-shade", "cover2", -42, (1.655, .13, .189), (1.7, .135, .178), (1.712, .14, .16))
    p.add(cut("cover-pool", "tank", CP, NT, [(.05, -.22), (-.1, -.21), (-.21, -.1), (-.222, .07), (-.14, -.02)], "yz", 1.71, 1.744, role="texture", tone=.62))
    spun(p, "neck", "flange", "rust", [[-.02, .06], [-.02, .092], [.09, .092], [.09, .06], [-.02, .06]], role="texture")
    spun(p, "bore", "flange", "bore", [[.03, 0], [.03, .062], [.055, .062], [.055, 0]])
    spun(p, "lid", "cover", "flange", [[0, 0], [0, .09], [.03, .09], [.03, 0]], origin=(0, 0, .075))
    p.add(cut("lid-bloom", "cover", FS, BS, [(-.078, .05), (-.07, .12), (-.02, .155), (.02, .15), (-.015, .1)], "yz", .026, .042, role="texture", tone=.66))
    p.add(stroke("flange-run", "tank", FS, BP, (.2, -.29, 0), (.1, -.29, 0), .036, .028, role="texture", tone=.85))
    for name, u in (("cold", .12), ("return", .3), ("flow", .8), ("circulation", 1.1)): spun(p, f"cap-{name}", "tank", "cap2", [[-.362, 0], [-.362, .031], [-.285, .031], [-.285, 0]], axis=(0, 0, 1), origin=(u, 0, 0), role="texture")
    for side, z in (("r", -.1875), ("l", .1875)):
        q = 1 if z > 0 else -1
        block(p, f"truck-rail-{side}", "truck", "red", (1.188, .055, .055), (.485, -.015, z))
        p.add(stroke(f"truck-rail-{side}-shade", "truck", TS, AZ, (.12, -.03, z + .012), (.8, -.028, z + .014), .029, .02, role="texture", tone=.68))
        block(p, f"truck-grip-{side}", "truck", "tyre", (.052, .15, .058), (1.06, .055, z), round=.012)
        spun(p, f"wheel-{side}", "truck", "tyre", [[q * .207, 0], [q * .207, .108], [q * .265, .108], [q * .265, 0]][::q], axis=(0, 0, 1))
        p.add(blob(f"wheel-{side}-shade", "truck", RU, SE, (-.045, -.045, q * .242), (.046, .055, .042), role="texture", tone=.45))
    block(p, "truck-bar", "truck", "red2", (.08, .035, .33), (.89, -.0175, 0), role="texture")
    block(p, "truck-toe", "truck", "red", (.044, .32, .42), (-.086, -.18, 0))
    block(p, "truck-toe-shade", "truck", "red2", (.02, .15, .25), (-.056, -.24, -.06), role="texture")


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.1, 0), (.1, .02), (1.1, -.03), (.5, -.2), (-.9, -.16)])
    s.ground(F_, "ground", ROOT, [(-.42, 0), (.2, .02), (.95, -.04), (.4, -.2), (-.3, -.15)])
    s.ground(P_, "ground", ROOT, [(-.25, -.36), (.58, -.36), (.72, .1), (.82, -.4), (.2, -.6)])
    s.glaze(E_, "pallet", "pallet", [(-.6, 0, K), (-.6, .15, K), (.6, .15, K), (.6, 0, K)], YO, .7, 1)
    bar(p, (E_, F_, P_), "neck", "flange", "rust", (2.4, 3.7, 3.2), (-.01, .02, 0, .09, .09), (.09, .02, 0, .088, .09), line=False)
    CASE_E = [(-.3, .146, K), (-.306, 1.0), (-.298, 1.83, K), (-.235, 1.892, K), (.24, 1.894, K), (.3, 1.832, K), (.305, 1.0), (.3, .146, K)]
    s.glaze(E_, "casing-paper", "tank", CASE_E, PA, .95, 2.8)
    s.wash(E_, "casing", "tank", CASE_E, PA, .95, 3)
    s.glaze(E_, "casing-shade", "tank", [(.02, .225), (.225, .225), (.23, 1.2), (.19, 1.7), (.09, .95)], NT, .55, 3.1)
    s.glaze(E_, "truck", "truck", [(-1.055, .02, K), (-1.055, 1.19, K), (-.98, 1.19, K), (-.98, .02, K)], AZ, .68, 7)
    s.glaze(E_, "wheel", "truck", ring(-1.018, .11, [.11, .108, .11, .11, .108]), NT, .48, 8)
    for side, q in (("r", -1), ("l", 1)): way(p, (F_, P_), f"wheel-{side}", "truck", "tyre", (0, .5, 1.9), (-1.02, .11, q * .2, .108), (-1.02, .11, q * .28, .108))
    s.glaze(F_, "truck", "truck", [(-.2, .02, K), (-.2, 1.19, K), (.2, 1.19, K), (.2, .02, K)], AZ, .68, .4)
    s.glaze(P_, "truck", "truck", [(-1.06, -.205, K), (-1.06, .205, K), (-.98, .205, K), (-.98, -.205, K)], AZ, .68, 2)
    s.glaze(F_, "pallet", "pallet", [(-.4, 0, K), (-.4, .15, K), (.4, .15, K), (.4, 0, K)], YO, .7, 3.4)
    CASE = [(0, .146, 0, .3, .3), (0, 1.0, 0, .3, .307), (0, 1.834, 0, .297, .3), (0, 1.894, 0, .24, .24)]
    veil(p, (F_, P_), "casing-paper", "tank", "bare", (0, 2.9, 3.9), CASE)
    veil(p, (F_, P_), "casing", "tank", "casing", (0, 3, 4), CASE, line=True)
    veil(p, (F_,), "casing-shade", "tank", "deep", 3.1, [(.15, .225, .125, .14, .1), (.15, .95, .165, .14, .06), (.15, 1.7, .2, .14, .025)])
    way(p, (P_,), "casing-shade", "tank", "deep", 4.1, (-.03, 1.9, -.15, .07), (.11, 1.9, -.1, .11), (.15, 1.9, .05, .07))
    s.glaze(P_, "pallet", "pallet", [(-.6, -.4, K), (-.6, .4, K), (.6, .4, K), (.6, -.4, K)], OP, .95, 1)
    s.glaze(P_, "pallet-shade", "pallet", [(.08, -.31), (.52, -.32, K), (.52, -.1), (.51, .12), (.38, -.13)], YO, .7, 1.1)
    pen(p, .13)

    wood(p, "deck", (1.2, .146, .8), (0, .073, 0), round=.02)
    p.add(cut("deck-shade", "pallet", PI, YO, [(-.36, .6), (-.36, 1.16), (.2, 1.16), (-.1, 1.08), (-.24, .9)], "zx", .12, .178, role="texture", tone=.7))
    spun(p, "casing", "tank", "casing", [[0, 0], [0, .3], [.85, .306], [1.69, .3], [1.75, .24], [1.75, 0]])
    moon(p, "casing-shade", "deep", 80, (.08, .13, .21), (.8, .17, .165), (1.55, .24, .08))
    moon(p, "casing-cool", "cool", 20, (.08, .16, .175), (.8, .2, .135), (1.45, .27, .055))
    spun(p, "neck", "flange", "rust", [[.01, 0], [.01, .09], [.09, .09], [.09, 0]], role="texture")
    block(p, "truck", "truck", "red", (1.17, .078, .41), (.497, 0, 0), round=.012)
    p.add(cut("truck-shade", "truck", TS, AZ, [(-.17, .0), (.17, .0), (.172, .95), (.08, .6), (-.05, .35)], "zx", -.075, -.03, role="texture", tone=.68))
    for side, q in (("r", -1), ("l", 1)): spun(p, f"wheel-{side}", "truck", "tyre", [[q * .2, 0], [q * .2, .108], [q * .28, .108], [q * .28, 0]][::q], axis=(0, 0, 1))


SHEETS = [
    (50, s50,
     [("The casing is bare paper with a yellowed corner; a grey veil, a cool strip and one narrow dark touch turn it from the light. The rusty flange with its sepia bore and the lid beside it make the figure eight low in the front view.", "Der Mantel ist blankes Papier mit einer vergilbten Ecke; ein grauer Schleier, ein kühler Streifen und ein schmaler dunkler Tupfer wenden ihn vom Licht ab. Der rostige Flansch mit seiner Bohrung in Sepia und der Deckel daneben bilden die Acht unten in der Vorderansicht."),
      ("Outer points on the sizes of the asset, edges bowed by 2 to 4 mm; strap painted 15 mm thick in the side view (true 3 mm), bolt holes 15 mm.", "Außenpunkte auf den Maßen des Objekts, Kanten um 2 bis 4 mm gebogen; Gurt in der Seitenansicht 15 mm dick gemalt (wahr 3 mm), Schraubenlöcher 15 mm."),
      ("The hoop is one band, the ratchet a block with one dark touch; the far rail and wheel of the truck are left out of the side view.", "Der Gurtring ist ein Band, die Ratsche ein Block mit einem dunklen Tupfer; Holm und Rad der Karre auf der fernen Seite fehlen in der Seitenansicht."),
      ("Hem lines but one, nails, two of the plate lines, dial ticks, sensor pocket.", "Falzlinien bis auf eine, Nägel, zwei Zeilen des Typenschilds, Skalenstriche, Fühlertasche.")],
     [("A turned casing with a faint swell; veil, cool strip and dark touch are smaller round bodies pushed 7 to 12 mm out of it. The flange is an open tube with a sepia ground and a lime crust.", "Ein gedrehter Mantel mit leichter Schwellung; Schleier, kühler Streifen und dunkler Tupfer sind kleinere runde Körper, die 7 bis 12 mm daraus vortreten. Der Flansch ist ein offenes Rohr mit einem Grund in Sepia und einer Kalkkruste."),
      ("Strap 6 mm thick instead of 3 mm, tube wall 9 mm.", "Gurt 6 mm statt 3 mm dick, Rohrwand 9 mm."),
      ("The type plate is a thin ochre leaf set into the curve; blocks and cross boards carry the full ochre.", "Das Typenschild ist ein dünnes ockerfarbenes Blatt in der Rundung; Klötze und Querbretter tragen den vollen Ocker."),
      ("Seam, scratches, grain and the ground wash.", "Naht, Kratzer, Maserung und die Bodenlavierung.")]),
    (100, s100,
     [("A white column under a dark cap, held by one blue line; flange, bore and lid stay three separate touches.", "Eine weiße Säule unter einer dunklen Kappe, gehalten von einer blauen Linie; Flansch, Bohrung und Deckel bleiben drei eigene Tupfer."),
      ("Strap 30 mm, caps 52 mm, truck rails 34 mm wide.", "Gurt 30 mm, Kappen 52 mm, Holme der Karre 34 mm breit."),
      ("Veil and one dark touch, no cool strip; five deck boards run into three; each cap is one touch.", "Schleier und ein dunkler Tupfer, kein kühler Streifen; fünf Deckbretter laufen zu dreien zusammen; jede Kappe ist ein Tupfer."),
      ("Bolt holes, dial needle, plate lines, ribs of the cover, block grain, chips.", "Schraubenlöcher, Zeiger, Zeilen des Typenschilds, Rippen der Abdeckung, Maserung der Klötze, Abplatzungen.")],
     [("The same column with three round touches 10 to 20 mm proud; open flange tube, lid and bloom as own bodies.", "Dieselbe Säule mit drei runden Tupfern, 10 bis 20 mm vorstehend; offenes Flanschrohr, Deckel und Rostblüte als eigene Körper."),
      ("Strap 14 mm thick, tube wall 30 mm.", "Gurt 14 mm dick, Rohrwand 30 mm."),
      ("Standing ring and wheels are solid, caps are plain cylinders.", "Standring und Räder sind massiv, Kappen sind einfache Zylinder."),
      ("Bolts, holes, needle, lever, axle, middle cross bar.", "Schrauben, Löcher, Zeiger, Hebel, Achse, mittlere Querstrebe.")]),
    (200, s200,
     [("One white mass with a grey fall of shadow and a dark cap; low at the front two rusty discs, one of them open.", "Eine weiße Masse mit grauem Schattenfall und dunkler Kappe; unten vorn zwei rostige Scheiben, eine davon offen."),
      ("Truck rails painted 56 mm wide, caps 62 mm.", "Holme der Karre 56 mm breit gemalt, Kappen 62 mm."),
      ("The pallet is one ochre wash; the truck is painted without a line; one rust run stands for all.", "Die Palette ist eine Ockerlavierung; die Karre ist ohne Linie gemalt; ein Rostläufer steht für alle."),
      ("Strap, anode, dial, plate and every pencil detail.", "Gurt, Anode, Thermometer, Typenschild und jedes Bleistiftdetail.")],
     [("Turned column with three touches 16 to 20 mm proud, a dark lens on the cap, an open flange tube and the lid beside it.", "Gedrehte Säule mit drei Tupfern, 16 bis 20 mm vorstehend, einer dunklen Linse auf der Kappe, einem offenen Flanschrohr und dem Deckel daneben."),
      ("Tube wall 32 mm, rails 55 mm.", "Rohrwand 32 mm, Holme 55 mm."),
      ("Deck and three runners, outer runners in full ochre.", "Deck und drei Kufen, die äußeren in vollem Ocker."),
      ("Strap, anode, dial, runs below the caps.", "Gurt, Anode, Thermometer, Läufer unter den Kappen.")]),
    (500, s500,
     [("A white column with a dark drop on an ochre dash, a red stroke behind it and one rust drop at its foot.", "Eine weiße Säule mit dunklem Tropfen auf einem Ockerstrich, dahinter ein roter Strich und ein Rosttropfen an ihrem Fuß."),
      ("Truck 75 mm wide in the side view, flange drop 180 mm.", "Karre in der Seitenansicht 75 mm breit, Flanschtropfen 180 mm."),
      ("Ring, casing and cover are one contour, the only one with a pencil line; frame and toe of the truck are one stroke.", "Ring, Mantel und Abdeckung sind eine Kontur, die einzige mit Bleistiftlinie; Rahmen und Schaufel der Karre sind ein Strich."),
      ("Lid, caps, runs, gaps of the pallet, all details.", "Deckel, Kappen, Läufer, Lücken der Palette, alle Details.")],
     [("One turned column with a dark and a cool touch 35 to 40 mm proud, a pallet block, a flat red truck on two wheels.", "Eine gedrehte Säule mit einem dunklen und einem kühlen Tupfer, 35 bis 40 mm vorstehend, ein Palettenblock, eine flache rote Karre auf zwei Rädern."),
      ("Truck frame 78 mm deep, wheels 80 mm wide.", "Karrenrahmen 78 mm tief, Räder 80 mm breit."),
      ("The flange is one rusty stub.", "Der Flansch ist ein rostiger Stumpf."),
      ("Lid, bore, caps, strap, runners.", "Deckel, Bohrung, Kappen, Gurt, Kufen.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
