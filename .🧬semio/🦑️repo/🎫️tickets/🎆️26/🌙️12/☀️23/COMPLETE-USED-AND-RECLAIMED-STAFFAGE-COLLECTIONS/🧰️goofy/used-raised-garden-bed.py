"""🥬 Goofy used raised garden bed: every number placed by hand (rest-pose metres: ahead along the bed from its west end, up, left to the north; the south side with the fresh top plank is on the right, −left).

Usage: python3 used-raised-garden-bed.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-raised-garden-bed.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-raised-garden-bed"
GREY, FRESH, SOIL, LEAF = "larch-weathered", "larch-fresh", "soil-moist", "leaf-green"
UP, LEFT = (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)
CORNERS = (("south-west", 0, -1), ("south-east", 1, -1), ("north-west", 0, 1), ("north-east", 1, 1))


def rank(k, id, lo, hi, lift=0.0, top=0.0):
    """🥇 Paints a part by its nearest face in every view: low and high corner (ahead, up, left); `top` paints it later in the plan only."""
    k.centre[id] = tuple((a + b) / 2 for a, b in zip(lo, hi))
    k.near[id] = {"e": (hi[2] - lo[2]) / 2 + lift, "f": (hi[0] - lo[0]) / 2 + lift, "p": (hi[1] - lo[1]) / 2 + lift + top}


def belly(k, id, sw, mat, x0, x1, y, z, bow, hy, hz):
    """🤰 One long plank that bellies out between the posts: both ends, centre height, place of its ends to the left, the bow at mid length (negative to the south), half height, half thickness."""
    q = k.rotation("frame", UP, LEFT)
    sections = []
    for t, s in ((0.0, 0.94), (0.02, 1.0), (0.15, 1.0), (0.32, 1.0), (0.5, 1.0), (0.68, 1.0), (0.85, 1.0), (0.98, 1.0), (1.0, 0.94)):
        sections.append({"at": k.point("frame", (x0 + (x1 - x0) * t, y, z + bow * (1 - (2 * t - 1) ** 2))), "rx": hy * s, "ry": hz * s, "exponent": 7, "rotation": q})
    k._both(id, "frame", sw, mat, "body", sections, (0.0, 0.0, 0.0), None)
    rank(k, id, (x0, y - hy, min(z, z + bow) - hz), (x1, y + hy, max(z, z + bow) + hz))


def lath(k, id, bone, sw, mat, x0, x1, y, z, hy, hz):
    """🪵 A soap-bar board running ahead: both ends, centre height, place to the left, half height, half width."""
    k.egg(id, bone, sw, mat, "x", [(x0, y, hy * 0.94, hz * 0.94), (x0 + 0.03, y, hy, hz), (x1 - 0.03, y, hy, hz), (x1, y, hy * 0.94, hz * 0.94)], exponent=7, cz=z)
    rank(k, id, (x0, y - hy, z - hz), (x1, y + hy, z + hz))


def plank(k, id, bone, sw, mat, z0, z1, x, y, hx, hy):
    """🧈 A soap-bar board running to the left: both ends, place ahead, centre height, half thickness, half height."""
    k.egg(id, bone, sw, mat, "z", [(z0, x, hx * 0.94, hy * 0.94), (z0 + 0.03, x, hx, hy), (z1 - 0.03, x, hx, hy), (z1, x, hx * 0.94, hy * 0.94)], exponent=7, cz=y)
    rank(k, id, (x - hx, y - hy, z0), (x + hx, y + hy, z1))


def frame(k, half, x, z, courses, south, north, hy, hz, ends, cap):
    """📦 The plank box: four corner posts, bellied long planks (bows per course, the top south one fresh), straight end planks and the cap of four boards (half thickness, half width)."""
    for tag, east, side in CORNERS:
        px = x if east == 0 else 2.0 - x
        k.egg("post-" + tag, "frame", "shade", GREY, "y", [(0.0, px, half * 0.88, half * 0.88), (0.03, px, half, half), (0.72, px, half, half), (0.75, px, half * 0.92, half * 0.92)], exponent=4, cz=z * side)
        rank(k, "post-" + tag, (px - half, 0.0, z * side - half), (px + half, 0.75, z * side + half))
    for i, y in enumerate(courses):
        fresh = i == len(courses) - 1
        belly(k, "board-south-%d" % (i + 1), "sunflower" if fresh else "shade", FRESH if fresh else GREY, 0.10, 1.90, y, -z, -south[i], hy, hz)
        belly(k, "board-north-%d" % (i + 1), "shade", GREY, 0.10, 1.90, y, z, north[i], hy, hz)
        plank(k, "board-west-%d" % (i + 1), "frame", "shade", GREY, -0.39, 0.39, hz + ends[i], y, hz, hy)
        plank(k, "board-east-%d" % (i + 1), "frame", "shade", GREY, -0.39, 0.39, 2.0 - hz - ends[i], y, hz, hy)
    top = 0.795 - cap[0]
    lath(k, "cap-south", "frame", "shade", GREY, -0.02, 2.02, top, -0.52 + cap[1], cap[0], cap[1])
    lath(k, "cap-north", "frame", "shade", GREY, -0.02, 2.02, top, 0.52 - cap[1], cap[0], cap[1])
    plank(k, "cap-west", "frame", "shade", GREY, -0.52 + 2 * cap[1], 0.52 - 2 * cap[1], -0.02 + cap[1], top, cap[1], cap[0])
    plank(k, "cap-east", "frame", "shade", GREY, -0.52 + 2 * cap[1], 0.52 - 2 * cap[1], 2.02 - cap[1], top, cap[1], cap[0])


def earth(k, top):
    """🟫 The earth: one soap bar under the rim."""
    k.box("soil", "soil", "shade", SOIL, 1.0, top - 0.18, 0.0, 0.90, 0.18, 0.40)
    rank(k, "soil", (0.10, top - 0.36, -0.40), (1.90, top, 0.40))


def lump(k, id, bone, sw, mat, c, r, lift=0.0, top=0.0):
    """🫧 A ball or a flat mark: centre and radii (ahead, up, left)."""
    k.bead(id, bone, sw, mat, c, r)
    rank(k, id, tuple(c[i] - r[i] for i in range(3)), tuple(c[i] + r[i] for i in range(3)), lift, top)


def stick(k, id, bone, sw, mat, p, q, r0, r1=None, lift=0.0):
    """🥖 A hose between two points."""
    k.bar(id, bone, sw, mat, p, q, r0, r1)
    r = max(r0, r1 or r0)
    rank(k, id, tuple(min(p[i], q[i]) - r for i in range(3)), tuple(max(p[i], q[i]) + r for i in range(3)), lift)


def lettuce(k, tag, x, z, r, heart):
    """🥬 One lettuce: a fat green ball sunk into the earth with a yellow heart on top."""
    lump(k, "lettuce-%s" % tag, "plants", "grass", LEAF, (x, 0.80, z), (r, r * 0.74, r))
    if heart:
        lump(k, "lettuce-%s-heart" % tag, "plants", "sunflower", LEAF, (x, 0.80 + r * 0.66, z), (heart, heart * 0.8, heart), top=0.05)


def character(k):
    k.pen = 0.14
    frame(k, 0.060, 0.05, 0.44, (0.075, 0.225, 0.375, 0.525, 0.675), (0.025, 0.045, 0.060, 0.045, 0.020), (0.020, 0.035, 0.050, 0.035, 0.015), 0.072, 0.030, (0.0, -0.002, 0.003, 0.0, 0.004), (0.0225, 0.075))
    earth(k, 0.73)
    lump(k, "polish", "frame", "cream", GREY, (1.0, 0.797, -0.445), (0.22, 0.004, 0.045))
    stick(k, "open-mitre", "frame", "ink", GREY, (1.885, 0.797, -0.375), (2.008, 0.797, -0.508), 0.012)
    lump(k, "splash-1", "frame", "ink", GREY, (0.50, 0.050, -0.490), (0.070, 0.045, 0.004), lift=0.03)
    lump(k, "splash-2", "frame", "ink", GREY, (1.05, 0.058, -0.498), (0.085, 0.055, 0.004), lift=0.03)
    lump(k, "splash-3", "frame", "ink", GREY, (1.50, 0.045, -0.490), (0.060, 0.040, 0.004), lift=0.03)
    k.bend("check-south", "frame", "ink", GREY, [(0.60, 0.235, -0.507, 0.009), (0.75, 0.220, -0.514, 0.011), (0.90, 0.230, -0.517, 0.009)])
    rank(k, "check-south", (0.59, 0.21, -0.528), (0.91, 0.245, -0.498))
    stick(k, "check-east", "frame", "ink", GREY, (2.003, 0.400, -0.20), (2.003, 0.370, 0.05), 0.010)
    lettuce(k, "a1", 0.30, -0.20, 0.115, 0.045)
    lettuce(k, "a2", 0.31, 0.01, 0.105, 0.040)
    lettuce(k, "b1", 0.66, -0.21, 0.110, 0.042)
    lettuce(k, "b2", 0.65, 0.00, 0.120, 0.046)
    lettuce(k, "b3", 0.67, 0.21, 0.105, 0.040)
    lump(k, "stump", "plants", "cream", LEAF, (0.31, 0.745, 0.21), (0.040, 0.022, 0.040))
    stick(k, "kale-1-stem", "plants", "grass", LEAF, (1.10, 0.72, -0.16), (1.12, 0.96, -0.15), 0.028, 0.022)
    lump(k, "kale-1-leaf-1", "plants", "sky", LEAF, (1.12, 1.010, -0.15), (0.100, 0.075, 0.100))
    lump(k, "kale-1-leaf-2", "plants", "sky", LEAF, (1.01, 0.900, -0.09), (0.110, 0.060, 0.080))
    lump(k, "kale-1-leaf-3", "plants", "sky", LEAF, (1.22, 0.920, -0.23), (0.110, 0.060, 0.080))
    stick(k, "stake", "plants", "sunflower", LEAF, (1.165, 0.72, -0.045), (1.170, 1.122, -0.050), 0.026)
    stick(k, "kale-2-stem", "plants", "grass", LEAF, (1.24, 0.72, 0.19), (1.22, 0.86, 0.18), 0.028, 0.022)
    lump(k, "kale-2-leaf-1", "plants", "sky", LEAF, (1.22, 0.920, 0.18), (0.095, 0.070, 0.095))
    lump(k, "kale-2-leaf-2", "plants", "sky", LEAF, (1.33, 0.850, 0.25), (0.100, 0.055, 0.075))
    lump(k, "kale-2-leaf-3", "plants", "sky", LEAF, (1.12, 0.840, 0.12), (0.100, 0.055, 0.075))
    for i, tip in enumerate(((1.645, 1.00, 0.275), (1.575, 0.97, 0.215), (1.670, 0.93, 0.200))):
        stick(k, "chives-1-blade-%d" % (i + 1), "plants", "grass", LEAF, (1.62, 0.73, 0.24), tip, 0.018, 0.012)
    lump(k, "chives-1-bloom-1", "plants", "cherry", LEAF, (1.648, 1.030, 0.280), (0.035, 0.035, 0.035), top=0.05)
    lump(k, "chives-1-bloom-2", "plants", "cherry", LEAF, (1.570, 1.000, 0.212), (0.035, 0.035, 0.035), top=0.05)
    for i, tip in enumerate(((1.765, 0.96, 0.075), (1.715, 0.93, 0.020))):
        stick(k, "chives-2-blade-%d" % (i + 1), "plants", "grass", LEAF, (1.75, 0.73, 0.05), tip, 0.018, 0.012)
    lump(k, "chives-2-bloom-1", "plants", "cherry", LEAF, (1.767, 0.990, 0.080), (0.035, 0.035, 0.035), top=0.05)
    lump(k, "thyme", "plants", "grass", LEAF, (1.70, 0.765, -0.25), (0.120, 0.050, 0.100))
    lump(k, "thyme-lobe-1", "plants", "grass", LEAF, (1.80, 0.760, -0.19), (0.070, 0.045, 0.065))
    stick(k, "vine-1", "plants", "grass", LEAF, (1.86, 0.75, -0.03), (1.955, 0.815, -0.17), 0.016)
    lump(k, "nasturtium-leaf-1", "plants", "grass", LEAF, (1.965, 0.825, -0.22), (0.060, 0.025, 0.060))
    lump(k, "nasturtium-leaf-2", "plants", "grass", LEAF, (1.965, 0.825, 0.13), (0.055, 0.025, 0.055))
    lump(k, "nasturtium-leaf-3", "plants", "grass", LEAF, (1.84, 0.775, -0.10), (0.055, 0.025, 0.055))
    lump(k, "nasturtium-bloom-1", "plants", "sunflower", LEAF, (1.93, 0.850, -0.12), (0.035, 0.035, 0.035), top=0.05)
    lump(k, "nasturtium-bloom-2", "plants", "sunflower", LEAF, (1.99, 0.850, 0.04), (0.035, 0.035, 0.035), top=0.05)
    return (
        text("The character: a pot-bellied plank box whose long sides bulge out between four stout corner posts under a flat cap, five fat lettuces with yellow hearts, two blue kale plants at a yellow stake, chives with cherry pompoms and a nasturtium creeping onto the east cap.", "Die Figur: eine dickbäuchige Bretterkiste, deren Längsseiten sich zwischen vier stämmigen Eckpfosten unter einem flachen Abdeckbrett auswölben, fünf dicke Salatköpfe mit gelben Herzen, zwei blaue Kohlpflanzen an einem gelben Stab, Schnittlauch mit kirschroten Pompons und eine Kapuzinerkresse, die auf das östliche Abdeckbrett kriecht."),
        text("The long planks bow by 20 to 60 mm instead of 2 to 30 mm and are drawn in by 30 mm at the posts, so the belly stays inside the real width; planks 60 mm thick instead of 40 mm, posts 120 mm instead of 90 mm, the cap 45 mm; lettuces are balls of 0.21 to 0.24 m with hearts of 80 to 90 mm, kale leaves balls of 0.2 m, chive blades 36 mm thick instead of 6 mm with pompoms of 70 mm, the stake 52 mm instead of 16 mm.", "Die langen Bretter wölben sich um 20 bis 60 mm statt 2 bis 30 mm und sind an den Pfosten um 30 mm eingezogen, so bleibt der Bauch in der wirklichen Breite; Bretter 60 mm dick statt 40 mm, Pfosten 120 mm statt 90 mm, das Abdeckbrett 45 mm; die Salate sind Bälle von 0,21 bis 0,24 m mit Herzen von 80 bis 90 mm, die Kohlblätter Bälle von 0,2 m, die Schnittlauchhalme 36 mm dick statt 6 mm mit Pompons von 70 mm, der Stab 52 mm statt 16 mm."),
        text("Every lettuce is one ball with a heart, every kale plant a stem with three leaf balls, each chive tuft two or three blades, the thyme two cushions, the nasturtium one vine with three round leaves; chive and nasturtium blossoms are added as the goofy plants carry them. The woody fill is hidden and not built. Traces of use: the bow, the one fresh sunflower plank on top of the south side, the cream polished stretch on the south cap, the opened mitre as an ink crack, three ink mud splashes at the foot, two ink drying checks, the gap in the lettuce row with its cream stump.", "Jeder Salat ist ein Ball mit Herz, jede Kohlpflanze ein Stiel mit drei Blattbällen, jeder Schnittlauchhorst zwei oder drei Halme, der Thymian zwei Polster, die Kapuzinerkresse eine Ranke mit drei runden Blättern; Schnittlauch- und Kresseblüten sind ergänzt, wie die Goofy-Pflanzen sie tragen. Die Holzfüllung ist verdeckt und nicht gebaut. Gebrauchsspuren: die Ausbauchung, das eine frische sonnengelbe Brett zuoberst auf der Südseite, die cremeweiß polierte Stelle auf dem südlichen Abdeckbrett, die aufgegangene Gehrung als Tuscheriss, drei Tusche-Schmutzspritzer am Fuß, zwei Trockenrisse in Tusche, die Lücke in der Salatreihe mit ihrem cremeweißen Strunk."),
        text("Single leaves and midribs, screws, three closed mitres, most chive blades, two vines and six nasturtium leaves.", "Einzelne Blätter und Blattrippen, Schrauben, drei geschlossene Gehrungen, die meisten Schnittlauchhalme, zwei Ranken und sechs Kresseblätter."),
    )


def toy(k):
    k.pen = 0.10
    frame(k, 0.066, 0.055, 0.435, (0.095, 0.2825, 0.47, 0.6575), (0.030, 0.055, 0.055, 0.025), (0.025, 0.045, 0.045, 0.020), 0.090, 0.035, (0.0, 0.003, -0.002, 0.004), (0.025, 0.075))
    earth(k, 0.73)
    lump(k, "polish", "frame", "cream", GREY, (1.0, 0.798, -0.445), (0.24, 0.005, 0.050))
    lump(k, "splash-2", "frame", "ink", GREY, (1.05, 0.065, -0.504), (0.100, 0.060, 0.005), lift=0.03)
    lettuce(k, "a1", 0.30, -0.20, 0.120, 0.050)
    lettuce(k, "a2", 0.31, 0.01, 0.110, 0.048)
    lettuce(k, "b1", 0.66, -0.21, 0.115, 0.048)
    lettuce(k, "b2", 0.65, 0.00, 0.125, 0.052)
    lettuce(k, "b3", 0.67, 0.21, 0.110, 0.048)
    stick(k, "kale-1-stem", "plants", "grass", LEAF, (1.10, 0.72, -0.16), (1.12, 0.94, -0.15), 0.032, 0.028)
    lump(k, "kale-1-leaf-1", "plants", "sky", LEAF, (1.12, 1.000, -0.15), (0.110, 0.085, 0.110))
    lump(k, "kale-1-leaf-2", "plants", "sky", LEAF, (1.00, 0.890, -0.09), (0.120, 0.065, 0.090))
    stick(k, "stake", "plants", "sunflower", LEAF, (1.185, 0.72, -0.020), (1.190, 1.118, -0.025), 0.030)
    stick(k, "kale-2-stem", "plants", "grass", LEAF, (1.24, 0.72, 0.19), (1.22, 0.85, 0.18), 0.032, 0.028)
    lump(k, "kale-2-leaf-1", "plants", "sky", LEAF, (1.22, 0.920, 0.18), (0.105, 0.075, 0.105))
    lump(k, "kale-2-leaf-2", "plants", "sky", LEAF, (1.33, 0.850, 0.25), (0.110, 0.060, 0.080))
    stick(k, "chives-1-blade-1", "plants", "grass", LEAF, (1.62, 0.73, 0.24), (1.650, 0.99, 0.275), 0.025, 0.018)
    stick(k, "chives-1-blade-2", "plants", "grass", LEAF, (1.62, 0.73, 0.24), (1.570, 0.95, 0.205), 0.025, 0.018)
    lump(k, "chives-1-bloom-1", "plants", "cherry", LEAF, (1.655, 1.020, 0.280), (0.045, 0.045, 0.045), top=0.05)
    stick(k, "chives-2-blade-1", "plants", "grass", LEAF, (1.75, 0.73, 0.05), (1.765, 0.95, 0.070), 0.025, 0.018)
    lump(k, "chives-2-bloom-1", "plants", "cherry", LEAF, (1.768, 0.985, 0.073), (0.045, 0.045, 0.045), top=0.05)
    lump(k, "thyme", "plants", "grass", LEAF, (1.72, 0.765, -0.24), (0.140, 0.055, 0.110))
    lump(k, "nasturtium-leaf-1", "plants", "grass", LEAF, (1.955, 0.830, -0.21), (0.070, 0.030, 0.070))
    lump(k, "nasturtium-leaf-2", "plants", "grass", LEAF, (1.955, 0.830, 0.12), (0.070, 0.030, 0.070))
    lump(k, "nasturtium-bloom-1", "plants", "sunflower", LEAF, (1.93, 0.855, -0.05), (0.045, 0.045, 0.045), top=0.05)
    return (
        text("The toy: the pot-bellied plank box of four courses under its cap, five lettuce balls with yellow hearts, two blue kale plants at a yellow stake, chives with cherry pompoms, a thyme cushion and two nasturtium leaves on the east cap.", "Das Spielzeug: die dickbäuchige Bretterkiste aus vier Lagen unter ihrem Abdeckbrett, fünf Salatbälle mit gelben Herzen, zwei blaue Kohlpflanzen an einem gelben Stab, Schnittlauch mit kirschroten Pompons, ein Thymianpolster und zwei Kresseblätter auf dem östlichen Abdeckbrett."),
        text("Four courses of 180 mm stand for five of 150 mm, planks 70 mm thick, posts 132 mm, bows of 20 to 55 mm; hearts 100 mm, kale leaves 0.22 m, chive blades 50 mm with pompoms of 90 mm, the stake 60 mm, so that every colour survives the 0.25 mm contour.", "Vier Lagen von 180 mm stehen für fünf von 150 mm, Bretter 70 mm dick, Pfosten 132 mm, Ausbauchung 20 bis 55 mm; Herzen 100 mm, Kohlblätter 0,22 m, Schnittlauchhalme 50 mm mit Pompons von 90 mm, der Stab 60 mm, damit jede Farbe die 0,25-mm-Kontur übersteht."),
        text("Each kale plant is a stem with two leaf balls, the chive tufts two blades and one, the thyme one cushion, the nasturtium two leaves and one blossom without vine. Traces of use: the bow, the fresh sunflower plank, the cream polished stretch on the south cap, one ink mud splash.", "Jede Kohlpflanze ist ein Stiel mit zwei Blattbällen, die Schnittlauchhorste zwei Halme und einer, der Thymian ein Polster, die Kresse zwei Blätter und eine Blüte ohne Ranke. Gebrauchsspuren: die Ausbauchung, das frische sonnengelbe Brett, die cremeweiß polierte Stelle auf dem südlichen Abdeckbrett, ein Tusche-Schmutzspritzer."),
        text("A fifth course, opened mitre, drying checks, two splashes, lettuce stump, third kale leaf, three chive blades, a pompom, thyme lobe, vine, a leaf and a blossom of the nasturtium.", "Eine fünfte Lage, aufgegangene Gehrung, Trockenrisse, zwei Spritzer, Salatstrunk, drittes Kohlblatt, drei Schnittlauchhalme, ein Pompon, Thymianlappen, Ranke, ein Blatt und eine Blüte der Kresse."),
    )


def pictogram(k):
    k.pen = 0.07
    frame(k, 0.070, 0.06, 0.43, (0.125, 0.375, 0.625), (0.025, 0.050, 0.025), (0.025, 0.050, 0.020), 0.122, 0.040, (0.0, 0.003, 0.0), (0.030, 0.075))
    earth(k, 0.73)
    lump(k, "polish", "frame", "cream", GREY, (1.0, 0.798, -0.445), (0.26, 0.005, 0.055))
    lettuce(k, "a1", 0.30, -0.20, 0.125, 0.0)
    lettuce(k, "a2", 0.31, 0.01, 0.115, 0.0)
    lettuce(k, "b1", 0.66, -0.21, 0.120, 0.0)
    lettuce(k, "b2", 0.65, 0.00, 0.130, 0.0)
    lettuce(k, "b3", 0.67, 0.21, 0.115, 0.0)
    stick(k, "kale-1-stem", "plants", "grass", LEAF, (1.10, 0.72, -0.16), (1.115, 0.90, -0.15), 0.040)
    lump(k, "kale-1-leaf-1", "plants", "sky", LEAF, (1.12, 0.990, -0.15), (0.140, 0.100, 0.130))
    stick(k, "stake", "plants", "sunflower", LEAF, (1.215, 0.72, 0.010), (1.215, 1.11, 0.010), 0.035)
    stick(k, "kale-2-stem", "plants", "grass", LEAF, (1.26, 0.72, 0.21), (1.26, 0.82, 0.21), 0.040)
    lump(k, "kale-2-leaf-1", "plants", "sky", LEAF, (1.26, 0.900, 0.21), (0.130, 0.090, 0.120))
    k.egg("chives-1", "plants", "grass", LEAF, "y", [(0.72, 1.62, 0.055, 0.055), (0.80, 1.62, 0.050, 0.050), (0.94, 1.63, 0.036, 0.036), (0.98, 1.63, 0.020, 0.020)], cz=0.24)
    rank(k, "chives-1", (1.565, 0.72, 0.185), (1.675, 0.98, 0.295))
    lump(k, "chives-1-bloom-1", "plants", "cherry", LEAF, (1.635, 1.000, 0.245), (0.060, 0.060, 0.060), top=0.05)
    k.egg("chives-2", "plants", "grass", LEAF, "y", [(0.72, 1.75, 0.050, 0.050), (0.80, 1.75, 0.045, 0.045), (0.90, 1.755, 0.034, 0.034), (0.94, 1.755, 0.020, 0.020)], cz=0.05)
    rank(k, "chives-2", (1.70, 0.72, 0.0), (1.80, 0.94, 0.10))
    lump(k, "thyme", "plants", "grass", LEAF, (1.78, 0.775, -0.20), (0.170, 0.060, 0.140))
    lump(k, "nasturtium-bloom-1", "plants", "sunflower", LEAF, (1.93, 0.845, -0.10), (0.055, 0.055, 0.055), top=0.05)
    return (
        text("The pictogram: the pot-bellied box of three courses under its cap, five green lettuce balls, two blue kale balls on stems at a yellow stake, two chive tufts with one cherry pompom, a herb cushion with a yellow blossom.", "Das Piktogramm: die dickbäuchige Kiste aus drei Lagen unter ihrem Abdeckbrett, fünf grüne Salatbälle, zwei blaue Kohlbälle auf Stielen an einem gelben Stab, zwei Schnittlauchhorste mit einem kirschroten Pompon, ein Kräuterpolster mit gelber Blüte."),
        text("Three courses of 244 mm stand for five, planks 80 mm thick, posts 140 mm, bows of 20 to 50 mm; kale balls 0.26 to 0.28 m, stems and stake 70 to 80 mm, chive tufts 100 to 110 mm, pompom and blossom 110 to 120 mm (1.6 times), so that every colour survives the 0.175 mm contour.", "Drei Lagen von 244 mm stehen für fünf, Bretter 80 mm dick, Pfosten 140 mm, Ausbauchung 20 bis 50 mm; Kohlbälle 0,26 bis 0,28 m, Stiele und Stab 70 bis 80 mm, Schnittlauchhorste 100 bis 110 mm, Pompon und Blüte 110 bis 120 mm (1,6-mal), damit jede Farbe die 0,175-mm-Kontur übersteht."),
        text("Lettuces without hearts, each kale plant one ball on its stem, each chive tuft one cone, thyme and nasturtium one cushion with one blossom. Traces of use: the bow, the fresh sunflower plank and the cream polished stretch on the south cap.", "Salate ohne Herzen, jede Kohlpflanze ein Ball auf ihrem Stiel, jeder Schnittlauchhorst ein Kegel, Thymian und Kresse ein Polster mit einer Blüte. Gebrauchsspuren: die Ausbauchung, das frische sonnengelbe Brett und die cremeweiß polierte Stelle auf dem südlichen Abdeckbrett."),
        text("Lettuce hearts, side leaves of the kale, second pompom, nasturtium leaves, mud splash.", "Salatherzen, Seitenblätter des Kohls, zweiter Pompon, Kresseblätter, Schmutzspritzer."),
    )


def confetti(k):
    k.pen = 0.04
    for tag, east, side in CORNERS:
        px = 0.07 if east == 0 else 1.93
        k.egg("post-" + tag, "frame", "shade", GREY, "y", [(0.0, px, 0.072, 0.072), (0.04, px, 0.080, 0.080), (0.71, px, 0.080, 0.080), (0.75, px, 0.074, 0.074)], exponent=4, cz=0.42 * side)
        rank(k, "post-" + tag, (px - 0.08, 0.0, 0.42 * side - 0.08), (px + 0.08, 0.75, 0.42 * side + 0.08))
    belly(k, "board-south-1", "shade", GREY, 0.12, 1.88, 0.275, -0.42, -0.045, 0.270, 0.055)
    belly(k, "board-south-5", "sunflower", FRESH, 0.12, 1.88, 0.650, -0.42, -0.035, 0.100, 0.055)
    belly(k, "board-north-1", "shade", GREY, 0.12, 1.88, 0.375, 0.42, 0.040, 0.370, 0.055)
    plank(k, "board-west-1", "frame", "shade", GREY, -0.36, 0.36, 0.055, 0.375, 0.055, 0.370)
    plank(k, "board-east-1", "frame", "shade", GREY, -0.36, 0.36, 1.945, 0.375, 0.055, 0.370)
    lath(k, "cap-south", "frame", "shade", GREY, -0.02, 2.02, 0.76, -0.44, 0.035, 0.080)
    lath(k, "cap-north", "frame", "shade", GREY, -0.02, 2.02, 0.76, 0.44, 0.035, 0.080)
    plank(k, "cap-west", "frame", "shade", GREY, -0.36, 0.36, 0.06, 0.76, 0.080, 0.035)
    plank(k, "cap-east", "frame", "shade", GREY, -0.36, 0.36, 1.94, 0.76, 0.080, 0.035)
    earth(k, 0.725)
    lump(k, "lettuce-a1", "plants", "grass", LEAF, (0.31, 0.83, -0.09), (0.165, 0.120, 0.240))
    lump(k, "lettuce-b2", "plants", "grass", LEAF, (0.67, 0.83, 0.00), (0.165, 0.120, 0.300))
    k.egg("kale-1-leaf-1", "plants", "sky", LEAF, "y", [(0.72, 1.12, 0.070, 0.070), (0.84, 1.12, 0.120, 0.110), (0.98, 1.12, 0.160, 0.150), (1.09, 1.12, 0.120, 0.110), (1.15, 1.12, 0.040, 0.040)], cz=-0.15)
    rank(k, "kale-1-leaf-1", (0.96, 0.72, -0.30), (1.28, 1.15, 0.0))
    lump(k, "kale-2-leaf-1", "plants", "sky", LEAF, (1.27, 0.900, 0.20), (0.150, 0.120, 0.140))
    lump(k, "thyme", "plants", "grass", LEAF, (1.70, 0.830, 0.00), (0.170, 0.110, 0.260))
    lump(k, "chives-1-bloom-1", "plants", "cherry", LEAF, (1.66, 0.930, 0.18), (0.075, 0.075, 0.075), top=0.05)
    return (
        text("The confetti: a cocoa box with a belly and one yellow plank under its cap, two green salad rolls, two blue kale balls, a green herb cushion with one cherry pompom.", "Das Konfetti: eine kakaobraune Kiste mit Bauch und einem gelben Brett unter ihrem Abdeckbrett, zwei grüne Salatrollen, zwei blaue Kohlbälle, ein grünes Kräuterpolster mit einem kirschroten Pompon."),
        text("Walls 110 mm thick (1.8 times the 1:50 plank) with bows of 35 to 45 mm, posts 160 mm, cap boards 70 mm thick and 160 mm wide, the fresh plank swollen to 200 mm; salad rolls 0.33 m wide and 0.24 m high above the earth, the tall kale a pear of 0.32 m up to the full height, the low one a ball of 0.3 m, the pompom 150 mm (twice); drawn with the 0.04 pen (0.1 mm contour).", "Wände 110 mm dick (1,8-mal das Brett von 1:50) mit 35 bis 45 mm Ausbauchung, Pfosten 160 mm, Abdeckbretter 70 mm dick und 160 mm breit, das frische Brett auf 200 mm geschwollen; Salatrollen 0,33 m breit und 0,24 m hoch über der Erde, der hohe Kohl eine 0,32 m dicke Birne bis zur vollen Höhe, der niedrige ein Ball von 0,3 m, der Pompon 150 mm (doppelt); mit dem 0,04er Stift gezeichnet (0,1 mm Kontur)."),
        text("Courses merged into one slab per side, the south one into a grey slab and the fresh plank; each lettuce row is one roll, each kale plant one ball, herbs, chives and nasturtium one cushion with one pompom. Traces of use: the bow and the fresh sunflower plank on top of the south side.", "Die Lagen sind zu einer Platte je Seite verschmolzen, die südliche zu einer grauen Platte und dem frischen Brett; jede Salatreihe ist eine Rolle, jede Kohlpflanze ein Ball, Kräuter, Schnittlauch und Kresse ein Polster mit einem Pompon. Gebrauchsspuren: die Ausbauchung und das frische sonnengelbe Brett zuoberst auf der Südseite."),
        text("Stake, kale stems, polished stretch, single lettuces, chive tufts, nasturtium blossom.", "Stab, Kohlstiele, polierte Stelle, einzelne Salate, Schnittlauchhorste, Kresseblüte."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-23")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
