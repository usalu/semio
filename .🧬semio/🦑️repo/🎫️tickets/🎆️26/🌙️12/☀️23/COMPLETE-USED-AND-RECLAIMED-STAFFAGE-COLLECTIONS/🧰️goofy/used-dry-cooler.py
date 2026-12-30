"""🌬️ Goofy used dry cooler: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-dry-cooler.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-dry-cooler.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import Y, n
from objects_board import Board, text

SLUG = "🧱️components/used-dry-cooler"
WOOD, ZINC, COAT, FINS, COPPER, FLANGE, BOLT, WIRE, MOTOR, BLADE, BOX, CABLE, SLING, CARD = "spruce-weathered", "galvanised-steel", "coated-sheet", "aluminium-fins", "copper-oxidised", "primed-steel", "zinc-plated-steel", "coated-wire", "motor-housing", "aluminium-impeller", "polycarbonate", "pvc-cable", "polyester-sling", "tag-card"
FANS = ((1, 0.655), (2, 1.845))
CORNERS = (("rear-r", 0.140, -1), ("rear-l", 0.140, 1), ("front-r", 2.360, -1), ("front-l", 2.360, 1))
LUGS = (("rear-r", 0.300, -0.515), ("rear-l", 0.300, 0.515), ("front-r", 2.200, -0.515), ("front-l", 2.200, 0.515))


def holed(k, id, x, back, ahead, side, hole, y, half, step):
    """🕳️ A deck plate with a round fan hole: a flat section led round the shaft, from the hole out to a soap-bar edge."""
    sections = []
    for a in range(0, 361, step):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        edge = (abs(c / (ahead if c > 0 else back)) ** 12 + abs(s / side) ** 12) ** (-1 / 12)
        mid = (hole + edge) / 2
        sections.append({"at": k.point("unit", (x + mid * c, y, mid * s)), "rx": n((edge - hole) / 2), "ry": n(half), "exponent": 7, "rotation": k.rotation("unit", (c, 0.0, s), Y)})
    k._both(id, "unit", "cream", COAT, "body", sections, (x, y, 0.0), None)


def ring(k, id, sw, mat, x, y, loop, r, step=15):
    """🍩 A collar or hoop: a hose led round the shaft (centre ahead and up, radius of the centre line, radius of the hose)."""
    sections = [{"at": k.point("unit", (x + loop * math.cos(math.radians(a)), y, loop * math.sin(math.radians(a)))), "rx": n(r), "ry": n(r), "rotation": k.rotation("unit", (math.cos(math.radians(a)), 0.0, math.sin(math.radians(a))), Y)} for a in range(0, 361, step)]
    k._both(id, "unit", sw, mat, "body", sections, (x, y, 0.0), None)


def paddles(k, tag, x, y, turns, inner, outer, r0, r1):
    for j, turn in enumerate(turns):
        id = "fan-%d-blade-%d" % (tag, j + 1)
        k.bar(id, "fan-%d" % tag, "sky", BLADE, (x + inner * math.cos(turn), y, inner * math.sin(turn)), (x + outer * math.cos(turn + 0.3), y, outer * math.sin(turn + 0.3)), r0, r1)
        inside(k, 0.07, id)


def spokes(k, tag, x, y, turns, inner, outer, r):
    for j, turn in enumerate(turns):
        id = "guard-%d-strut-%d" % (tag, j + 1)
        k.bar(id, "unit", "ink", WIRE, (x + inner * math.cos(turn), y, inner * math.sin(turn)), (x + outer * math.cos(turn), y, outer * math.sin(turn)), r)
        inside(k, 0.05, id)


def inside(k, lift, *ids):
    """🫥 What sits inside a collar is painted before it from the side and from the end, and after it from above."""
    for id in ids:
        k.near[id].update(e=-0.7, f=-0.7, p=lift)


def fins(k, side, z, low, high, r, feet, heads):
    """🪮 Fin ribs on one long face of the coil, each from its foot to its head ahead: hail has knocked some of them askew."""
    for j, (a, b) in enumerate(zip(feet, heads)):
        k.bar("fin-%s-%d" % (side, j + 1), "unit", "ink", FINS, (a, low, z), (b, high, z), r)


def flange(k, name, y, z, radius, back, face, sw="sunflower"):
    k.egg("flange-" + name, "unit", sw, FLANGE, "x", [(back, y, radius * 0.86, radius * 0.86), (back + 0.012, y, radius, radius), (face - 0.012, y, radius, radius), (face, y, radius * 0.86, radius * 0.86)], cz=z)


def lie(tag, r):
    """🪢 How far a sling part of radius r is moved along the up axis of its bone so that it lies on deck and yard (the bone runs 10 mm above them; up is +y on the rear bones, -y on the front ones)."""
    return (1 if tag.startswith("rear") else -1) * (r - 0.010)


def slings(k, r, rear, front):
    for tag, length in (("rear-r", rear), ("rear-l", rear), ("front-r", front), ("front-l", front)):
        k.own_rope("sling-%s-leg" % tag, "sling-" + tag, "grass", SLING, (0.030, lie(tag, r), 0.0), (length, lie(tag, r), 0.0), r)


LINK_UP = 1


def link(k, loop, r):
    k.own_bend("sling-link-ring", "sling-link", "sky", ZINC, [(0.050 + loop * math.cos(math.radians(a)), loop * math.sin(math.radians(a)), LINK_UP * (r - 0.010), r) for a in range(0, 361, 30)])


def character(k):
    k.pen = 0.12
    k.box("bearer-rear-timber", "bearer-rear", "shade", WOOD, 0.140, 0.050, 0.0, 0.055, 0.050, 0.550)
    k.box("bearer-front-timber", "bearer-front", "shade", WOOD, 2.360, 0.050, 0.0, 0.055, 0.050, 0.550)
    for tag, x, side in CORNERS:
        k.bar("leg-" + tag, "unit", "sky", ZINC, (x, 0.580, side * 0.490), (x, 0.170, side * 0.490), 0.055, 0.038)
        k.box("foot-" + tag, "unit", "cherry", ZINC, x, 0.122, side * 0.485, 0.075, 0.022, 0.064)
    for tag, x in (("rear", 0.140), ("front", 2.360)):
        k.bar("cross-strut-" + tag, "unit", "sky", ZINC, (x, 0.330, -0.450), (x, 0.330, 0.450), 0.022)
    k.box("coil", "unit", "shade", FINS, 1.250, 0.710, 0.0, 1.180, 0.110, 0.535)
    fins(k, "r", -0.538, 0.640, 0.785, 0.007, (0.150, 0.310, 0.470, 0.560, 0.780, 0.940, 1.100, 1.260, 1.420, 1.660, 1.690, 1.900, 2.060, 2.220, 2.350), (0.150, 0.310, 0.430, 0.660, 0.750, 0.940, 1.100, 1.260, 1.420, 1.560, 1.770, 1.860, 2.060, 2.220, 2.350))
    fins(k, "l", 0.538, 0.640, 0.785, 0.007, (0.150, 0.310, 0.470, 0.630, 0.790, 0.950, 1.110, 1.270, 1.430, 1.590, 1.750, 1.910, 2.070, 2.230, 2.350), (0.150, 0.310, 0.470, 0.630, 0.790, 0.950, 1.110, 1.270, 1.430, 1.590, 1.750, 1.910, 2.070, 2.230, 2.350))
    k.box("side-panel-r", "unit", "cream", COAT, 1.250, 0.945, -0.530, 1.190, 0.125, 0.020)
    k.box("side-panel-l", "unit", "cream", COAT, 1.250, 0.945, 0.530, 1.190, 0.125, 0.020)
    k.box("partition", "unit", "cream", COAT, 1.250, 0.940, 0.0, 0.015, 0.120, 0.510)
    k.box("end-plate-rear", "unit", "cream", COAT, 0.075, 0.945, 0.0, 0.020, 0.125, 0.510)
    k.box("end-plate-front", "unit", "cream", COAT, 2.430, 0.835, 0.0, 0.020, 0.235, 0.545)
    k.box("bend-cover", "unit", "cream", COAT, 0.036, 0.710, 0.0, 0.036, 0.100, 0.490)
    holed(k, "deck-1", 0.655, 0.605, 0.595, 0.550, 0.325, 1.085, 0.018, 8)
    holed(k, "deck-2", 1.845, 0.595, 0.605, 0.550, 0.325, 1.085, 0.018, 8)
    for (tag, x), turns in zip(FANS, ((0.20, 1.457, 2.713, 3.970, 5.227), (0.75, 2.007, 3.263, 4.520, 5.777))):
        k.bead("well-%d" % tag, "unit", "shade", FINS, (x, 0.822, 0.0), (0.300, 0.004, 0.300))
        inside(k, 0.320, "well-%d" % tag)
        ring(k, "collar-%d" % tag, "cream", COAT, x, 1.137, 0.333, 0.045)
        paddles(k, tag, x, 1.095, turns, 0.090, 0.215, 0.028, 0.050)
        k.bead("fan-%d-hub" % tag, "fan-%d" % tag, "sunflower", MOTOR, (x, 1.105, 0.0), (0.110, 0.055, 0.110))
        k.bead("motor-%d" % tag, "unit", "ink", MOTOR, (x, 1.165, 0.0), (0.062, 0.035, 0.062))
        inside(k, 0.070, "fan-%d-hub" % tag, "motor-%d" % tag)
        spokes(k, tag, x, 1.186, (0.785, 2.356, 3.927, 5.498), 0.050, 0.330, 0.007)
        ring(k, "guard-%d-hoop" % tag, "ink", WIRE, x, 1.186, 0.200, 0.007)
        inside(k, 0.050, "guard-%d-hoop" % tag)
    k.bar("header-inlet", "unit", "cherry", COPPER, (2.488, 0.770, -0.415), (2.488, 0.770, 0.415), 0.036)
    k.bar("header-outlet", "unit", "cherry", COPPER, (2.488, 0.655, -0.415), (2.488, 0.655, 0.415), 0.036)
    for name, y, z in (("inlet", 0.770, 0.290), ("outlet", 0.655, -0.290)):
        k.bar("stub-" + name, "unit", "cherry", COPPER, (2.500, y, z), (2.540, y, z), 0.034)
        flange(k, name, y, z, 0.094, 2.546, 2.590)
        for j, (up, left) in enumerate(((0.045, 0.045), (0.045, -0.045), (-0.045, -0.045), (-0.045, 0.045))):
            k.bead("flange-%s-bolt-%d" % (name, j + 1), "unit", "ink", BOLT, (2.590, y + up, z + left), (0.010, 0.015, 0.015))
    k.box("terminal-box", "unit", "shade", BOX, 2.495, 0.980, 0.0, 0.045, 0.095, 0.105)
    k.bead("switch", "unit", "cherry", BOX, (2.542, 0.990, 0.0), (0.014, 0.034, 0.034))
    k.bar("cable-tail", "unit", "ink", CABLE, (2.500, 0.880, 0.050), (2.535, 0.825, 0.075), 0.014, 0.010)
    k.box("exchange-tag", "unit", "grass", CARD, 2.531, 0.700, 0.420, 0.004, 0.050, 0.036)
    for tag, x, z in LUGS:
        k.egg("lug-" + tag, "unit", "sky", ZINC, "y", [(1.085, x, 0.048, 0.013), (1.120, x, 0.048, 0.014), (1.155, x, 0.040, 0.014), (1.180, x, 0.022, 0.012)], exponent=4, cz=z)
        k.own_bead("sling-%s-shackle" % tag, "sling-" + tag, "sunflower", ZINC, (0.0, lie(tag, 0.022), 0.0), (0.022, 0.022, 0.032))
    slings(k, 0.018, 1.715, 1.615)
    link(k, 0.048, 0.013)
    k.box("type-plate", "unit", "sunflower", FINS, 2.180, 0.960, -0.552, 0.090, 0.048, 0.004)
    k.bend("chalk-number", "unit", "sky", COAT, [(1.330, 0.890, -0.552, 0.019), (1.400, 1.015, -0.552, 0.019), (1.470, 0.890, -0.552, 0.019), (1.540, 1.010, -0.552, 0.019), (1.600, 0.905, -0.552, 0.019), (1.720, 0.920, -0.552, 0.019)])
    for j, (x, low, r) in enumerate(((0.420, 0.920, 0.013), (0.500, 0.985, 0.010), (1.900, 0.945, 0.012))):
        k.bar("dust-run-%d" % (j + 1), "unit", "shade", COAT, (x, 1.040, -0.551), (x, low, -0.551), r, r * 0.6)
    return (
        text("The character: a long cream soap bar on four sky-blue stilts with rusty cherry feet, standing high over two cocoa timbers. A cocoa strip of coil runs along its foot, ribbed by black fins that hail has knocked askew; two fat cream doughnuts on the deck frame open wells with a sky-blue five-paddle fan and a sunflower hub under a black grille. At one end only two cherry pipes with two big sunflower flanges, a cocoa terminal box and a green tag; four grass-green slings lie along the deck edges.", "Die Figur: ein langes cremeweißes Seifenstück auf vier himmelblauen Stelzen mit rostig kirschroten Füßen, hoch über zwei kakaobraunen Hölzern. Unten läuft ein kakaobrauner Registerstreifen entlang, gerippt von schwarzen Lamellen, die der Hagel schief geschlagen hat; zwei dicke cremeweiße Ringe auf dem Deck rahmen offene Mulden mit himmelblauem Fünf-Paddel-Ventilator und gelber Nabe unter schwarzem Gitter. Nur an einem Ende zwei kirschrote Rohre mit zwei großen gelben Flanschen, ein kakaobrauner Klemmenkasten und ein grünes Etikett; vier grasgrüne Schlingen liegen entlang der Deckkanten."),
        text("Collars are doughnuts of a 90 mm hose instead of 15 mm sheet rings, casing sheets 40 mm instead of 2 mm, legs tapered hoses of 110 to 76 mm, feet 44 mm high, headers 72 mm instead of 54 mm, flanges 188 mm instead of 165 mm, bolt heads 30 mm, paddles sausages of 56 to 100 mm, grille wires 14 mm instead of 4 to 10 mm, slings 36 mm instead of 20 mm.", "Die Kragen sind Ringe aus 90-mm-Schlauch statt 15-mm-Blechringe, Gehäusebleche 40 mm statt 2 mm, Beine konische Schläuche von 110 auf 76 mm, Füße 44 mm hoch, Sammler 72 mm statt 54 mm, Flansche 188 mm statt 165 mm, Schraubenköpfe 30 mm, Paddel Würste von 56 bis 100 mm, Gitterdrähte 14 mm statt 4 bis 10 mm, Schlingen 36 mm statt 20 mm."),
        text("The casing is hollow: walls, partition and a deck with two real round holes over the coil. Fifteen black ribs a side stand for the fins, four struts and one hoop for each grille. Traces of use: ribs knocked askew on the right side, rusty feet, dust runs under the deck edge, a sky-blue chalk scribble, the blank type plate, blanked flanges, the cut cable and the green tag.", "Das Gehäuse ist hohl: Wände, Trennwand und ein Deck mit zwei echten runden Öffnungen über dem Register. Fünfzehn schwarze Rippen je Seite stehen für die Lamellen, vier Streben und ein Ring für jedes Gitter. Gebrauchsspuren: schief geschlagene Rippen rechts, rostige Füße, Staubläufer unter der Deckkante, ein himmelblaues Kreidegekritzel, das leere Typenschild, blindgeflanschte Stutzen, das abgeschnittene Kabel und das grüne Etikett."),
        text("Tube ends at the headers, three of four guard hoops, shackle bows (a sunflower knob stands for each), the label ghost and the dust arcs round the collars.", "Rohrenden an den Sammlern, drei von vier Gitterringen, Schäkelbügel (je ein gelber Knopf steht dafür), der Etikettschatten und die Staubbögen um die Kragen."),
    )


def toy(k):
    k.pen = 0.08
    k.box("bearer-rear-timber", "bearer-rear", "shade", WOOD, 0.140, 0.050, 0.0, 0.060, 0.050, 0.550)
    k.box("bearer-front-timber", "bearer-front", "shade", WOOD, 2.360, 0.050, 0.0, 0.060, 0.050, 0.550)
    for tag, x, side in CORNERS:
        k.bar("leg-" + tag, "unit", "sky", ZINC, (x, 0.570, side * 0.485), (x, 0.190, side * 0.485), 0.060, 0.045)
        k.box("foot-" + tag, "unit", "cherry", ZINC, x, 0.130, side * 0.480, 0.082, 0.030, 0.068)
    for tag, x in (("rear", 0.140), ("front", 2.360)):
        k.bar("cross-strut-" + tag, "unit", "sky", ZINC, (x, 0.340, -0.440), (x, 0.340, 0.440), 0.027)
    k.box("coil", "unit", "shade", FINS, 1.250, 0.710, 0.0, 1.180, 0.110, 0.530)
    fins(k, "r", -0.534, 0.645, 0.780, 0.011, (0.190, 0.460, 0.620, 1.000, 1.270, 1.660, 1.810, 2.080, 2.310), (0.190, 0.400, 0.760, 0.950, 1.270, 1.520, 1.890, 2.080, 2.310))
    fins(k, "l", 0.534, 0.645, 0.780, 0.011, (0.190, 0.455, 0.720, 0.985, 1.250, 1.515, 1.780, 2.045, 2.310), (0.190, 0.455, 0.720, 0.985, 1.250, 1.515, 1.780, 2.045, 2.310))
    k.box("side-panel-r", "unit", "cream", COAT, 1.250, 0.945, -0.522, 1.190, 0.125, 0.028)
    k.box("side-panel-l", "unit", "cream", COAT, 1.250, 0.945, 0.522, 1.190, 0.125, 0.028)
    k.box("partition", "unit", "cream", COAT, 1.250, 0.935, 0.0, 0.022, 0.115, 0.495)
    k.box("end-plate-rear", "unit", "cream", COAT, 0.085, 0.945, 0.0, 0.028, 0.125, 0.495)
    k.box("end-plate-front", "unit", "cream", COAT, 2.422, 0.835, 0.0, 0.028, 0.235, 0.545)
    k.box("bend-cover", "unit", "cream", COAT, 0.038, 0.710, 0.0, 0.038, 0.100, 0.480)
    holed(k, "deck-1", 0.655, 0.605, 0.595, 0.550, 0.325, 1.080, 0.024, 12)
    holed(k, "deck-2", 1.845, 0.595, 0.605, 0.550, 0.325, 1.080, 0.024, 12)
    for (tag, x), turns in zip(FANS, ((0.20, 1.771, 3.342, 4.912), (0.90, 2.471, 4.042, 5.612))):
        k.bead("well-%d" % tag, "unit", "shade", FINS, (x, 0.822, 0.0), (0.300, 0.004, 0.300))
        inside(k, 0.320, "well-%d" % tag)
        ring(k, "collar-%d" % tag, "cream", COAT, x, 1.137, 0.328, 0.048, 20)
        paddles(k, tag, x, 1.095, turns, 0.095, 0.205, 0.032, 0.056)
        k.bead("fan-%d-hub" % tag, "fan-%d" % tag, "sunflower", MOTOR, (x, 1.105, 0.0), (0.118, 0.058, 0.118))
        k.bead("motor-%d" % tag, "unit", "ink", MOTOR, (x, 1.162, 0.0), (0.066, 0.038, 0.066))
        inside(k, 0.070, "fan-%d-hub" % tag, "motor-%d" % tag)
        spokes(k, tag, x, 1.186, (0.785, 2.356, 3.927, 5.498), 0.050, 0.325, 0.010)
    k.bar("header-inlet", "unit", "cherry", COPPER, (2.490, 0.775, -0.405), (2.490, 0.775, 0.405), 0.040)
    k.bar("header-outlet", "unit", "cherry", COPPER, (2.490, 0.650, -0.405), (2.490, 0.650, 0.405), 0.040)
    for name, y, z in (("inlet", 0.775, 0.280), ("outlet", 0.650, -0.280)):
        flange(k, name, y, z, 0.100, 2.520, 2.594)
        for j, (up, left) in enumerate(((0.045, 0.0), (-0.030, -0.042), (-0.030, 0.042))):
            k.bead("flange-%s-bolt-%d" % (name, j + 1), "unit", "ink", BOLT, (2.592, y + up, z + left), (0.010, 0.020, 0.020))
    k.box("terminal-box", "unit", "shade", BOX, 2.497, 0.985, 0.0, 0.050, 0.095, 0.115)
    k.bead("switch", "unit", "cherry", BOX, (2.549, 0.990, 0.0), (0.014, 0.045, 0.045))
    k.bar("cable-tail", "unit", "ink", CABLE, (2.505, 0.885, 0.050), (2.545, 0.835, 0.080), 0.020, 0.016)
    k.box("exchange-tag", "unit", "grass", CARD, 2.535, 0.700, 0.425, 0.005, 0.060, 0.045)
    for tag, x, z in LUGS:
        k.egg("lug-" + tag, "unit", "sky", ZINC, "y", [(1.085, x, 0.055, 0.020), (1.120, x, 0.055, 0.021), (1.155, x, 0.045, 0.021), (1.182, x, 0.026, 0.018)], exponent=4, cz=z)
    slings(k, 0.026, 1.715, 1.612)
    link(k, 0.050, 0.017)
    k.box("type-plate", "unit", "sunflower", FINS, 2.160, 0.955, -0.553, 0.110, 0.058, 0.005)
    k.bend("chalk-number", "unit", "sky", COAT, [(1.320, 0.890, -0.550, 0.028), (1.420, 1.010, -0.550, 0.028), (1.520, 0.890, -0.550, 0.028), (1.620, 1.010, -0.550, 0.028), (1.720, 0.900, -0.550, 0.028)])
    k.bar("dust-run-1", "unit", "shade", COAT, (0.440, 1.030, -0.552), (0.440, 0.920, -0.552), 0.019, 0.013)
    return (
        text("The toy: a cream soap bar on four blue stilts with cherry feet, a brown strip with nine black ribs, two doughnuts with a blue four-paddle fan in an open well, two cherry pipes with yellow flanges at one end, green slings on the deck.", "Das Spielzeug: ein cremeweißes Seifenstück auf vier blauen Stelzen mit kirschroten Füßen, ein brauner Streifen mit neun schwarzen Rippen, zwei Ringe mit blauem Vier-Paddel-Ventilator in offener Mulde, an einem Ende zwei kirschrote Rohre mit gelben Flanschen, grüne Schlingen auf dem Deck."),
        text("Casing walls 56 mm, deck 48 mm, legs 120 to 90 mm, feet 60 mm high, headers 80 mm, flanges 200 mm and 74 mm thick, paddles 64 to 112 mm, ribs 22 mm, grille wires 20 mm, slings 52 mm, lugs 42 mm thick.", "Gehäusewände 56 mm, Deck 48 mm, Beine 120 auf 90 mm, Füße 60 mm hoch, Sammler 80 mm, Flansche 200 mm und 74 mm dick, Paddel 64 bis 112 mm, Rippen 22 mm, Gitterdrähte 20 mm, Schlingen 52 mm, Ösen 42 mm dick."),
        text("Hollow casing with two round holes in the deck. Nine ribs a side for fifteen, four paddles for five, four struts without a hoop, three bolts for four, the flanges sit straight on the headers. Traces: askew ribs, rusty feet, one dust run, the chalk scribble, the type plate, the cut cable, the green tag.", "Hohles Gehäuse mit zwei runden Öffnungen im Deck. Neun Rippen je Seite für fünfzehn, vier Paddel für fünf, vier Streben ohne Ring, drei Schrauben für vier, die Flansche sitzen direkt auf den Sammlern. Spuren: schiefe Rippen, rostige Füße, ein Staubläufer, das Kreidegekritzel, das Typenschild, das abgeschnittene Kabel, das grüne Etikett."),
        text("Pipe stubs, guard hoops, shackle knobs, two dust runs, everything the character omits.", "Rohrstutzen, Gitterringe, Schäkelknöpfe, zwei Staubläufer, alles, was schon die Figur weglässt."),
    )


def pictogram(k):
    k.pen = 0.05
    k.box("bearer-rear-timber", "bearer-rear", "shade", WOOD, 0.140, 0.050, 0.0, 0.070, 0.050, 0.550)
    k.box("bearer-front-timber", "bearer-front", "shade", WOOD, 2.360, 0.050, 0.0, 0.070, 0.050, 0.550)
    for tag, x, side in CORNERS:
        k.bar("leg-" + tag, "unit", "sky", ZINC, (x, 0.560, side * 0.478), (x, 0.220, side * 0.478), 0.066, 0.054)
        k.box("foot-" + tag, "unit", "cherry", ZINC, x, 0.140, side * 0.470, 0.095, 0.040, 0.078)
    k.box("coil", "unit", "shade", FINS, 1.250, 0.700, 0.0, 1.180, 0.120, 0.525)
    fins(k, "r", -0.530, 0.645, 0.780, 0.018, (0.260, 0.640, 1.200, 1.760, 2.240), (0.260, 0.820, 1.200, 1.600, 2.240))
    fins(k, "l", 0.530, 0.645, 0.780, 0.018, (0.260, 0.755, 1.250, 1.745, 2.240), (0.260, 0.755, 1.250, 1.745, 2.240))
    k.box("side-panel-r", "unit", "cream", COAT, 1.250, 0.950, -0.510, 1.190, 0.130, 0.040)
    k.box("side-panel-l", "unit", "cream", COAT, 1.250, 0.950, 0.510, 1.190, 0.130, 0.040)
    k.box("end-plate-rear", "unit", "cream", COAT, 0.100, 0.950, 0.0, 0.040, 0.130, 0.475)
    k.box("end-plate-front", "unit", "cream", COAT, 2.410, 0.840, 0.0, 0.040, 0.240, 0.545)
    k.box("bend-cover", "unit", "cream", COAT, 0.040, 0.700, 0.0, 0.040, 0.100, 0.460)
    holed(k, "deck-1", 0.655, 0.605, 0.595, 0.550, 0.315, 1.070, 0.034, 15)
    holed(k, "deck-2", 1.845, 0.595, 0.605, 0.550, 0.315, 1.070, 0.034, 15)
    for (tag, x), turns in zip(FANS, ((-0.20, 1.894, 3.989), (0.847, 2.941, 5.036))):
        k.bead("well-%d" % tag, "unit", "shade", FINS, (x, 0.822, 0.0), (0.290, 0.004, 0.290))
        inside(k, 0.320, "well-%d" % tag)
        ring(k, "collar-%d" % tag, "cream", COAT, x, 1.138, 0.320, 0.054, 24)
        paddles(k, tag, x, 1.095, turns, 0.100, 0.190, 0.042, 0.066)
        k.bead("fan-%d-hub" % tag, "fan-%d" % tag, "sunflower", MOTOR, (x, 1.110, 0.0), (0.120, 0.064, 0.120))
        inside(k, 0.070, "fan-%d-hub" % tag)
        k.bar("guard-%d-bar" % tag, "unit", "ink", WIRE, (x, 1.184, -0.320), (x, 1.184, 0.320), 0.016)
        inside(k, 0.050, "guard-%d-bar" % tag)
    k.bar("header-inlet", "unit", "cherry", COPPER, (2.496, 0.785, -0.390), (2.496, 0.785, 0.390), 0.050)
    k.bar("header-outlet", "unit", "cherry", COPPER, (2.496, 0.645, -0.390), (2.496, 0.645, 0.390), 0.050)
    flange(k, "inlet", 0.785, 0.265, 0.115, 2.500, 2.600)
    flange(k, "outlet", 0.645, -0.265, 0.115, 2.500, 2.600)
    k.box("terminal-box", "unit", "shade", BOX, 2.500, 0.985, 0.0, 0.058, 0.092, 0.135)
    k.bead("switch", "unit", "cherry", BOX, (2.560, 0.988, 0.0), (0.016, 0.058, 0.058))
    for tag, x, z in LUGS:
        k.egg("lug-" + tag, "unit", "sky", ZINC, "y", [(1.080, x, 0.068, 0.032), (1.120, x, 0.068, 0.034), (1.155, x, 0.056, 0.034), (1.185, x, 0.034, 0.030)], exponent=4, cz=z)
    slings(k, 0.034, 1.710, 1.608)
    link(k, 0.052, 0.024)
    k.box("type-plate", "unit", "sunflower", FINS, 2.120, 0.955, -0.553, 0.140, 0.066, 0.006)
    return (
        text("The pictogram: a cream bar on four blue stilts with cherry feet, a brown strip with five black strokes, two doughnuts with a blue three-paddle fan, two cherry rolls with a yellow dot each at one end, green ropes along the deck.", "Das Piktogramm: ein cremeweißer Balken auf vier blauen Stelzen mit kirschroten Füßen, ein brauner Streifen mit fünf schwarzen Strichen, zwei Ringe mit blauem Drei-Paddel-Ventilator, an einem Ende zwei kirschrote Rollen mit je einem gelben Punkt, grüne Seile entlang des Decks."),
        text("Casing walls 80 mm, deck 68 mm, legs 132 to 108 mm, feet 80 mm high, headers 100 mm, flanges 230 mm, paddles 84 to 132 mm, ribs 36 mm, guard bar 32 mm, slings 68 mm, lugs 68 mm thick.", "Gehäusewände 80 mm, Deck 68 mm, Beine 132 auf 108 mm, Füße 80 mm hoch, Sammler 100 mm, Flansche 230 mm, Paddel 84 bis 132 mm, Rippen 36 mm, Gitterstab 32 mm, Schlingen 68 mm, Ösen 68 mm dick."),
        text("The casing stays hollow under a deck with two round holes. Five ribs a side, three paddles, one bar per grille, flanges without bolts. Traces: two askew ribs, the rusty feet, the blank type plate.", "Das Gehäuse bleibt hohl unter einem Deck mit zwei runden Öffnungen. Fünf Rippen je Seite, drei Paddel, ein Stab je Gitter, Flansche ohne Schrauben. Spuren: zwei schiefe Rippen, die rostigen Füße, das leere Typenschild."),
        text("Cross struts, partition, motors, bolts, cable, tag, chalk, dust, everything the toy omits.", "Querstreben, Trennwand, Motoren, Schrauben, Kabel, Etikett, Kreide, Staub, alles, was schon das Spielzeug weglässt."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("bearer-rear-timber", "bearer-rear", "shade", WOOD, 0.140, 0.055, 0.0, 0.090, 0.055, 0.550)
    k.box("bearer-front-timber", "bearer-front", "shade", WOOD, 2.360, 0.055, 0.0, 0.090, 0.055, 0.550)
    for tag, x, side in CORNERS:
        k.bar("leg-" + tag, "unit", "sky", ZINC, (x, 0.560, side * 0.465), (x, 0.185, side * 0.465), 0.080, 0.080)
    k.box("coil", "unit", "shade", FINS, 1.230, 0.690, 0.0, 1.200, 0.110, 0.535)
    k.box("casing", "unit", "cream", COAT, 1.220, 0.945, 0.0, 1.220, 0.155, 0.550)
    for tag, x in FANS:
        ring(k, "collar-%d" % tag, "cream", COAT, x, 1.135, 0.300, 0.065, 30)
        k.bead("fan-%d-wheel" % tag, "fan-%d" % tag, "sky", BLADE, (x, 1.125, 0.0), (0.245, 0.055, 0.245))
        inside(k, 0.070, "fan-%d-wheel" % tag)
    k.bar("manifold", "unit", "cherry", COPPER, (2.500, 0.700, -0.360), (2.500, 0.700, 0.360), 0.090)
    k.bead("flange-inlet", "unit", "sunflower", FLANGE, (2.555, 0.720, 0.250), (0.050, 0.140, 0.140))
    k.bead("flange-outlet", "unit", "sunflower", FLANGE, (2.555, 0.690, -0.250), (0.050, 0.140, 0.140))
    slings(k, 0.047, 1.690, 1.590)
    k.own_bead("sling-link-ring", "sling-link", "sky", ZINC, (0.045, 0.0, LINK_UP * 0.035), (0.085, 0.085, 0.045))
    k.near["sling-link-ring"].update(p=0.100)
    k.near["flange-outlet"].update(p=0.050)
    return (
        text("The confetti: a cream bar with a brown sole on four blue stilts, two rings with a blue dot on top, one cherry roll with two yellow dots at one end, two green strokes along the deck.", "Das Konfetti: ein cremeweißer Balken mit brauner Sohle auf vier blauen Stelzen, obenauf zwei Ringe mit blauem Punkt, an einem Ende eine kirschrote Rolle mit zwei gelben Punkten, zwei grüne Striche entlang des Decks."),
        text("Legs 160 mm, bearers 180 mm wide, collars a 130 mm hose, each fan one disc of 490 mm, manifold 180 mm, flanges 280 mm, slings 94 mm, the master link a disc of 170 mm.", "Beine 160 mm, Kanthölzer 180 mm breit, Kragen ein 130-mm-Schlauch, jeder Ventilator eine Scheibe von 490 mm, Sammler 180 mm, Flansche 280 mm, Schlingen 94 mm, das Aufhängeglied eine Scheibe von 170 mm."),
        text("Casing and deck are one closed block over the coil; both headers are one roll. The two blanked flanges are the one trace that survives.", "Gehäuse und Deck sind ein geschlossener Block über dem Register; beide Sammler sind eine Rolle. Die zwei blindgeflanschten Stutzen sind die eine Spur, die bleibt."),
        text("Fan wells, paddles, hubs, grilles, fin ribs, feet, bend cover, terminal box, lugs, type plate, everything the pictogram omits.", "Ventilatormulden, Paddel, Naben, Gitter, Lamellenrippen, Füße, Bogenabdeckung, Klemmenkasten, Ösen, Typenschild, alles, was schon das Piktogramm weglässt."),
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
