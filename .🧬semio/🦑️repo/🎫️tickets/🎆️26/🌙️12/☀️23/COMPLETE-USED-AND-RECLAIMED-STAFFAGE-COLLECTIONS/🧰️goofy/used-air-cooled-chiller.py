"""❄️ Goofy used air-cooled chiller: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-air-cooled-chiller.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-air-cooled-chiller.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import RIM, X, Z, n
from objects_board import Board, text

SLUG = "🧱️components/used-air-cooled-chiller"
WOOD, ZINC, COAT, FINS, WIRE, PAINT, COPPER, FOAM, PIPE, CAP, CABLE = "bearer-softwood", "galvanised-steel", "powder-coat-faded", "aluminium-fins", "coated-wire", "painted-steel", "copper-oxidised", "elastomer-foam", "steel-pipe", "pe-cap", "rubber-cable"
FRONT, REAR = ("front", 0.5), ("rear", -0.5)


def lean(k, id, sw, mat, x, rx, low, high, rz, disc=False):
    """📐 A slab that leans sideways: flat sections from `low` (up, left) to `high`, a soap bar, or a round flat mark with `disc`."""
    q = k.rotation("unit", X, Z)
    steps = [((t + 1) / 2, math.sqrt(1 - t * t)) for t in RIM] if disc else [(0.0, 0.97), (0.16, 1.0), (0.84, 1.0), (1.0, 0.97)]
    sections = [{"at": k.point("unit", (x, low[0] + (high[0] - low[0]) * t, low[1] + (high[1] - low[1]) * t)), "rx": n(rx * s), "ry": n(rz if disc else rz * s), **({} if disc else {"exponent": 7}), "rotation": q} for t, s in steps]
    k._both(id, "unit", sw, mat, "body", sections, (x, (low[0] + high[0]) / 2, (low[1] + high[1]) / 2), None)


def wires(k, side, sign, heights, half, r, low, high):
    """🧵 Guard wires along one coil face that runs from `low` to `high` (up, left of the right face)."""
    for j, y in enumerate(heights):
        z = sign * (low[1] + (high[1] - low[1]) * (y - low[0]) / (high[0] - low[0]) - r - 0.001)
        k.bar("guard-wire-%s-%d" % (side, j + 1), "unit", "ink", WIRE, (-half, y, z), (half, y, z), r)
        k.near["guard-wire-%s-%d" % (side, j + 1)].update(e=0.4)


def ring(k, id, sw, mat, x, y, loop, r):
    """🍩 A cowl or hoop: a hose bent to a lying circle (centre ahead and up, radius of the centre line, radius of the hose)."""
    k.bend(id, "unit", sw, mat, [(x + loop * math.cos(math.radians(a)), y, loop * math.sin(math.radians(a)), r) for a in range(-15, 376, 15)], sagittal=False)


def paddles(k, tag, x, y, turns, inner, outer, r0, r1):
    for j, turn in enumerate(turns):
        id = "fan-%s-blade-%d" % (tag, j + 1)
        k.bar(id, "fan-" + tag, "cherry", PAINT, (x + inner * math.cos(turn), y, inner * math.sin(turn)), (x + outer * math.cos(turn + 0.3), y, outer * math.sin(turn + 0.3)), r0, r1)
        tuck(k, id)


def spokes(k, tag, x, y, turns, inner, outer, r):
    for j, turn in enumerate(turns):
        id = "guard-%s-spoke-%d" % (tag, j + 1)
        k.bar(id, "unit", "ink", WIRE, (x + inner * math.cos(turn), y, inner * math.sin(turn)), (x + outer * math.cos(turn), y, outer * math.sin(turn)), r)
        tuck(k, id)


def tuck(k, *ids):
    """🫥 What sits inside a cowl is painted before the cowl from the side and from the end."""
    for id in ids:
        k.near[id].update(e=-0.7, f=-0.7)


def order(k, isolators):
    """🪜 Front view as the realistic list ends: panel, front bearer, isolators."""
    k.near["service-panel"].update(f=1.2)
    k.near["bearer-front"].update(f=0.75)
    for id in isolators:
        k.near[id].update(f=0.65)


def character(k):
    k.pen = 0.12
    k.box("bearer-rear", "bearers", "sunflower", WOOD, -0.600, 0.070, 0.0, 0.070, 0.070, 0.600)
    k.box("bearer-front", "bearers", "sunflower", WOOD, 0.600, 0.070, 0.0, 0.070, 0.070, 0.600)
    k.own("service-panel", "service-panel", "cream", COAT, [(0.000, 0.025, 0.024, 0.446), (0.050, 0.025, 0.025, 0.460), (0.570, 0.025, 0.025, 0.460), (0.620, 0.025, 0.024, 0.446)], exponent=7)
    for tag, x, z in (("rear-right", -0.850, -0.470), ("front-right", 0.850, -0.470), ("rear-left", -0.850, 0.470), ("front-left", 0.850, 0.470)):
        k.bead("isolator-" + tag, "isolators", "cherry", PAINT, (x, 0.075, z), (0.060, 0.050, 0.050))
    k.box("rail-right", "unit", "sky", ZINC, 0.0, 0.210, -0.470, 1.000, 0.070, 0.030)
    k.box("rail-left", "unit", "sky", ZINC, 0.0, 0.210, 0.470, 1.000, 0.070, 0.030)
    k.box("cross-rail-rear", "unit", "sky", ZINC, -0.970, 0.210, 0.0, 0.030, 0.070, 0.440)
    k.box("cross-rail-front", "unit", "sky", ZINC, 0.970, 0.210, 0.0, 0.030, 0.070, 0.440)
    for tag, x, z in (("rear-right", -0.750, -0.503), ("front-right", 0.750, -0.503), ("rear-left", -0.750, 0.503), ("front-left", 0.750, 0.503)):
        k.bead("lifting-hole-" + tag, "unit", "ink", ZINC, (x, 0.210, z), (0.036, 0.036, 0.004))
    k.box("casing", "unit", "cream", COAT, -0.300, 0.610, 0.0, 0.700, 0.330, 0.500)
    k.box("bay-back", "unit", "shade", FINS, 0.404, 0.610, 0.0, 0.004, 0.280, 0.450)
    k.box("bay-floor", "unit", "sky", ZINC, 0.700, 0.305, 0.0, 0.300, 0.025, 0.500)
    k.box("bay-roof", "unit", "cream", COAT, 0.700, 0.915, 0.0, 0.300, 0.025, 0.500)
    k.box("bay-wall-right", "unit", "cream", COAT, 0.700, 0.610, -0.475, 0.300, 0.280, 0.025)
    k.box("bay-wall-left", "unit", "cream", COAT, 0.700, 0.610, 0.475, 0.300, 0.280, 0.025)
    k.box("evaporator", "unit", "ink", FOAM, 0.715, 0.600, 0.290, 0.095, 0.270, 0.130)
    for j, z in ((1, -0.300), (2, -0.020)):
        k.egg("compressor-%d" % j, "unit", "ink", PAINT, "y", [(0.330, 0.720, 0.095, 0.095), (0.370, 0.720, 0.125, 0.125), (0.740, 0.720, 0.125, 0.125), (0.830, 0.720, 0.100, 0.100), (0.875, 0.720, 0.045, 0.045)], cz=z)
        k.box("terminal-box-%d" % j, "unit", "sunflower", PAINT, 0.865, 0.560, z, 0.035, 0.050, 0.050)
    k.bar("suction-header", "unit", "cherry", COPPER, (0.870, 0.760, -0.300), (0.870, 0.760, -0.020), 0.024)
    lean(k, "coil-right", "shade", FINS, 0.0, 0.920, (0.940, -0.1575), (1.670, -0.4375), 0.0525)
    lean(k, "coil-left", "shade", FINS, 0.0, 0.920, (0.940, 0.1575), (1.670, 0.4375), 0.0525)
    wires(k, "right", 1, (1.030, 1.1225, 1.215, 1.3075, 1.400, 1.4925, 1.585), 0.900, 0.008, (0.940, -0.210), (1.670, -0.490))
    wires(k, "left", -1, (1.030, 1.1225, 1.215, 1.3075, 1.400, 1.4925, 1.585), 0.900, 0.008, (0.940, -0.210), (1.670, -0.490))
    lean(k, "dented-fins", "ink", FINS, 0.400, 0.150, (1.180, -0.306), (1.400, -0.390), 0.004, disc=True)
    k.near["dented-fins"].update(e=0.3)
    for tag, x in (("rear", -0.950), ("front", 0.950)):
        k.egg("end-panel-" + tag, "unit", "cream", COAT, "y", [(0.940, x, 0.029, 0.222), (1.060, x, 0.030, 0.276), (1.550, x, 0.030, 0.464), (1.670, x, 0.029, 0.494)], exponent=7)
    k.box("fan-deck", "unit", "cream", COAT, 0.0, 1.695, 0.0, 1.000, 0.025, 0.500)
    for (tag, x), turns in ((FRONT, (0.20, 1.457, 2.713, 3.970, 5.227)), (REAR, (0.75, 2.007, 3.263, 4.520, 5.777))):
        k.bead("fan-well-" + tag, "unit", "shade", FINS, (x, 1.722, 0.0), (0.290, 0.004, 0.290))
        k.bead("fan-%s-hub" % tag, "fan-" + tag, "sunflower", PAINT, (x, 1.765, 0.0), (0.100, 0.030, 0.100))
        paddles(k, tag, x, 1.772, turns, 0.090, 0.195, 0.030, 0.056)
        k.bead("motor-" + tag, "unit", "ink", PAINT, (x, 1.800, 0.0), (0.052, 0.030, 0.052))
        spokes(k, tag, x, 1.831, (0.0, 1.047, 2.094, 3.142, 4.189, 5.236), 0.045, 0.340, 0.007)
        ring(k, "guard-%s-hoop" % tag, "ink", WIRE, x, 1.831, 0.200, 0.007)
        ring(k, "cowl-" + tag, "cream", COAT, x, 1.780, 0.345, 0.060)
        tuck(k, "fan-well-" + tag, "fan-%s-hub" % tag, "motor-" + tag, "guard-%s-hoop" % tag)
    k.bar("stub-supply", "unit", "shade", PIPE, (-1.000, 0.450, 0.300), (-1.055, 0.450, 0.300), 0.034)
    k.bar("stub-return", "unit", "shade", PIPE, (-1.000, 0.750, 0.300), (-1.055, 0.750, 0.300), 0.034)
    k.bead("cap-supply", "unit", "sky", CAP, (-1.074, 0.450, 0.300), (0.024, 0.050, 0.050))
    k.bead("cap-return", "unit", "cherry", CAP, (-1.074, 0.750, 0.300), (0.024, 0.050, 0.050))
    k.bar("cut-cable", "unit", "ink", CABLE, (-1.000, 0.600, -0.300), (-1.078, 0.560, -0.300), 0.020, 0.013)
    k.box("type-plate", "unit", "sky", FINS, -0.220, 0.750, -0.503, 0.090, 0.060, 0.004)
    k.bead("faded-paint", "unit", "shade", COAT, (-0.480, 0.400, -0.503), (0.300, 0.036, 0.004))
    order(k, ["isolator-" + tag for tag in ("rear-right", "front-right", "rear-left", "front-left")])
    return (
        text("The character: a cream machine in three storeys on two sunflower timbers: a soap-bar casing on sky-blue rails with black lifting holes, a cocoa V of coils ribbed by black guard wires between cream funnel ends, and a cream deck carrying two fat doughnut cowls with a cherry five-paddle fan and a sunflower hub under a spider of wires in each. The service end is an open cupboard with two black round-shouldered compressors tied by a cherry copper pipe beside a tall black box; its door lies on the floor between the timbers.", "Die Figur: eine cremeweiße Maschine in drei Geschossen auf zwei sonnengelben Kanthölzern: ein Seifenstück-Gehäuse auf himmelblauen Schienen mit schwarzen Hebelöchern, ein kakaobraunes V aus Registern, gerippt von schwarzen Schutzdrähten zwischen cremeweißen Trichterenden, und ein cremeweißes Deck mit zwei dicken Krapfen-Hauben, in jeder ein kirschroter Ventilator mit fünf Paddeln und sonnengelber Nabe unter einer Drahtspinne. Das Bedienende ist ein offener Schrank mit zwei schwarzen, rundschultrigen Verdichtern, verbunden durch ein kirschrotes Kupferrohr, neben einem hohen schwarzen Kasten; seine Tür liegt zwischen den Hölzern am Boden."),
        text("Cowls are doughnuts of a 120 mm hose instead of 30 mm sheet rings, fan hubs 200 mm instead of 140 mm, paddles sausages of 60 to 112 mm standing above the deck instead of in it, guard wires 14 to 16 mm instead of 4 mm with six spokes for eight and one hoop for three, deck 50 mm instead of 40 mm, bay walls 50 mm instead of 20 mm, panel 50 mm instead of 25 mm, isolators one cherry ball of 120 mm each, lifting holes 72 mm instead of 50 mm, caps 100 mm on stubs of 68 mm, compressors 250 mm instead of 240 mm.", "Hauben sind Krapfen aus einem 120-mm-Schlauch statt 30-mm-Blechringen, Ventilatornaben 200 mm statt 140 mm, Paddel Würste von 60 bis 112 mm über dem Deck statt darin, Schutzdrähte 14 bis 16 mm statt 4 mm mit sechs Speichen für acht und einem Ring für drei, Deck 50 mm statt 40 mm, Schrankwände 50 mm statt 20 mm, Paneel 50 mm statt 25 mm, Schwingungsdämpfer je eine kirschrote Kugel von 120 mm, Hebelöcher 72 mm statt 50 mm, Kappen 100 mm auf Stutzen von 68 mm, Verdichter 250 mm statt 240 mm."),
        text("The bay is hollow: floor, roof, two walls and a cocoa back as the shadowed inside. Each coil is one leaning cocoa slab with seven wires on its face, the V between them is empty under the deck. Lifting holes are black discs on the rails. Traces of use: the missing panel and the open bay, the panel on the floor, a sky-blue and a cherry cap on the two stubs, the drooping cut cable, the dented fins as a black patch on the right coil, a cocoa streak of faded paint low on the casing, the blank sky-blue type plate.", "Der Schrank ist hohl: Boden, Dach, zwei Wände und eine kakaobraune Rückwand als verschattetes Inneres. Jedes Register ist eine geneigte kakaobraune Platte mit sieben Drähten auf der Fläche, das V dazwischen ist unter dem Deck leer. Hebelöcher sind schwarze Scheiben auf den Schienen. Gebrauchsspuren: das fehlende Paneel und der offene Schrank, das Paneel am Boden, eine himmelblaue und eine kirschrote Kappe auf den zwei Stutzen, das hängende abgeschnittene Kabel, die verbeulten Lamellen als schwarzer Fleck auf dem rechten Register, ein kakaobrauner Streifen verblasster Farbe unten am Gehäuse, das leere himmelblaue Typenschild."),
        text("Fins of the coils, plates, studs and caps of the isolators, compressor feet, evaporator bracket, bay posts, two of three guard hoops and two of eight spokes, the holes of the deck.", "Lamellen der Register, Platten, Bolzen und Kappen der Schwingungsdämpfer, Verdichterfüße, Verdampferkonsole, Schrankpfosten, zwei von drei Schutzringen und zwei von acht Speichen, die Öffnungen im Deck."),
    )


def toy(k):
    k.pen = 0.08
    k.box("bearer-rear", "bearers", "sunflower", WOOD, -0.600, 0.070, 0.0, 0.075, 0.070, 0.600)
    k.box("bearer-front", "bearers", "sunflower", WOOD, 0.600, 0.070, 0.0, 0.075, 0.070, 0.600)
    k.own("service-panel", "service-panel", "cream", COAT, [(0.000, 0.035, 0.034, 0.446), (0.060, 0.035, 0.035, 0.460), (0.560, 0.035, 0.035, 0.460), (0.620, 0.035, 0.034, 0.446)], exponent=7)
    for tag, x, z in (("rear-right", -0.850, -0.460), ("front-right", 0.850, -0.460), ("rear-left", -0.850, 0.460), ("front-left", 0.850, 0.460)):
        k.bead("isolator-" + tag, "isolators", "cherry", PAINT, (x, 0.075, z), (0.070, 0.050, 0.060))
    k.box("rail-right", "unit", "sky", ZINC, 0.0, 0.210, -0.460, 1.000, 0.070, 0.040)
    k.box("rail-left", "unit", "sky", ZINC, 0.0, 0.210, 0.460, 1.000, 0.070, 0.040)
    k.box("cross-rail-rear", "unit", "sky", ZINC, -0.960, 0.210, 0.0, 0.040, 0.070, 0.420)
    k.box("cross-rail-front", "unit", "sky", ZINC, 0.960, 0.210, 0.0, 0.040, 0.070, 0.420)
    for tag, x, z in (("rear-right", -0.750, -0.503), ("front-right", 0.750, -0.503), ("rear-left", -0.750, 0.503), ("front-left", 0.750, 0.503)):
        k.bead("lifting-hole-" + tag, "unit", "ink", ZINC, (x, 0.210, z), (0.045, 0.045, 0.004))
    k.box("casing", "unit", "cream", COAT, -0.300, 0.610, 0.0, 0.700, 0.330, 0.500)
    k.box("bay-back", "unit", "shade", FINS, 0.404, 0.610, 0.0, 0.004, 0.250, 0.420)
    k.box("bay-floor", "unit", "sky", ZINC, 0.700, 0.320, 0.0, 0.300, 0.040, 0.500)
    k.box("bay-roof", "unit", "cream", COAT, 0.700, 0.900, 0.0, 0.300, 0.040, 0.500)
    k.box("bay-wall-right", "unit", "cream", COAT, 0.700, 0.610, -0.460, 0.300, 0.250, 0.040)
    k.box("bay-wall-left", "unit", "cream", COAT, 0.700, 0.610, 0.460, 0.300, 0.250, 0.040)
    k.box("evaporator", "unit", "ink", FOAM, 0.715, 0.600, 0.270, 0.100, 0.240, 0.130)
    for j, z in ((1, -0.295), (2, -0.030)):
        k.egg("compressor-%d" % j, "unit", "ink", PAINT, "y", [(0.360, 0.720, 0.085, 0.085), (0.400, 0.720, 0.110, 0.110), (0.720, 0.720, 0.110, 0.110), (0.810, 0.720, 0.085, 0.085), (0.850, 0.720, 0.040, 0.040)], cz=z)
    k.bar("suction-header", "unit", "cherry", COPPER, (0.870, 0.740, -0.295), (0.870, 0.740, -0.030), 0.032)
    lean(k, "coil-right", "shade", FINS, 0.0, 0.900, (0.940, -0.155), (1.640, -0.435), 0.055)
    lean(k, "coil-left", "shade", FINS, 0.0, 0.900, (0.940, 0.155), (1.640, 0.435), 0.055)
    wires(k, "right", 1, (1.060, 1.220, 1.380, 1.540), 0.870, 0.012, (0.940, -0.210), (1.640, -0.490))
    wires(k, "left", -1, (1.060, 1.220, 1.380, 1.540), 0.870, 0.012, (0.940, -0.210), (1.640, -0.490))
    lean(k, "dented-fins", "ink", FINS, 0.400, 0.170, (1.200, -0.318), (1.380, -0.390), 0.004, disc=True)
    k.near["dented-fins"].update(e=0.3)
    for tag, x in (("rear", -0.940), ("front", 0.940)):
        k.egg("end-panel-" + tag, "unit", "cream", COAT, "y", [(0.940, x, 0.039, 0.232), (1.050, x, 0.040, 0.284), (1.530, x, 0.040, 0.476), (1.640, x, 0.039, 0.494)], exponent=7)
    k.box("fan-deck", "unit", "cream", COAT, 0.0, 1.680, 0.0, 1.000, 0.040, 0.500)
    for (tag, x), turns in ((FRONT, (0.20, 1.771, 3.342, 4.912)), (REAR, (0.90, 2.471, 4.042, 5.612))):
        k.bead("fan-well-" + tag, "unit", "shade", FINS, (x, 1.722, 0.0), (0.285, 0.004, 0.285))
        k.bead("fan-%s-hub" % tag, "fan-" + tag, "sunflower", PAINT, (x, 1.768, 0.0), (0.110, 0.034, 0.110))
        paddles(k, tag, x, 1.772, turns, 0.095, 0.200, 0.028, 0.052)
        k.bead("motor-" + tag, "unit", "ink", PAINT, (x, 1.802, 0.0), (0.070, 0.034, 0.070))
        spokes(k, tag, x, 1.829, (0.0, 1.571, 3.142, 4.712), 0.060, 0.340, 0.0095)
        ring(k, "cowl-" + tag, "cream", COAT, x, 1.780, 0.345, 0.060)
        tuck(k, "fan-well-" + tag, "fan-%s-hub" % tag, "motor-" + tag)
    k.bar("stub-supply", "unit", "shade", PIPE, (-1.000, 0.450, 0.300), (-1.045, 0.450, 0.300), 0.040)
    k.bar("stub-return", "unit", "shade", PIPE, (-1.000, 0.750, 0.300), (-1.045, 0.750, 0.300), 0.040)
    k.bead("cap-supply", "unit", "sky", CAP, (-1.068, 0.450, 0.300), (0.030, 0.058, 0.058))
    k.bead("cap-return", "unit", "cherry", CAP, (-1.068, 0.750, 0.300), (0.030, 0.058, 0.058))
    k.bar("cut-cable", "unit", "ink", CABLE, (-1.000, 0.600, -0.300), (-1.072, 0.560, -0.300), 0.024, 0.018)
    k.box("type-plate", "unit", "sky", FINS, -0.220, 0.740, -0.503, 0.110, 0.070, 0.004)
    order(k, ["isolator-" + tag for tag in ("rear-right", "front-right", "rear-left", "front-left")])
    return (
        text("The toy: a cream block on blue rails over two yellow timbers, a brown V of coils with four black wires a side between cream funnel ends, a cream deck with two doughnut cowls, each with a cherry four-paddle fan under a cross of wires; the open cupboard shows two black compressors with a cherry pipe and a black box; the door lies below.", "Das Spielzeug: ein cremeweißer Block auf blauen Schienen über zwei gelben Kanthölzern, ein braunes V aus Registern mit vier schwarzen Drähten je Seite zwischen cremeweißen Trichterenden, ein cremeweißes Deck mit zwei Krapfen-Hauben, in jeder ein kirschroter Ventilator mit vier Paddeln unter einem Drahtkreuz; der offene Schrank zeigt zwei schwarze Verdichter mit kirschrotem Rohr und einen schwarzen Kasten; die Tür liegt darunter."),
        text("Bay walls, floor, roof, deck, end panels and rails 80 mm thick, panel 70 mm, guard wires 24 mm on the coils and 19 mm on the cowls, paddles 56 to 104 mm, hubs 220 mm, lifting holes 90 mm, caps 116 mm, cable 48 mm, copper pipe 64 mm.", "Schrankwände, Boden, Dach, Deck, Stirnbleche und Schienen 80 mm dick, Paneel 70 mm, Schutzdrähte 24 mm an den Registern und 19 mm an den Hauben, Paddel 56 bis 104 mm, Naben 220 mm, Hebelöcher 90 mm, Kappen 116 mm, Kabel 48 mm, Kupferrohr 64 mm."),
        text("Hollow bay of floor, roof, two walls and cocoa back. Four wires a side stand for seven, four paddles for five, four spokes for eight wires and three hoops. Traces: open bay and panel on the floor, two caps, cut cable, the black dent on the right coil, the blank type plate.", "Hohler Schrank aus Boden, Dach, zwei Wänden und kakaobrauner Rückwand. Vier Drähte je Seite stehen für sieben, vier Paddel für fünf, vier Speichen für acht Drähte und drei Ringe. Spuren: offener Schrank und Paneel am Boden, zwei Kappen, abgeschnittenes Kabel, die schwarze Delle im rechten Register, das leere Typenschild."),
        text("Terminal boxes, guard hoops, the streak of faded paint, everything the character omits.", "Klemmenkästen, Schutzringe, der Streifen verblasster Farbe, alles, was schon die Figur weglässt."),
    )


def pictogram(k):
    k.pen = 0.05
    k.box("bearer-rear", "bearers", "sunflower", WOOD, -0.600, 0.070, 0.0, 0.080, 0.070, 0.600)
    k.box("bearer-front", "bearers", "sunflower", WOOD, 0.600, 0.070, 0.0, 0.080, 0.070, 0.600)
    k.own("service-panel", "service-panel", "cream", COAT, [(0.000, 0.050, 0.048, 0.446), (0.080, 0.050, 0.050, 0.460), (0.540, 0.050, 0.050, 0.460), (0.620, 0.050, 0.048, 0.446)], exponent=7)
    for tag, x, z in (("rear-right", -0.850, -0.440), ("front-right", 0.850, -0.440), ("rear-left", -0.850, 0.440), ("front-left", 0.850, 0.440)):
        k.bead("isolator-" + tag, "isolators", "cherry", PAINT, (x, 0.075, z), (0.085, 0.052, 0.060))
    k.box("skid", "unit", "sky", ZINC, 0.0, 0.210, 0.0, 1.000, 0.070, 0.500)
    for tag, x, z in (("rear-right", -0.750, -0.503), ("front-right", 0.750, -0.503), ("rear-left", -0.750, 0.503), ("front-left", 0.750, 0.503)):
        k.bead("lifting-hole-" + tag, "unit", "ink", ZINC, (x, 0.210, z), (0.055, 0.050, 0.004))
    k.box("casing", "unit", "cream", COAT, -0.300, 0.610, 0.0, 0.700, 0.330, 0.500)
    k.box("bay-back", "unit", "shade", FINS, 0.404, 0.550, 0.0, 0.004, 0.270, 0.380)
    k.box("bay-roof", "unit", "cream", COAT, 0.700, 0.880, 0.0, 0.300, 0.060, 0.500)
    k.box("bay-wall-right", "unit", "cream", COAT, 0.700, 0.550, -0.440, 0.300, 0.270, 0.060)
    k.box("bay-wall-left", "unit", "cream", COAT, 0.700, 0.550, 0.440, 0.300, 0.270, 0.060)
    k.box("evaporator", "unit", "ink", FOAM, 0.715, 0.540, 0.235, 0.110, 0.260, 0.110)
    for j, z in ((1, -0.275), (2, -0.045)):
        k.egg("compressor-%d" % j, "unit", "ink", PAINT, "y", [(0.280, 0.720, 0.070, 0.070), (0.330, 0.720, 0.090, 0.090), (0.650, 0.720, 0.090, 0.090), (0.740, 0.720, 0.068, 0.068), (0.780, 0.720, 0.032, 0.032)], cz=z)
    lean(k, "coil-right", "shade", FINS, 0.0, 0.880, (0.940, -0.150), (1.600, -0.430), 0.060)
    lean(k, "coil-left", "shade", FINS, 0.0, 0.880, (0.940, 0.150), (1.600, 0.430), 0.060)
    wires(k, "right", 1, (1.140, 1.420), 0.840, 0.018, (0.940, -0.210), (1.600, -0.490))
    wires(k, "left", -1, (1.140, 1.420), 0.840, 0.018, (0.940, -0.210), (1.600, -0.490))
    lean(k, "dented-fins", "ink", FINS, 0.400, 0.200, (1.190, -0.318), (1.370, -0.394), 0.004, disc=True)
    k.near["dented-fins"].update(e=0.3)
    for tag, x in (("rear", -0.940), ("front", 0.940)):
        k.egg("end-panel-" + tag, "unit", "cream", COAT, "y", [(0.940, x, 0.058, 0.244), (1.050, x, 0.060, 0.297), (1.490, x, 0.060, 0.483), (1.600, x, 0.058, 0.494)], exponent=7)
    k.box("fan-deck", "unit", "cream", COAT, 0.0, 1.660, 0.0, 1.000, 0.060, 0.500)
    for (tag, x), turns in ((FRONT, (-0.20, 1.894, 3.989)), (REAR, (0.847, 2.941, 5.036))):
        k.bead("fan-well-" + tag, "unit", "shade", FINS, (x, 1.722, 0.0), (0.285, 0.004, 0.285))
        k.bead("fan-%s-hub" % tag, "fan-" + tag, "sunflower", PAINT, (x, 1.775, 0.0), (0.120, 0.045, 0.120))
        paddles(k, tag, x, 1.776, turns, 0.100, 0.190, 0.038, 0.060)
        k.bar("guard-%s-bar" % tag, "unit", "ink", WIRE, (x, 1.824, -0.330), (x, 1.824, 0.330), 0.015)
        ring(k, "cowl-" + tag, "cream", COAT, x, 1.780, 0.340, 0.060)
        tuck(k, "fan-well-" + tag, "fan-%s-hub" % tag, "guard-%s-bar" % tag)
    k.bead("cap-supply", "unit", "sky", CAP, (-1.045, 0.450, 0.300), (0.050, 0.075, 0.075))
    k.bead("cap-return", "unit", "cherry", CAP, (-1.045, 0.750, 0.300), (0.050, 0.075, 0.075))
    k.bar("cut-cable", "unit", "ink", CABLE, (-1.000, 0.600, -0.300), (-1.060, 0.560, -0.300), 0.032, 0.026)
    order(k, ["isolator-" + tag for tag in ("rear-right", "front-right", "rear-left", "front-left")])
    return (
        text("The pictogram: a cream block on one blue skid with black holes, a brown V with two black wires and a black dent, a cream deck with two doughnuts and a cherry three-paddle fan in each; the open end shows two black shells and a black box; the door lies between two yellow blocks.", "Das Piktogramm: ein cremeweißer Block auf einer blauen Kufe mit schwarzen Löchern, ein braunes V mit zwei schwarzen Drähten und einer schwarzen Delle, ein cremeweißes Deck mit zwei Krapfen und je einem kirschroten Ventilator mit drei Paddeln; das offene Ende zeigt zwei schwarze Kessel und einen schwarzen Kasten; die Tür liegt zwischen zwei gelben Klötzen."),
        text("Walls, roof, deck and end panels 120 mm, panel 100 mm, wires 36 mm, paddles 76 to 120 mm, hubs 240 mm, lifting holes 110 mm, caps 150 mm, cable 64 mm, isolators 170 mm long.", "Wände, Dach, Deck und Stirnbleche 120 mm, Paneel 100 mm, Drähte 36 mm, Paddel 76 bis 120 mm, Naben 240 mm, Hebelöcher 110 mm, Kappen 150 mm, Kabel 64 mm, Schwingungsdämpfer 170 mm lang."),
        text("Rails, cross rails and bay floor are one skid; the bay keeps roof, two walls and the cocoa back and stays hollow. Two wires a side, three paddles, one guard bar across each cowl; the caps stand for the stubs. Traces: open bay and panel on the floor, the two caps, the cut cable, the dent.", "Schienen, Querschienen und Schrankboden sind eine Kufe; der Schrank behält Dach, zwei Wände und die kakaobraune Rückwand und bleibt hohl. Zwei Drähte je Seite, drei Paddel, ein Schutzstab quer über jeder Haube; die Kappen stehen für die Stutzen. Spuren: offener Schrank und Paneel am Boden, die zwei Kappen, das abgeschnittene Kabel, die Delle."),
        text("Copper pipe, motors, stubs, type plate, guard spokes, everything the toy omits.", "Kupferrohr, Motoren, Stutzen, Typenschild, Schutzspeichen, alles, was schon das Spielzeug weglässt."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("bearer-rear", "bearers", "sunflower", WOOD, -0.600, 0.070, 0.0, 0.100, 0.070, 0.600)
    k.box("bearer-front", "bearers", "sunflower", WOOD, 0.600, 0.070, 0.0, 0.100, 0.070, 0.600)
    k.own("service-panel", "service-panel", "cream", COAT, [(0.000, 0.050, 0.048, 0.446), (0.100, 0.050, 0.050, 0.460), (0.520, 0.050, 0.050, 0.460), (0.620, 0.050, 0.048, 0.446)], exponent=7)
    k.bar("isolators-rear", "isolators", "cherry", PAINT, (-0.850, 0.075, -0.400), (-0.850, 0.075, 0.400), 0.052)
    k.bar("isolators-front", "isolators", "cherry", PAINT, (0.850, 0.075, -0.400), (0.850, 0.075, 0.400), 0.052)
    k.box("skid", "unit", "sky", ZINC, 0.0, 0.240, 0.0, 1.000, 0.100, 0.500)
    k.box("casing", "unit", "cream", COAT, 0.0, 0.640, 0.0, 1.000, 0.300, 0.500)
    k.box("open-bay", "unit", "shade", FINS, 1.002, 0.630, 0.0, 0.004, 0.220, 0.400)
    k.bead("compressors", "unit", "ink", PAINT, (1.008, 0.600, -0.130), (0.004, 0.170, 0.210))
    k.egg("coils", "unit", "shade", FINS, "y", [(0.940, 0.0, 0.850, 0.204), (1.040, 0.0, 0.880, 0.250), (1.460, 0.0, 0.880, 0.440), (1.560, 0.0, 0.850, 0.475)], exponent=7)
    for tag, x in (("rear", -0.930), ("front", 0.930)):
        k.egg("end-panel-" + tag, "unit", "cream", COAT, "y", [(0.940, x, 0.068, 0.204), (1.040, x, 0.070, 0.250), (1.460, x, 0.070, 0.440), (1.560, x, 0.068, 0.475)], exponent=7)
    k.box("fan-deck", "unit", "cream", COAT, 0.0, 1.640, 0.0, 1.000, 0.080, 0.500)
    for tag, x in (FRONT, REAR):
        k.bead("fan-%s-wheel" % tag, "fan-" + tag, "cherry", PAINT, (x, 1.782, 0.0), (0.270, 0.052, 0.270))
        ring(k, "cowl-" + tag, "cream", COAT, x, 1.780, 0.340, 0.060)
        tuck(k, "fan-%s-wheel" % tag)
    k.bead("cap-return", "unit", "cherry", CAP, (-1.040, 0.640, 0.300), (0.058, 0.120, 0.110))
    order(k, ["isolators-rear", "isolators-front"])
    return (
        text("The confetti: a cream block on a blue skid over two yellow dots, a brown funnel between cream ends, a cream lid with two rings and a cherry disc in each; the open end is a brown window with a black blob.", "Das Konfetti: ein cremeweißer Block auf einer blauen Kufe über zwei gelben Punkten, ein brauner Trichter zwischen cremeweißen Enden, ein cremeweißer Deckel mit zwei Ringen und je einer kirschroten Scheibe; das offene Ende ist ein braunes Fenster mit einem schwarzen Klecks."),
        text("Skid 200 mm, deck 160 mm, end panels 140 mm, panel 100 mm thick, bearers 200 mm wide, the cap 240 mm high, each fan one disc of 540 mm, the isolators two cherry rolls of 104 mm.", "Kufe 200 mm, Deck 160 mm, Stirnbleche 140 mm, Paneel 100 mm dick, Kanthölzer 200 mm breit, die Kappe 240 mm hoch, jeder Ventilator eine Scheibe von 540 mm, die Schwingungsdämpfer zwei kirschrote Rollen von 104 mm."),
        text("Casing and bay are one block; the open bay, the one trace that survives, is a cocoa window on the service end with one black blob for both compressors, which the panel covers when it is put back. Both coils are one funnel. One cherry cap stands for stubs and cable.", "Gehäuse und Schrank sind ein Block; der offene Schrank, die eine Spur, die bleibt, ist ein kakaobraunes Fenster am Bedienende mit einem schwarzen Klecks für beide Verdichter, den das Paneel deckt, wenn es wieder eingesetzt ist. Beide Register sind ein Trichter. Eine kirschrote Kappe steht für Stutzen und Kabel."),
        text("Lifting holes, evaporator, guard wires, dent, fan wells, paddles and hubs, cable, the second cap, everything the pictogram omits.", "Hebelöcher, Verdampfer, Schutzdrähte, Delle, Ventilatormulden, Paddel und Naben, Kabel, die zweite Kappe, alles, was schon das Piktogramm weglässt."),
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
