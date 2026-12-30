"""🗼 Goofy used cooling tower: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-cooling-tower.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-cooling-tower.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import Y, n
from objects_board import Board, text

SLUG = "🧱️components/used-cooling-tower"
GRP, FILL, PVC, ZINC, PAINT, ALU, WOOD = "grp-weathered", "pvc-fill-scaled", "pvc-grey", "galvanised-steel", "painted-steel", "aluminium", "spruce-weathered"
FACES = {"right": (0.0, -1.0), "left": (0.0, 1.0), "front": (1.0, 0.0), "rear": (-1.0, 0.0)}
CORNERS = (("rr", -1, -1), ("rl", -1, 1), ("fr", 1, -1), ("fl", 1, 1))


def wall(k, id, bone, sw, mat, y, tall, outer, inner=None, hole=None, step=6):
    """🧱 A square ring with soap corners about the tower axis, open in the middle: its inside is a smaller square (half side `inner`) or a round hole (radius `hole`)."""
    sections = []
    for a in range(0, 361, step):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        soft = (abs(c) ** 12 + abs(s) ** 12) ** (-1 / 12)
        far, close = outer * soft, hole if hole else inner * soft
        mid = (far + close) / 2
        sections.append({"at": k.point(bone, (0.65 + mid * c, y, mid * s)), "rx": n((far - close) / 2), "ry": n(tall), "exponent": 7, "rotation": k.rotation(bone, (c, 0.0, s), Y)})
    k._both(id, bone, sw, mat, "body", sections, (0.65, y, 0.0), None)


def hoop(k, id, bone, sw, mat, x, y, loop, wide, tall, lean=0.0, exponent=2, step=10):
    """🍩 A round ring about a vertical axis: radius of its centre line, half width, half height, and how far its top leans outwards in degrees."""
    t, sections = math.radians(lean), []
    for a in range(0, 361, step):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        out, up = (math.cos(t) * c, -math.sin(t), math.cos(t) * s), (math.sin(t) * c, math.cos(t), math.sin(t) * s)
        sections.append({"at": k.point(bone, (x + loop * c, y, loop * s)), "rx": n(wide), "ry": n(tall), **({"exponent": exponent} if exponent != 2 else {}), "rotation": k.rotation(bone, out, up)})
    k._both(id, bone, sw, mat, "body", sections, (x, y, 0.0), None)


def slat(k, id, face, y, reach, half, deep, thick):
    """🪟 One sloping louvre slat on a face of the tower, its outer edge hanging 30 degrees."""
    ox, oz = FACES[face]
    c, s = math.cos(math.radians(30)), math.sin(math.radians(30))
    turn = k.rotation("louvres", (c * ox, -s, c * oz), (s * ox, c, s * oz))
    at = (0.65 + reach * ox, y, reach * oz)
    sections = [{"at": k.point("louvres", (at[0] - oz * half * t, y, at[2] + ox * half * t)), "rx": n(deep * f), "ry": n(thick * f), "exponent": 4, "rotation": turn} for t, f in ((-1.0, 0.8), (-0.96, 1.0), (0.96, 1.0), (1.0, 0.8))]
    k._both(id, "louvres", "shade", GRP, "body", sections, at, None)


def band(k, heights, reach, half, deep, thick):
    for face in FACES:
        for j, y in enumerate(heights):
            slat(k, "louvre-%s-%d" % (face, j + 1), face, y, reach, half, deep, thick)


def tide(k, id, face, reach, rows, thick):
    """🧂 The limescale water line of the basin: a flat wavy band lying on a face, rows of (along the face from its middle, height, half height)."""
    ox, oz = FACES[face]
    places = [(0.65 + reach * ox - oz * t, y, reach * oz + ox * t) for t, y, half in rows]
    sections = [{"at": k.point("tower", p), "rx": n(thick), "ry": n(half), "exponent": 3, "rotation": k.rotation("tower", (ox, 0.0, oz), Y)} for p, (t, y, half) in zip(places, rows)]
    k._both(id, "tower", "shade", GRP, "body", sections, places[len(places) // 2], None)


def run(k, id, face, reach, along, rows, thick):
    """💧 A lime run hanging down a face and ending in a fat drop: rows of (height, half width, drift along the face)."""
    ox, oz = FACES[face]
    places = [(0.65 + reach * ox - oz * (along + drift), y, reach * oz + ox * (along + drift)) for y, half, drift in rows]
    sections = [{"at": k.point("tower", p), "rx": n(thick), "ry": n(half), "rotation": k.rotation("tower", (ox, 0.0, oz), (-oz, 0.0, ox))} for p, (y, half, drift) in zip(places, rows)]
    k._both(id, "tower", "shade", GRP, "body", sections, places[len(places) // 2], None)


def posts(k, centre, half, y, tall):
    for tag, ahead, left in CORNERS:
        k.box("post-" + tag, "tower", "cream", GRP, 0.65 + ahead * centre, y, left * centre, half, tall, half)


def paddles(k, turns, y, inner, outer, r0, r1):
    for j, turn in enumerate(turns):
        k.bar("fan-blade-%d" % (j + 1), "fan", "sky", ALU, (2.10 + inner * math.cos(turn), y, inner * math.sin(turn)), (2.10 + outer * math.cos(turn + 0.3), y, outer * math.sin(turn + 0.3)), r0, r1)


def inside(k, *ids):
    """🫥 What sits inside a casing or a ring is painted before it from the side and from the end."""
    for id in ids:
        k.near[id].update(e=-0.7, f=-0.7)


def character(k):
    k.pen = 0.12
    k.box("bearer-rear-timber", "bearer-rear", "shade", WOOD, 0.200, 0.050, 0.0, 0.055, 0.050, 0.700)
    k.box("bearer-front-timber", "bearer-front", "shade", WOOD, 1.100, 0.050, 0.0, 0.055, 0.050, 0.700)
    k.box("skid-r", "tower", "sky", ZINC, 0.650, 0.160, -0.615, 0.650, 0.060, 0.035)
    k.box("skid-l", "tower", "sky", ZINC, 0.650, 0.160, 0.615, 0.650, 0.060, 0.035)
    k.box("cross-rear", "tower", "sky", ZINC, 0.040, 0.160, 0.0, 0.035, 0.050, 0.575)
    k.box("cross-front", "tower", "sky", ZINC, 1.260, 0.160, 0.0, 0.035, 0.050, 0.575)
    k.box("basin-floor", "tower", "cream", GRP, 0.650, 0.245, 0.0, 0.610, 0.022, 0.610)
    wall(k, "basin", "tower", "cream", GRP, 0.410, 0.190, 0.650, inner=0.600)
    tide(k, "lime-line-right", "right", 0.655, [(-0.545, 0.468, 0.014), (-0.500, 0.470, 0.027), (-0.280, 0.461, 0.032), (-0.020, 0.476, 0.026), (0.240, 0.463, 0.033), (0.500, 0.472, 0.027), (0.545, 0.470, 0.014)], 0.005)
    tide(k, "lime-line-front", "front", 0.655, [(-0.545, 0.470, 0.014), (-0.500, 0.468, 0.027), (-0.230, 0.476, 0.028), (0.040, 0.462, 0.033), (0.300, 0.474, 0.026), (0.500, 0.466, 0.028), (0.545, 0.468, 0.014)], 0.005)
    tide(k, "lime-line-left", "left", 0.655, [(-0.545, 0.470, 0.014), (-0.500, 0.466, 0.027), (-0.180, 0.475, 0.030), (0.160, 0.462, 0.032), (0.500, 0.471, 0.027), (0.545, 0.469, 0.014)], 0.005)
    tide(k, "lime-line-rear", "rear", 0.655, [(-0.545, 0.468, 0.014), (-0.500, 0.472, 0.027), (-0.120, 0.461, 0.032), (0.220, 0.475, 0.029), (0.500, 0.467, 0.027), (0.545, 0.469, 0.014)], 0.005)
    run(k, "lime-run-1", "right", 0.658, -0.410, [(0.440, 0.016, 0.000), (0.390, 0.014, 0.004), (0.335, 0.020, 0.002), (0.300, 0.029, 0.000), (0.272, 0.016, 0.000)], 0.006)
    run(k, "lime-run-2", "right", 0.658, -0.120, [(0.436, 0.017, 0.000), (0.370, 0.014, -0.004), (0.300, 0.021, -0.002), (0.262, 0.031, 0.000), (0.232, 0.017, 0.000)], 0.006)
    run(k, "lime-run-3", "right", 0.658, 0.350, [(0.434, 0.015, 0.000), (0.395, 0.014, 0.003), (0.352, 0.026, 0.000), (0.326, 0.015, 0.000)], 0.006)
    run(k, "lime-run-front", "front", 0.658, 0.020, [(0.432, 0.015, 0.000), (0.395, 0.014, -0.003), (0.362, 0.026, 0.000), (0.336, 0.015, 0.000)], 0.006)
    run(k, "lime-run-overflow", "front", 0.660, -0.350, [(0.505, 0.020, 0.000), (0.440, 0.017, 0.004), (0.385, 0.022, 0.002), (0.345, 0.034, 0.000), (0.312, 0.018, 0.000)], 0.007)
    posts(k, 0.585, 0.065, 0.840, 0.250)
    band(k, (0.665, 0.785, 0.905, 1.025), 0.585, 0.515, 0.055, 0.022)
    for j, (x, y, wide) in enumerate(((0.330, 0.650, 0.075), (0.760, 0.770, 0.110), (0.560, 0.890, 0.060), (0.980, 1.010, 0.085))):
        k.bead("lime-crust-%d" % (j + 1), "louvres", "cream", GRP, (x, y, -0.640), (wide, 0.018, 0.010))
    k.bead("lime-crust-front", "louvres", "cream", GRP, (1.290, 0.770, 0.180), (0.010, 0.018, 0.100))
    k.box("fill", "tower", "shade", FILL, 0.650, 1.430, 0.0, 0.585, 0.300, 0.585)
    k.box("eliminator", "tower", "shade", PVC, 0.650, 2.000, 0.0, 0.585, 0.055, 0.585)
    k.bead("lime-patch", "tower", "cream", PVC, (0.800, 2.057, 0.120), (0.160, 0.004, 0.100))
    inside(k, "basin-floor", "fill", "eliminator", "lime-patch")
    wall(k, "casing", "tower", "cream", GRP, 1.610, 0.530, 0.650, inner=0.600)
    wall(k, "deck", "tower", "cream", GRP, 2.135, 0.022, 0.650, hole=0.460)
    hoop(k, "collar", "tower", "cream", GRP, 0.650, 2.158, 0.495, 0.035, 0.026, exponent=3)
    for j in range(8):
        a = math.radians(22.5 + 45 * j)
        k.bar("stud-%d" % (j + 1), "tower", "sky", ZINC, (0.650 + 0.495 * math.cos(a), 2.175, 0.495 * math.sin(a)), (0.650 + 0.495 * math.cos(a), 2.196, 0.495 * math.sin(a)), 0.014)
    for tag, ahead, left in CORNERS:
        x = 0.650 + ahead * 0.590
        k.egg("lug-" + tag, "tower", "sky", ZINC, "y", [(2.150, x, 0.045, 0.013), (2.175, x, 0.045, 0.014), (2.195, x, 0.036, 0.014), (2.208, x, 0.020, 0.012)], exponent=4, cz=left * 0.600)
    k.box("hatch", "tower", "cream", GRP, 0.650, 1.570, -0.656, 0.250, 0.200, 0.012)
    k.bead("hatch-latch-rear", "tower", "ink", ZINC, (0.440, 1.570, -0.670), (0.020, 0.036, 0.006))
    k.bead("hatch-latch-front", "tower", "ink", ZINC, (0.860, 1.570, -0.670), (0.020, 0.036, 0.006))
    k.bar("spray-stub", "tower", "shade", PVC, (1.290, 1.840, 0.0), (1.365, 1.840, 0.0), 0.035)
    k.bead("spray-cap", "tower", "shade", PVC, (1.385, 1.840, 0.0), (0.020, 0.060, 0.060))
    k.bar("outlet-stub", "tower", "shade", PVC, (1.290, 0.320, 0.300), (1.385, 0.320, 0.300), 0.050)
    k.bead("outlet-blank", "tower", "sky", ZINC, (1.403, 0.320, 0.300), (0.013, 0.110, 0.110))
    k.bar("overflow-stub", "tower", "shade", PVC, (1.290, 0.540, -0.350), (1.345, 0.540, -0.350), 0.034)
    k.bar("make-up-stub", "tower", "shade", PVC, (1.290, 0.540, 0.480), (1.335, 0.540, 0.480), 0.022)
    for j, (x, low, r) in enumerate(((0.250, 1.860, 0.020), (0.330, 1.950, 0.017), (1.050, 1.800, 0.019))):
        k.bar("chalk-streak-%d" % (j + 1), "tower", "shade", GRP, (x, 2.100, -0.652), (x, low, -0.652), r, r * 0.6)
    k.bead("moss", "tower", "grass", GRP, (1.120, 2.158, -0.500), (0.090, 0.006, 0.080))
    k.bead("moss-lobe", "tower", "grass", GRP, (1.190, 2.095, -0.652), (0.060, 0.040, 0.006))
    hoop(k, "ring-flange", "fan-ring", "cream", GRP, 2.100, 0.018, 0.485, 0.045, 0.018, exponent=3)
    paddles(k, (0.35, 1.921, 3.492, 5.062), 0.070, 0.100, 0.370, 0.030, 0.055)
    k.bead("fan-hub", "fan", "sunflower", ALU, (2.100, 0.070, 0.0), (0.120, 0.030, 0.120))
    hoop(k, "ring-shell", "fan-ring", "cream", GRP, 2.100, 0.165, 0.465, 0.022, 0.150, lean=6, exponent=4)
    k.egg("motor", "fan-ring", "cherry", PAINT, "y", [(0.095, 2.100, 0.070, 0.070), (0.120, 2.100, 0.100, 0.100), (0.220, 2.100, 0.105, 0.105), (0.262, 2.100, 0.080, 0.080)])
    k.box("terminal-box", "fan-ring", "ink", PAINT, 2.100, 0.195, 0.135, 0.045, 0.040, 0.035)
    k.bar("bridge-r", "fan-ring", "sky", ZINC, (1.640, 0.272, -0.080), (2.560, 0.272, -0.080), 0.020)
    k.bar("bridge-l", "fan-ring", "sky", ZINC, (1.640, 0.272, 0.080), (2.560, 0.272, 0.080), 0.020)
    hoop(k, "guard-rim", "fan-ring", "sky", ZINC, 2.100, 0.302, 0.495, 0.022, 0.018)
    k.bar("guard-rod-x", "fan-ring", "ink", ZINC, (1.620, 0.308, 0.0), (2.580, 0.308, 0.0), 0.009)
    k.bar("guard-rod-z", "fan-ring", "ink", ZINC, (2.100, 0.308, -0.480), (2.100, 0.308, 0.480), 0.009)
    hoop(k, "guard-hoop-1", "fan-ring", "ink", ZINC, 2.100, 0.308, 0.160, 0.009, 0.009)
    hoop(k, "guard-hoop-2", "fan-ring", "ink", ZINC, 2.100, 0.308, 0.330, 0.009, 0.009)
    inside(k, "fan-hub", "motor", "terminal-box", "bridge-r", "bridge-l", "guard-rod-x", "guard-rod-z", "guard-hoop-1", "guard-hoop-2", *("fan-blade-%d" % j for j in (1, 2, 3, 4)))
    k.bar("dirt-run-1", "fan-ring", "shade", GRP, (2.100, 0.280, -0.503), (2.100, 0.110, -0.485), 0.012, 0.007)
    k.bar("dirt-run-2", "fan-ring", "shade", GRP, (2.230, 0.280, -0.486), (2.230, 0.170, -0.474), 0.010, 0.006)
    k.bar("dirt-run-3", "fan-ring", "shade", GRP, (2.593, 0.280, 0.110), (2.575, 0.130, 0.110), 0.012, 0.007)
    return (
        text("The character: a tall cream soap-bar box on two sky-blue skids over two cocoa timbers. Low on all four sides a dark band of fat sloping cocoa slats between four corner posts, crusted with cream lime; on top a deck with a real round hole in a fat collar, eight empty sky-blue studs round it, and the cocoa eliminator with a lime patch down inside. Beside it the fan ring stands on the ground: a flared cream doughnut with a sky-blue rim and a black wire guard, a cherry motor on two sky-blue bars, four sky-blue paddles on a sunflower hub.", "Die Figur: ein hoher cremeweißer Seifenkasten auf zwei himmelblauen Kufen über zwei kakaobraunen Hölzern. Unten läuft rundum ein dunkles Band dicker, schräger kakaobrauner Lamellen zwischen vier Eckpfosten, mit cremeweißem Kalk verkrustet; oben ein Deck mit echtem rundem Loch in einem dicken Kragen, rundherum acht leere himmelblaue Stehbolzen, tief darin der kakaobraune Tropfenabscheider mit Kalkfleck. Daneben steht der Lüfterring am Boden: ein ausgestellter cremeweißer Ring mit himmelblauem Rand und schwarzem Drahtgitter, ein kirschroter Motor auf zwei himmelblauen Stäben, vier himmelblaue Paddel an gelber Nabe."),
        text("Casing and basin walls 50 mm instead of 8 mm, slats 44 mm thick at 30 degrees instead of 8 mm at 45, collar a 70 mm roll, studs 28 mm instead of 10 mm, ring shell 44 mm thick and leaning 6 degrees, guard wires 18 mm instead of 8 mm, bridge bars 40 mm round, paddles sausages of 60 to 110 mm, the blank a 220 mm disc, the spray cap a 120 mm button. The lime line is a band of 55 to 65 mm, cocoa because cream lime would vanish on the cream gelcoat; its runs end in drops of 50 to 70 mm.", "Gehäuse- und Wannenwände 50 mm statt 8 mm, Lamellen 44 mm dick mit 30 Grad statt 8 mm mit 45, der Kragen ein 70-mm-Wulst, Stehbolzen 28 mm statt 10 mm, Ringmantel 44 mm dick und 6 Grad geneigt, Gitterdrähte 18 mm statt 8 mm, Brückenstäbe 40 mm rund, Paddel Würste von 60 bis 110 mm, der Blinddeckel eine 220-mm-Scheibe, die Sprühkappe ein 120-mm-Knopf. Der Kalkrand ist ein Band von 55 bis 65 mm, kakaobraun, weil cremeweißer Kalk auf dem cremeweißen Gelcoat verschwände; seine Läufer enden in Tropfen von 50 bis 70 mm."),
        text("Basin, casing, deck, collar and ring are real open rings: the louvre band and the deck hole are open, fill and eliminator sit inside. Two guard hoops for four. Traces of use: the ring taken off with the empty studs, lime crust on the slats and on the eliminator, the cocoa lime line round the basin with three runs below it on the side, one on the connection face and a fat one below the overflow, chalking streaks under the deck edge, moss on one deck corner, dirt runs on the ring, the capped spray stub and the blanked outlet.", "Wanne, Gehäuse, Deck, Kragen und Ring sind echte offene Ringe: Lamellenband und Decköffnung sind offen, Füllkörper und Abscheider sitzen innen. Zwei Gitterringe für vier. Gebrauchsspuren: der abgenommene Ring mit den leeren Stehbolzen, Kalkkruste auf den Lamellen und dem Abscheider, der kakaobraune Kalkrand rund um die Wanne mit drei Läufern darunter an der Seite, einem an der Anschlussseite und einem dicken unter dem Überlauf, Kreidungsläufer unter der Deckkante, Moos auf einer Deckecke, Schmutzläufer am Ring, der verschlossene Sprühstutzen und der blindgeflanschte Ablauf."),
        text("Fill and eliminator supports, spray header and laterals (hidden inside), the type plate, panel joints and ring ribs.", "Auflager von Füllkörper und Abscheider, Sprührohr und Stränge (innen verborgen), das Typenschild, Plattenfugen und Ringrippen."),
    )


def toy(k):
    k.pen = 0.08
    k.box("bearer-rear-timber", "bearer-rear", "shade", WOOD, 0.200, 0.050, 0.0, 0.060, 0.050, 0.700)
    k.box("bearer-front-timber", "bearer-front", "shade", WOOD, 1.100, 0.050, 0.0, 0.060, 0.050, 0.700)
    k.box("skid-r", "tower", "sky", ZINC, 0.650, 0.160, -0.610, 0.650, 0.060, 0.040)
    k.box("skid-l", "tower", "sky", ZINC, 0.650, 0.160, 0.610, 0.650, 0.060, 0.040)
    k.box("basin-floor", "tower", "cream", GRP, 0.650, 0.250, 0.0, 0.600, 0.026, 0.600)
    wall(k, "basin", "tower", "cream", GRP, 0.410, 0.190, 0.650, inner=0.590)
    tide(k, "lime-line-right", "right", 0.657, [(-0.530, 0.468, 0.018), (-0.480, 0.470, 0.036), (-0.160, 0.460, 0.042), (0.180, 0.476, 0.036), (0.480, 0.466, 0.038), (0.530, 0.468, 0.018)], 0.007)
    tide(k, "lime-line-front", "front", 0.657, [(-0.530, 0.470, 0.018), (-0.480, 0.466, 0.036), (-0.140, 0.476, 0.037), (0.200, 0.462, 0.042), (0.480, 0.470, 0.036), (0.530, 0.468, 0.018)], 0.007)
    run(k, "lime-run-1", "right", 0.661, -0.160, [(0.424, 0.022, 0.000), (0.350, 0.020, -0.004), (0.292, 0.040, 0.000), (0.256, 0.022, 0.000)], 0.008)
    run(k, "lime-run-overflow", "front", 0.662, -0.350, [(0.490, 0.026, 0.000), (0.420, 0.022, 0.004), (0.368, 0.042, 0.000), (0.330, 0.023, 0.000)], 0.009)
    posts(k, 0.580, 0.070, 0.840, 0.250)
    band(k, (0.680, 0.840, 1.000), 0.580, 0.505, 0.070, 0.028)
    k.bead("lime-crust-1", "louvres", "cream", GRP, (0.350, 0.665, -0.648), (0.100, 0.024, 0.012))
    k.bead("lime-crust-2", "louvres", "cream", GRP, (0.860, 0.825, -0.648), (0.130, 0.024, 0.012))
    k.bead("lime-crust-front", "louvres", "cream", GRP, (1.298, 0.825, 0.180), (0.012, 0.024, 0.120))
    k.box("fill", "tower", "shade", FILL, 0.650, 1.430, 0.0, 0.575, 0.300, 0.575)
    k.box("eliminator", "tower", "shade", PVC, 0.650, 2.000, 0.0, 0.575, 0.055, 0.575)
    k.bead("lime-patch", "tower", "cream", PVC, (0.800, 2.058, 0.120), (0.190, 0.005, 0.120))
    inside(k, "basin-floor", "fill", "eliminator", "lime-patch")
    wall(k, "casing", "tower", "cream", GRP, 1.610, 0.530, 0.650, inner=0.590)
    wall(k, "deck", "tower", "cream", GRP, 2.132, 0.025, 0.650, hole=0.450)
    hoop(k, "collar", "tower", "cream", GRP, 0.650, 2.157, 0.490, 0.040, 0.027, exponent=3)
    for j in range(4):
        a = math.radians(45 + 90 * j)
        k.bar("stud-%d" % (j + 1), "tower", "sky", ZINC, (0.650 + 0.490 * math.cos(a), 2.172, 0.490 * math.sin(a)), (0.650 + 0.490 * math.cos(a), 2.193, 0.490 * math.sin(a)), 0.018)
    for tag, ahead, left in CORNERS:
        x = 0.650 + ahead * 0.585
        k.egg("lug-" + tag, "tower", "sky", ZINC, "y", [(2.150, x, 0.055, 0.020), (2.180, x, 0.055, 0.021), (2.208, x, 0.034, 0.018)], exponent=4, cz=left * 0.595)
    k.box("hatch", "tower", "cream", GRP, 0.650, 1.570, -0.658, 0.260, 0.210, 0.014)
    k.bar("spray-stub", "tower", "shade", PVC, (1.290, 1.840, 0.0), (1.355, 1.840, 0.0), 0.048)
    k.bar("outlet-stub", "tower", "shade", PVC, (1.290, 0.330, 0.300), (1.380, 0.330, 0.300), 0.058)
    k.bead("outlet-blank", "tower", "sky", ZINC, (1.400, 0.330, 0.300), (0.016, 0.120, 0.120))
    k.bar("overflow-stub", "tower", "shade", PVC, (1.290, 0.530, -0.350), (1.335, 0.530, -0.350), 0.040)
    k.bar("chalk-streak-1", "tower", "shade", GRP, (0.260, 2.095, -0.655), (0.260, 1.840, -0.655), 0.024, 0.014)
    k.bar("chalk-streak-2", "tower", "shade", GRP, (1.050, 2.095, -0.655), (1.050, 1.790, -0.655), 0.023, 0.014)
    k.bead("moss", "tower", "grass", GRP, (1.120, 2.158, -0.500), (0.100, 0.007, 0.085))
    hoop(k, "ring-flange", "fan-ring", "cream", GRP, 2.100, 0.022, 0.480, 0.050, 0.022, exponent=3)
    paddles(k, (0.35, 1.921, 3.492, 5.062), 0.075, 0.100, 0.355, 0.034, 0.060)
    k.bead("fan-hub", "fan", "sunflower", ALU, (2.100, 0.075, 0.0), (0.130, 0.034, 0.130))
    hoop(k, "ring-shell", "fan-ring", "cream", GRP, 2.100, 0.165, 0.462, 0.026, 0.150, lean=6, exponent=4)
    k.egg("motor", "fan-ring", "cherry", PAINT, "y", [(0.105, 2.100, 0.080, 0.080), (0.140, 2.100, 0.110, 0.110), (0.220, 2.100, 0.110, 0.110), (0.258, 2.100, 0.080, 0.080)])
    k.bar("bridge-r", "fan-ring", "sky", ZINC, (1.650, 0.268, -0.085), (2.550, 0.268, -0.085), 0.024)
    k.bar("bridge-l", "fan-ring", "sky", ZINC, (1.650, 0.268, 0.085), (2.550, 0.268, 0.085), 0.024)
    hoop(k, "guard-rim", "fan-ring", "sky", ZINC, 2.100, 0.299, 0.492, 0.026, 0.021)
    k.bar("guard-rod-x", "fan-ring", "ink", ZINC, (1.630, 0.307, 0.0), (2.570, 0.307, 0.0), 0.011)
    k.bar("guard-rod-z", "fan-ring", "ink", ZINC, (2.100, 0.307, -0.470), (2.100, 0.307, 0.470), 0.011)
    hoop(k, "guard-hoop-1", "fan-ring", "ink", ZINC, 2.100, 0.307, 0.250, 0.011, 0.011)
    inside(k, "fan-hub", "motor", "bridge-r", "bridge-l", "guard-rod-x", "guard-rod-z", "guard-hoop-1", *("fan-blade-%d" % j for j in (1, 2, 3, 4)))
    k.bar("dirt-run-1", "fan-ring", "shade", GRP, (2.100, 0.275, -0.506), (2.100, 0.110, -0.489), 0.016, 0.010)
    return (
        text("The toy: the cream box on sky-blue skids and cocoa timbers, three fat cocoa slats a side between the corner posts, the open deck hole in its collar with four sky-blue studs, and the cream fan ring beside it with a sky-blue rim, a black cross and hoop, the cherry motor and four sky-blue paddles.", "Das Spielzeug: der cremeweiße Kasten auf himmelblauen Kufen und kakaobraunen Hölzern, je Seite drei dicke kakaobraune Lamellen zwischen den Eckpfosten, die offene Decköffnung im Kragen mit vier himmelblauen Stehbolzen und daneben der cremeweiße Lüfterring mit himmelblauem Rand, schwarzem Kreuz und Ring, kirschrotem Motor und vier himmelblauen Paddeln."),
        text("Walls 60 mm, slats 56 mm thick, collar an 80 mm roll, studs 36 mm, lugs 40 mm thick, ring shell 52 mm, guard wires 22 mm, bridge bars 48 mm, paddles 68 to 120 mm, the blank a 240 mm disc, the lime line a band of 72 to 84 mm with drops of 80 mm.", "Wände 60 mm, Lamellen 56 mm dick, der Kragen ein 80-mm-Wulst, Stehbolzen 36 mm, Ösen 40 mm dick, Ringmantel 52 mm, Gitterdrähte 22 mm, Brückenstäbe 48 mm, Paddel 68 bis 120 mm, der Blinddeckel eine 240-mm-Scheibe, der Kalkrand ein Band von 72 bis 84 mm mit Tropfen von 80 mm."),
        text("Basin, casing, deck, collar and ring stay open rings. Three slats for four, four studs for eight, one guard hoop for four, the spray stub and its cap are one plug. Traces: the ring taken off, lime on two slats and on the eliminator, the cocoa lime line on the side and on the connection face with one run on the side and one below the overflow, two chalking streaks, the moss, one dirt run, the blanked outlet.", "Wanne, Gehäuse, Deck, Kragen und Ring bleiben offene Ringe. Drei Lamellen für vier, vier Stehbolzen für acht, ein Gitterring für vier, Sprühstutzen und Kappe sind ein Stopfen. Spuren: der abgenommene Ring, Kalk auf zwei Lamellen und dem Abscheider, der kakaobraune Kalkrand an der Seite und an der Anschlussseite mit einem Läufer an der Seite und einem unter dem Überlauf, zwei Kreidungsläufer, das Moos, ein Schmutzläufer, der blindgeflanschte Ablauf."),
        text("Cross members, hatch latches, make-up stub, terminal box, the moss lobe, the lime line of the two far faces and three of the five runs, everything the character omits.", "Querträger, Lukenverschlüsse, Nachspeisestutzen, Klemmenkasten, der Mooslappen, der Kalkrand der beiden abgewandten Seiten und drei der fünf Läufer, alles, was schon die Figur weglässt."),
    )


def pictogram(k):
    k.pen = 0.05
    k.box("bearer-rear-timber", "bearer-rear", "shade", WOOD, 0.200, 0.055, 0.0, 0.070, 0.055, 0.700)
    k.box("bearer-front-timber", "bearer-front", "shade", WOOD, 1.100, 0.055, 0.0, 0.070, 0.055, 0.700)
    k.box("skid-r", "tower", "sky", ZINC, 0.650, 0.165, -0.600, 0.650, 0.060, 0.050)
    k.box("skid-l", "tower", "sky", ZINC, 0.650, 0.165, 0.600, 0.650, 0.060, 0.050)
    k.box("basin-floor", "tower", "cream", GRP, 0.650, 0.255, 0.0, 0.580, 0.030, 0.580)
    wall(k, "basin", "tower", "cream", GRP, 0.410, 0.190, 0.650, inner=0.570, step=9)
    posts(k, 0.570, 0.080, 0.840, 0.250)
    band(k, (0.715, 0.965), 0.565, 0.490, 0.085, 0.045)
    k.bead("lime-crust-1", "louvres", "cream", GRP, (0.780, 0.690, -0.652), (0.170, 0.034, 0.014))
    k.box("eliminator", "tower", "shade", PVC, 0.650, 2.000, 0.0, 0.560, 0.055, 0.560)
    k.bead("lime-patch", "tower", "cream", PVC, (0.800, 2.059, 0.110), (0.220, 0.006, 0.150))
    inside(k, "basin-floor", "eliminator", "lime-patch")
    wall(k, "casing", "tower", "cream", GRP, 1.610, 0.530, 0.650, inner=0.570, step=9)
    wall(k, "deck", "tower", "cream", GRP, 2.128, 0.028, 0.650, hole=0.440, step=9)
    hoop(k, "collar", "tower", "cream", GRP, 0.650, 2.158, 0.485, 0.045, 0.026, exponent=3)
    k.box("hatch", "tower", "cream", GRP, 0.650, 1.570, -0.660, 0.270, 0.220, 0.016)
    k.bar("spray-stub", "tower", "shade", PVC, (1.290, 1.840, 0.0), (1.350, 1.840, 0.0), 0.052)
    k.bar("outlet-stub", "tower", "shade", PVC, (1.290, 0.340, 0.300), (1.375, 0.340, 0.300), 0.065)
    k.bead("outlet-blank", "tower", "sky", ZINC, (1.396, 0.340, 0.300), (0.020, 0.135, 0.135))
    k.bar("chalk-streak-1", "tower", "shade", GRP, (1.040, 2.090, -0.660), (1.040, 1.780, -0.660), 0.034, 0.020)
    k.bead("moss", "tower", "grass", GRP, (1.120, 2.158, -0.500), (0.110, 0.008, 0.095))
    hoop(k, "ring-flange", "fan-ring", "cream", GRP, 2.100, 0.026, 0.478, 0.052, 0.026, exponent=3)
    paddles(k, (0.35, 1.921, 3.492, 5.062), 0.085, 0.080, 0.335, 0.042, 0.068)
    hoop(k, "ring-shell", "fan-ring", "cream", GRP, 2.100, 0.165, 0.458, 0.030, 0.150, lean=6, exponent=4)
    k.bead("motor", "fan-ring", "cherry", PAINT, (2.100, 0.180, 0.0), (0.125, 0.085, 0.125))
    k.bar("bridge", "fan-ring", "sky", ZINC, (1.670, 0.262, 0.0), (2.530, 0.262, 0.0), 0.032)
    hoop(k, "guard-rim", "fan-ring", "sky", ZINC, 2.100, 0.296, 0.488, 0.030, 0.024)
    k.bar("guard-rod-z", "fan-ring", "ink", ZINC, (2.100, 0.306, -0.465), (2.100, 0.306, 0.465), 0.013)
    inside(k, "motor", "bridge", "guard-rod-z", *("fan-blade-%d" % j for j in (1, 2, 3, 4)))
    return (
        text("The pictogram: a cream box on blue skids and two brown timbers, two fat brown slats a side between four posts, a round hole in the collar on top, and beside it the cream ring with a blue rim, a cherry motor on one blue bar and four blue paddles.", "Das Piktogramm: ein cremeweißer Kasten auf blauen Kufen und zwei braunen Hölzern, je Seite zwei dicke braune Lamellen zwischen vier Pfosten, oben ein rundes Loch im Kragen und daneben der cremeweiße Ring mit blauem Rand, kirschrotem Motor auf einem blauen Stab und vier blauen Paddeln."),
        text("Walls 80 mm, slats 90 mm thick and 170 mm deep, posts 160 mm, collar a 90 mm roll, ring shell 60 mm, the bridge one 64 mm bar, one guard wire of 26 mm, paddles 84 to 136 mm, the blank a 270 mm disc.", "Wände 80 mm, Lamellen 90 mm dick und 170 mm tief, Pfosten 160 mm, der Kragen ein 90-mm-Wulst, Ringmantel 60 mm, die Brücke ein 64-mm-Stab, ein Gitterdraht von 26 mm, Paddel 84 bis 136 mm, der Blinddeckel eine 270-mm-Scheibe."),
        text("Basin, casing, deck, collar and ring stay open rings. Two slats for four, one bridge bar for two, one guard wire for the whole guard, the motor a ball. Traces: the ring taken off, one swollen lime crust, the lime patch on the eliminator, one chalking streak, the moss, the blanked outlet.", "Wanne, Gehäuse, Deck, Kragen und Ring bleiben offene Ringe. Zwei Lamellen für vier, ein Brückenstab für zwei, ein Gitterdraht für das ganze Gitter, der Motor eine Kugel. Spuren: der abgenommene Ring, eine geschwollene Kalkkruste, der Kalkfleck auf dem Abscheider, ein Kreidungsläufer, das Moos, der blindgeflanschte Ablauf."),
        text("Fill, studs, lugs, overflow stub, the lime line of the basin and its runs, fan hub, guard hoop, dirt runs, everything the toy omits.", "Füllkörper, Stehbolzen, Ösen, Überlaufstutzen, der Kalkrand der Wanne und seine Läufer, Lüfternabe, Gitterring, Schmutzläufer, alles, was schon das Spielzeug weglässt."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("bearer-rear-timber", "bearer-rear", "shade", WOOD, 0.200, 0.055, 0.0, 0.090, 0.055, 0.700)
    k.box("bearer-front-timber", "bearer-front", "shade", WOOD, 1.100, 0.055, 0.0, 0.090, 0.055, 0.700)
    k.box("skid-r", "tower", "sky", ZINC, 0.650, 0.170, -0.585, 0.650, 0.065, 0.065)
    k.box("skid-l", "tower", "sky", ZINC, 0.650, 0.170, 0.585, 0.650, 0.065, 0.065)
    k.box("basin", "tower", "cream", GRP, 0.650, 0.420, 0.0, 0.650, 0.190, 0.650)
    k.box("louvre-band", "louvres", "shade", GRP, 0.650, 0.840, 0.0, 0.615, 0.250, 0.615)
    k.box("casing", "tower", "cream", GRP, 0.650, 1.585, 0.0, 0.650, 0.510, 0.650)
    k.bead("eliminator", "tower", "shade", PVC, (0.650, 2.100, 0.0), (0.430, 0.020, 0.430))
    k.bead("lime-patch", "tower", "cream", PVC, (0.760, 2.122, 0.090), (0.200, 0.006, 0.140))
    inside(k, "eliminator", "lime-patch")
    wall(k, "deck", "tower", "cream", GRP, 2.134, 0.050, 0.650, hole=0.400, step=15)
    k.bead("outlet-blank", "tower", "sky", ZINC, (1.376, 0.360, 0.300), (0.040, 0.150, 0.150))
    k.bead("fan-wheel", "fan", "sky", ALU, (2.100, 0.100, 0.0), (0.300, 0.060, 0.300))
    hoop(k, "ring-shell", "fan-ring", "cream", GRP, 2.100, 0.160, 0.430, 0.100, 0.160, exponent=3, step=15)
    k.bead("motor", "fan-ring", "cherry", PAINT, (2.100, 0.220, 0.0), (0.140, 0.090, 0.140))
    inside(k, "fan-wheel", "motor")
    return (
        text("The confetti: a cream block with a brown belt low down, on blue runners and two brown timbers, a dark round hole on top, and beside it a cream ring with a blue disc and a cherry dot.", "Das Konfetti: ein cremeweißer Block mit braunem Gürtel unten, auf blauen Kufen und zwei braunen Hölzern, oben ein dunkles rundes Loch und daneben ein cremeweißer Ring mit blauer Scheibe und kirschrotem Punkt."),
        text("Bearers 180 mm wide, skids 130 mm, the ring one roll of 200 by 320 mm, the fan one disc of 600 mm, the motor a ball of 280 mm, the blank a disc of 300 mm, the deck 100 mm thick with a hole of 800 mm.", "Kanthölzer 180 mm breit, Kufen 130 mm, der Ring ein Wulst von 200 auf 320 mm, der Lüfter eine Scheibe von 600 mm, der Motor eine Kugel von 280 mm, der Blinddeckel eine Scheibe von 300 mm, das Deck 100 mm dick mit einem Loch von 800 mm."),
        text("Basin and casing are closed blocks, the louvre band is one dark block between them, the deck keeps its round hole over the dark eliminator disc, the ring stays an open ring. The ring taken off, the lime patch and the blanked outlet are the traces that survive.", "Wanne und Gehäuse sind geschlossene Blöcke, das Lamellenband ist ein dunkler Block dazwischen, das Deck behält sein rundes Loch über der dunklen Abscheiderscheibe, der Ring bleibt ein offener Ring. Der abgenommene Ring, der Kalkfleck und der blindgeflanschte Ablauf sind die Spuren, die bleiben."),
        text("Corner posts, slats, collar, hatch, stubs, bridge, guard, paddles, chalking streak, moss, everything the pictogram omits.", "Eckpfosten, Lamellen, Kragen, Luke, Stutzen, Brücke, Gitter, Paddel, Kreidungsläufer, Moos, alles, was schon das Piktogramm weglässt."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.lead(("fan",), "p", 2.3)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
