"""🧯 Used refrigerant recovery cylinders in a chained steel pallet in aquarell at 1:50, 1:100, 1:200 and 1:500: six squat grey bottles as pale neutral washes with a dark turn-away, each under a wet ochre shoulder and an open guard, held by a line of galvanised blue; scale, hoses and recovery machine stand ahead. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, FLAT, text, ring, blob, soft, slab, lathe, cut
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-refrigerant-cylinders", "yard"
GE, YE, BR, HW, ZN, FK, HR, AL, AB, MH = "grey-enamel", "yellow-enamel", "brass", "handwheel-plastic", "galvanised-steel", "fork-steel", "hose-rubber", "platform-aluminium", "display-abs", "machine-housing"
NP, NT, YP, YO, UP, UM, SB, PA, SE, BS, AZ = "neutral-tint-pale", "neutral-tint", "yellow-ochre-pale", "yellow-ochre", "ultramarine-pale", "ultramarine", "shadow-blue", "paper", "sepia", "burnt-sienna", "alizarin"
INK = {"hose": (HR, NT, .5), "hose2": (HR, SE, .5), "chain": (ZN, NT, .55), "grip": (MH, SB, .8)}
NOTES = text("Six used refrigerant recovery cylinders chained in a galvanised pallet, painted wet: the scuffed grey bodies are pale neutral washes with one dark touch where they turn from the light, shoulders and open guards a running ochre, the pallet a pale ultramarine line, the hoses two strokes of the brush over the rear rail. Rust at foot rings and runners, torn labels and the rub mark of the chain stay as touches. The colours of handwheels and housing are those the realistic model names or a choice of the style.", "Sechs gebrauchte Kältemittel-Recyclingflaschen, angekettet in einer verzinkten Palette, nass gemalt: die verschrammten grauen Körper sind helle neutrale Lavierungen mit einem dunklen Tupfer, wo sie sich vom Licht abwenden, Schultern und offene Schutzkragen ein verlaufender Ocker, die Palette eine helle Ultramarinlinie, die Schläuche zwei Pinselstriche über dem hinteren Riegel. Rost an Fußringen und Kufen, zerrissene Etiketten und die Scheuerspur der Kette bleiben als Tupfer. Die Farben von Handrädern und Gehäuse nennt das realistische Modell oder wählt der Stil.")
REAR = (("cylinder-27-right", -.31), ("cylinder-27-mid", 0.0), ("cylinder-27-left", .31))
FRONT = (("cylinder-12-service", -.31), ("cylinder-12-mid", 0.0), ("cylinder-12-left", .31))


def at(cx, y0, points, sway=((0, 0),)):
    """🖐️ Lays hand-placed offsets round the axis of one bottle and lets the hand shake by the given millimetre pairs in turn."""
    return [(cx + q[0] + sway[i % len(sway)][0] / 1000, y0 + q[1] + sway[i % len(sway)][1] / 1000, *q[2:]) for i, q in enumerate(points)]


def pot(id, bone, material, swatch, axis, profile, **extra):
    """🏺 A body turned about the upright axis of a bottle: a loop is a shell, an open line is filled to the axis."""
    if profile[0] != profile[-1]: profile = [[profile[0][0], 0], *profile, [profile[-1][0], 0]]
    return lathe(id, bone, material, swatch, profile, [0, 1, 0], [axis, 0, 0], **extra)


def lens(id, bone, material, swatch, axis, rows, tone=.55):
    """🌘 The second touch of a round body: a smaller body pushed out of the bottle on the side away from the light, rows (height, ahead, left, radius)."""
    return soft(id, bone, material, swatch, [(axis + u, v, w, q, q) for v, u, w, q in rows], rot=FLAT, flow=2, role="texture", tone=tone)


def cheek(id, bone, axis, outer, inner, half, side, lo, hi):
    """🛡️ One cheek of the valve guard: a bent plate open to front and rear."""
    turn = [half * k for k in (-1, -.6, -.2, .2, .6, 1)]
    point = lambda q, a: (side * q * math.cos(math.radians(a)), axis + q * math.sin(math.radians(a)))
    return cut(id, bone, YE, YP, [point(outer, a) for a in turn] + [point(inner, a) for a in reversed(turn)], "zx", lo, hi, tone=.85)


def strokes(s, view, id, bone, rings, swatch, tone, z):
    """💧 Several separate touches of one brush load as one wash."""
    s.wash(view, id, bone, rings[0], swatch, tone, z, role="texture", holes=rings[1:])


def pen(p, mm):
    """✏️ One pen in paper millimetres for every pencil line of the page."""
    for shapes in p.s.views.values():
        for shape in shapes:
            if shape["role"] in ("body", "detail"): shape["penMm"] = mm


BIG_SHELL = [(-.125, 0, K), (-.126, .036), (-.142, .066), (-.149, .1), (-.15, .26), (-.149, .425, K), (-.07, .432), (.02, .418), (.09, .43), (.149, .425, K), (.151, .27), (.148, .1), (.141, .064), (.126, .036), (.125, 0, K), (0, -.001)]
BIG_SIDE = [(-.149, .425, K), (-.139, .452), (-.113, .473), (-.096, .479, K), (-.095, .514, K), (-.075, .518, K), (-.076, .592, K), (-.095, .597, K), (-.096, .606), (-.087, .613), (0, .615), (.088, .613), (.096, .605), (.095, .596, K), (.075, .593, K), (.074, .517, K), (.095, .515, K), (.096, .478, K), (.114, .472), (.14, .451), (.149, .425, K), (.09, .43), (.02, .418), (-.07, .432)]
BIG_FACE = [(-.149, .425, K), (-.139, .452), (-.113, .473), (-.095, .48, K), (-.096, .55), (-.095, .604), (-.087, .613), (0, .615), (.088, .613), (.096, .603), (.094, .55), (.096, .479, K), (.114, .472), (.14, .451), (.149, .425, K), (.09, .43), (.02, .418), (-.07, .432)]
BIG_HOLE = [(-.061, .517, K), (-.063, .56), (-.06, .594, K), (.005, .597), (.062, .594, K), (.06, .555), (.062, .516, K), (0, .514)]
SMALL_SHELL = [(-.1, 0, K), (-.101, .032), (-.11, .055), (-.114, .08), (-.115, .21), (-.114, .345, K), (-.05, .35), (.02, .339), (.07, .349), (.114, .345, K), (.116, .2), (.113, .078), (.109, .053), (.1, .03), (.1, 0, K), (0, -.001)]
SMALL_SIDE = [(-.114, .345, K), (-.106, .368), (-.092, .38), (-.085, .384, K), (-.085, .41, K), (-.066, .413, K), (-.067, .495, K), (-.085, .5, K), (-.086, .509), (-.078, .516), (0, .518), (.079, .516), (.086, .508), (.085, .5, K), (.066, .496, K), (.065, .412, K), (.085, .41, K), (.086, .383, K), (.093, .379), (.107, .366), (.114, .345, K), (.07, .349), (.02, .339), (-.05, .35)]
SMALL_FACE = [(-.114, .345, K), (-.106, .368), (-.092, .38), (-.085, .385, K), (-.086, .45), (-.085, .507), (-.078, .516), (0, .518), (.079, .516), (.086, .506), (.084, .45), (.086, .384, K), (.093, .379), (.107, .366), (.114, .345, K), (.07, .349), (.02, .339), (-.05, .35)]
SMALL_HOLE = [(-.054, .413, K), (-.056, .455), (-.053, .496, K), (.004, .499), (.055, .496, K), (.053, .45), (.055, .412, K), (0, .41)]
SWAY = {"cylinder-27-right": ((0, 0), (1, 2), (-1, -1), (2, 0), (-1, 1)), "cylinder-27-mid": ((0, 0), (-1, -2), (1, 1), (-2, 1)), "cylinder-27-left": ((0, 0), (2, 1), (-1, 2), (0, -2), (1, 0), (-1, -1)), "cylinder-12-service": ((0, 0), (1, -1), (-1, 2)), "cylinder-12-mid": ((0, 0), (-1, 1), (1, 0), (0, -1), (1, 2)), "cylinder-12-left": ((0, 0), (1, 1), (-2, 0), (1, -2))}


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.2, 0), (.25, .008), (.72, 0), (1.1, .006), (1.5, -.002), (2.24, .006), (2.29, -.018), (1.6, -.028), (1.1, -.022), (.5, -.032), (-.16, -.024)])
    s.ground(F_, "ground", ROOT, [(-.56, 0), (-.1, .008), (.3, 0), (.6, .005), (.64, -.018), (.2, -.032), (-.52, -.024)])
    s.ground(P_, "ground", ROOT, [(.1, -.47, K), (.65, -.47, K), (.652, .1), (.65, .36, K), (.712, .1), (.736, -.2), (.75, -.5), (.69, -.555), (.3, -.55), (.14, -.53)])
    s.ground(P_, "ground-machine", ROOT, [(1.82, -.43), (2.05, -.436), (2.19, -.43), (2.2, -.3), (2.23, -.36), (2.24, -.46), (2.1, -.48), (1.88, -.465)])
    for name, z in (("fork-right", -.18), ("fork-left", .18)):
        if z < 0: s.glaze(E_, name, "forks", [(-.14, .462, K), (-.081, .461, K), (-.083, .25), (-.08, .07), (-.05, .042), (.03, .04, K), (.03, .001, K), (-.06, .003), (-.11, .02), (-.121, .07), (-.118, .25), (-.121, .425), (-.14, .43, K)], NT, .55, 1)
        strokes(s, P_, name, "forks", [[(-.14, z - .05, K), (-.142, z), (-.14, z + .049, K), (-.05, z + .051), (.03, z + .05, K), (.031, z - .049, K), (-.06, z - .051)], [(.66, z - .049, K), (.66, z + .05, K), (.719, z + .048, K), (.721, z), (.718, z - .049, K)]], NT, .55, .5)
        s.glaze(F_, name, "forks", [(z - .05, .002, K), (z - .052, .05), (z - .05, .1, K), (z + .05, .1, K), (z + .051, .05), (z + .05, .002, K)], NT, .55, .6)
        p.add(cut(name, "forks", FK, NT, [(.02, 0), (.84, 0), (.84, .014), (.62, .04), (.07, .042), (.042, .07), (.04, .462), (-.02, .462), (-.02, .427), (0, .425), (.001, .025)], "xy", z - .05, z + .05, tone=.5))
        p.add(blob(name + "-wear", "forks", FK, SE, (.045, .035, z), (.022, .028, .046), role="texture", tone=.45))
    s.glaze(E_, "fork-heel", "forks", [(-.112, .03), (-.09, .012), (-.05, .01), (-.066, .028), (-.088, .06), (-.09, .13), (-.103, .09)], SE, .5, 1.1)

    s.wash(E_, "cylinder-12-mid-shell", "cylinder-12-mid", at(.509, .14, SMALL_SHELL, SWAY["cylinder-12-mid"]), NP, .85, 2)
    s.wash(E_, "cylinder-12-mid-cap", "cylinder-12-mid", at(.509, .14, SMALL_SIDE, SWAY["cylinder-12-mid"]), YP, .9, 2.1)
    s.glaze(E_, "cylinder-12-mid-shade", "cylinder-12-mid", at(.509, .14, [(.05, .01), (.092, .01), (.107, .07), (.108, .2), (.106, .33), (.085, .3), (.075, .18), (.06, .08)]), NT, .62, 2.2)
    s.glaze(E_, "cylinder-12-mid-cap-shade", "cylinder-12-mid", at(.509, .14, [(.04, .355), (.08, .357), (.105, .352), (.096, .369), (.078, .388), (.064, .412), (.064, .49), (.046, .492), (.042, .44), (.046, .39)]), YO, .7, 2.3)
    b, sw = "cylinder-27-right", SWAY["cylinder-27-right"]
    s.wash(E_, b + "-shell", b, at(.239, .14, BIG_SHELL, sw), NP, .85, 3)
    s.glaze(E_, b + "-shade", b, at(.239, .14, [(.03, .012), (.118, .01), (.121, .038), (.142, .1), (.143, .27), (.141, .408), (.116, .36), (.106, .25), (.088, .13), (.06, .06)]), NT, .66, 3.1)
    s.glaze(E_, b + "-cool", b, at(.239, .14, [(-.02, .03), (.05, .014), (.082, .07), (.1, .18), (.074, .15), (.04, .08)]), SB, .8, 3.1)
    s.wash(E_, b + "-cap", b, at(.239, .14, BIG_SIDE, sw), YP, .92, 3.2)
    s.glaze(E_, b + "-cap-shade", b, at(.239, .14, [(.03, .437), (.09, .438), (.137, .434), (.13, .452), (.104, .467), (.087, .49), (.064, .512), (.065, .585), (.044, .588), (.038, .53), (.044, .48)]), YO, .7, 3.3)
    s.glaze(E_, b + "-hoop", b, at(.239, .14, [(-.03, .599), (.04, .597), (.088, .598), (.09, .605), (.083, .609), (.02, .61)]), YO, .7, 3.35)
    s.pencil(E_, b + "-weld", b, at(.239, .14, [(-.143, .2), (-.05, .193), (.05, .194), (.14, .202)]), 3.4)
    s.pencil(E_, b + "-cheek", b, at(.239, .14, [(-.074, .594), (0, .598), (.073, .595)]), 3.4)
    b, sw = "cylinder-12-service", SWAY["cylinder-12-service"]
    for k in "ab":
        s.glaze(E_, f"{b}-paper-{k}", b, at(.509, .14, SMALL_SHELL, sw), PA, .95, 4)
        s.glaze(E_, f"{b}-cap-paper-{k}", b, at(.509, .14, SMALL_SIDE, sw), PA, .95, 4)
    s.wash(E_, b + "-shell", b, at(.509, .14, SMALL_SHELL, sw), NP, .85, 4.1)
    s.glaze(E_, b + "-shade", b, at(.509, .14, [(.01, .012), (.093, .01), (.097, .035), (.107, .078), (.109, .2), (.107, .332), (.09, .325), (.084, .25), (.066, .2), (.062, .11), (.035, .05)]), NT, .66, 4.2)
    s.glaze(E_, b + "-cool", b, at(.509, .14, [(-.045, .02), (.012, .02), (.045, .07), (.06, .16), (.03, .12), (-.01, .055)]), SB, .8, 4.2)
    s.glaze(E_, b + "-label", b, at(.509, .14, [(-.075, .21, K), (-.076, .295, K), (-.02, .297), (.03, .293, K), (.022, .27), (.034, .245), (.012, .225), (.0, .209, K), (-.04, .212)]), PA, .95, 4.3)
    s.pencil(E_, b + "-label-line", b, at(.509, .14, [(-.066, .276), (-.03, .279), (.01, .275)]), 4.4)
    s.pencil(E_, b + "-label-edge", b, at(.509, .14, [(.03, .293), (.022, .27), (.034, .245), (.012, .225), (0, .209)]), 4.4)
    s.glaze(E_, b + "-rust", b, at(.509, .14, [(-.094, .004), (-.05, .006), (-.012, .003), (-.02, .022), (-.045, .017), (-.062, .035), (-.09, .028)]), BS, .65, 4.3)
    s.pencil(E_, b + "-scuff", b, at(.509, .14, [(-.095, .15), (-.07, .135), (-.035, .14)]), 4.4)
    s.wash(E_, b + "-cap", b, at(.509, .14, SMALL_SIDE, sw), YP, .92, 4.5)
    s.glaze(E_, b + "-cap-shade", b, at(.509, .14, [(.02, .355), (.07, .356), (.105, .352), (.096, .369), (.078, .388), (.056, .412), (.056, .49), (.036, .492), (.03, .44), (.034, .39)]), YO, .7, 4.6)
    s.glaze(E_, b + "-hoop", b, at(.509, .14, [(-.02, .502), (.04, .5), (.079, .501), (.081, .508), (.074, .512), (.02, .513)]), YO, .7, 4.65)
    s.pencil(E_, b + "-cheek", b, at(.509, .14, [(-.064, .497), (0, .501), (.064, .498)]), 4.7)
    s.glaze(E_, b + "-chip", b, at(.509, .14, [(-.06, .42), (-.04, .418), (-.038, .435), (-.052, .447), (-.061, .438)]), BS, .6, 4.7)

    s.wash(E_, "frame", "pallet", [(0, .138, K), (-.002, .5), (0, .84, K), (.3, .843), (.68, .84, K), (.683, .45), (.68, .138, K), (.64, .138, K), (.638, .3), (.641, .439, K), (.34, .441), (.04, .439, K), (.042, .28), (.04, .138, K)], UP, .9, 6, holes=[[(.04, .48, K), (.038, .65), (.041, .8, K), (.35, .798), (.64, .801, K), (.642, .63), (.64, .48, K), (.33, .483)]])
    s.glaze(E_, "frame-shade", "pallet", [(.655, .15, K), (.675, .15, K), (.677, .45), (.675, .76, K), (.664, .62), (.662, .4)], NT, .6, 6.1)
    s.glaze(E_, "rail-shade", "pallet", [(.16, .443), (.4, .444), (.632, .445), (.62, .456), (.42, .455), (.25, .452)], NT, .6, 6.1)
    s.glaze(E_, "rail-top-shade", "pallet", [(.3, .803), (.5, .803), (.632, .805), (.62, .817), (.45, .814)], NT, .6, 6.1)
    s.glaze(E_, "post-white-rust", "pallet", [(.006, .56), (.024, .565), (.03, .62), (.02, .7), (.008, .67)], PA, .9, 6.1)
    s.glaze(E_, "base-paper", "pallet", [(0, 0, K), (0, .14, K), (.68, .14, K), (.68, 0, K)], PA, .95, 6.1, curve=False)
    s.wash(E_, "base", "pallet", [(0, 0, K), (-.002, .07), (0, .14, K), (.3, .143), (.68, .14, K), (.682, .06), (.68, 0, K), (.36, .003)], UP, .9, 6.2)
    s.pencil(E_, "deck-line", "pallet", [(.004, .1), (.3, .103), (.676, .099)], 6.4)
    s.glaze(E_, "base-shade", "pallet", [(.2, .008), (.45, .006), (.672, .009), (.673, .05), (.668, .092), (.6, .075), (.48, .03), (.32, .02)], NT, .62, 6.3)
    s.glaze(E_, "base-rust", "pallet", [(.006, .006), (.09, .006), (.12, .018), (.07, .028), (.045, .06), (.02, .05)], BS, .65, 6.35)
    s.glaze(E_, "weld-rust", "pallet", [(.612, .16), (.638, .14), (.66, .146), (.655, .19), (.645, .235), (.637, .185)], BS, .6, 6.4)

    s.wash(E_, "platform", "scale", [(.82, .012, K), (.819, .045, K), (.94, .047), (1.06, .045, K), (1.061, .012, K), (.94, .01)], NP, .85, 5)
    s.glaze(E_, "platform-shade", "scale", [(.9, .014), (1.0, .013), (1.055, .015), (1.054, .035), (1.0, .03)], NT, .6, 5.1)
    s.glaze(E_, "platform-feet", "scale", [(.835, .002), (.865, .002), (.868, .014), (.834, .014)], SE, .5, 4.9)
    s.glaze(E_, "platform-feet-front", "scale", [(1.015, .002), (1.045, .002), (1.046, .014), (1.013, .014)], SE, .5, 4.9)
    s.wash(E_, "machine", "machine", [(1.777, .035), (1.774, .18), (1.777, .315), (1.79, .33), (1.98, .333), (2.18, .33), (2.194, .315), (2.197, .17), (2.193, .034), (2.18, .02), (1.98, .018), (1.79, .02)], PA, .95, 5)
    s.glaze(E_, "machine-shade", "machine", [(1.85, .03), (2.05, .026), (2.175, .028), (2.186, .05), (2.188, .18), (2.184, .3), (2.165, .27), (2.15, .15), (2.08, .075), (1.95, .05)], SB, .85, 5.1)
    s.glaze(E_, "machine-shade-deep", "machine", [(2.04, .034), (2.17, .034), (2.18, .06), (2.18, .16), (2.165, .1), (2.12, .055)], SB, .85, 5.15)
    s.glaze(E_, "machine-scuff", "machine", [(1.784, .285), (1.8, .322), (1.84, .324), (1.815, .305), (1.797, .27)], "yellow-ochre-pale", .85, 5.1)
    for k, x in enumerate((1.93, 1.965, 2.0, 2.035)):
        s.pencil(E_, f"machine-louvre-{k}", "machine", [(x, .15 + .004 * (k % 2)), (x + .003, .2), (x - .001, .252 - .005 * (k % 3))], 5.3)
    s.pencil(E_, "machine-seam", "machine", [(1.785, .108), (1.9, .111), (2.02, .107)], 5.3)
    s.glaze(E_, "machine-feet", "machine", [(1.795, .002), (1.835, .002), (1.836, .021), (1.794, .021)], NT, .5, 4.9)
    s.glaze(E_, "machine-feet-front", "machine", [(2.135, .002), (2.175, .002), (2.176, .021), (2.134, .021)], NT, .5, 4.9)
    s.glaze(E_, "machine-ports", "machine", [(1.756, .262), (1.757, .279), (1.778, .281), (1.779, .261)], YO, .8, 5.2)
    p.branch("machine-handle", "machine", "grip", (4.8, 8.6, 9.3), (1.875, .325, -.31, .012), (1.876, .37, -.31, .012), (1.895, .385, -.31, .012), (1.985, .386, -.31, .0125), (2.075, .385, -.31, .012), (2.094, .37, -.31, .012), (2.095, .325, -.31, .012))

    s.wash(F_, "frame", "pallet", [(-.5, .138, K), (-.502, .5), (-.5, .84, K), (0, .843), (.5, .84, K), (.503, .47), (.5, .138, K), (.46, .138, K), (.462, .5), (.46, .8, K), (.1, .802), (-.2, .798), (-.46, .8, K), (-.458, .45), (-.46, .138, K)], UP, .9, 1.5)
    s.glaze(F_, "frame-shade", "pallet", [(.474, .15, K), (.495, .15, K), (.497, .45), (.494, .78, K), (.485, .65), (.481, .4)], NT, .6, 1.6)
    s.glaze(F_, "rail-top-shade", "pallet", [(-.1, .803), (.2, .804), (.452, .803), (.44, .816), (.2, .814), (.0, .811)], NT, .6, 1.6)
    s.glaze(F_, "post-white-rust", "pallet", [(-.494, .52), (-.476, .53), (-.468, .6), (-.478, .69), (-.492, .64)], PA, .9, 1.6)
    fins = {"cylinder-27-right": [(.09, .05), (.12, .035), (.142, .1), (.144, .27), (.141, .41), (.124, .36), (.12, .2)], "cylinder-27-mid": [(.1, .06), (.122, .036), (.142, .11), (.143, .3), (.14, .412), (.128, .39), (.118, .22)], "cylinder-27-left": [(.05, .012), (.118, .01), (.122, .038), (.143, .1), (.144, .27), (.141, .408), (.12, .39), (.118, .25), (.112, .1)]}
    wet = {"cylinder-27-right": [(.05, .437), (.137, .434), (.129, .453), (.104, .468), (.089, .49), (.088, .59), (.072, .593), (.071, .51), (.05, .48)], "cylinder-27-mid": [(.02, .433), (.09, .44), (.138, .435), (.126, .455), (.1, .471), (.088, .5), (.087, .57), (.073, .575), (.07, .505), (.04, .492)], "cylinder-27-left": [(.06, .438), (.138, .434), (.13, .452), (.105, .467), (.089, .495), (.088, .6), (.04, .607), (.071, .59), (.072, .51), (.066, .47)]}
    for b, z in REAR:
        sw = SWAY[b]
        s.wash(F_, b + "-shell", b, at(z, .14, BIG_SHELL, sw), NP, .85, 3)
        s.glaze(F_, b + "-shade", b, at(z, .14, fins[b]), NT, .66, 3.1)
        s.wash(F_, b + "-cap", b, at(z, .14, BIG_FACE, sw), YP, .92, 3.2, holes=[at(z, .14, BIG_HOLE, sw)])
        s.glaze(F_, b + "-cap-shade", b, at(z, .14, wet[b]), YO, .7, 3.3)
        strokes(s, F_, b + "-valves", b, [at(z, .14, [(-.041, .515, K), (-.04, .557, K), (-.02, .558, K), (-.018, .515, K)]), at(z, .14, [(.018, .515, K), (.02, .557, K), (.041, .558, K), (.042, .515, K)])], YO, .85, 3.3)
        s.glaze(F_, b + "-wheel-liquid", b, at(z, .14, [(-.053, .562), (-.03, .559), (-.006, .563), (-.007, .58), (-.03, .583), (-.053, .579)]), UM, .7, 3.4)
        s.glaze(F_, b + "-wheel-vapour", b, at(z, .14, [(.007, .563), (.03, .559), (.054, .562), (.053, .58), (.03, .583), (.007, .579)]), AZ, .7, 3.4)
    fins = {"cylinder-12-service": [(.02, .012), (.093, .01), (.097, .034), (.108, .08), (.109, .22), (.107, .332), (.088, .31), (.078, .2), (.07, .1), (.045, .045)], "cylinder-12-mid": [(.05, .014), (.093, .012), (.107, .075), (.109, .2), (.107, .334), (.075, .336), (.09, .28), (.073, .21), (.082, .12), (.07, .05)], "cylinder-12-left": [(-.02, .01), (.093, .01), (.107, .07), (.109, .21), (.106, .3), (.092, .24), (.076, .14), (.05, .07), (.02, .035)]}
    wet = {"cylinder-12-service": [(.03, .354), (.105, .353), (.096, .369), (.079, .388), (.078, .49), (.063, .494), (.062, .41), (.045, .385)], "cylinder-12-mid": [(-.01, .349), (.06, .357), (.105, .353), (.094, .371), (.079, .392), (.077, .46), (.063, .465), (.06, .405), (.03, .388)], "cylinder-12-left": [(.05, .356), (.106, .353), (.096, .369), (.08, .39), (.079, .5), (.035, .509), (.062, .495), (.063, .41), (.056, .38)]}
    for b, z in FRONT:
        sw = SWAY[b]
        for k in "ab":
            s.glaze(F_, f"{b}-paper-{k}", b, at(z, .14, SMALL_SHELL, sw), PA, .95, 4)
            s.glaze(F_, f"{b}-cap-paper-{k}", b, at(z, .14, SMALL_FACE, sw), PA, .95, 4)
        s.wash(F_, b + "-shell", b, at(z, .14, SMALL_SHELL, sw), NP, .85, 4.1)
        s.glaze(F_, b + "-shade", b, at(z, .14, fins[b]), NT, .66, 4.2)
        s.wash(F_, b + "-cap", b, at(z, .14, SMALL_FACE, sw), YP, .92, 4.5, holes=[at(z, .14, SMALL_HOLE, sw)])
        s.glaze(F_, b + "-cap-shade", b, at(z, .14, wet[b]), YO, .7, 4.6)
        strokes(s, F_, b + "-valves", b, [at(z, .14, [(-.041, .412, K), (-.04, .457, K), (-.02, .458, K), (-.018, .412, K)]), at(z, .14, [(.018, .412, K), (.02, .457, K), (.041, .458, K), (.042, .412, K)])], YO, .85, 4.6)
        s.glaze(F_, b + "-wheel-liquid", b, at(z, .14, [(-.051, .463), (-.03, .459), (-.006, .463), (-.007, .481), (-.03, .484), (-.051, .479)]), UM, .7, 4.7)
        s.glaze(F_, b + "-wheel-vapour", b, at(z, .14, [(.007, .463), (.03, .459), (.051, .462), (.051, .48), (.03, .484), (.007, .479)]), AZ, .7, 4.7)
    s.glaze(F_, "cylinder-12-mid-label", "cylinder-12-mid", at(0, .14, [(-.06, .145, K), (-.062, .235, K), (0, .238), (.05, .234, K), (.052, .2), (.034, .18), (.04, .16), (.01, .144, K)]), PA, .95, 4.3)
    s.pencil(F_, "cylinder-12-mid-label-line", "cylinder-12-mid", at(0, .14, [(-.05, .214), (-.01, .217), (.04, .213)]), 4.4)
    s.pencil(F_, "cylinder-12-mid-label-line-2", "cylinder-12-mid", at(0, .14, [(-.05, .186), (0, .189)]), 4.4)
    s.glaze(F_, "cylinder-12-left-label", "cylinder-12-left", at(.31, .14, [(-.07, .13, K), (-.068, .225, K), (-.03, .227), (-.022, .2), (-.036, .175), (-.02, .15), (-.03, .131, K)]), PA, .95, 4.3)
    s.glaze(F_, "cylinder-12-mid-rust", "cylinder-12-mid", at(0, .14, [(-.092, .004), (-.03, .005), (.02, .003), (.0, .018), (-.04, .016), (-.055, .036), (-.088, .028)]), BS, .65, 4.3)
    s.glaze(F_, "cylinder-12-left-rust", "cylinder-12-left", at(.31, .14, [(-.09, .004), (-.055, .004), (-.05, .03), (-.066, .06), (-.075, .032), (-.09, .025)]), BS, .65, 4.3)
    s.pencil(F_, "cylinder-12-mid-rub", "cylinder-12-mid", at(0, .14, [(-.09, .262), (-.02, .254), (.05, .257)]), 4.4)
    s.pencil(F_, "cylinder-12-left-rub", "cylinder-12-left", at(.31, .14, [(-.08, .26), (-.01, .253), (.075, .26)]), 4.4)
    s.glaze(F_, "cylinder-12-left-chip", "cylinder-12-left", at(.31, .14, [(-.08, .43), (-.062, .427), (-.063, .455), (-.074, .468), (-.082, .452)]), BS, .6, 4.7)
    p.branch("chain", "pallet", "chain", (5.8, 5, 1.8), (.66, .425, -.462, .009), (.661, .413, -.3, .0095), (.66, .406, -.1, .009), (.661, .407, .12, .0095), (.66, .414, .31, .009), (.66, .426, .462, .009))
    s.wash(F_, "base", "pallet", [(-.5, .1, K), (-.501, .14, K), (0, .143), (.5, .14, K), (.502, .1, K), (.44, .099, K), (.441, .05), (.44, 0, K), (.36, .001, K), (.358, .05), (.36, .098, K), (0, .101), (-.36, .099, K), (-.361, .05), (-.36, 0, K), (-.44, 0, K), (-.441, .05), (-.44, .1, K)], UP, .9, 2)
    s.glaze(F_, "base-shade", "pallet", [(.08, .104, K), (.3, .105), (.496, .104, K), (.495, .127, K), (.38, .117), (.22, .11)], NT, .62, 2.1)
    s.glaze(F_, "runner-dark", "pallet", [(.372, .014), (.429, .014), (.43, .085), (.371, .086)], NT, .6, 2.1, curve=False)
    s.glaze(F_, "runner-dark-right", "pallet", [(-.428, .014), (-.371, .014), (-.37, .085), (-.429, .086)], NT, .6, 2.1, curve=False)
    s.glaze(F_, "base-rust", "pallet", [(.362, .005), (.44, .004), (.438, .02), (.415, .014), (.38, .017)], BS, .65, 2.2)
    s.glaze(F_, "platform", "scale", [(-.43, .012, K), (-.431, .044, K), (-.19, .045, K), (-.189, .013, K)], NP, .85, 7)
    s.wash(F_, "display", "scale", [(-.13, .001, K), (-.131, .03, K), (-.085, .032), (-.04, .029, K), (-.039, .001, K)], NT, .6, 7)
    s.glaze(F_, "display-cable", "scale", [(-.192, .012), (-.16, .008), (-.128, .012), (-.128, .026), (-.16, .022), (-.192, .027)], SE, .5, 6.9)
    for k in "ab":
        s.glaze(F_, f"machine-paper-{k}", "machine", [(-.43, .02, K), (-.43, .33, K), (-.19, .33, K), (-.19, .02, K)], PA, .95, 8, curve=False)
    s.wash(F_, "machine", "machine", [(-.429, .034), (-.431, .17), (-.428, .316), (-.415, .33), (-.31, .333), (-.204, .33), (-.191, .315), (-.188, .17), (-.192, .035), (-.205, .02), (-.31, .018), (-.416, .021)], PA, .95, 8.1)
    s.glaze(F_, "machine-shade", "machine", [(-.35, .026), (-.21, .026), (-.198, .04), (-.196, .18), (-.198, .3), (-.21, .26), (-.218, .12), (-.26, .05)], SB, .85, 8.2)
    s.wash(F_, "machine-grille", "machine", ring(-.312, .175, [.084, .08, .086, .082, .085, .079, .083, .086]), NP, .85, 8.3)
    s.glaze(F_, "machine-grille-shade", "machine", [(-.33, .108), (-.28, .104), (-.24, .15), (-.24, .2), (-.262, .22), (-.268, .17), (-.29, .135)], NT, .65, 8.4)
    s.pencil(F_, "machine-grille-ring", "machine", ring(-.312, .175, [.045, .042, .046, .043, .044, .042]), 8.5, closed=True)
    s.glaze(F_, "machine-feet", "machine", [(-.408, .002), (-.37, .002), (-.371, .021), (-.409, .021)], NT, .5, 7.9)
    s.glaze(F_, "machine-feet-left", "machine", [(-.25, .002), (-.212, .002), (-.211, .021), (-.251, .021)], NT, .5, 7.9)

    s.wash(P_, "deck", "pallet", [(0, -.5, K), (0, .5, K), (.68, .5, K), (.68, -.5, K)], UP, .85, 1, role="texture", curve=False)
    s.glaze(P_, "deck-shade", "pallet", [(.2, -.456), (.45, -.452), (.62, -.456, K), (.63, -.3), (.632, -.12), (.622, .16), (.638, .4), (.656, .2), (.667, 0), (.668, -.3), (.672, -.49, K), (.4, -.492), (.2, -.49)], SB, .85, 1.2)
    s.wash(P_, "frame", "pallet", [(0, -.5, K), (.33, -.503), (.68, -.5, K), (.682, -.46, K), (.35, -.462), (.041, -.459, K), (.039, 0), (.04, .46, K), (.35, .458), (.68, .46, K), (.68, .5, K), (.3, .503), (0, .5, K), (-.002, 0)], UP, .9, 6)
    s.glaze(P_, "frame-shade", "pallet", [(.18, -.496, K), (.45, -.497), (.675, -.496, K), (.674, -.473, K), (.55, -.482), (.38, -.489)], NT, .6, 6.1)
    s.glaze(P_, "rail-white-rust", "pallet", [(.007, .05), (.03, .06), (.033, .16), (.02, .23), (.006, .18)], PA, .9, 6.1)
    s.pencil(P_, "chequer-1", "pallet", [(.385, .17), (.4, .145), (.42, .12)], 1.4)
    s.pencil(P_, "chequer-2", "pallet", [(.385, -.12), (.4, -.15), (.415, -.17)], 1.4)
    s.pencil(P_, "chequer-3", "pallet", [(.565, .17), (.59, .15), (.61, .125)], 1.4)
    tops = {"cylinder-27-right": ([.149, .147, .151, .148, .15, .147, .149, .152], [(-.06, -.115), (0, -.138), (.075, -.118), (.126, -.05), (.134, .03), (.108, -.01), (.08, -.066), (.02, -.108)]), "cylinder-27-mid": ([.15, .149, .147, .151, .149, .15, .148, .147], [(-.02, -.12), (.06, -.125), (.115, -.076), (.137, .0), (.128, .066), (.112, .02), (.1, -.05), (.05, -.1)]), "cylinder-27-left": ([.148, .151, .15, .147, .15, .148, .151, .149], [(-.095, -.085), (-.03, -.13), (.05, -.13), (.11, -.08), (.128, -.02), (.1, -.035), (.06, -.09), (-.02, -.108)]), "cylinder-12-service": ([.114, .112, .115, .113, .114, .116, .113, .112], [(-.03, -.09), (.03, -.101), (.08, -.065), (.103, 0), (.094, .05), (.085, -.01), (.06, -.066), (.01, -.088)]), "cylinder-12-mid": ([.113, .115, .114, .112, .115, .113, .114, .115], [(0, -.092), (.05, -.092), (.096, -.04), (.1, .03), (.087, .0), (.07, -.055)]), "cylinder-12-left": ([.115, .113, .112, .115, .114, .113, .115, .113], [(-.06, -.075), (0, -.1), (.06, -.085), (.1, -.03), (.09, .02), (.075, -.04), (.02, -.087)])}
    for (b, z), x, inner, level in [(q, .239, .08, 3) for q in REAR] + [(q, .509, .07, 2) for q in FRONT]:
        rim, fin = tops[b]
        for k in "ab": s.glaze(P_, f"{b}-paper-{k}", b, ring(x, z, rim), PA, .95, level)
        s.wash(P_, b + "-cap", b, ring(x, z, rim), YP, .92, level + .1)
        s.glaze(P_, b + "-cap-shade", b, [(x + u, z + w) for u, w in fin], YO, .7, level + .2)
        s.glaze(P_, b + "-well", b, ring(x, z, [inner, inner - .002, inner + .001, inner - .001, inner, inner - .002]), NP, .9, level + .3)
        s.wash(P_, b + "-guard", b, ring(x, z, [inner + .015, inner + .013, inner + .016, inner + .014, inner + .015, inner + .014, inner + .016, inner + .013]), YP, .92, level + .5, holes=[ring(x, z, [inner, inner - .002, inner + .001, inner - .001, inner, inner - .002])])
        s.glaze(P_, b + "-wheel-liquid", b, ring(x, z - .031, [.022, .02, .023, .021, .022]), UM, .7, level + .4)
        s.glaze(P_, b + "-wheel-vapour", b, ring(x, z + .031, [.022, .023, .02, .022, .021]), AZ, .7, level + .4)
    s.wash(P_, "platform", "scale", [(.822, -.428, K), (.819, -.31), (.821, -.192, K), (.94, -.189), (1.058, -.191, K), (1.062, -.31), (1.059, -.43, K), (.94, -.432)], NP, .85, .8)
    s.glaze(P_, "platform-shade", "scale", [(.85, -.418), (.98, -.42), (1.048, -.418), (1.051, -.32), (1.047, -.21), (1.022, -.25), (1.015, -.33), (.96, -.375), (.9, -.395)], NT, .65, .9)
    s.pencil(P_, "platform-rib", "scale", [(.85, -.25), (.93, -.247), (1.0, -.251)], .95)
    s.pencil(P_, "platform-rib-2", "scale", [(.85, -.3), (.91, -.297), (.97, -.301)], .95)
    s.wash(P_, "display", "scale", [(.86, -.13, K), (.859, -.085), (.861, -.041, K), (.94, -.039), (1.02, -.04, K), (1.021, -.085), (1.019, -.13, K), (.94, -.131)], NT, .6, .8)
    s.glaze(P_, "display-window", "scale", [(.878, -.075), (.95, -.074), (.952, -.05), (.878, -.051)], PA, .9, .9)
    s.glaze(P_, "display-cable", "scale", [(.932, -.192), (.93, -.16), (.934, -.128), (.948, -.128), (.946, -.16), (.948, -.192)], SE, .5, .7)
    s.wash(P_, "machine", "machine", [(1.777, -.418), (1.773, -.31), (1.777, -.203), (1.79, -.19), (1.98, -.187), (2.18, -.19), (2.194, -.204), (2.197, -.31), (2.193, -.417), (2.18, -.43), (1.98, -.433), (1.79, -.43)], PA, .95, 9)
    s.glaze(P_, "machine-shade", "machine", [(1.85, -.422), (2.05, -.425), (2.178, -.42), (2.187, -.3), (2.184, -.21), (2.165, -.27), (2.14, -.36), (2.03, -.395)], SB, .85, 9.1)
    s.glaze(P_, "machine-recess", "machine", [(1.85, -.342), (1.98, -.345), (2.12, -.341), (2.122, -.28), (1.98, -.276), (1.849, -.28)], NP, .8, 9.15)
    s.glaze(P_, "machine-ports", "machine", [(1.756, -.35), (1.757, -.27), (1.777, -.27), (1.777, -.35)], YO, .8, 8.9)
    s.pencil(P_, "machine-vent", "machine", [(1.86, -.225), (1.95, -.222), (2.04, -.226)], 9.2)
    s.pencil(P_, "machine-vent-2", "machine", [(1.86, -.25), (1.93, -.247), (2.0, -.25)], 9.2)
    for name, z, ink in (("liquid", -.34, "hose"), ("vapour", -.28, "hose")):
        p.branch(f"hose-{name}-1", "hose-1", ink, (5, 1.7, 7), (-.015, .44, z, .0085), (-.017, .6, z + .002, .0075), (-.014, .74, z - .001, .0075), (-.015, .849, z, .0075))
        p.branch(f"hose-{name}-2", "hose-2", ink, (5, 1.7, 7.1), (-.016, .843, z, .0075), (.002, .849, z, .0075), (.02, .85, z, .0075), (.038, .849, z, .0075), (.056, .843, z, .0075))
        p.branch(f"hose-{name}-3", "hose-3", ink, (5, 1.7, 7), (.055, .849, z, .0075), (.057, .72, z - .002, .0075), (.054, .58, z + .001, .0075), (.055, .444, z, .0085))
        p.dab(f"hose-{name}-fitting-1", "hose-1", "hose2", (5.1, 1.75, 7.05), (-.015, .457, z), (.0105, .019, .0105))
        p.dab(f"hose-{name}-fitting-3", "hose-3", "hose2", (5.1, 1.75, 7.05), (.055, .461, z), (.0105, .019, .0105))
    pool(p, {"chain", "machine-handle"} | {f"hose-{n}-{t}" for n in ("liquid", "vapour") for t in ("1", "2", "3", "fitting-1", "fitting-3")})
    s.views[E_] = [shape for shape in s.views[E_] if not shape["id"].startswith("hose-vapour")]

    touch = {"cylinder-27-right": (.002, .012), "cylinder-27-mid": (0, .018), "cylinder-27-left": (-.001, .025), "cylinder-12-service": (.001, .006), "cylinder-12-mid": (0, .012), "cylinder-12-left": (-.001, .019)}
    for b, _ in REAR:
        du, dw = touch[b]
        p.add(pot(b + "-foot-ring", b, GE, NT, .149, [[0, .114], [0, .1245], [.046, .1255], [.046, .114], [0, .114]], role="texture", tone=.6), pot(b + "-shell", b, GE, NP, .149, [[.012, .07], [.022, .088], [.036, .119], [.055, .141], [.085, .149], [.25, .1503], [.425, .149]], tone=.85),
              pot(b + "-shoulder", b, YE, YP, .149, [[.42, .15], [.443, .146], [.46, .132], [.475, .111], [.488, .08]], tone=.9),
              lens(b + "-shade", b, GE, NT, .149, [(.055, .055, dw, .075), (.1, .063, dw, .09), (.2, .062 + du, dw + .004, .092), (.3, .066 + du, dw + .01, .083), (.385, .072, dw + .016, .066)]),
              lens(b + "-shoulder-shade", b, YE, YO, .149, [(.424, .064, dw, .089), (.446, .064, dw, .084), (.466, .056, dw, .073), (.482, .046, dw, .06)]),
              pot(b + "-guard-band", b, YE, YP, .149, [[.478, .085], [.478, .095], [.516, .0955], [.516, .085], [.478, .085]], tone=.88),
              cheek(b + "-cheek-left", b, .149, .095, .085, 50, 1, .51, .602), cheek(b + "-cheek-right", b, .149, .0945, .085, 50, -1, .51, .602),
              pot(b + "-hoop", b, YE, YO, .149, [[.596, .087], [.6, .0945], [.606, .0965], [.612, .094], [.6145, .087], [.611, .0795], [.605, .078], [.599, .08], [.596, .087]], role="texture", tone=.65),
              slab(b + "-valves", b, BR, YO, (.03, .058, .088), (.149, .515, 0), tone=.7, round=.008),
              pot(b + "-wheel-liquid", b, HW, UM, .149, [[.547, .021], [.555, .0235], [.564, .021]], role="texture", tone=.55), pot(b + "-wheel-vapour", b, HW, AZ, .149, [[.547, .021], [.555, .0235], [.564, .021]], role="texture", tone=.55))
        p.solids[-2]["origin"][2], p.solids[-1]["origin"][2] = -.031, .031
    for b, _ in FRONT:
        du, dw = touch[b]
        p.add(pot(b + "-foot-ring", b, GE, NT, .114, [[0, .09], [0, .0995], [.041, .1005], [.041, .09], [0, .09]], role="texture", tone=.6), pot(b + "-shell", b, GE, NP, .114, [[.012, .055], [.02, .07], [.031, .093], [.046, .108], [.07, .114], [.2, .1152], [.345, .114]], tone=.85),
              pot(b + "-shoulder", b, YE, YP, .114, [[.341, .115], [.358, .112], [.373, .102], [.384, .088], [.392, .07]], tone=.9),
              lens(b + "-shade", b, GE, NT, .114, [(.045, .045, dw, .06), (.09, .05, dw, .071), (.17, .05 + du, dw + .003, .072), (.25, .053 + du, dw + .008, .064), (.315, .057, dw + .013, .05)]),
              lens(b + "-shoulder-shade", b, YE, YO, .114, [(.344, .05, dw, .068), (.36, .05, dw, .066), (.376, .043, dw, .056), (.388, .036, dw, .046)]),
              pot(b + "-guard-band", b, YE, YP, .114, [[.379, .076], [.379, .085], [.412, .0855], [.412, .076], [.379, .076]], tone=.88),
              cheek(b + "-cheek-left", b, .114, .085, .076, 48, 1, .408, .505), cheek(b + "-cheek-right", b, .114, .0845, .076, 48, -1, .408, .505),
              pot(b + "-hoop", b, YE, YO, .114, [[.499, .077], [.503, .0845], [.509, .0865], [.515, .084], [.5175, .077], [.514, .0695], [.508, .068], [.502, .07], [.499, .077]], role="texture", tone=.65),
              slab(b + "-valves", b, BR, YO, (.03, .058, .088), (.114, .415, 0), tone=.7, round=.008),
              pot(b + "-wheel-liquid", b, HW, UM, .114, [[.447, .021], [.455, .0235], [.464, .021]], role="texture", tone=.55), pot(b + "-wheel-vapour", b, HW, AZ, .114, [[.447, .021], [.455, .0235], [.464, .021]], role="texture", tone=.55))
        p.solids[-2]["origin"][2], p.solids[-1]["origin"][2] = -.031, .031
    for name, z in (("right", -.4), ("left", .4)):
        p.add(cut(f"runner-{name}", "pallet", ZN, UP, [(0, z - .04), (.1, z - .04), (.1, z + .04), (0, z + .04)], "yz", 0, .68, tone=.85, holes=[[[.009, z - .031], [.091, z - .031], [.091, z + .031], [.009, z + .031]]]))
    p.add(slab("deck", "pallet", ZN, UP, (.68, .04, 1.0), (.34, .12, 0), tone=.85, round=.006), slab("deck-plate", "pallet", ZN, SB, (.596, .006, .916), (.34, .14, 0), role="texture", tone=.7))
    for name, x, z in (("rear-right", .02, -.48), ("rear-left", .02, .48), ("front-right", .66, -.48), ("front-left", .66, .48)):
        p.add(slab(f"post-{name}", "pallet", ZN, UP, (.04, .703, .04), (x, .4885, z), tone=.88, round=.006))
    for name, y in (("mid", .46), ("top", .82)):
        p.add(slab(f"rail-rear-{name}", "pallet", ZN, UP, (.038, .04, .924), (.02, y, 0), tone=.88, round=.006), slab(f"rail-right-{name}", "pallet", ZN, UP, (.604, .04, .038), (.34, y, -.48), tone=.88, round=.006), slab(f"rail-left-{name}", "pallet", ZN, UP, (.604, .04, .038), (.34, y, .48), tone=.88, round=.006))
    p.add(cut("base-shade", "pallet", ZN, NT, [(.2, .008), (.45, .006), (.672, .009), (.673, .05), (.668, .092), (.6, .075), (.48, .03), (.32, .02)], "xy", -.444, -.439, role="texture", tone=.55),
          cut("base-shade-left", "pallet", ZN, NT, [(.28, .008), (.5, .007), (.672, .009), (.673, .06), (.662, .09), (.58, .05), (.42, .028)], "xy", .439, .444, role="texture", tone=.55),
          cut("base-shade-front", "pallet", ZN, NT, [(.103, .05), (.103, .49), (.13, .494), (.121, .3), (.108, .15)], "yz", .679, .684, role="texture", tone=.55),
          cut("post-shade-left", "pallet", ZN, NT, [(.15, .474), (.15, .497), (.5, .497), (.76, .493), (.62, .482), (.35, .484)], "yz", .679, .684, role="texture", tone=.55),
          cut("post-shade-right", "pallet", ZN, NT, [(.15, -.482), (.15, -.463), (.45, -.463), (.68, -.467), (.5, -.476)], "yz", .679, .684, role="texture", tone=.55),
          cut("rail-shade-right", "pallet", ZN, NT, [(.16, .443), (.4, .443), (.632, .444), (.62, .456), (.42, .455), (.25, .452)], "xy", -.504, -.498, role="texture", tone=.55),
          cut("rail-shade-top", "pallet", ZN, NT, [(.3, .803), (.5, .803), (.632, .804), (.62, .817), (.45, .814)], "xy", -.504, -.498, role="texture", tone=.55),
          blob("weld-rust", "pallet", ZN, BS, (.66, .165, -.5), (.018, .035, .005), role="texture", tone=.5), blob("weld-rust-left", "pallet", ZN, BS, (.681, .17, .478), (.005, .035, .014), role="texture", tone=.5), blob("base-rust", "pallet", ZN, BS, (.055, .03, -.441), (.045, .024, .005), role="texture", tone=.5), blob("post-white-rust", "pallet", ZN, PA, (.02, .63, -.5), (.013, .07, .004), role="texture", tone=.9))
    p.add(soft("cylinder-12-service-label", "cylinder-12-service", GE, PA, [(.107, .212, -.0405, .072, .078), (.108, .25, -.041, .074, .0785), (.106, .294, -.0405, .072, .078)], rot=FLAT, role="texture", tone=.9),
          blob("cylinder-12-mid-rust", "cylinder-12-mid", GE, BS, (.21, .018, -.03), (.008, .02, .032), role="texture", tone=.5), blob("cylinder-12-left-rust", "cylinder-12-left", GE, BS, (.2, .024, -.052), (.012, .026, .022), role="texture", tone=.5), blob("cylinder-12-service-rust", "cylinder-12-service", GE, BS, (.085, .018, -.095), (.03, .018, .008), role="texture", tone=.5),
          blob("cylinder-12-left-chip", "cylinder-12-left", YE, BS, (.16, .45, .073), (.014, .017, .007), role="texture", tone=.5))
    p.add(slab("platform", "scale", AL, NP, (.24, .03, .24), (.12, .026, 0), tone=.75, round=.008), cut("platform-shade", "scale", AL, NT, [(-.108, .03), (-.11, .16), (-.108, .228), (-.01, .231), (.1, .227), (.06, .202), (-.02, .195), (-.065, .14), (-.085, .08)], "zx", .039, .0455, role="texture", tone=.55), slab("display", "scale", AB, NT, (.16, .03, .09), (.12, .015, .225), tone=.5, round=.006), slab("display-window", "scale", AB, PA, (.074, .005, .026), (.095, .031, .247), role="texture", tone=.9))
    for name, u, w in (("a", .03, -.09), ("b", .03, .09), ("c", .21, -.09), ("d", .21, .09)):
        p.add(pot(f"platform-foot-{name}", "scale", HR, SE, u, [[0, .015], [.014, .015]], role="texture", tone=.45))
        p.solids[-1]["origin"][2] = w
    p.add(soft("display-cable", "scale", HR, SE, [(.12, .016, .112, .008, .008), (.118, .013, .15, .008, .008), (.12, .016, .186, .008, .008)], limb=False, role="texture", tone=.45))
    p.add(slab("machine", "machine", MH, PA, (.42, .312, .24), (.21, .174, 0), tone=.95, round=.022), cut("machine-shade", "machine", MH, SB, [(.075, .03), (.275, .026), (.39, .034), (.404, .06), (.408, .18), (.404, .28), (.385, .25), (.37, .15), (.3, .075), (.175, .05)], "xy", -.125, -.118, role="texture", tone=.75),
          cut("machine-shade-front", "machine", MH, SB, [(.03, -.04), (.03, .09), (.045, .107), (.18, .112), (.3, .108), (.25, .1), (.12, .093), (.055, .045)], "yz", .418, .425, role="texture", tone=.75),
          cut("machine-recess", "machine", MH, NP, [(-.032, .075), (-.034, .345), (.03, .347), (.032, .074)], "zx", .328, .334, role="texture", tone=.75),
          lathe("machine-grille", "machine", MH, NP, [[.415, 0], [.415, .078], [.424, .082], [.427, .074], [.427, 0]], [1, 0, 0], [0, .175, 0], tone=.8), lathe("machine-grille-shade", "machine", MH, NT, [[.42, 0], [.42, .042], [.429, .045], [.432, .03], [.432, 0]], [1, 0, 0], [0, .17, .008], role="texture", tone=.55),
          slab("machine-ports", "machine", BR, YO, (.03, .018, .08), (-.006, .27, 0), role="texture", tone=.65), lathe("machine-gauge-liquid", "machine", AB, NT, [[-.012, 0], [-.012, .026], [-.008, .03], [.005, .03], [.005, 0]], [1, 0, 0], [0, .27, -.082], role="texture", tone=.5), lathe("machine-gauge-vapour", "machine", AB, NT, [[-.012, 0], [-.012, .026], [-.008, .03], [.005, .03], [.005, 0]], [1, 0, 0], [0, .27, .082], role="texture", tone=.5))
    for name, u, w in (("a", .04, -.08), ("b", .04, .08), ("c", .38, -.08), ("d", .38, .08)):
        p.add(pot(f"machine-foot-{name}", "machine", HR, NT, u, [[0, .02], [.022, .02]], role="texture", tone=.5))
        p.solids[-1]["origin"][2] = w


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.22, 0), (.3, .012), (.8, 0), (1.4, .01), (2.26, 0), (2.32, -.03), (1.5, -.046), (.6, -.052), (-.17, -.04)])
    s.ground(F_, "ground", ROOT, [(-.58, 0), (0, .012), (.6, 0), (.66, -.03), (.1, -.052), (-.54, -.038)])
    s.ground(P_, "ground", ROOT, [(.12, -.47, K), (.65, -.47, K), (.65, .34, K), (.72, .05), (.755, -.25), (.77, -.54), (.6, -.59), (.2, -.565)])
    s.ground(P_, "ground-machine", ROOT, [(1.84, -.43), (2.05, -.438), (2.19, -.43), (2.21, -.3), (2.255, -.4), (2.24, -.49), (1.95, -.485)])
    s.glaze(E_, "fork-right", "forks", [(-.14, .462, K), (-.08, .46, K), (-.082, .24), (-.075, .06), (.03, .042, K), (.03, .001, K), (-.08, .004), (-.121, .05), (-.12, .24), (-.14, .42, K)], NT, .55, 1)
    for name, z in (("fork-right", -.18), ("fork-left", .18)):
        strokes(s, P_, name, "forks", [[(-.14, z - .05, K), (-.142, z + .049, K), (-.05, z + .052), (.03, z + .05, K), (.03, z - .05, K), (-.05, z - .052)], [(.65, z - .05, K), (.65, z + .051, K), (.718, z + .049, K), (.721, z - .048, K)]], NT, .55, .5)
        s.glaze(F_, name, "forks", [(z - .05, .002, K), (z - .05, .1, K), (z + .051, .1, K), (z + .05, .002, K)], NT, .55, .6)
        p.add(cut(name, "forks", FK, NT, [(.01, 0), (.84, 0), (.84, .018), (.62, .042), (.045, .044), (.042, .462), (-.02, .462), (-.018, .42), (.0, .3)], "xy", z - .05, z + .05, tone=.5))

    s.wash(E_, "cylinder-12-mid-shell", "cylinder-12-mid", [(.409, .14, K), (.397, .2), (.394, .34), (.396, .486, K), (.51, .48), (.623, .485, K), (.625, .33), (.621, .2), (.609, .14, K)], NP, .85, 2)
    s.wash(E_, "cylinder-12-mid-cap", "cylinder-12-mid", [(.396, .485, K), (.424, .524, K), (.425, .655, K), (.51, .658), (.594, .655, K), (.595, .523, K), (.623, .485, K), (.51, .48)], YP, .92, 2.1)
    s.glaze(E_, "cylinder-12-mid-shade", "cylinder-12-mid", [(.56, .152), (.602, .15), (.615, .23), (.614, .46), (.59, .42), (.585, .28)], NT, .62, 2.2)
    s.glaze(E_, "cylinder-12-mid-cap-shade", "cylinder-12-mid", [(.545, .492), (.611, .49), (.592, .52), (.585, .54), (.584, .64), (.556, .643), (.559, .57)], YO, .7, 2.3)
    s.wash(E_, "cylinder-27-right-shell", "cylinder-27-right", [(.114, .14, K), (.108, .19), (.091, .235), (.088, .4), (.09, .566, K), (.18, .571), (.3, .558), (.388, .565, K), (.391, .4), (.387, .23), (.37, .19), (.364, .14, K)], NP, .85, 3)
    s.glaze(E_, "cylinder-27-right-shade", "cylinder-27-right", [(.27, .155), (.354, .153), (.38, .24), (.381, .42), (.376, .545), (.345, .48), (.335, .34), (.31, .23)], NT, .66, 3.1)
    s.wash(E_, "cylinder-27-right-cap", "cylinder-27-right", [(.09, .565, K), (.105, .6), (.143, .619, K), (.145, .7), (.142, .752, K), (.24, .756), (.335, .752, K), (.333, .68), (.335, .618, K), (.375, .598), (.388, .565, K), (.3, .558), (.18, .571)], YP, .92, 3.2)
    s.glaze(E_, "cylinder-27-right-cap-shade", "cylinder-27-right", [(.27, .575), (.373, .574), (.345, .604), (.32, .625), (.319, .738), (.285, .741), (.288, .66)], YO, .7, 3.3)
    b = "cylinder-12-service"
    for k in "ab": s.glaze(E_, f"{b}-paper-{k}", b, [(.409, .14, K), (.394, .34), (.396, .485, K), (.424, .524, K), (.425, .655, K), (.594, .655, K), (.595, .523, K), (.623, .485, K), (.625, .33), (.609, .14, K)], PA, .95, 4)
    s.wash(E_, b + "-shell", b, [(.409, .14, K), (.404, .18), (.395, .215), (.394, .35), (.395, .485, K), (.46, .49), (.55, .479), (.623, .485, K), (.624, .34), (.622, .21), (.612, .175), (.609, .14, K)], NP, .85, 4.1)
    s.glaze(E_, b + "-shade", b, [(.51, .154), (.6, .152), (.614, .22), (.615, .35), (.612, .47), (.588, .43), (.582, .32), (.555, .22)], NT, .66, 4.2)
    s.glaze(E_, b + "-cool", b, [(.46, .165), (.52, .162), (.565, .25), (.57, .32), (.54, .27)], SB, .8, 4.2)
    s.glaze(E_, b + "-label", b, [(.43, .355, K), (.432, .43, K), (.53, .428, K), (.525, .39), (.5, .353, K)], PA, .95, 4.3)
    s.glaze(E_, b + "-rust", b, [(.415, .145), (.49, .145), (.475, .168), (.42, .17)], BS, .65, 4.3)
    s.wash(E_, b + "-cap", b, [(.395, .485, K), (.405, .508), (.424, .522, K), (.426, .59), (.424, .655, K), (.51, .659), (.595, .655, K), (.593, .59), (.595, .522, K), (.614, .507), (.623, .485, K), (.55, .479), (.46, .49)], YP, .92, 4.5)
    s.glaze(E_, b + "-cap-shade", b, [(.53, .495), (.61, .494), (.59, .515), (.581, .54), (.58, .643), (.55, .645), (.555, .57)], YO, .7, 4.6)
    s.pencil(E_, b + "-cheek", b, [(.435, .634), (.51, .638), (.585, .633)], 4.7)
    s.wash(E_, "frame", "pallet", [(0, .138, K), (-.003, .5), (0, .84, K), (.34, .844), (.68, .84, K), (.684, .48), (.68, .138, K), (.638, .138, K), (.64, .438, K), (.34, .441), (.042, .438, K), (.042, .138, K)], UP, .9, 6, holes=[[(.042, .482, K), (.04, .64), (.042, .798, K), (.34, .796), (.638, .798, K), (.64, .64), (.638, .482, K), (.34, .484)]])
    s.glaze(E_, "frame-shade", "pallet", [(.65, .16, K), (.674, .16, K), (.676, .5), (.673, .75, K), (.66, .6), (.656, .38)], NT, .6, 6.1)
    s.glaze(E_, "rail-shade", "pallet", [(.22, .443), (.635, .444), (.61, .469), (.4, .464)], NT, .6, 6.1)
    s.glaze(E_, "base-paper", "pallet", [(0, 0, K), (0, .14, K), (.68, .14, K), (.68, 0, K)], PA, .95, 6.1, curve=False)
    s.wash(E_, "base", "pallet", [(0, 0, K), (-.003, .07), (0, .14, K), (.34, .144), (.68, .14, K), (.683, .07), (.68, 0, K), (.34, .004)], UP, .9, 6.2)
    s.glaze(E_, "base-shade", "pallet", [(.26, .014), (.665, .014), (.668, .1), (.6, .085), (.45, .045)], NT, .62, 6.3)
    s.glaze(E_, "base-rust", "pallet", [(.012, .012), (.12, .012), (.09, .045), (.03, .07)], BS, .65, 6.3)
    s.pencil(E_, "deck-line", "pallet", [(.01, .1), (.3, .104), (.67, .101)], 6.4)
    s.wash(E_, "platform", "scale", [(.82, 0, K), (.818, .045, K), (.94, .048), (1.06, .045, K), (1.062, 0, K)], NP, .85, 5)
    s.glaze(E_, "platform-shade", "scale", [(.9, .004), (1.05, .004), (1.052, .034), (.98, .03)], NT, .6, 5.1)
    s.wash(E_, "machine", "machine", [(1.776, .02), (1.773, .18), (1.777, .318), (1.8, .33), (1.98, .334), (2.17, .33), (2.193, .316), (2.198, .17), (2.193, .015), (2.17, .001), (1.98, .002), (1.8, .001)], PA, .95, 5)
    s.glaze(E_, "machine-shade", "machine", [(1.88, .016), (2.17, .015), (2.183, .06), (2.183, .29), (2.15, .23), (2.12, .1), (2.0, .05)], SB, .85, 5.1)
    s.glaze(E_, "machine-shade-deep", "machine", [(2.06, .02), (2.17, .022), (2.176, .16), (2.14, .08)], SB, .85, 5.15)
    s.glaze(E_, "machine-ports", "machine", [(1.755, .254), (1.755, .286), (1.786, .286), (1.786, .254)], YO, .8, 5.2)
    s.pencil(E_, "machine-louvre", "machine", [(1.93, .14), (1.934, .2), (1.929, .26)], 5.3)
    s.pencil(E_, "machine-louvre-2", "machine", [(1.99, .13), (1.993, .19), (1.99, .25)], 5.3)
    p.branch("machine-handle", "machine", "grip", (4.8, 8.6, 9.3), (1.875, .32, -.31, .015), (1.878, .372, -.31, .015), (1.905, .384, -.31, .015), (1.99, .386, -.31, .0155), (2.07, .384, -.31, .015), (2.094, .37, -.31, .015), (2.095, .32, -.31, .015))

    s.wash(F_, "frame", "pallet", [(-.5, .138, K), (-.503, .5), (-.5, .84, K), (0, .845), (.5, .84, K), (.503, .5), (.5, .138, K), (.458, .138, K), (.46, .5), (.458, .798, K), (0, .8), (-.458, .798, K), (-.456, .5), (-.458, .138, K)], UP, .9, 1.5)
    s.glaze(F_, "frame-shade", "pallet", [(.47, .16, K), (.494, .16, K), (.496, .5), (.492, .77, K), (.48, .62), (.475, .4)], NT, .6, 1.6)
    s.glaze(F_, "rail-top-shade", "pallet", [(0, .803), (.455, .803), (.44, .828), (.2, .823)], NT, .6, 1.6)
    fins = ([(-.225, .19), (-.19, .17), (-.169, .24), (-.167, .54), (-.19, .5)], [(.09, .19), (.12, .17), (.141, .24), (.142, .55), (.115, .47)], [(.36, .16), (.428, .155), (.45, .24), (.452, .54), (.424, .5), (.42, .3)])
    wet = ([(-.27, .58), (-.176, .574), (-.2, .606), (-.224, .63), (-.225, .74), (-.245, .742), (-.244, .64)], [(.0, .572), (.13, .574), (.1, .61), (.088, .64), (.087, .72), (.066, .722), (.067, .64), (.03, .61)], [(.35, .58), (.444, .574), (.42, .605), (.397, .63), (.396, .748), (.34, .75), (.376, .73), (.376, .64)])
    for (b, z), fin, drop in zip(REAR, fins, wet):
        s.wash(F_, b + "-shell", b, at(z, .14, [(-.125, 0, K), (-.13, .045), (-.148, .095), (-.151, .26), (-.149, .426, K), (-.06, .431), (.06, .418), (.149, .425, K), (.151, .26), (.147, .093), (.131, .045), (.125, 0, K)], SWAY[b]), NP, .85, 3)
        s.glaze(F_, b + "-shade", b, fin, NT, .66, 3.1)
        s.wash(F_, b + "-cap", b, at(z, .14, [(-.149, .425, K), (-.134, .46), (-.096, .479, K), (-.095, .612, K), (0, .616), (.096, .612, K), (.095, .478, K), (.135, .459), (.149, .425, K), (.06, .418), (-.06, .431)], SWAY[b]), YP, .92, 3.2, holes=[at(z, .14, [(-.063, .516, K), (-.062, .59, K), (.062, .592, K), (.064, .515, K)])])
        s.glaze(F_, b + "-cap-shade", b, drop, YO, .7, 3.3)
        s.glaze(F_, b + "-wheel-liquid", b, at(z, .14, [(-.056, .53), (-.03, .527), (-.005, .531), (-.006, .562), (-.03, .565), (-.055, .56)]), UM, .7, 3.4)
        s.glaze(F_, b + "-wheel-vapour", b, at(z, .14, [(.006, .531), (.03, .527), (.056, .53), (.055, .561), (.03, .565), (.006, .56)]), AZ, .7, 3.4)
    fins = ([(-.28, .155), (-.216, .152), (-.202, .23), (-.203, .46), (-.226, .42), (-.232, .28)], [(.04, .158), (.092, .154), (.108, .24), (.107, .47), (.07, .465), (.085, .36), (.075, .23)], [(.29, .152), (.402, .152), (.418, .23), (.418, .4), (.396, .33), (.375, .22), (.34, .185)])
    wet = ([(-.28, .495), (-.212, .493), (-.226, .515), (-.237, .54), (-.238, .63), (-.253, .632), (-.254, .55)], [(-.01, .492), (.098, .493), (.08, .52), (.077, .6), (.06, .602), (.058, .545), (.03, .525)], [(.35, .497), (.41, .493), (.392, .518), (.384, .54), (.383, .646), (.33, .649), (.366, .63), (.367, .55)])
    for (b, z), fin, drop in zip(FRONT, fins, wet):
        for k in "ab": s.glaze(F_, f"{b}-paper-{k}", b, at(z, .14, [(-.1, 0, K), (-.115, .2), (-.114, .345, K), (-.086, .383, K), (-.086, .515, K), (.086, .515, K), (.086, .383, K), (.114, .345, K), (.115, .2), (.1, 0, K)]), PA, .95, 4)
        s.wash(F_, b + "-shell", b, at(z, .14, [(-.1, 0, K), (-.105, .04), (-.114, .075), (-.116, .21), (-.114, .345, K), (-.05, .35), (.05, .339), (.114, .345, K), (.116, .21), (.113, .073), (.104, .04), (.1, 0, K)], SWAY[b]), NP, .85, 4.1)
        s.glaze(F_, b + "-shade", b, fin, NT, .66, 4.2)
        s.wash(F_, b + "-cap", b, at(z, .14, [(-.114, .345, K), (-.104, .369), (-.085, .383, K), (-.086, .515, K), (0, .519), (.086, .515, K), (.085, .382, K), (.105, .368), (.114, .345, K), (.05, .339), (-.05, .35)], SWAY[b]), YP, .92, 4.5, holes=[at(z, .14, [(-.056, .413, K), (-.055, .494, K), (.055, .496, K), (.057, .412, K)])])
        s.glaze(F_, b + "-cap-shade", b, drop, YO, .7, 4.6)
        s.glaze(F_, b + "-wheel-liquid", b, at(z, .14, [(-.052, .43), (-.03, .427), (-.005, .431), (-.006, .462), (-.03, .465), (-.051, .46)]), UM, .7, 4.7)
        s.glaze(F_, b + "-wheel-vapour", b, at(z, .14, [(.006, .431), (.03, .427), (.052, .43), (.051, .461), (.03, .465), (.006, .46)]), AZ, .7, 4.7)
    s.glaze(F_, "cylinder-12-mid-label", "cylinder-12-mid", [(-.07, .29, K), (-.071, .37, K), (.03, .372, K), (.025, .33), (.005, .288, K)], PA, .95, 4.3)
    s.glaze(F_, "cylinder-12-mid-rust", "cylinder-12-mid", [(-.094, .145), (-.005, .145), (-.03, .168), (-.085, .175)], BS, .65, 4.3)
    s.pencil(F_, "cylinder-12-left-rub", "cylinder-12-left", [(.22, .4), (.3, .391), (.395, .4)], 4.4)
    p.branch("chain", "pallet", "chain", (5.8, 5, 1.8), (.66, .425, -.462, .015), (.661, .41, -.2, .015), (.66, .406, .1, .0155), (.66, .425, .462, .015))
    s.wash(F_, "base", "pallet", [(-.5, .1, K), (-.501, .14, K), (0, .144), (.5, .14, K), (.502, .1, K), (.442, .099, K), (.44, 0, K), (.36, 0, K), (.358, .098, K), (0, .101), (-.358, .098, K), (-.36, 0, K), (-.44, 0, K), (-.442, .1, K)], UP, .9, 2)
    s.glaze(F_, "base-shade", "pallet", [(.06, .105, K), (.28, .106), (.495, .105, K), (.492, .131, K), (.36, .12), (.2, .112)], NT, .62, 2.1)
    s.glaze(F_, "runner-dark", "pallet", [(.375, .015), (.426, .015), (.426, .085), (.375, .085)], NT, .6, 2.1, curve=False)
    s.glaze(F_, "runner-dark-right", "pallet", [(-.426, .015), (-.375, .015), (-.375, .085), (-.426, .085)], NT, .6, 2.1, curve=False)
    s.glaze(F_, "platform", "scale", [(-.43, .001, K), (-.431, .044, K), (-.19, .045, K), (-.189, .001, K)], NP, .85, 7)
    s.glaze(F_, "display", "scale", [(-.13, .001, K), (-.131, .031, K), (-.04, .03, K), (-.039, .001, K)], NT, .6, 7)
    for k in "ab": s.glaze(F_, f"machine-paper-{k}", "machine", [(-.43, 0, K), (-.43, .33, K), (-.19, .33, K), (-.19, 0, K)], PA, .95, 8, curve=False)
    s.wash(F_, "machine", "machine", [(-.429, .016), (-.432, .17), (-.427, .316), (-.41, .33), (-.31, .334), (-.21, .33), (-.192, .315), (-.187, .17), (-.192, .016), (-.21, .001), (-.31, .002), (-.41, .001)], PA, .95, 8.1)
    s.glaze(F_, "machine-shade", "machine", [(-.33, .012), (-.21, .012), (-.199, .04), (-.198, .29), (-.218, .22), (-.23, .09)], SB, .85, 8.2)
    s.wash(F_, "machine-grille", "machine", ring(-.312, .175, [.084, .079, .086, .081, .085, .08]), NP, .85, 8.3)
    s.glaze(F_, "machine-grille-shade", "machine", [(-.34, .11), (-.28, .106), (-.24, .155), (-.243, .21), (-.27, .18), (-.295, .145)], NT, .65, 8.4)

    s.wash(P_, "deck", "pallet", [(0, -.5, K), (0, .5, K), (.68, .5, K), (.68, -.5, K)], UP, .85, 1, role="texture", curve=False)
    s.glaze(P_, "deck-shade", "pallet", [(.3, -.45), (.62, -.452, K), (.632, -.1), (.636, .3), (.662, .1), (.67, -.49, K), (.45, -.491), (.3, -.488)], SB, .85, 1.2)
    s.wash(P_, "frame", "pallet", [(0, -.5, K), (.34, -.504), (.68, -.5, K), (.682, -.458, K), (.34, -.46), (.042, -.458, K), (.04, 0), (.042, .458, K), (.34, .456), (.68, .458, K), (.68, .5, K), (.34, .503), (0, .5, K), (-.003, 0)], UP, .9, 6)
    s.glaze(P_, "frame-shade", "pallet", [(.2, -.496, K), (.45, -.497), (.674, -.496, K), (.672, -.466, K), (.52, -.478), (.36, -.488)], NT, .6, 6.1)
    tops = {"cylinder-27-right": ([.149, .146, .152, .147, .15, .148], [(-.05, -.11), (.03, -.132), (.11, -.08), (.133, .01), (.1, -.02), (.05, -.09)]), "cylinder-27-mid": ([.15, .148, .151, .147, .149, .151], [(0, -.115), (.08, -.11), (.13, -.03), (.126, .05), (.103, .0), (.07, -.075)]), "cylinder-27-left": ([.148, .151, .147, .15, .152, .147], [(-.08, -.085), (0, -.13), (.09, -.1), (.128, -.03), (.09, -.045), (.01, -.1)]), "cylinder-12-service": ([.114, .111, .116, .112, .115, .113], [(-.02, -.082), (.05, -.09), (.098, -.02), (.09, .035), (.07, -.03)]), "cylinder-12-mid": ([.112, .116, .113, .115, .112, .115], [(.01, -.086), (.07, -.074), (.1, 0), (.085, .02), (.065, -.045)]), "cylinder-12-left": ([.115, .112, .115, .113, .116, .112], [(-.055, -.066), (.0, -.096), (.075, -.07), (.098, -.01), (.06, -.05)])}
    for (b, z), x, inner, level in [(q, .239, .078, 3) for q in REAR] + [(q, .509, .068, 2) for q in FRONT]:
        rim, fin = tops[b]
        for k in "ab": s.glaze(P_, f"{b}-paper-{k}", b, ring(x, z, rim), PA, .95, level)
        s.wash(P_, b + "-cap", b, ring(x, z, rim), YP, .92, level + .1)
        s.glaze(P_, b + "-cap-shade", b, [(x + u, z + w) for u, w in fin], YO, .7, level + .2)
        s.wash(P_, b + "-well", b, ring(x, z, [inner, inner - .003, inner + .002, inner - .001, inner, inner - .002]), NP, .9, level + .3)
        s.glaze(P_, b + "-wheel-liquid", b, ring(x, z - .033, [.027, .024, .028, .025, .026]), UM, .7, level + .4)
        s.glaze(P_, b + "-wheel-vapour", b, ring(x, z + .033, [.026, .028, .024, .027, .025]), AZ, .7, level + .4)
    s.wash(P_, "platform", "scale", [(.821, -.429, K), (.818, -.31), (.821, -.191, K), (.94, -.188), (1.059, -.191, K), (1.063, -.31), (1.059, -.43, K), (.94, -.433)], NP, .85, .8)
    s.glaze(P_, "platform-shade", "scale", [(.87, -.416), (1.045, -.416), (1.048, -.22), (1.015, -.28), (.98, -.37)], NT, .65, .9)
    s.glaze(P_, "display", "scale", [(.86, -.13, K), (.859, -.041, K), (1.02, -.04, K), (1.021, -.13, K)], NT, .6, .8)
    s.wash(P_, "machine", "machine", [(1.777, -.41), (1.773, -.31), (1.777, -.21), (1.8, -.19), (1.98, -.187), (2.17, -.19), (2.194, -.21), (2.198, -.31), (2.193, -.41), (2.17, -.43), (1.98, -.434), (1.8, -.43)], PA, .95, 9)
    s.glaze(P_, "machine-shade", "machine", [(1.87, -.417), (2.17, -.416), (2.184, -.3), (2.18, -.22), (2.15, -.3), (2.12, -.37), (2.0, -.392)], SB, .85, 9.1)
    s.pencil(P_, "machine-vent", "machine", [(1.86, -.235), (1.95, -.231), (2.06, -.236)], 9.2)
    for name, z in (("liquid", -.34), ("vapour", -.28)):
        p.branch(f"hose-{name}-1", "hose-1", "hose", (5, 1.7, 7), (-.015, .444, z, .0155), (-.018, .65, z, .015), (-.015, .846, z, .015))
        p.branch(f"hose-{name}-2", "hose-2", "hose", (5, 1.7, 7.1), (-.017, .842, z, .015), (.02, .85, z, .015), (.057, .842, z, .015))
        p.branch(f"hose-{name}-3", "hose-3", "hose", (5, 1.7, 7), (.055, .846, z, .015), (.058, .64, z, .015), (.055, .444, z, .0155))
    pool(p, {"chain", "machine-handle"} | {f"hose-{n}-{t}" for n in ("liquid", "vapour") for t in "123"})
    s.views[E_] = [shape for shape in s.views[E_] if not shape["id"].startswith("hose-vapour")]

    for b, dw in (("cylinder-27-right", .012), ("cylinder-27-mid", .02), ("cylinder-27-left", .027)):
        p.add(pot(b + "-shell", b, GE, NP, .149, [[0, .125], [.04, .125], [.06, .14], [.09, .149], [.25, .1505], [.425, .149]], tone=.85), pot(b + "-shoulder", b, YE, YP, .149, [[.419, .1505], [.445, .145], [.468, .122], [.484, .09]], tone=.9),
              lens(b + "-shade", b, GE, NT, .149, [(.03, .062, dw, .072), (.1, .073, dw, .085), (.22, .074, dw + .004, .086), (.32, .078, dw + .01, .076), (.39, .082, dw + .016, .058)]), lens(b + "-shoulder-shade", b, YE, YO, .149, [(.426, .072, dw, .086), (.455, .068, dw, .078), (.478, .054, dw, .062)]),
              pot(b + "-guard", b, YE, YP, .149, [[.476, .08], [.476, .095], [.52, .0955], [.52, .08], [.476, .08]], tone=.88), cheek(b + "-cheek-left", b, .149, .095, .08, 50, 1, .51, .6), cheek(b + "-cheek-right", b, .149, .095, .08, 50, -1, .51, .6),
              pot(b + "-hoop", b, YE, YO, .149, [[.594, .079], [.594, .0955], [.604, .0975], [.614, .0945], [.614, .079], [.594, .079]], role="texture", tone=.65),
              slab(b + "-wheel-liquid", b, HW, UM, (.046, .06, .046), (.149, .53, -.031), role="texture", tone=.55, round=.014), slab(b + "-wheel-vapour", b, HW, AZ, (.046, .06, .046), (.149, .53, .031), role="texture", tone=.55, round=.014))
    for b, dw in (("cylinder-12-service", .006), ("cylinder-12-mid", .013), ("cylinder-12-left", .02)):
        p.add(pot(b + "-shell", b, GE, NP, .114, [[0, .1], [.036, .1], [.05, .108], [.075, .114], [.2, .1155], [.345, .114]], tone=.85), pot(b + "-shoulder", b, YE, YP, .114, [[.34, .1155], [.36, .112], [.377, .097], [.39, .076]], tone=.9),
              lens(b + "-shade", b, GE, NT, .114, [(.025, .05, dw, .058), (.08, .058, dw, .067), (.17, .059, dw + .003, .067), (.25, .062, dw + .008, .058), (.315, .065, dw + .013, .044)]), lens(b + "-shoulder-shade", b, YE, YO, .114, [(.346, .058, dw, .066), (.368, .054, dw, .06), (.386, .043, dw, .048)]),
              pot(b + "-guard", b, YE, YP, .114, [[.378, .071], [.378, .085], [.416, .0855], [.416, .071], [.378, .071]], tone=.88), cheek(b + "-cheek-left", b, .114, .085, .071, 48, 1, .41, .503), cheek(b + "-cheek-right", b, .114, .085, .071, 48, -1, .41, .503),
              pot(b + "-hoop", b, YE, YO, .114, [[.497, .07], [.497, .0855], [.507, .0875], [.517, .0845], [.517, .07], [.497, .07]], role="texture", tone=.65),
              slab(b + "-wheel-liquid", b, HW, UM, (.046, .06, .046), (.114, .43, -.031), role="texture", tone=.55, round=.014), slab(b + "-wheel-vapour", b, HW, AZ, (.046, .06, .046), (.114, .43, .031), role="texture", tone=.55, round=.014))
    for name, z in (("right", -.4), ("left", .4)):
        p.add(cut(f"runner-{name}", "pallet", ZN, UP, [(0, z - .04), (.104, z - .04), (.104, z + .04), (0, z + .04)], "yz", 0, .68, tone=.85, holes=[[[.015, z - .025], [.085, z - .025], [.085, z + .025], [.015, z + .025]]]))
    p.add(slab("deck", "pallet", ZN, UP, (.68, .04, 1.0), (.34, .12, 0), tone=.85, round=.008), slab("deck-plate", "pallet", ZN, SB, (.592, .008, .912), (.34, .14, 0), role="texture", tone=.7))
    for name, x, z in (("rear-right", .021, -.479), ("rear-left", .021, .479), ("front-right", .659, -.479), ("front-left", .659, .479)):
        p.add(slab(f"post-{name}", "pallet", ZN, UP, (.042, .703, .042), (x, .4885, z), tone=.88, round=.008))
    for name, y in (("mid", .46), ("top", .819)):
        p.add(slab(f"rail-rear-{name}", "pallet", ZN, UP, (.04, .042, .92), (.021, y, 0), tone=.88, round=.008), slab(f"rail-right-{name}", "pallet", ZN, UP, (.6, .042, .04), (.34, y, -.479), tone=.88, round=.008), slab(f"rail-left-{name}", "pallet", ZN, UP, (.6, .042, .04), (.34, y, .479), tone=.88, round=.008))
    p.add(cut("base-shade", "pallet", ZN, NT, [(.26, .014), (.665, .014), (.668, .092), (.6, .078), (.45, .042)], "xy", -.448, -.438, role="texture", tone=.55), cut("base-shade-left", "pallet", ZN, NT, [(.3, .014), (.665, .014), (.668, .09), (.57, .06), (.44, .035)], "xy", .438, .448, role="texture", tone=.55),
          cut("base-shade-front", "pallet", ZN, NT, [(.106, .0), (.106, .492), (.133, .488), (.124, .25)], "yz", .678, .687, role="texture", tone=.55), cut("post-shade-left", "pallet", ZN, NT, [(.16, .467), (.16, .497), (.5, .497), (.74, .492), (.6, .473)], "yz", .678, .687, role="texture", tone=.55),
          cut("rail-shade-right", "pallet", ZN, NT, [(.22, .443), (.635, .444), (.61, .467), (.4, .463)], "xy", -.507, -.497, role="texture", tone=.55), blob("base-rust", "pallet", ZN, BS, (.065, .038, -.441), (.05, .03, .008), role="texture", tone=.5), blob("weld-rust-left", "pallet", ZN, BS, (.681, .19, .476), (.008, .05, .017), role="texture", tone=.5),
          soft("cylinder-12-service-label", "cylinder-12-service", GE, PA, [(.107, .213, -.039, .074, .0825), (.106, .288, -.039, .074, .0825)], rot=FLAT, role="texture", tone=.9), blob("cylinder-12-mid-rust", "cylinder-12-mid", GE, BS, (.206, .02, -.035), (.014, .024, .034), role="texture", tone=.5))
    p.add(slab("platform", "scale", AL, NP, (.24, .042, .24), (.12, .021, 0), tone=.75, round=.01), cut("platform-shade", "scale", AL, NT, [(-.106, .05), (-.106, .225), (.09, .228), (.03, .195), (-.06, .16)], "zx", .038, .048, role="texture", tone=.55), slab("display", "scale", AB, NT, (.16, .03, .09), (.12, .015, .225), role="texture", tone=.5, round=.008),
          slab("machine", "machine", MH, PA, (.42, .33, .24), (.21, .165, 0), tone=.95, round=.026), cut("machine-shade", "machine", MH, SB, [(.105, .016), (.39, .02), (.405, .06), (.404, .28), (.375, .23), (.345, .1), (.225, .05)], "xy", -.13, -.117, role="texture", tone=.75), cut("machine-shade-front", "machine", MH, SB, [(.02, -.02), (.025, .1), (.05, .112), (.29, .11), (.22, .095), (.09, .085)], "yz", .417, .428, role="texture", tone=.75),
          lathe("machine-grille", "machine", MH, NP, [[.41, 0], [.41, .078], [.427, .083], [.431, .072], [.431, 0]], [1, 0, 0], [0, .175, 0], tone=.8), lathe("machine-grille-shade", "machine", MH, NT, [[.42, 0], [.42, .045], [.434, .048], [.438, .03], [.438, 0]], [1, 0, 0], [0, .168, .01], role="texture", tone=.55), slab("machine-ports", "machine", BR, YO, (.034, .032, .092), (-.003, .27, 0), role="texture", tone=.65, round=.006))
    pen(p, .13)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.26, 0), (.4, .02), (1.3, .004), (2.28, 0), (2.36, -.055), (1.4, -.085), (.4, -.1), (-.2, -.07)])
    s.ground(F_, "ground", ROOT, [(-.62, 0), (0, .02), (.62, 0), (.72, -.06), (.1, -.1), (-.56, -.07)])
    s.ground(P_, "ground", ROOT, [(.16, -.46, K), (.64, -.46, K), (.64, .32, K), (.74, -.05), (.79, -.35), (.8, -.58), (.5, -.62), (.2, -.59)])
    s.glaze(E_, "fork-right", "forks", [(-.13, .462, K), (-.07, .46, K), (-.068, .2), (-.05, .062), (.03, .06, K), (.03, 0, K), (-.09, .002), (-.128, .06), (-.13, .25)], NT, .55, 1)
    for name, z in (("fork-right", -.18), ("fork-left", .18)):
        strokes(s, P_, name, "forks", [[(-.13, z - .05, K), (-.131, z + .05, K), (.03, z + .052, K), (.03, z - .052, K)], [(.62, z - .051, K), (.62, z + .05, K), (.72, z + .049, K), (.72, z - .05, K)]], NT, .55, .5)
        s.glaze(F_, name, "forks", [(z - .05, 0, K), (z - .052, .09, K), (z + .05, .09, K), (z + .05, 0, K)], NT, .55, .6)
        p.add(cut(name, "forks", FK, NT, [(-.01, .02), (.02, 0), (.84, 0), (.84, .042), (.05, .044), (.05, .462), (-.01, .462)], "xy", z - .05, z + .05, tone=.5))
    s.wash(E_, "cylinder-12-mid-shell", "cylinder-12-mid", [(.41, .14, K), (.395, .24), (.394, .37), (.396, .486, K), (.51, .481), (.622, .485, K), (.625, .33), (.62, .21), (.608, .14, K)], NP, .85, 2)
    s.glaze(E_, "cylinder-12-mid-shade", "cylinder-12-mid", [(.55, .17), (.598, .168), (.61, .27), (.608, .455), (.58, .39), (.572, .27)], NT, .64, 2.05)
    s.wash(E_, "cylinder-12-mid-cap", "cylinder-12-mid", [(.396, .486, K), (.426, .526, K), (.427, .655, K), (.51, .659), (.593, .655, K), (.593, .526, K), (.622, .485, K), (.51, .481)], YP, .92, 2.1)
    s.glaze(E_, "cylinder-12-mid-cap-shade", "cylinder-12-mid", [(.53, .5), (.6, .5), (.58, .538), (.578, .638), (.545, .64), (.548, .57)], YO, .72, 2.3)
    s.wash(E_, "cylinder-27-right-shell", "cylinder-27-right", [(.114, .14, K), (.09, .24), (.088, .42), (.091, .567, K), (.24, .56), (.388, .565, K), (.391, .4), (.386, .23), (.364, .14, K)], NP, .85, 3)
    s.glaze(E_, "cylinder-27-right-shade", "cylinder-27-right", [(.25, .17), (.35, .168), (.373, .28), (.37, .53), (.325, .45), (.31, .29)], NT, .66, 3.1)
    s.wash(E_, "cylinder-27-right-cap", "cylinder-27-right", [(.091, .567, K), (.142, .615, K), (.144, .754, K), (.24, .758), (.334, .753, K), (.336, .615, K), (.388, .565, K), (.24, .56)], YP, .92, 3.2)
    s.glaze(E_, "cylinder-27-right-cap-shade", "cylinder-27-right", [(.24, .58), (.36, .58), (.318, .625), (.316, .735), (.26, .738), (.266, .65)], YO, .72, 3.3)
    b = "cylinder-12-service"
    for k in "ab": s.glaze(E_, f"{b}-paper-{k}", b, [(.41, .14, K), (.394, .3), (.396, .485, K), (.426, .525, K), (.426, .656, K), (.594, .656, K), (.594, .525, K), (.622, .485, K), (.624, .3), (.608, .14, K)], PA, .95, 4)
    s.wash(E_, b + "-shell", b, [(.41, .14, K), (.394, .23), (.393, .36), (.396, .486, K), (.51, .48), (.623, .485, K), (.626, .34), (.621, .22), (.608, .14, K)], NP, .85, 4.1)
    s.glaze(E_, b + "-shade", b, [(.48, .17), (.594, .168), (.608, .26), (.606, .46), (.57, .4), (.555, .27)], NT, .66, 4.2)
    s.wash(E_, b + "-cap", b, [(.396, .486, K), (.424, .524, K), (.426, .657, K), (.51, .661), (.595, .656, K), (.594, .524, K), (.623, .485, K), (.51, .48)], YP, .92, 4.5)
    s.glaze(E_, b + "-cap-shade", b, [(.5, .502), (.6, .502), (.578, .54), (.576, .64), (.525, .642), (.53, .57)], YO, .72, 4.6)
    s.wash(E_, "frame", "pallet", [(0, .13, K), (-.004, .5), (0, .84, K), (.34, .846), (.68, .84, K), (.685, .5), (.68, .13, K), (.624, .13, K), (.627, .435, K), (.34, .439), (.054, .435, K), (.056, .13, K)], UP, 1.0, 6, role="texture", holes=[[(.055, .487, K), (.052, .64), (.055, .785, K), (.34, .782), (.625, .785, K), (.628, .64), (.625, .487, K), (.34, .49)]])
    s.glaze(E_, "frame-shade", "pallet", [(.638, .15, K), (.67, .15, K), (.673, .5), (.669, .76, K), (.652, .6), (.647, .38)], NT, .6, 6.1)
    s.glaze(E_, "base-paper", "pallet", [(0, 0, K), (0, .14, K), (.68, .14, K), (.68, 0, K)], PA, .95, 6.1, curve=False)
    s.wash(E_, "base", "pallet", [(0, 0, K), (-.004, .07), (0, .14, K), (.34, .146), (.68, .14, K), (.685, .07), (.68, 0, K), (.34, .005)], UP, .95, 6.2)
    s.glaze(E_, "base-shade", "pallet", [(.3, .03), (.65, .03), (.652, .112), (.5, .095)], NT, .62, 6.3)
    s.glaze(E_, "base-rust", "pallet", [(.03, .03), (.15, .03), (.12, .085), (.045, .1)], BS, .65, 6.3)
    s.glaze(E_, "platform", "scale", [(.82, 0, K), (.818, .058, K), (.94, .062), (1.06, .058, K), (1.062, 0, K)], NT, .6, 5)
    s.wash(E_, "machine", "machine", [(1.776, .02), (1.772, .18), (1.78, .32), (1.98, .335), (2.18, .325), (2.199, .17), (2.192, .015), (1.98, .001), (1.79, .003)], PA, .95, 5)
    s.glaze(E_, "machine-shade", "machine", [(1.9, .03), (2.155, .03), (2.168, .15), (2.16, .28), (2.1, .19), (2.0, .1)], SB, .95, 5.1)
    p.branch("machine-handle", "machine", "grip", (4.8, 8.6, 9.3), (1.87, .32, -.31, .024), (1.89, .37, -.31, .024), (1.985, .38, -.31, .025), (2.08, .37, -.31, .024), (2.1, .32, -.31, .024))

    s.wash(F_, "frame", "pallet", [(-.5, .13, K), (-.504, .5), (-.5, .84, K), (0, .846), (.5, .84, K), (.504, .5), (.5, .13, K), (.445, .13, K), (.448, .5), (.445, .785, K), (0, .789), (-.445, .785, K), (-.443, .5), (-.445, .13, K)], UP, 1.0, 5.5, role="texture")
    s.glaze(F_, "frame-shade", "pallet", [(.458, .15, K), (.49, .15, K), (.493, .5), (.488, .77, K), (.472, .6), (.466, .4)], NT, .6, 5.6)
    s.wash(F_, "rear-row", "cylinder-27-mid", [(-.435, .14, K), (-.459, .24), (-.46, .567, K), (-.31, .56), (-.156, .566, K), (0, .56), (.155, .567, K), (.31, .56), (.459, .566, K), (.461, .24), (.435, .14, K)], NP, .85, 3)
    s.glaze(F_, "rear-row-shade", "cylinder-27-mid", [(.424, .19), (.441, .24), (.443, .54), (.42, .5)], NT, .66, 3.1)
    for (b, z), drop in zip(REAR, ([(-.29, .585), (-.18, .582), (-.222, .63), (-.224, .73), (-.285, .735), (-.28, .65)], [(.0, .58), (.12, .582), (.085, .625), (.083, .738), (.05, .74), (.045, .65)], [(.32, .588), (.436, .582), (.394, .63), (.392, .738), (.345, .742), (.35, .66)])):
        s.wash(F_, b + "-cap", b, at(z, .14, [(-.147, .427, K), (-.097, .476, K), (-.095, .614, K), (0, .618), (.095, .613, K), (.096, .475, K), (.148, .426, K), (0, .42)], SWAY[b]), YP, .92, 3.2)
        s.glaze(F_, b + "-cap-shade", b, drop, YO, .72, 3.3)
    fins = ([(-.33, .165), (-.225, .165), (-.21, .26), (-.213, .46), (-.255, .4), (-.265, .26)], [(.01, .168), (.084, .165), (.1, .26), (.098, .465), (.05, .455), (.065, .3)], [(.3, .165), (.394, .165), (.41, .25), (.41, .42), (.37, .34), (.35, .23)])
    wet = ([(-.31, .505), (-.222, .502), (-.243, .54), (-.245, .635), (-.292, .64), (-.29, .57)], [(-.02, .502), (.09, .503), (.068, .545), (.067, .64), (.035, .642), (.036, .56)], [(.32, .505), (.398, .503), (.378, .54), (.377, .645), (.33, .646), (.336, .57)])
    for (b, z), fin, drop in zip(FRONT, fins, wet):
        for k in "ab": s.glaze(F_, f"{b}-paper-{k}", b, at(z, .14, [(-.1, 0, K), (-.115, .16), (-.114, .345, K), (-.086, .384, K), (-.085, .516, K), (.085, .516, K), (.086, .384, K), (.114, .345, K), (.115, .16), (.1, 0, K)]), PA, .95, 4)
        s.wash(F_, b + "-shell", b, at(z, .14, [(-.1, 0, K), (-.115, .09), (-.116, .22), (-.114, .346, K), (0, .34), (.114, .345, K), (.116, .2), (.113, .08), (.1, 0, K)], SWAY[b]), NP, .85, 4.1)
        s.glaze(F_, b + "-shade", b, fin, NT, .66, 4.2)
        s.wash(F_, b + "-cap", b, at(z, .14, [(-.114, .346, K), (-.086, .384, K), (-.085, .516, K), (0, .521), (.085, .516, K), (.086, .383, K), (.114, .345, K), (0, .34)], SWAY[b]), YP, .92, 4.5)
        s.glaze(F_, b + "-cap-shade", b, drop, YO, .72, 4.6)
    p.branch("chain", "pallet", "chain", (5.8, 5.8, 1.8), (.655, .425, -.462, .026), (.655, .407, 0, .027), (.655, .425, .462, .026))
    s.wash(F_, "base", "pallet", [(-.5, .09, K), (-.501, .14, K), (0, .146), (.5, .14, K), (.502, .09, K), (.443, .088, K), (.44, 0, K), (.36, 0, K), (.357, .088, K), (0, .091), (-.357, .088, K), (-.36, 0, K), (-.44, 0, K), (-.443, .09, K)], UP, .95, 2)
    s.glaze(F_, "base-shade", "pallet", [(.02, .095, K), (.26, .097), (.488, .095, K), (.485, .134, K), (.34, .122), (.18, .108)], NT, .62, 2.1)
    s.glaze(F_, "platform", "scale", [(-.43, 0, K), (-.431, .058, K), (-.19, .058, K), (-.189, 0, K)], NT, .6, 7)
    for k in "ab": s.glaze(F_, f"machine-paper-{k}", "machine", [(-.43, 0, K), (-.43, .33, K), (-.19, .33, K), (-.19, 0, K)], PA, .95, 8, curve=False)
    s.wash(F_, "machine", "machine", [(-.428, .02), (-.433, .17), (-.424, .318), (-.31, .335), (-.196, .318), (-.186, .17), (-.192, .018), (-.31, .001)], PA, .95, 8.1)
    s.glaze(F_, "machine-shade", "machine", [(-.32, .03), (-.222, .03), (-.212, .15), (-.218, .28), (-.25, .2), (-.275, .09)], SB, .95, 8.2)

    s.wash(P_, "deck", "pallet", [(0, -.5, K), (-.004, 0), (0, .5, K), (.34, .504), (.68, .5, K), (.684, 0), (.68, -.5, K), (.34, -.504)], UP, .85, 1)
    s.glaze(P_, "deck-shade", "pallet", [(.2, -.47), (.42, -.478), (.655, -.476, K), (.66, -.1), (.645, .3), (.628, 0), (.618, -.41, K), (.42, -.43)], NT, .6, 1.2)
    s.glaze(P_, "frame", "pallet", [(0, -.5, K), (.68, -.5, K), (.68, -.446, K), (.34, -.449), (.055, -.446, K), (.052, 0), (.055, .446, K), (.34, .449), (.68, .446, K), (.68, .5, K), (0, .5, K)], UP, 1.0, 6)
    tops = {"cylinder-27-right": ([.149, .146, .152, .147, .15, .148], [(-.07, -.1), (.04, -.126), (.12, -.06), (.125, .02), (.08, -.04), (.02, -.08)]), "cylinder-27-mid": ([.15, .147, .151, .148, .15, .147], [(0, -.118), (.08, -.105), (.13, -.01), (.115, .06), (.09, -.02), (.05, -.07)]), "cylinder-27-left": ([.147, .151, .147, .15, .151, .148], [(-.05, -.112), (.05, -.12), (.115, -.065), (.12, -.01), (.06, -.06)]), "cylinder-12-service": ([.114, .111, .116, .112, .115, .113], [(-.03, -.08), (.05, -.088), (.096, -.02), (.09, .03), (.05, -.045)]), "cylinder-12-mid": ([.112, .116, .113, .115, .112, .115], [(0, -.088), (.07, -.075), (.098, 0), (.08, .02), (.045, -.05)]), "cylinder-12-left": ([.115, .112, .115, .113, .116, .112], [(-.05, -.07), (.03, -.095), (.09, -.045), (.085, 0), (.03, -.055)])}
    for (b, z), x, inner, level in [(q, .239, .068, 3) for q in REAR] + [(q, .509, .058, 2) for q in FRONT]:
        rim, fin = tops[b]
        s.glaze(P_, b + "-paper", b, ring(x, z, rim), PA, .95, level)
        s.wash(P_, b + "-cap", b, ring(x, z, rim), YP, .92, level + .1)
        s.glaze(P_, b + "-cap-shade", b, [(x + u, z + w) for u, w in fin], YO, .72, level + .2)
        s.glaze(P_, b + "-well", b, ring(x, z, [inner, inner - .005, inner + .003, inner - .003, inner + .002]), NT, .6, level + .3)
    s.glaze(P_, "platform", "scale", [(.821, -.429, K), (.818, -.31), (.821, -.191, K), (1.059, -.191, K), (1.063, -.31), (1.059, -.43, K)], NT, .6, .8)
    s.wash(P_, "machine", "machine", [(1.778, -.41), (1.772, -.31), (1.78, -.206), (1.98, -.186), (2.185, -.2), (2.199, -.31), (2.19, -.412), (1.98, -.434)], PA, .95, 9)
    s.glaze(P_, "machine-shade", "machine", [(1.88, -.4), (2.16, -.4), (2.17, -.3), (2.162, -.23), (2.1, -.32), (2.0, -.36)], SB, .95, 9.1)
    p.soft("hose-1", "hose-1", [(-.003, 0, 0, .021, .045, 4), (.2, .004, .002, .02, .044, 4), (.404, 0, 0, .021, .045, 4)], NT, HR, .5, (5, 1.7, 7), line=False, cap=(.004, .012), flow=1)
    p.soft("hose-2", "hose-2", [(-.018, -.004, 0, .021, .045, 4), (.035, .003, 0, .021, .045, 4), (.088, -.004, 0, .021, .045, 4)], NT, HR, .5, (5, 1.7, 7.1), line=False, cap=(.006, .006), flow=1)
    p.soft("hose-3", "hose-3", [(-.004, 0, 0, .021, .045, 4), (.2, .004, -.002, .02, .044, 4), (.404, 0, 0, .021, .045, 4)], NT, HR, .5, (5, 1.7, 7), line=False, cap=(.012, .004), flow=1)
    pool(p, {"chain", "machine-handle"})

    for b, dw in (("cylinder-27-right", .012), ("cylinder-27-mid", .022), ("cylinder-27-left", .03)):
        p.add(pot(b + "-shell", b, GE, NP, .149, [[0, .124], [.05, .128], [.09, .1485], [.26, .151], [.425, .149]], tone=.85), pot(b + "-shoulder", b, YE, YP, .149, [[.415, .151], [.45, .142], [.486, .092]], tone=.9), pot(b + "-guard", b, YE, YP, .149, [[.478, .074], [.478, .095], [.614, .0965], [.614, .074], [.478, .074]], tone=.88),
              lens(b + "-shade", b, GE, NT, .149, [(.03, .068, dw, .076), (.12, .082, dw, .086), (.26, .086, dw + .005, .08), (.37, .092, dw + .014, .06)]), lens(b + "-cap-shade", b, YE, YO, .149, [(.426, .08, dw, .084), (.46, .072, dw, .072), (.5, .05, dw * .8, .058), (.598, .05, dw * .8, .056)], tone=.6), pot(b + "-well", b, BR, NT, .149, [[.48, .073], [.56, .073]], role="texture", tone=.5))
    for b, dw in (("cylinder-12-service", .006), ("cylinder-12-mid", .014), ("cylinder-12-left", .022)):
        p.add(pot(b + "-shell", b, GE, NP, .114, [[0, .099], [.04, .102], [.075, .1135], [.21, .116], [.345, .114]], tone=.85), pot(b + "-shoulder", b, YE, YP, .114, [[.336, .116], [.365, .109], [.39, .082]], tone=.9), pot(b + "-guard", b, YE, YP, .114, [[.38, .066], [.38, .085], [.517, .0865], [.517, .066], [.38, .066]], tone=.88),
              lens(b + "-shade", b, GE, NT, .114, [(.03, .058, dw, .06), (.1, .07, dw, .066), (.2, .073, dw + .004, .061), (.3, .077, dw + .011, .045)]), lens(b + "-cap-shade", b, YE, YO, .114, [(.348, .066, dw, .064), (.374, .058, dw, .057), (.41, .048, dw * .8, .05), (.502, .048, dw * .8, .048)], tone=.6), pot(b + "-well", b, BR, NT, .114, [[.385, .065], [.465, .065]], role="texture", tone=.5))
    p.add(slab("runner-right", "pallet", ZN, UP, (.68, .108, .08), (.34, .054, -.4), tone=.85, round=.01), slab("runner-left", "pallet", ZN, UP, (.68, .108, .08), (.34, .054, .4), tone=.85, round=.01), slab("deck", "pallet", ZN, UP, (.68, .05, 1.0), (.34, .115, 0), tone=.85, round=.012), slab("deck-touch", "pallet", ZN, SB, (.56, .02, .88), (.34, .138, 0), role="texture", tone=.7))
    for name, x, z in (("rear-right", .0275, -.4725), ("rear-left", .0275, .4725), ("front-right", .6525, -.4725), ("front-left", .6525, .4725)):
        p.add(slab(f"post-{name}", "pallet", ZN, UP, (.055, .705, .055), (x, .4875, z), tone=.9, round=.012))
    p.add(slab("rail-rear", "pallet", ZN, UP, (.05, .055, .9), (.027, .8125, 0), tone=.9, round=.012), slab("rail-right", "pallet", ZN, UP, (.58, .055, .05), (.34, .8125, -.4735), tone=.9, round=.012), slab("rail-left", "pallet", ZN, UP, (.58, .055, .05), (.34, .8125, .4735), tone=.9, round=.012),
          slab("rail-mid-rear", "pallet", ZN, NT, (.05, .052, .9), (.027, .461, 0), role="texture", tone=.55, round=.012), slab("rail-mid-right", "pallet", ZN, UP, (.58, .052, .05), (.34, .461, -.4735), tone=.9, round=.012), slab("rail-mid-left", "pallet", ZN, UP, (.58, .052, .05), (.34, .461, .4735), tone=.9, round=.012),
          cut("base-shade", "pallet", ZN, NT, [(.3, .02), (.66, .02), (.665, .13), (.5, .1)], "xy", -.51, -.43, role="texture", tone=.55), cut("base-shade-front", "pallet", ZN, NT, [(.095, -.05), (.095, .49), (.136, .485), (.128, .15)], "yz", .67, .7, role="texture", tone=.55), cut("post-shade-left", "pallet", ZN, NT, [(.15, .455), (.15, .496), (.5, .497), (.74, .49), (.6, .463)], "yz", .67, .7, role="texture", tone=.55),
          blob("base-rust", "pallet", ZN, BS, (.09, .062, -.44), (.06, .04, .02), role="texture", tone=.5),
          slab("platform", "scale", AL, NT, (.24, .056, .24), (.12, .028, 0), tone=.55, round=.012), slab("machine", "machine", MH, PA, (.422, .334, .244), (.21, .167, 0), tone=.95, round=.04), cut("machine-shade", "machine", MH, SB, [(.125, .03), (.38, .03), (.393, .15), (.385, .28), (.325, .19), (.225, .1)], "xy", -.138, -.11, role="texture", tone=.75), cut("machine-shade-front", "machine", MH, SB, [(.03, -.01), (.03, .088), (.15, .098), (.28, .092), (.2, .06), (.09, .035)], "yz", .41, .438, role="texture", tone=.75))
    pen(p, .13)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.34, 0), (.9, .03), (2.34, 0), (2.2, -.17), (.4, -.2)])
    s.ground(F_, "ground", ROOT, [(-.68, 0), (0, .03), (.7, 0), (.5, -.18), (-.5, -.17)])
    s.ground(P_, "ground", ROOT, [(.2, -.45, K), (.62, -.45, K), (.62, .3, K), (.78, -.1), (.86, -.45), (.7, -.7), (.25, -.68)])
    s.glaze(E_, "fork-right", "forks", [(-.14, .462, K), (-.05, .46, K), (-.045, .1), (.05, .08, K), (.05, 0, K), (-.12, .01)], NT, .5, 1)
    s.wash(E_, "load", "pallet", [(.1, .1, K), (.088, .35), (.095, .575, K), (.24, .585), (.385, .565, K), (.4, .485, K), (.51, .492), (.62, .483, K), (.625, .3), (.61, .1, K)], NP, .9, 2)
    strokes(s, E_, "caps", "pallet", [[(.1, .575, K), (.15, .64), (.145, .75, K), (.33, .755, K), (.332, .64), (.385, .565, K)], [(.41, .49, K), (.435, .53), (.43, .65, K), (.59, .65, K), (.588, .53), (.612, .488, K)]], YO, .8, 2.1)
    b = "cylinder-12-service"
    s.glaze(E_, b + "-paper", b, [(.41, .14, K), (.393, .3), (.396, .49, K), (.424, .656, K), (.595, .656, K), (.623, .49, K), (.626, .3), (.61, .14, K)], PA, .95, 4)
    s.glaze(E_, b + "-shell", b, [(.41, .14, K), (.393, .3), (.396, .49, K), (.623, .485, K), (.626, .3), (.61, .14, K)], NP, .9, 4.1)
    s.glaze(E_, b + "-shade", b, [(.5, .17, K), (.6, .17, K), (.607, .3), (.602, .455, K), (.565, .33)], NT, .62, 4.15)
    s.glaze(E_, b + "-cap", b, [(.4, .49, K), (.426, .54), (.424, .656, K), (.595, .656, K), (.594, .54), (.62, .487, K)], YO, .85, 4.2)
    s.wash(E_, "frame", "pallet", [(0, 0, K), (-.006, .42), (0, .84, K), (.34, .85), (.68, .84, K), (.688, .42), (.68, 0, K), (.34, .006)], UP, 1.0, 6, role="texture", holes=[[(.078, .15, K), (.075, .45), (.078, .762, K), (.34, .758), (.602, .762, K), (.605, .45), (.602, .15, K), (.34, .146)]])
    s.glaze(E_, "base-shade", "pallet", [(.28, .02, K), (.48, .018), (.665, .02, K), (.667, .13, K), (.55, .1), (.42, .06)], NT, .62, 6.1)
    s.glaze(E_, "platform", "scale", [(.82, 0, K), (.815, .076, K), (1.062, .076, K), (1.062, 0, K)], NT, .55, 5)
    s.wash(E_, "machine", "machine", [(1.776, .015), (1.771, .18), (1.785, .325), (1.98, .338), (2.18, .326), (2.2, .17), (2.19, .01), (1.98, 0)], PA, .95, 5)
    s.glaze(E_, "machine-shade", "machine", [(1.9, .03), (2.16, .03), (2.172, .16), (2.16, .29), (2.09, .2), (2.0, .1)], SB, 1.0, 5.1)
    p.branch("machine-handle", "machine", "grip", (4.8, 8.6, 9.3), (1.87, .31, -.31, .03), (1.9, .362, -.31, .03), (1.985, .37, -.31, .031), (2.07, .362, -.31, .03), (2.1, .31, -.31, .03))
    s.wash(F_, "load", "pallet", [(-.44, .1, K), (-.462, .35), (-.455, .57), (-.31, .59), (-.155, .565), (0, .59), (.155, .565), (.31, .59), (.455, .57), (.463, .35), (.44, .1, K), (0, .096)], NP, .9, 2)
    strokes(s, F_, "caps", "pallet", [[(z - .135, .575, K), (z - .095, .64), (z - .097, .752, K), (z + .096, .754, K), (z + .094, .64), (z + .136, .573, K)] for z in (-.31, .002, .309)], YO, .7, 2.1)
    s.glaze(F_, "load-shade", "pallet", [(.2, .17), (.41, .165), (.428, .3), (.415, .48), (.36, .33), (.29, .23)], NT, .62, 2.2)
    s.glaze(F_, b + "-paper", b, [(-.41, .14, K), (-.426, .3), (-.424, .49, K), (-.395, .656, K), (-.225, .656, K), (-.196, .49, K), (-.194, .3), (-.21, .14, K)], PA, .95, 4)
    s.glaze(F_, b + "-shell", b, [(-.41, .14, K), (-.426, .3), (-.424, .49, K), (-.196, .487, K), (-.194, .3), (-.21, .14, K)], NP, .9, 4.1)
    s.glaze(F_, b + "-cap", b, [(-.42, .49, K), (-.395, .54), (-.395, .656, K), (-.225, .656, K), (-.225, .54), (-.2, .488, K)], YO, .85, 4.2)
    s.wash(F_, "frame", "pallet", [(-.5, 0, K), (-.506, .42), (-.5, .84, K), (0, .85), (.5, .84, K), (.507, .42), (.5, 0, K), (0, .006)], UP, 1.0, 1.5, role="texture", holes=[[(-.424, .15, K), (-.427, .45), (-.424, .765, K), (0, .761), (.424, .765, K), (.427, .45), (.424, .15, K), (0, .146)]])
    p.branch("chain", "pallet", "chain", (5.8, 5.8, 1.8), (.642, .42, -.43, .031), (.642, .408, 0, .032), (.642, .42, .43, .031))
    s.glaze(F_, "platform", "scale", [(-.43, 0, K), (-.432, .076, K), (-.19, .076, K), (-.188, 0, K)], NT, .55, 7)
    s.glaze(F_, "machine-paper", "machine", [(-.43, 0, K), (-.43, .33, K), (-.19, .33, K), (-.19, 0, K)], PA, .95, 8, curve=False)
    s.wash(F_, "machine", "machine", [(-.426, .012), (-.434, .18), (-.422, .325), (-.31, .338), (-.198, .325), (-.185, .18), (-.195, .01), (-.31, 0)], PA, .95, 8.1)
    s.glaze(F_, "machine-shade", "machine", [(-.32, .03), (-.218, .03), (-.208, .16), (-.215, .29), (-.25, .2), (-.28, .09)], SB, 1.0, 8.2)
    s.wash(P_, "frame", "pallet", [(0, -.5, K), (-.006, 0), (0, .5, K), (.34, .507), (.68, .5, K), (.687, 0), (.68, -.5, K), (.34, -.507)], UP, 1.0, 1)
    s.glaze(P_, "deck-shade", "pallet", [(.15, -.47, K), (.4, -.476), (.65, -.47, K), (.654, -.1), (.64, .3, K), (.615, -.05), (.598, -.4, K), (.4, -.43)], NT, .55, 1.2)
    strokes(s, P_, "caps", "pallet", [ring(.239, z, q) for z, q in ((-.31, [.147, .142, .151, .144, .149]), (0, [.15, .143, .147, .151, .144]), (.31, [.143, .15, .145, .148, .15]))] + [ring(.509, z, q) for z, q in ((0, [.112, .108, .116, .111, .114]), (.31, [.115, .11, .112, .116, .109]))], YO, .7, 3)
    s.glaze(P_, b + "-cap", b, ring(.509, -.31, [.115, .109, .116, .111, .113]), YO, .85, 2)
    s.glaze(P_, "fork-right", "forks", [(-.14, -.23, K), (-.14, -.13, K), (.02, -.13, K), (.02, -.23, K)], NT, .5, .5)
    s.glaze(P_, "fork-left", "forks", [(-.14, .13, K), (-.14, .23, K), (.02, .23, K), (.02, .13, K)], NT, .5, .5)
    s.glaze(P_, "platform", "scale", [(.82, -.43, K), (.816, -.31), (.82, -.19, K), (1.06, -.19, K), (1.064, -.31), (1.06, -.43, K)], NT, .55, .8)
    s.wash(P_, "machine", "machine", [(1.78, -.41), (1.769, -.31), (1.79, -.2), (1.98, -.184), (2.18, -.2), (2.2, -.31), (2.185, -.418), (1.98, -.435)], PA, .95, 9)
    s.glaze(P_, "machine-shade", "machine", [(1.88, -.4), (2.16, -.4), (2.172, -.3), (2.16, -.225), (2.1, -.32), (2.0, -.365)], SB, 1.0, 9.1)
    p.soft("hose-1", "hose-1", [(0, .004, 0, .032, .05, 4), (.2, .007, .003, .031, .048, 4), (.39, .002, 0, .032, .05, 4)], NT, HR, .5, (5, 1.7, 7), line=False, cap=(.004, .02), flow=1)
    p.soft("hose-2", "hose-2", [(-.026, -.012, 0, .032, .05, 4), (.035, -.006, 0, .033, .05, 4), (.096, -.012, 0, .032, .05, 4)], NT, HR, .5, (5, 1.7, 7.1), line=False, cap=(.01, .01), flow=1)
    p.soft("hose-3", "hose-3", [(.01, .002, 0, .032, .05, 4), (.2, .007, -.003, .031, .048, 4), (.4, .004, 0, .032, .05, 4)], NT, HR, .5, (5, 1.7, 7), line=False, cap=(.02, .004), flow=1)
    pool(p, {"chain", "machine-handle"})

    for bone, x, z, q in (("cylinder-27-right", .149, 0, .149), ("cylinder-27-mid", .149, 0, .15), ("cylinder-27-left", .149, 0, .149)):
        p.add(pot(bone + "-shell", bone, GE, NP, x, [[0, .13], [.1, q], [.425, q]], tone=.85), pot(bone + "-cap", bone, YE, YO, x, [[.42, q - .004], [.49, .1], [.613, .098]], role="texture", tone=.65))
    for bone in ("cylinder-12-service", "cylinder-12-mid", "cylinder-12-left"):
        p.add(pot(bone + "-shell", bone, GE, NP, .114, [[0, .102], [.08, .114], [.345, .115]], tone=.85), pot(bone + "-cap", bone, YE, YO, .114, [[.34, .111], [.395, .089], [.516, .087]], role="texture", tone=.65))
    p.add(lens("cylinder-12-service-shade", "cylinder-12-service", GE, NT, .114, [(.02, .072, 0, .062), (.15, .09, .004, .062), (.29, .088, .012, .046)]), lens("cylinder-12-mid-shade", "cylinder-12-mid", GE, NT, .114, [(.02, .07, .014, .062), (.15, .088, .018, .062), (.28, .086, .026, .048)]), lens("cylinder-12-left-shade", "cylinder-12-left", GE, NT, .114, [(.02, .066, .028, .062), (.15, .084, .034, .062), (.3, .08, .04, .044)]))
    p.add(slab("base", "pallet", ZN, UP, (.68, .145, 1.0), (.34, .0725, 0), tone=.9, round=.025))
    for name, x, z in (("rear-right", .039, -.461), ("rear-left", .039, .461), ("front-right", .641, -.461), ("front-left", .641, .461)):
        p.add(slab(f"post-{name}", "pallet", ZN, UP, (.078, .72, .078), (x, .48, z), tone=.9, round=.02))
    p.add(slab("rail-rear", "pallet", ZN, UP, (.075, .078, .87), (.039, .801, 0), tone=.9, round=.02), slab("rail-right", "pallet", ZN, UP, (.55, .078, .075), (.34, .801, -.461), tone=.9, round=.02), slab("rail-left", "pallet", ZN, UP, (.55, .078, .075), (.34, .801, .461), tone=.9, round=.02),
          cut("base-shade", "pallet", ZN, NT, [(.26, .02), (.66, .02), (.665, .125), (.5, .1)], "xy", -.525, -.47, role="texture", tone=.55), cut("base-shade-front", "pallet", ZN, NT, [(.02, -.08), (.02, .48), (.128, .485), (.09, .15)], "yz", .65, .708, role="texture", tone=.55),
          cut("fork-right", "forks", FK, NT, [(-.02, .01), (.02, 0), (.72, 0), (.72, .075), (.065, .08), (.065, .462), (-.02, .462)], "xy", -.23, -.13, tone=.5), cut("fork-left", "forks", FK, NT, [(-.02, .01), (.02, 0), (.72, 0), (.72, .075), (.065, .08), (.065, .462), (-.02, .462)], "xy", .13, .23, tone=.5),
          slab("platform", "scale", AL, NT, (.242, .075, .24), (.12, .0375, 0), tone=.55, round=.02), slab("machine", "machine", MH, PA, (.424, .338, .246), (.21, .169, 0), tone=.95, round=.05), cut("machine-shade", "machine", MH, SB, [(.12, .03), (.38, .03), (.392, .16), (.38, .29), (.31, .2), (.22, .1)], "xy", -.16, -.09, role="texture", tone=.8), cut("machine-shade-front", "machine", MH, SB, [(.03, -.05), (.03, .085), (.16, .098), (.29, .085), (.2, .04), (.1, .01)], "yz", .39, .45, role="texture", tone=.8))


SHEETS = [
    (50, s50,
     [("Every bottle is a pale neutral wash in a swaying pencil contour with a dark turn-away of its own shape, an ochre shoulder that runs down over the grey, and a guard whose opening is bare paper with a blue and a red wheel in it.", "Jede Flasche ist eine helle neutrale Lavierung in einer schwankenden Bleistiftkontur mit einer dunklen Abkehrseite eigener Form, einer Ockerschulter, die über das Grau herabläuft, und einem Schutzkragen, dessen Öffnung blankes Papier mit einem blauen und einem roten Rad ist."),
      ("Hoses painted 15 mm wide (true 12 mm), the chain 19 mm; all outer points on the sizes of the asset, edges bowed by 1 to 4 mm.", "Schläuche 15 mm breit gemalt (wahr 12 mm), die Kette 19 mm; alle Außenpunkte auf den Maßen des Objekts, Kanten um 1 bis 4 mm gebogen."),
      ("Posts, rails and near side of the pallet are one wash with a reserved window; valves and ports of a guard are two brass touches; both hoses lie over each other in the side view.", "Pfosten, Riegel und nahe Seite der Palette sind eine Lavierung mit ausgespartem Fenster; Ventile und Anschlüsse eines Kragens sind zwei Messingtupfer; beide Schläuche liegen in der Seitenansicht übereinander."),
      ("Chain links, stamps, most chequer marks, the far bottles hidden in the side view.", "Kettenglieder, Stempel, die meisten Tränen des Blechs, die in der Seitenansicht verdeckten hinteren Flaschen.")],
     [("Turned bodies with a faint swell; the dark touch is a second body pushed 5 to 10 mm out of the shell away from the light, the guard is open with band, two bent cheeks and an ochre hoop round the valves.", "Gedrehte Körper mit leichter Schwellung; der dunkle Tupfer ist ein zweiter Körper, der 5 bis 10 mm aus dem Mantel vom Licht weg tritt, der Schutzkragen ist offen mit Band, zwei gebogenen Wangen und einem Ockerbügel um die Ventile."),
      ("Guard walls 9 to 10 mm and runner walls 9 mm instead of 3 mm.", "Wände des Schutzkragens 9 bis 10 mm und der Kufen 9 mm statt 3 mm."),
      ("The two valves are one brass block with two wheels; the chequer plate is one cool sheet.", "Die zwei Ventile sind ein Messingblock mit zwei Rädern; das Tränenblech ist eine kühle Platte."),
      ("Pencil lines, louvres, scuffs and the ground wash.", "Bleistiftlinien, Lüftungsschlitze, Schrammen und die Bodenlavierung.")]),
    (100, s100,
     [("Two rows of grey bottles with wet ochre caps behind one chain; one dark touch each and one torn label in each view.", "Zwei Reihen grauer Flaschen mit nassen Ockerkappen hinter einer Kette; je ein dunkler Tupfer und ein zerrissenes Etikett je Ansicht."),
      ("Hoses, chain and handle are brush lines of 30 mm; the wheels are touches of 50 mm.", "Schläuche, Kette und Griff sind Pinsellinien von 30 mm; die Räder sind Tupfer von 50 mm."),
      ("Shoulder and guard are one cap with a reserved opening; valve and wheel are one touch of colour; foot ring and shell are one wash.", "Schulter und Schutzkragen sind eine Kappe mit ausgesparter Öffnung; Ventil und Rad sind ein Farbtupfer; Fußring und Mantel sind eine Lavierung."),
      ("Hoop and cheek lines but one, weld lines, gauges, feet, cable, chequer marks.", "Bügel- und Wangenlinien bis auf eine, Schweißnähte, Manometer, Füße, Kabel, Tränen des Blechs.")],
     [("One shell, one shoulder and one open guard per bottle, each with its touch in full pigment 10 mm proud.", "Je Flasche ein Mantel, eine Schulter und ein offener Schutzkragen, jeweils mit einem 10 mm vorstehenden Tupfer in vollem Pigment."),
      ("Guard walls 15 mm thick, hoses 30 mm.", "Wände des Schutzkragens 15 mm dick, Schläuche 30 mm."),
      ("Valve and wheel are one coloured body; the machine is one soft box with a grille.", "Ventil und Rad sind ein farbiger Körper; das Gerät ist ein weicher Kasten mit einem Gitter."),
      ("Feet, gauges, cable, chips and the marks of the pencil.", "Füße, Manometer, Kabel, Abplatzungen und die Striche des Bleistifts.")]),
    (200, s200,
     [("One wash per mass: the rear row runs together into one grey, six ochre caps stand out of it, the blue frame is painted without a line.", "Eine Lavierung je Masse: die hintere Reihe läuft zu einem Grau zusammen, sechs Ockerkappen stehen daraus hervor, der blaue Rahmen ist ohne Linie gemalt."),
      ("Frame members painted 55 mm wide (true 40 mm); both hoses are one strand 90 mm wide; the chain is a stroke of 52 mm.", "Rahmenstäbe 55 mm breit gemalt (wahr 40 mm); beide Schläuche sind ein Strang von 90 mm Breite; die Kette ist ein Strich von 52 mm."),
      ("Shoulder and guard are one cap, the valves in it one dark drop in the plan; platform and display are one touch.", "Schulter und Schutzkragen sind eine Kappe, die Ventile darin ein dunkler Tropfen im Grundriss; Plattform und Anzeige sind ein Tupfer."),
      ("All pencil details, labels, wheels, louvres, grille.", "Alle Bleistiftdetails, Etiketten, Räder, Lüftungsschlitze, Gitter.")],
     [("Shell, shoulder and an open collar with a dark well per bottle; the touches stand 18 mm proud as slim curved lenses.", "Je Flasche Mantel, Schulter und ein offener Kragen mit dunklem Grund; die Tupfer stehen als schmale gewölbte Linsen 18 mm vor."),
      ("Collar walls 21 mm thick; frame bars 55 mm; one hose strand 42 by 90 mm.", "Kragenwände 21 mm dick; Rahmenstäbe 55 mm; ein Schlauchstrang 42 mal 90 mm."),
      ("The valves are the dark well; runners are solid; the scale is one plate.", "Die Ventile sind der dunkle Grund; die Kufen sind massiv; die Waage ist eine Platte."),
      ("Wheels, display, ports, grille, labels.", "Räder, Anzeige, Anschlüsse, Gitter, Etiketten.")]),
    (500, s500,
     [("A pale grey blot with ochre drops in a blue frame on a blue dash; the bottle that travels is a blot of its own.", "Ein heller grauer Klecks mit Ockertropfen in einem blauen Rahmen auf einem blauen Strich; die Flasche, die wandert, ist ein eigener Klecks."),
      ("Frame painted 78 mm wide, the hoses 100 mm, the chain 75 mm.", "Rahmen 78 mm breit gemalt, die Schläuche 100 mm, die Kette 75 mm."),
      ("Five bottles are one wash; this mass, in the plan the pallet, and the paper housing of the machine carry the pencil; the machine has one blue touch and its handle as one stroke of 60 mm, the scale is one touch.", "Fünf Flaschen sind eine Lavierung; diese Masse, im Grundriss die Palette, und das papierhelle Gehäuse des Geräts tragen den Bleistift; das Gerät hat einen blauen Tupfer und seinen Griff als einen Strich von 60 mm, die Waage ist ein Tupfer."),
      ("Middle rails, guards, labels, rust, every pencil detail.", "Mittlere Riegel, Schutzkragen, Etiketten, Rost, jedes Bleistiftdetail.")],
     [("Six grey bodies with ochre caps in a heavy blue frame, dark touches on the front row and low on the base.", "Sechs graue Körper mit Ockerkappen in einem schweren blauen Rahmen, dunkle Tupfer an der vorderen Reihe und tief am Sockel."),
      ("Bars 78 mm, hose strand 68 by 100 mm, touches 30 to 60 mm proud.", "Stäbe 78 mm, Schlauchstrang 68 mal 100 mm, Tupfer 30 bis 60 mm vorstehend."),
      ("Runners and deck are one base; shoulder and guard one closed cap.", "Kufen und Boden sind ein Sockel; Schulter und Schutzkragen eine geschlossene Kappe."),
      ("Middle rails, valves, display.", "Mittlere Riegel, Ventile, Anzeige.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
