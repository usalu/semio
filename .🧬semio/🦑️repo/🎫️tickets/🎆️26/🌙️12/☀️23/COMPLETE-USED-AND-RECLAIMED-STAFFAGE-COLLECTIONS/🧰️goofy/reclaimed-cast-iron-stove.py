"""🔥 Goofy reclaimed cast-iron stove: every number placed by hand (rest-pose metres: ahead, up, left; the stove stands strapped on its pallet, doors ahead, the loose elbow in front of the ash door).

Usage: python3 reclaimed-cast-iron-stove.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-cast-iron-stove.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from board import Z, n
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-cast-iron-stove"
RUST, BLACK, SOOT, CEMENT, BOLT = "cast-iron-rusted", "cast-iron-blacked", "cast-iron-sooted", "furnace-cement", "steel-bolt"
BLUED, SHEET, ZINC, GREY, FRESH, WEB = "sheet-steel-blued", "sheet-steel-plate", "steel-zinc", "spruce-weathered", "spruce-new", "polyester-webbing"
HOOK, KNEE, RIM = (0.6, 0.144), (0.54788, 0.27604), (0.165, 1.246)
SIDES = (("l", 0.13), ("r", -0.13))
ENDS = (("front", 1), ("back", -1))


def drum(k, id, sw, mat, x, z, rows, exponent=2, near=None):
    """🥁 A turned casting on the stove: place ahead and left, rows of (up, radius)."""
    k.egg(id, "stove", sw, mat, "y", [(y, x, r, r) for y, r in rows], exponent=exponent, cz=z, near=near)


def pillow(k, id, x, rx, rz, rows, near=None):
    """🚪 A door as a plump black pillow on the front of the drum: centre ahead, half depth, half width, rows of (up, share of the size)."""
    k.egg(id, "stove", "ink", BLACK, "y", [(y, x, rx * s, rz * s) for y, s in rows], exponent=4, near=near or dict(e=-0.4))


def pipe(k, id, bone, sw, mat, rows, near=None):
    """🪠 A round pipe along a bent path in the plane of the elevation: rows of (ahead, up, direction in degrees, radius); a mouth is a lip followed by the inner skin."""
    sections = []
    for x, y, turn, r in rows:
        a = math.radians(turn)
        sections.append({"at": k.point(bone, (x, y, 0.0)), "rx": n(r), "ry": n(r), "rotation": k.rotation(bone, (-math.sin(a), math.cos(a), 0.0), Z)})
    k._both(id, bone, sw, mat, "body", sections, (sum(r[0] for r in rows) / len(rows), sum(r[1] for r in rows) / len(rows), 0.0), near)


def mouth(k, id, bone, sw, mat, origin, turn, outer, inner, near=None):
    """👄 An open pipe end turned about its own axis: origin, direction in degrees, outer rows of (along, radius) and the radius of the hollow."""
    a = math.radians(turn)
    d = (math.cos(a), math.sin(a), 0.0)
    k.lathe(id, bone, sw, mat, origin, d, [*outer, (outer[-1][0], inner), (outer[0][0], inner), outer[0]])
    at = lambda t: tuple(origin[i] + d[i] * t for i in range(3))
    q = k.rotation(bone, (-d[1], d[0], 0.0), Z)
    k._both(id, bone, sw, mat, "body", [{"at": k.point(bone, at(t)), "rx": n(r), "ry": n(r), "rotation": q} for t, r in outer], at((outer[0][0] + outer[-1][0]) / 2), near, solid=False)


def strap(k, id, bone, sw, mat, p, q, z, thick, half, s, inward, near=None):
    """🥨 A flat fat band between two points of the strap line: half thickness, half width, length of the rounded ends; it lies on the inner (1) or outer (-1) side of the line."""
    length = math.hypot(q[0] - p[0], q[1] - p[1])
    d = ((q[0] - p[0]) / length, (q[1] - p[1]) / length)
    side = inward if d[0] < 0 else -inward
    normal = (-d[1] * side, d[0] * side)
    turn = k.rotation(bone, (-d[1], d[0], 0.0), Z)
    sections = [{"at": k.point(bone, (p[0] + d[0] * t + normal[0] * thick, p[1] + d[1] * t + normal[1] * thick, z)), "rx": n(thick * f), "ry": n(half * f), "exponent": 4, "rotation": turn} for t, f in ((0, 0.82), (s, 1), (length - s, 1), (length, 0.82))]
    k._both(id, bone, sw, mat, "body", sections, ((p[0] + q[0]) / 2, (p[1] + q[1]) / 2, z), near)


def straps(k, thick, half, s, left):
    """🎪 The tent of the two yellow straps, three bands per leg, each on its own bone: half thickness, half width, rounded ends, distance from the centre line."""
    for side, sign in (("l", 1), ("r", -1)):
        for end, ahead in ENDS:
            name, z = "strap-" + side + "-" + end, sign * left
            at = lambda p: (ahead * p[0], p[1])
            strap(k, name + "-end", name, "sunflower", WEB, at(HOOK), at(KNEE), z, thick, half, s, 1)
            strap(k, name + "-leg", name + "-run", "sunflower", WEB, at(KNEE), at(RIM), z, thick, half, s, 1, near=dict(p=0.5))
            strap(k, name + "-top", name + "-top", "sunflower", WEB, at(RIM), (0.0, RIM[1]), z, thick, half, s, 1, near=dict(p=0.1, f=0.3 * ahead))


def ratchets(k, ahead, up, long, thick, half):
    """⚙️ The two dull zinc ratchets on the outside of the front legs: lower and upper end by distance along the leg, half thickness and half width."""
    d = (-0.36727, 0.93011)
    for side, sign in (("l", 1), ("r", -1)):
        p, q = [(ahead + d[0] * t, up + d[1] * t) for t in (-long, long)]
        strap(k, "strap-" + side + "-ratchet", "strap-" + side + "-ratchet", "sky", ZINC, p, q, sign * 0.13, thick, half, 0.02, -1, near=dict(p=0.8, e=0.02, f=0.1))


def character(k):
    k.pen = 0.10
    for name, z, half in (("left", 0.35, 0.05), ("centre", 0.0, 0.0725), ("right", -0.35, 0.05)):
        k.box("bottom-board-" + name, "pallet", "shade", GREY, 0.0, 0.017, z, 0.60, 0.017, half)
        for place, x in (("back", -0.5275), ("middle", 0.0), ("front", 0.5275)):
            k.box("block-" + place + "-" + name, "pallet", "shade", GREY, x, 0.047, z, 0.070, 0.019, half * 0.94)
    for place, x in (("back", -0.5275), ("middle", 0.0), ("front", 0.5275)):
        k.box("stringer-" + place, "pallet", "shade", GREY, x, 0.076, 0.0, 0.0725, 0.016, 0.40)
    for name, z, half in (("1", 0.3275, 0.0725), ("2", 0.16375, 0.05), ("3", 0.0, 0.0725), ("4", -0.16375, 0.05), ("5", -0.3275, 0.0725)):
        k.box("deck-board-" + name, "pallet", "sunflower" if name == "4" else "shade", FRESH if name == "4" else GREY, 0.0, 0.116, z, 0.60, 0.028, half)
    k.box("hearth-plate", "hearth-plate", "cream", SHEET, 0.05, 0.156, 0.0, 0.50, 0.012, 0.40)
    k.near["hearth-plate"] = dict(e=0.6, f=0.6)
    k.bead("scorch", "hearth-plate", "shade", SHEET, (0.385, 0.167, 0.0), (0.130, 0.005, 0.185))
    k.near["scorch"] = dict(e=-1.0, f=-1.0)
    for name, x, z in (("front-left", 0.115, 0.115), ("front-right", 0.115, -0.115), ("back-left", -0.115, 0.115), ("back-right", -0.115, -0.115)):
        drum(k, "foot-" + name, "shade", RUST, x, z, [(0.146, 0.030), (0.156, 0.042), (0.176, 0.043), (0.196, 0.030), (0.216, 0.027), (0.240, 0.042)])
    drum(k, "ash-drum", "cherry", RUST, 0, 0, [(0.256, 0.190), (0.290, 0.199), (0.350, 0.204), (0.410, 0.201), (0.456, 0.190)])
    drum(k, "base-skirt", "shade", RUST, 0, 0, [(0.224, 0.200), (0.231, 0.220), (0.244, 0.227), (0.258, 0.224), (0.270, 0.200)])
    drum(k, "fire-drum", "cherry", RUST, 0, 0, [(0.474, 0.180), (0.520, 0.192), (0.600, 0.203), (0.700, 0.207), (0.800, 0.203), (0.880, 0.192), (0.930, 0.180)])
    drum(k, "ash-ring", "shade", RUST, 0, 0, [(0.446, 0.195), (0.452, 0.210), (0.467, 0.215), (0.482, 0.210), (0.488, 0.195)])
    drum(k, "upper-drum", "cherry", RUST, 0, 0, [(0.950, 0.178), (0.990, 0.186), (1.050, 0.188), (1.110, 0.182), (1.160, 0.176)])
    drum(k, "belt-ring", "shade", RUST, 0, 0, [(0.920, 0.190), (0.926, 0.206), (0.942, 0.212), (0.958, 0.206), (0.964, 0.190)])
    drum(k, "cornice", "cherry", RUST, 0, 0, [(1.136, 0.178), (1.152, 0.186), (1.170, 0.198), (1.190, 0.205)])
    drum(k, "top-plate", "shade", RUST, 0, 0, [(1.182, 0.206), (1.188, 0.214), (1.202, 0.217), (1.214, 0.214), (1.220, 0.204)])
    k.bead("worn-black-side", "stove", "shade", RUST, (-0.055, 0.790, -0.184), (0.075, 0.052, 0.024))
    k.bar("worn-run-side-1", "stove", "shade", RUST, (-0.085, 0.780, -0.184), (-0.082, 0.660, -0.182), 0.017, 0.015)
    k.bar("worn-run-side-2", "stove", "shade", RUST, (-0.028, 0.780, -0.198), (-0.030, 0.710, -0.198), 0.015, 0.014)
    k.bead("worn-black-ash", "stove", "shade", RUST, (0.060, 0.352, -0.187), (0.048, 0.032, 0.020))
    k.bead("worn-black-front", "stove", "shade", RUST, (0.170, 1.072, 0.030), (0.024, 0.036, 0.055))
    k.bar("worn-run-front", "stove", "shade", RUST, (0.180, 1.060, 0.050), (0.180, 1.010, 0.050), 0.015, 0.014)
    for id in ("worn-black-side", "worn-run-side-1", "worn-run-side-2", "worn-black-ash"):
        k.near[id] = dict(f=-0.6)
    for id in ("worn-black-front", "worn-run-front"):
        k.near[id] = dict(e=-0.4)
    pillow(k, "fire-door", 0.170, 0.056, 0.104, [(0.560, 0.80), (0.572, 0.95), (0.600, 1.0), (0.790, 1.0), (0.818, 0.95), (0.830, 0.80)])
    k.bead("rubbed-edge-latch", "stove", "cream", BLACK, (0.2205, 0.634, -0.076), (0.005, 0.040, 0.016))
    k.bead("rubbed-edge-sill", "stove", "cream", BLACK, (0.2235, 0.584, 0.030), (0.005, 0.014, 0.042))
    k.bar("fire-door-latch", "stove", "sky", BOLT, (0.212, 0.712, -0.056), (0.246, 0.712, -0.078), 0.014, 0.024)
    k.bar("fire-door-hinge-1", "stove", "ink", BLACK, (0.180, 0.600, 0.114), (0.180, 0.640, 0.114), 0.015)
    k.bar("fire-door-hinge-2", "stove", "ink", BLACK, (0.180, 0.750, 0.114), (0.180, 0.790, 0.114), 0.015)
    pillow(k, "ash-door", 0.168, 0.052, 0.098, [(0.288, 0.82), (0.298, 0.96), (0.320, 1.0), (0.405, 1.0), (0.427, 0.96), (0.437, 0.82)])
    k.bead("air-rosette", "stove", "shade", BLACK, (0.217, 0.362, 0.0), (0.010, 0.046, 0.046))
    k.bead("air-rosette-boss", "stove", "ink", BLACK, (0.226, 0.362, 0.0), (0.009, 0.016, 0.016))
    k.bar("ash-door-latch", "stove", "shade", BLACK, (0.202, 0.362, -0.082), (0.224, 0.362, -0.104), 0.012, 0.019)
    k.bar("ash-door-hinge", "stove", "ink", BLACK, (0.180, 0.340, 0.106), (0.180, 0.386, 0.106), 0.014)
    for id in ("rubbed-edge-latch", "rubbed-edge-sill", "air-rosette", "air-rosette-boss", "fire-door-hinge-1", "fire-door-hinge-2", "ash-door-hinge"):
        k.near[id] = dict(e=-0.35)
    drum(k, "lid", "ink", BLACK, 0.075, 0, [(1.216, 0.080), (1.224, 0.087), (1.234, 0.085), (1.242, 0.070)])
    k.bead("rubbed-lid", "stove", "cream", BLACK, (0.118, 1.240, 0.040), (0.018, 0.005, 0.022))
    drum(k, "lid-knob", "shade", BLACK, 0.075, 0, [(1.238, 0.014), (1.250, 0.013), (1.260, 0.024), (1.276, 0.029), (1.290, 0.024), (1.298, 0.012)])
    mouth(k, "flue-collar", "stove", "shade", SOOT, (-0.11, 1.216, 0.0), 90, [(0.0, 0.060), (0.046, 0.060), (0.064, 0.064), (0.078, 0.066), (0.090, 0.062)], 0.047, near=dict(p=0.05))
    drum(k, "soot", "ink", SOOT, -0.11, 0, [(1.240, 0.044), (1.252, 0.048), (1.264, 0.048), (1.270, 0.044)], near=dict(e=-0.2, f=-0.3, p=0.2))
    drum(k, "cement-crust", "cream", CEMENT, -0.11, 0, [(1.216, 0.078), (1.224, 0.088), (1.238, 0.084), (1.252, 0.066)])
    k.bar("cement-crack", "stove", "ink", CEMENT, (-0.150, 1.250, 0.046), (-0.166, 1.226, 0.066), 0.007)
    pipe(k, "flue-elbow", "elbow", "sky", BLUED, [(0.46, 0.146, 90, 0.068), (0.46, 0.156, 90, 0.077), (0.46, 0.186, 90, 0.077), (0.46, 0.198, 90, 0.066), (0.46, 0.245, 90, 0.065), (0.455, 0.288, 104, 0.067), (0.438, 0.324, 125, 0.069), (0.405, 0.351, 148, 0.069), (0.365, 0.363, 170, 0.067), (0.330, 0.366, 180, 0.065), (0.284, 0.366, 180, 0.065)])
    mouth(k, "elbow-lip", "elbow", "sky", BLUED, (0.294, 0.366, 0.0), 180, [(0.0, 0.066), (0.012, 0.077), (0.044, 0.077), (0.054, 0.068)], 0.055, near=dict(e=0.01, p=0.05))
    pipe(k, "elbow-soot", "elbow", "ink", BLUED, [(0.310, 0.366, 180, 0.054), (0.280, 0.366, 180, 0.057), (0.272, 0.366, 180, 0.050)], near=dict(e=-0.2, f=-0.9, p=-0.9))
    pipe(k, "elbow-seam-1", "elbow", "shade", BLUED, [(0.4595, 0.252, 92, 0.066), (0.459, 0.258, 94, 0.073), (0.457, 0.276, 98, 0.074), (0.455, 0.283, 102, 0.067)], near=dict(e=0.01, f=0.2, p=-0.1))
    pipe(k, "elbow-seam-2", "elbow", "shade", BLUED, [(0.392, 0.356, 156, 0.068), (0.386, 0.3585, 159, 0.075), (0.370, 0.363, 167, 0.075), (0.363, 0.3645, 170, 0.067)], near=dict(e=0.01, f=-0.2, p=0.3))
    straps(k, 0.013, 0.031, 0.012, 0.13)
    ratchets(k, 0.4333, 0.57187, 0.064, 0.024, 0.046)
    for side, z in SIDES:
        k.bar("strap-" + side + "-ratchet-handle", "strap-" + side + "-ratchet", "ink", ZINC, (0.486, 0.566, z - 0.026), (0.486, 0.566, z + 0.026), 0.013)
        k.near["strap-" + side + "-ratchet-handle"] = dict(e=0.03, f=0.2, p=0.9)
        for end, ahead in ENDS:
            k.box("strap-" + side + "-" + end + "-hook", "pallet", "sky", ZINC, ahead * 0.594, 0.120, z, 0.014, 0.030, 0.038)
    return (
        text("The character: a pot-bellied cherry-red stove of three drums with cocoa rings, plump black pillow doors, a black lid with a fat knob and four paw feet, held on a pallet by a tent of two fat yellow straps; the sky-blue elbow stands in front of it like a periscope.", "Die Figur: ein dickbäuchiger kirschroter Ofen aus drei Trommeln mit kakaobraunen Ringen, prallen schwarzen Kissentüren, einem schwarzen Deckel mit dickem Knopf und vier Tatzenfüßen, von einem Zelt aus zwei dicken gelben Gurten auf der Palette gehalten; der himmelblaue Rohrbogen steht davor wie ein Periskop."),
        text("Fire drum swollen from 360 to 414 mm, rings to 30 to 46 mm height, doors 26 mm proud instead of 12 mm, knob 58 mm across against 32 mm, elbow with 154 mm lips on a 130 mm pipe, webbing 26 mm thick and 62 mm wide instead of 2 mm and 50 mm, hearth plate 24 mm instead of 2 mm, deck boards 56 mm and stringers 32 mm; the top plate lies 26 mm lower so that the straps lie on it within the true height. Pen 0.10 (0.25 mm contour).", "Feuertrommel von 360 auf 414 mm geschwollen, Ringe 30 bis 46 mm hoch, Türen 26 mm statt 12 mm vorstehend, Knopf 58 mm statt 32 mm, Rohrbogen mit 154-mm-Lippen an einem 130-mm-Rohr, Gurtband 26 mm dick und 62 mm breit statt 2 mm und 50 mm, Ofenblech 24 mm statt 2 mm, Deckbretter 56 mm und Querbretter 32 mm; die Deckplatte liegt 26 mm tiefer, damit die Gurte innerhalb der wahren Höhe auf ihr liegen. Stift 0,10 (0,25 mm Kontur)."),
        text("Rust is the cherry red itself; what is left of the stove black are cocoa patches with runs on side and front. Traces of use: the cream crust of cement round the collar with one black crack, the sky-blue bolt in place of the lost fire-door latch, cream rubbed edges on door and lid, the cocoa scorch on the hearth plate, the one yellow new deck board. The collar and the arm of the elbow are open pipes with black soot inside. Every strap band hangs on its own bone.", "Der Rost ist das Kirschrot selbst; vom Ofenschwarz sind kakaobraune Flecken mit Läufern an Seite und Front geblieben. Gebrauchsspuren: die cremefarbene Kittkruste um den Stutzen mit einem schwarzen Riss, die himmelblaue Schraube anstelle der verlorenen Feuertürklinke, cremefarbene blanke Kanten an Tür und Deckel, der kakaobraune Brandfleck auf dem Ofenblech, das eine gelbe neue Deckbrett. Der Stutzen und der Arm des Bogens sind offene Rohre mit schwarzem Ruß darin. Jedes Gurtstück hängt am eigenen Knochen."),
        text("Slots of the draught rosette, the third and fourth rust run, the hollow of the closed body.", "Schlitze der Luftrosette, der dritte und vierte Rostläufer, der Hohlraum des geschlossenen Körpers."),
    )


def toy(k):
    k.pen = 0.07
    for name, z, half in (("left", 0.34, 0.058), ("centre", 0.0, 0.075), ("right", -0.34, 0.058)):
        for place, x in (("back", -0.52), ("middle", 0.0), ("front", 0.52)):
            k.box("block-" + place + "-" + name, "pallet", "shade", GREY, x, 0.027, z, 0.078, 0.027, half)
    for place, x in (("back", -0.52), ("middle", 0.0), ("front", 0.52)):
        k.box("stringer-" + place, "pallet", "shade", GREY, x, 0.068, 0.0, 0.080, 0.018, 0.40)
    for name, z, half in (("1", 0.3125, 0.0875), ("3", 0.055, 0.155), ("5", -0.320, 0.080)):
        k.box("deck-board-" + name, "pallet", "shade", GREY, 0.0, 0.112, z, 0.60, 0.032, half)
    k.box("deck-board-4", "pallet", "sunflower", FRESH, 0.0, 0.112, -0.170, 0.60, 0.032, 0.060)
    k.box("hearth-plate", "hearth-plate", "cream", SHEET, 0.05, 0.161, 0.0, 0.50, 0.017, 0.40)
    k.near["hearth-plate"] = dict(e=0.6, f=0.6)
    k.bead("scorch", "hearth-plate", "shade", SHEET, (0.375, 0.176, 0.0), (0.140, 0.006, 0.200))
    k.near["scorch"] = dict(e=-1.0, f=-1.0)
    for name, x, z in (("front-left", 0.120, 0.120), ("front-right", 0.120, -0.120), ("back-left", -0.120, 0.120), ("back-right", -0.120, -0.120)):
        drum(k, "foot-" + name, "shade", RUST, x, z, [(0.148, 0.036), (0.164, 0.050), (0.190, 0.048), (0.214, 0.034), (0.246, 0.044)])
    drum(k, "ash-drum", "cherry", RUST, 0, 0, [(0.260, 0.190), (0.300, 0.202), (0.360, 0.206), (0.420, 0.202), (0.470, 0.186)])
    drum(k, "base-skirt", "shade", RUST, 0, 0, [(0.228, 0.200), (0.238, 0.226), (0.256, 0.231), (0.272, 0.226), (0.282, 0.200)])
    drum(k, "fire-drum", "cherry", RUST, 0, 0, [(0.462, 0.178), (0.530, 0.198), (0.630, 0.210), (0.760, 0.210), (0.860, 0.198), (0.930, 0.178)])
    drum(k, "upper-drum", "cherry", RUST, 0, 0, [(0.950, 0.178), (1.000, 0.188), (1.070, 0.188), (1.150, 0.176)])
    drum(k, "belt-ring", "shade", RUST, 0, 0, [(0.910, 0.190), (0.918, 0.212), (0.938, 0.218), (0.958, 0.212), (0.966, 0.190)])
    drum(k, "top-plate", "shade", RUST, 0, 0, [(1.120, 0.178), (1.145, 0.192), (1.165, 0.212), (1.186, 0.219), (1.204, 0.214), (1.210, 0.202)])
    k.bead("worn-black-side", "stove", "shade", RUST, (-0.050, 0.790, -0.186), (0.082, 0.058, 0.028))
    k.bar("worn-run-side-1", "stove", "shade", RUST, (-0.075, 0.770, -0.186), (-0.072, 0.650, -0.184), 0.023, 0.021)
    k.bead("worn-black-front", "stove", "shade", RUST, (0.168, 1.050, 0.020), (0.028, 0.040, 0.058))
    k.near["worn-black-side"] = k.near["worn-run-side-1"] = dict(f=-0.6)
    k.near["worn-black-front"] = dict(e=-0.4)
    pillow(k, "fire-door", 0.170, 0.062, 0.100, [(0.560, 0.80), (0.580, 0.97), (0.610, 1.0), (0.780, 1.0), (0.812, 0.97), (0.832, 0.80)])
    k.bead("rubbed-edge-sill", "stove", "cream", BLACK, (0.2290, 0.604, 0.018), (0.007, 0.022, 0.052))
    k.near["rubbed-edge-sill"] = dict(e=-0.35)
    k.bar("fire-door-latch", "stove", "sky", BOLT, (0.212, 0.715, -0.050), (0.246, 0.715, -0.066), 0.020, 0.032)
    pillow(k, "ash-door", 0.166, 0.056, 0.096, [(0.294, 0.82), (0.308, 0.97), (0.330, 1.0), (0.400, 1.0), (0.426, 0.97), (0.440, 0.82)])
    k.bead("air-rosette", "stove", "shade", BLACK, (0.218, 0.366, 0.0), (0.011, 0.050, 0.050))
    k.near["air-rosette"] = dict(e=-0.35)
    drum(k, "lid", "ink", BLACK, 0.080, 0, [(1.204, 0.080), (1.218, 0.090), (1.232, 0.086), (1.240, 0.066)])
    drum(k, "lid-knob", "shade", BLACK, 0.080, 0, [(1.234, 0.018), (1.248, 0.020), (1.262, 0.034), (1.280, 0.036), (1.296, 0.018)])
    mouth(k, "flue-collar", "stove", "shade", SOOT, (-0.11, 1.204, 0.0), 90, [(0.0, 0.062), (0.066, 0.062), (0.088, 0.067), (0.102, 0.062)], 0.046, near=dict(p=0.05))
    drum(k, "soot", "ink", SOOT, -0.11, 0, [(1.244, 0.042), (1.258, 0.049), (1.272, 0.048), (1.276, 0.042)], near=dict(e=-0.2, f=-0.3, p=0.2))
    drum(k, "cement-crust", "cream", CEMENT, -0.11, 0, [(1.204, 0.080), (1.216, 0.096), (1.236, 0.090), (1.252, 0.068)])
    pipe(k, "flue-elbow", "elbow", "sky", BLUED, [(0.46, 0.146, 90, 0.072), (0.46, 0.160, 90, 0.082), (0.46, 0.194, 90, 0.080), (0.46, 0.212, 90, 0.068), (0.458, 0.270, 98, 0.068), (0.434, 0.328, 128, 0.071), (0.375, 0.361, 162, 0.069), (0.310, 0.366, 180, 0.067), (0.284, 0.366, 180, 0.067)])
    mouth(k, "elbow-lip", "elbow", "sky", BLUED, (0.300, 0.366, 0.0), 180, [(0.0, 0.068), (0.012, 0.081), (0.048, 0.082), (0.060, 0.072)], 0.055, near=dict(e=0.01, p=0.05))
    pipe(k, "elbow-soot", "elbow", "ink", BLUED, [(0.310, 0.366, 180, 0.054), (0.280, 0.366, 180, 0.057), (0.272, 0.366, 180, 0.050)], near=dict(e=-0.2, f=-0.9, p=-0.9))
    pipe(k, "elbow-seam", "elbow", "shade", BLUED, [(0.460, 0.238, 90, 0.069), (0.460, 0.246, 92, 0.079), (0.459, 0.274, 96, 0.080), (0.457, 0.282, 99, 0.071)], near=dict(e=0.01, f=0.2, p=-0.1))
    straps(k, 0.018, 0.034, 0.016, 0.13)
    ratchets(k, 0.4333, 0.57187, 0.074, 0.028, 0.052)
    return (
        text("The toy: the red pot belly with two cocoa rings and a cocoa top plate, two black pillow doors, fat blue elbow with one seam, the yellow strap tent with two blue ratchets on a pallet of nine blocks, three stringers and four boards.", "Das Spielzeug: der rote Dickbauch mit zwei kakaobraunen Ringen und kakaobrauner Deckplatte, zwei schwarze Kissentüren, der dicke blaue Bogen mit einer Naht, das gelbe Gurtzelt mit zwei blauen Ratschen auf einer Palette aus neun Klötzen, drei Querbrettern und vier Deckbrettern."),
        text("Fire drum 420 mm, rings 54 to 56 mm high, feet 100 mm across, latch and knob 64 and 72 mm, webbing 36 mm thick and 68 mm wide, elbow lips 164 mm, hearth plate 34 mm; the top plate lies 36 mm lower for the straps. Pen 0.07 (0.175 mm contour).", "Feuertrommel 420 mm, Ringe 54 bis 56 mm hoch, Füße 100 mm breit, Klinke und Knopf 64 und 72 mm, Gurtband 36 mm dick und 68 mm breit, Bogenlippen 164 mm, Ofenblech 34 mm; die Deckplatte liegt für die Gurte 36 mm tiefer. Stift 0,07 (0,175 mm Kontur)."),
        text("Cornice and top plate are one flared cap, ash drum and fire drum meet without a ring, bottom boards are merged with the blocks, two deck boards with their neighbours. Traces of use: worn black patch with one run on the side and one patch in front, cream cement crust, blue bolt as latch, one rubbed edge, scorch, yellow new board. Collar and elbow stay open pipes with soot inside.", "Kranzgesims und Deckplatte sind eine ausgestellte Kappe, Aschen- und Feuertrommel stoßen ohne Ring aneinander, die Bodenbretter sind mit den Klötzen verschmolzen, zwei Deckbretter mit ihren Nachbarn. Gebrauchsspuren: schwarzer Restfleck mit einem Läufer an der Seite und ein Fleck vorn, cremefarbene Kittkruste, blaue Schraube als Klinke, eine blanke Kante, Brandfleck, gelbes neues Brett. Stutzen und Bogen bleiben offene Rohre mit Ruß darin."),
        text("Hinges, ash latch, rosette boss, crack in the cement, claw hooks, ratchet handles, second seam of the elbow, rubbed lid and latch edge.", "Scharniere, Aschentürklinke, Rosettenknopf, Riss im Kitt, Krallenhaken, Ratschengriffe, zweite Naht des Bogens, blanker Deckelrand und blanke Klinkenkante."),
    )


def pictogram(k):
    k.pen = 0.045
    for name, x in (("back", -0.50), ("middle", 0.0), ("front", 0.50)):
        k.box("skid-" + name, "pallet", "shade", GREY, x, 0.040, 0.0, 0.095, 0.040, 0.385)
    k.box("deck-left", "pallet", "shade", GREY, 0.0, 0.106, 0.155, 0.60, 0.038, 0.245)
    k.box("deck-board-4", "pallet", "sunflower", FRESH, 0.0, 0.106, -0.170, 0.60, 0.038, 0.076)
    k.box("deck-right", "pallet", "shade", GREY, 0.0, 0.106, -0.325, 0.60, 0.038, 0.075)
    k.box("hearth-plate", "hearth-plate", "cream", SHEET, 0.05, 0.168, 0.0, 0.50, 0.024, 0.40)
    k.near["hearth-plate"] = dict(e=0.6, f=0.6)
    k.bead("scorch", "hearth-plate", "shade", SHEET, (0.365, 0.190, 0.0), (0.150, 0.007, 0.225))
    k.near["scorch"] = dict(e=-1.0, f=-1.0)
    for name, x, z in (("front-left", 0.130, 0.130), ("front-right", 0.130, -0.130), ("back-left", -0.130, 0.130), ("back-right", -0.130, -0.130)):
        k.bead("foot-" + name, "stove", "shade", RUST, (x, 0.208, z), (0.056, 0.058, 0.056))
    drum(k, "ash-drum", "cherry", RUST, 0, 0, [(0.270, 0.196), (0.320, 0.214), (0.380, 0.216), (0.420, 0.210), (0.452, 0.190)])
    drum(k, "base-skirt", "shade", RUST, 0, 0, [(0.232, 0.200), (0.244, 0.234), (0.270, 0.240), (0.294, 0.234), (0.306, 0.200)])
    drum(k, "fire-drum", "cherry", RUST, 0, 0, [(0.430, 0.186), (0.540, 0.212), (0.690, 0.222), (0.840, 0.210), (0.930, 0.184)])
    drum(k, "upper-drum", "cherry", RUST, 0, 0, [(0.940, 0.180), (1.020, 0.192), (1.120, 0.180)])
    drum(k, "belt-ring", "shade", RUST, 0, 0, [(0.896, 0.196), (0.908, 0.220), (0.932, 0.226), (0.956, 0.220), (0.968, 0.196)])
    drum(k, "top-plate", "shade", RUST, 0, 0, [(1.096, 0.182), (1.126, 0.212), (1.156, 0.226), (1.186, 0.220), (1.198, 0.200)])
    k.bead("worn-black-side", "stove", "shade", RUST, (-0.040, 0.730, -0.196), (0.092, 0.085, 0.034))
    k.near["worn-black-side"] = dict(f=-0.6)
    pillow(k, "fire-door", 0.172, 0.068, 0.094, [(0.550, 0.82), (0.585, 1.0), (0.690, 1.0), (0.800, 1.0), (0.835, 0.82)])
    k.bar("fire-door-latch", "stove", "sky", BOLT, (0.215, 0.700, -0.055), (0.246, 0.700, -0.062), 0.034, 0.040)
    pillow(k, "ash-door", 0.172, 0.064, 0.094, [(0.284, 0.82), (0.310, 1.0), (0.365, 1.0), (0.414, 1.0), (0.436, 0.82)])
    drum(k, "lid", "ink", BLACK, 0.085, 0, [(1.190, 0.080), (1.212, 0.092), (1.232, 0.084), (1.252, 0.046), (1.276, 0.044), (1.292, 0.026)])
    mouth(k, "flue-collar", "stove", "shade", SOOT, (-0.11, 1.190, 0.0), 90, [(0.0, 0.072), (0.080, 0.072), (0.116, 0.070)], 0.046, near=dict(p=0.05))
    drum(k, "soot", "ink", SOOT, -0.11, 0, [(1.238, 0.042), (1.254, 0.050), (1.268, 0.049), (1.272, 0.042)], near=dict(e=-0.2, f=-0.3, p=0.2))
    drum(k, "cement-crust", "cream", CEMENT, -0.11, 0, [(1.190, 0.086), (1.206, 0.108), (1.230, 0.104), (1.248, 0.078)])
    pipe(k, "flue-elbow", "elbow", "sky", BLUED, [(0.46, 0.146, 90, 0.078), (0.46, 0.200, 90, 0.084), (0.456, 0.280, 100, 0.076), (0.428, 0.336, 130, 0.077), (0.370, 0.362, 165, 0.076), (0.290, 0.366, 180, 0.076)])
    mouth(k, "elbow-lip", "elbow", "sky", BLUED, (0.310, 0.366, 0.0), 180, [(0.0, 0.076), (0.020, 0.086), (0.056, 0.086), (0.070, 0.078)], 0.056, near=dict(e=0.01, p=0.05))
    pipe(k, "elbow-soot", "elbow", "ink", BLUED, [(0.310, 0.366, 180, 0.054), (0.280, 0.366, 180, 0.057), (0.272, 0.366, 180, 0.050)], near=dict(e=-0.2, f=-0.9, p=-0.9))
    straps(k, 0.025, 0.036, 0.02, 0.135)
    return (
        text("The pictogram: a red barrel with cocoa foot ring, belt and cap and two black doors in front, a blue elbow and a yellow tent of straps on a grey pallet.", "Das Piktogramm: eine rote Tonne mit kakaobraunem Sockel, Gürtel und Hut und zwei schwarzen Türen vorn, ein blauer Bogen und ein gelbes Gurtzelt auf einer grauen Palette."),
        text("Fire drum 444 mm instead of 360 mm, belt 72 mm high, feet balls of 112 mm, bolt 80 mm, webbing 50 mm thick and 72 mm wide, elbow 152 to 172 mm across, hearth plate 48 mm; the top plate lies 48 mm lower for the straps. Pen 0.045 (0.11 mm contour).", "Feuertrommel 444 mm statt 360 mm, Gürtel 72 mm hoch, Füße 112-mm-Kugeln, Schraube 80 mm, Gurtband 50 mm dick und 72 mm breit, Bogen 152 bis 172 mm, Ofenblech 48 mm; die Deckplatte liegt für die Gurte 48 mm tiefer. Stift 0,045 (0,11 mm Kontur)."),
        text("Ash pit and ash ring are one red drum, lid and knob one black drop, the nine blocks three cross skids, the deck two grey slabs and the yellow board. Traces of use: one worn black patch, cream cement crust, blue bolt, scorch, yellow board. Collar and elbow stay open pipes. All twelve strap bands stay, each on its bone.", "Aschenkasten und Aschenring sind eine rote Trommel, Deckel und Knopf ein schwarzer Tropfen, die neun Klötze drei Querkufen, das Deck zwei graue Platten und das gelbe Brett. Gebrauchsspuren: ein schwarzer Restfleck, cremefarbene Kittkruste, blaue Schraube, Brandfleck, gelbes Brett. Stutzen und Bogen bleiben offene Rohre. Alle zwölf Gurtstücke bleiben, jedes am eigenen Knochen."),
        text("Ratchets, rubbed edges, rosette, runs, patch in front, seam of the elbow.", "Ratschen, blanke Kanten, Rosette, Läufer, Fleck vorn, Naht des Bogens."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("pallet-block", "pallet", "shade", GREY, 0.0, 0.072, 0.0, 0.60, 0.072, 0.40)
    k.box("hearth-plate", "hearth-plate", "cream", SHEET, 0.05, 0.184, 0.0, 0.50, 0.040, 0.40)
    k.near["hearth-plate"] = dict(e=0.6, f=0.6)
    drum(k, "base-skirt", "shade", RUST, 0, 0, [(0.210, 0.190), (0.240, 0.238), (0.310, 0.240), (0.345, 0.200)])
    drum(k, "fire-drum", "cherry", RUST, 0, 0, [(0.320, 0.200), (0.470, 0.232), (0.690, 0.246), (0.900, 0.232), (1.030, 0.196)])
    drum(k, "top-plate", "shade", RUST, 0, 0, [(0.980, 0.196), (1.030, 0.234), (1.110, 0.236), (1.146, 0.206)])
    k.bead("worn-black-side", "stove", "shade", RUST, (-0.030, 0.720, -0.214), (0.095, 0.100, 0.044))
    k.near["worn-black-side"] = dict(f=-0.6)
    pillow(k, "fire-door", 0.186, 0.080, 0.048, [(0.530, 0.82), (0.580, 1.0), (0.800, 1.0), (0.850, 0.82)])
    drum(k, "flue-collar", "ink", SOOT, -0.11, 0, [(1.130, 0.078), (1.250, 0.078), (1.321, 0.072)])
    pipe(k, "flue-elbow", "elbow", "sky", BLUED, [(0.45, 0.146, 90, 0.090), (0.45, 0.230, 90, 0.098), (0.430, 0.310, 118, 0.094), (0.350, 0.352, 170, 0.092), (0.240, 0.356, 180, 0.090)])
    straps(k, 0.050, 0.052, 0.03, 0.170)
    return (
        text("The confetti: a red ball of a stove with cocoa foot and hat, one black door and a black stub on top, a blue comma in front of it and four fat yellow stripes that tie it to a grey slab.", "Das Konfetti: eine rote Kugel von Ofen mit kakaobraunem Fuß und Hut, einer schwarzen Tür und einem schwarzen Stummel obenauf, davor ein blaues Komma und vier dicke gelbe Streifen, die ihn an eine graue Platte binden."),
        text("Drum 492 mm instead of 360 mm, collar 156 mm against 120 mm, elbow 180 to 196 mm, webbing 100 mm thick and 104 mm wide, hearth plate 80 mm; the top plate lies 100 mm lower for the straps. Pen 0.04 (0.1 mm contour).", "Trommel 492 mm statt 360 mm, Stutzen 156 mm statt 120 mm, Bogen 180 bis 196 mm, Gurtband 100 mm dick und 104 mm breit, Ofenblech 80 mm; die Deckplatte liegt für die Gurte 100 mm tiefer. Stift 0,04 (0,1 mm Kontur)."),
        text("All three drums are one belly, feet and skirt one cocoa ring, the pallet one slab. The worn black patch is the one trace of use. Each strap band stays on its own bone, so the tent still falls open.", "Alle drei Trommeln sind ein Bauch, Füße und Sockelring ein kakaobrauner Ring, die Palette eine Platte. Der schwarze Restfleck ist die eine Gebrauchsspur. Jedes Gurtstück bleibt am eigenen Knochen, das Zelt fällt also weiterhin auseinander."),
        text("Ash door, latch, lid, belt ring, cement crust, scorch, yellow board, the hollow of collar and elbow.", "Aschentür, Klinke, Deckel, Gürtelring, Kittkruste, Brandfleck, gelbes Brett, die Höhlung von Stutzen und Bogen."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
