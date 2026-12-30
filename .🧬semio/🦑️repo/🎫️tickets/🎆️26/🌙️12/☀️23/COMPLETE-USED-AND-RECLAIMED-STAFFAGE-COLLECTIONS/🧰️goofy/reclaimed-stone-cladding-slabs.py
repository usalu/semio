"""🪨 Goofy reclaimed stone cladding slabs: every number placed by hand (rack in rest-pose metres: ahead, up, left; slabs, marks and laths in the frame of their leaning bone: along, up the slab, through the slab).

Usage: python3 reclaimed-stone-cladding-slabs.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-stone-cladding-slabs.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-stone-cladding-slabs"
SOILED, SAWN, TIMBER = "travertine-weathered", "travertine-sawn", "rack-softwood"
TRESTLES = (("rear", 0.1), ("front", 0.8))
SIDES = (("near", -1, "stack-a"), ("far", 1, "stack-b"))


def plate(k, id, bone, sw, mat, v, w, rv, rw, u0=0.0, u1=0.9):
    """🧼 A soap-bar plate in the frame of its leaning bone: centre up the slab and through it, half height, half thickness, from u0 to u1 along."""
    k.own(id, bone, sw, mat, [(u0, v, rv * 0.97, rw * 0.97), (u0 + 0.04, v, rv, rw), (u1 - 0.04, v, rv, rw), (u1, v, rv * 0.97, rw * 0.97)], w=w, exponent=7)


def wedge(k, id, x, sign, rx, outer, inner):
    """🧀 A seat wedge on a sleeper: thick at the outer end, thin towards the post."""
    rows = [(0.428, x, rx * 0.92, outer * 0.9), (0.405, x, rx, outer), (0.185, x, rx, inner), (0.160, x, rx * 0.92, inner * 0.75)]
    k.egg(id, "rack", "shade", TIMBER, "z", [(sign * z, c, a, b) for z, c, a, b in (rows[::-1] if sign > 0 else rows)], exponent=5, cz=0.098)


def lath(k, id, bone, u, w, rows):
    """🥢 A spacer lath between two slabs with a swollen head above their top edges: rows of (up the slab, radius)."""
    k.bend(id, bone, "sunflower", TIMBER, [(*k.world(bone, (u, v, w)), r) for v, r in rows])


def character(k):
    k.pen = 0.10
    for tag, x in TRESTLES:
        k.box("sleeper-" + tag, "rack", "sunflower", TIMBER, x, 0.04, 0.0, 0.05, 0.04, 0.48)
        for side, sign, _ in SIDES:
            wedge(k, "wedge-%s-%s" % (tag, side), x, sign, 0.046, 0.040, 0.008)
            k.bar("post-%s-%s" % (tag, side), "rack", "sunflower", TIMBER, (x, 0.09, sign * 0.126), (x, 0.775, sign * 0.031), 0.032)
    k.box("ridge", "rack", "sunflower", TIMBER, 0.45, 0.81, 0.0, 0.40, 0.03, 0.07)
    for side, sign, _ in SIDES:
        k.box("rail-" + side, "rack", "shade", TIMBER, 0.45, 0.04, sign * 0.39, 0.30, 0.04, 0.03)
    for i, (w, sw, mat) in enumerate(((-0.063, "shade", SOILED), (-0.021, "cream", SAWN), (0.021, "shade", SOILED), (0.063, "cream", SAWN))):
        plate(k, "stock-near-%d" % (i + 1), "stack-a", sw, mat, 0.30, w, 0.30, 0.017)
    for i, (w, sw, mat) in enumerate(((0.084, "cream", SAWN), (0.042, "shade", SOILED), (0.0, "cream", SAWN), (-0.042, "shade", SOILED), (-0.084, "cream", SAWN))):
        plate(k, "stock-far-%d" % (i + 1), "stack-b", sw, mat, 0.30, w, 0.30, 0.017)
    head = [(0.03, 0.004), (0.596, 0.004), (0.612, 0.013), (0.635, 0.016), (0.655, 0.008)]
    for line, u in (("rear", 0.212), ("front", 0.712)):
        for i, w in enumerate((-0.084, -0.042, 0.0, 0.042)):
            lath(k, "lath-near-%s-%d" % (line, i + 1), "stack-a", u, w, head)
        for i, w in enumerate((0.063, 0.021, -0.021, -0.063)):
            lath(k, "lath-far-%s-%d" % (line, i + 1), "stack-b", u, w, head)
    plate(k, "slab", "slab", "cream", SAWN, 0.0, 0.0, 0.30, 0.018)
    plate(k, "soiling", "slab", "shade", SOILED, 0.135, -0.021, 0.155, 0.003, 0.02, 0.88)
    k.own_bead("streak-1", "slab", "shade", SOILED, (0.12, -0.075, -0.021), (0.024, 0.085, 0.003))
    k.own_bead("streak-2", "slab", "shade", SOILED, (0.30, -0.045, -0.021), (0.018, 0.050, 0.003))
    k.own_bead("streak-3", "slab", "shade", SOILED, (0.64, -0.105, -0.021), (0.028, 0.120, 0.003))
    k.own_bead("streak-4", "slab", "shade", SOILED, (0.80, -0.060, -0.021), (0.020, 0.066, 0.003))
    plate(k, "sign-ghost", "slab", "cream", SAWN, 0.110, -0.027, 0.085, 0.003, 0.29, 0.61)
    for i, (u, v) in enumerate(((0.33, 0.165), (0.57, 0.165), (0.33, 0.055), (0.57, 0.055))):
        k.own_bead("drill-hole-%d" % (i + 1), "slab", "ink", SAWN, (u, v, -0.032), (0.014, 0.014, 0.002))
    k.own_bead("chip", "slab", "cream", SAWN, (0.858, 0.262, -0.027), (0.040, 0.036, 0.003))
    k.own_bead("slot-rear", "slab", "ink", SAWN, (0.18, 0.302, 0.0), (0.045, 0.003, 0.008))
    k.own_bead("slot-front", "slab", "ink", SAWN, (0.72, 0.302, 0.0), (0.045, 0.003, 0.008))
    return (
        text("The character: a yellow A-frame rack on two fat sleepers, on each side a pack of cream and cocoa stone bars leaning inwards with yellow lath heads peeping out between them, and in front the one offered slab with cocoa grime dripping from its top edge round the clean cream ghost of a sign with four drill holes.", "Die Figur: ein gelber A-Bock auf zwei dicken Schwellen, auf jeder Seite ein Paket cremeweißer und kakaobrauner Steinriegel, nach innen gelehnt, zwischen denen gelbe Lattenköpfe hervorschauen, und davor die eine angebotene Platte, von deren Oberkante kakaobrauner Schmutz um den sauberen cremeweißen Schatten eines Schildes mit vier Bohrlöchern herabtropft."),
        text("Slabs 34 to 36 mm thick instead of 30 mm (gap 8 mm instead of 12 mm), lath heads swollen to 32 mm and standing 50 mm above the slabs, posts as hoses of 64 mm, drill holes 28 mm instead of 14 mm, anchor slots 16 mm wide instead of 8 mm, chip 80 mm instead of 30 mm; pen 0.10 (0.25 mm contour) so that every slab keeps a core of colour; the outer box is the realistic one.", "Platten 34 bis 36 mm dick statt 30 mm (Fuge 8 mm statt 12 mm), Lattenköpfe auf 32 mm geschwollen und 50 mm über die Platten ragend, Pfosten als Schläuche von 64 mm, Bohrlöcher 28 mm statt 14 mm, Ankerschlitze 16 mm breit statt 8 mm, Abplatzung 80 mm statt 30 mm; Stift 0,10 (0,25 mm Kontur), damit jede Platte einen Farbkern behält; der Außenkasten ist der realistische."),
        text("Every slab is one soap bar, alternately cream (sawn) and cocoa (soiled) so that the joints read; face, core and back are merged. Traces of use on the offered slab: the cocoa soiling as a flat plate over the upper half with four streaks running down, the cream ghost of the removed sign with four ink drill holes, a cream chip at the top corner and two ink anchor slots in the top edge.", "Jede Platte ist ein Seifenstück, abwechselnd cremeweiß (gesägt) und kakaobraun (verschmutzt), damit die Fugen lesbar sind; Sichtfläche, Kern und Rückseite sind verschmolzen. Gebrauchsspuren an der angebotenen Platte: die kakaobraune Verschmutzung als flache Platte über der oberen Hälfte mit vier herablaufenden Schlieren, der cremeweiße Schatten des entfernten Schildes mit vier Bohrlöchern in Tusche, eine cremeweiße Abplatzung an der oberen Ecke und zwei Ankerschlitze in Tusche in der Oberkante."),
        text("Anchor slots of the stock slabs and in the bottom edges, pores of the travertine, saw marks.", "Ankerschlitze der Lagerplatten und in den Unterkanten, Poren des Travertins, Sägespuren."),
    )


def toy(k):
    k.pen = 0.075
    for tag, x in TRESTLES:
        k.box("sleeper-" + tag, "rack", "sunflower", TIMBER, x, 0.04, 0.0, 0.055, 0.04, 0.48)
        for side, sign, _ in SIDES:
            wedge(k, "wedge-%s-%s" % (tag, side), x, sign, 0.050, 0.040, 0.008)
            k.bar("post-%s-%s" % (tag, side), "rack", "sunflower", TIMBER, (x, 0.095, sign * 0.122), (x, 0.770, sign * 0.034), 0.036)
    k.box("ridge", "rack", "sunflower", TIMBER, 0.45, 0.805, 0.0, 0.40, 0.035, 0.07)
    for side, sign, _ in SIDES:
        k.box("rail-" + side, "rack", "shade", TIMBER, 0.45, 0.04, sign * 0.39, 0.30, 0.04, 0.035)
    for i, (w, sw, mat) in enumerate(((-0.056, "shade", SOILED), (-0.002, "cream", SAWN), (0.052, "shade", SOILED))):
        plate(k, "stock-near-%d" % (i + 1), "stack-a", sw, mat, 0.30, w, 0.30, 0.023)
    for i, (w, sw, mat) in enumerate(((0.075, "cream", SAWN), (0.025, "shade", SOILED), (-0.025, "cream", SAWN), (-0.075, "shade", SOILED))):
        plate(k, "stock-far-%d" % (i + 1), "stack-b", sw, mat, 0.30, w, 0.30, 0.021)
    head = [(0.03, 0.005), (0.596, 0.005), (0.615, 0.017), (0.642, 0.021), (0.668, 0.010)]
    for line, u in (("rear", 0.212), ("front", 0.712)):
        lath(k, "lath-near-%s-1" % line, "stack-a", u, -0.081, head)
        lath(k, "lath-near-%s-3" % line, "stack-a", u, 0.025, head)
        lath(k, "lath-far-%s-1" % line, "stack-b", u, 0.050, head)
        lath(k, "lath-far-%s-3" % line, "stack-b", u, -0.050, head)
    plate(k, "slab", "slab", "cream", SAWN, 0.0, 0.0, 0.30, 0.022)
    plate(k, "soiling", "slab", "shade", SOILED, 0.130, -0.025, 0.160, 0.003, 0.02, 0.88)
    k.own_bead("streak-1", "slab", "shade", SOILED, (0.13, -0.085, -0.025), (0.030, 0.100, 0.003))
    k.own_bead("streak-3", "slab", "shade", SOILED, (0.65, -0.115, -0.025), (0.035, 0.130, 0.003))
    k.own_bead("streak-4", "slab", "shade", SOILED, (0.81, -0.065, -0.025), (0.028, 0.080, 0.003))
    plate(k, "sign-ghost", "slab", "cream", SAWN, 0.110, -0.031, 0.090, 0.003, 0.27, 0.63)
    for i, (u, v) in enumerate(((0.33, 0.160), (0.57, 0.160), (0.33, 0.060), (0.57, 0.060))):
        k.own_bead("drill-hole-%d" % (i + 1), "slab", "ink", SAWN, (u, v, -0.036), (0.019, 0.019, 0.002))
    k.own_bead("chip", "slab", "cream", SAWN, (0.848, 0.252, -0.031), (0.050, 0.045, 0.003))
    return (
        text("The toy: the yellow A-frame with a pack of fat stone bars on each side and the offered slab in front, grime, sign ghost and drill holes as at 1:50 with calmer counts.", "Das Spielzeug: der gelbe A-Bock mit einem Paket dicker Steinriegel auf jeder Seite und der angebotenen Platte davor, Schmutz, Schildschatten und Bohrlöcher wie bei 1:50 in ruhigerer Zahl."),
        text("Slabs 42 to 46 mm thick, lath heads 42 mm, posts 72 mm, drill holes 38 mm, chip 100 mm, streaks 56 to 70 mm wide; pen 0.075 (0.19 mm contour): with the library's 0.08 the far pack was more ink than stone.", "Platten 42 bis 46 mm dick, Lattenköpfe 42 mm, Pfosten 72 mm, Bohrlöcher 38 mm, Abplatzung 100 mm, Schlieren 56 bis 70 mm breit; Stift 0,075 (0,19 mm Kontur): mit den 0,08 der Bibliothek war das hintere Paket mehr Tusche als Stein."),
        text("Seven stock slabs stand for nine (three near, four far), eight lath heads for sixteen, three streaks for four. Traces of use: the cocoa soiling with three streaks, the cream sign ghost with its four drill holes and the cream chip at the top corner.", "Sieben Lagerplatten stehen für neun (drei vorn, vier hinten), acht Lattenköpfe für sechzehn, drei Schlieren für vier. Gebrauchsspuren: die kakaobraune Verschmutzung mit drei Schlieren, der cremeweiße Schildschatten mit seinen vier Bohrlöchern und die cremeweiße Abplatzung an der oberen Ecke."),
        text("Anchor slots, the fourth streak and everything omitted at 1:50.", "Ankerschlitze, die vierte Schliere und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.05
    for tag, x in TRESTLES:
        k.box("sleeper-" + tag, "rack", "sunflower", TIMBER, x, 0.04, 0.0, 0.06, 0.04, 0.48)
        for side, sign, _ in SIDES:
            wedge(k, "wedge-%s-%s" % (tag, side), x, sign, 0.055, 0.040, 0.008)
            k.bar("post-%s-%s" % (tag, side), "rack", "sunflower", TIMBER, (x, 0.10, sign * 0.118), (x, 0.765, sign * 0.036), 0.042)
    k.box("ridge", "rack", "sunflower", TIMBER, 0.45, 0.80, 0.0, 0.40, 0.04, 0.075)
    plate(k, "stock-near-1", "stack-a", "shade", SOILED, 0.30, -0.035, 0.30, 0.034)
    plate(k, "stock-near-2", "stack-a", "cream", SAWN, 0.30, 0.037, 0.30, 0.034)
    plate(k, "stock-far-1", "stack-b", "cream", SAWN, 0.30, 0.068, 0.30, 0.030)
    plate(k, "stock-far-2", "stack-b", "shade", SOILED, 0.30, 0.0, 0.30, 0.034)
    plate(k, "stock-far-3", "stack-b", "cream", SAWN, 0.30, -0.068, 0.30, 0.030)
    head = [(0.04, 0.006), (0.590, 0.006), (0.620, 0.024), (0.655, 0.029), (0.690, 0.013)]
    for line, u in (("rear", 0.212), ("front", 0.712)):
        lath(k, "lath-near-%s-1" % line, "stack-a", u, 0.001, head)
        lath(k, "lath-far-%s-1" % line, "stack-b", u, 0.034, head)
    plate(k, "slab", "slab", "cream", SAWN, 0.0, 0.0, 0.30, 0.032)
    plate(k, "soiling", "slab", "shade", SOILED, 0.140, -0.035, 0.150, 0.003, 0.02, 0.88)
    k.own_bead("streak-1", "slab", "shade", SOILED, (0.15, -0.080, -0.035), (0.040, 0.110, 0.003))
    k.own_bead("streak-3", "slab", "shade", SOILED, (0.70, -0.110, -0.035), (0.045, 0.140, 0.003))
    plate(k, "sign-ghost", "slab", "cream", SAWN, 0.120, -0.041, 0.100, 0.003, 0.25, 0.65)
    k.own_bead("drill-hole-1", "slab", "ink", SAWN, (0.34, 0.120, -0.046), (0.026, 0.026, 0.002))
    k.own_bead("drill-hole-2", "slab", "ink", SAWN, (0.56, 0.120, -0.046), (0.026, 0.026, 0.002))
    return (
        text("The pictogram: a yellow A with three fat stone bars on each side; the front bar wears a cocoa bib with two drips and a cream patch with two black dots.", "Das Piktogramm: ein gelbes A mit drei dicken Steinriegeln auf jeder Seite; der vordere Riegel trägt ein kakaobraunes Lätzchen mit zwei Tropfen und einen cremeweißen Fleck mit zwei schwarzen Punkten."),
        text("Slabs 60 to 68 mm thick (twice), lath heads 58 mm, posts 84 mm, drill holes 52 mm, streaks 80 to 90 mm wide, sign ghost 400 by 200 mm; pen 0.05 (0.125 mm contour), because with the library's 0.06 the packs printed as ink blocks in front view and plan.", "Platten 60 bis 68 mm dick (doppelt), Lattenköpfe 58 mm, Pfosten 84 mm, Bohrlöcher 52 mm, Schlieren 80 bis 90 mm breit, Schildschatten 400 mal 200 mm; Stift 0,05 (0,125 mm Kontur), weil die Pakete mit den 0,06 der Bibliothek in Vorderansicht und Grundriss als Tuscheblöcke druckten."),
        text("Five stock slabs stand for nine (two near, three far), four lath heads for sixteen, two drill holes for four. Traces of use: the cocoa soiling with two streaks and the cream sign ghost with two drill holes.", "Fünf Lagerplatten stehen für neun (zwei vorn, drei hinten), vier Lattenköpfe für sechzehn, zwei Bohrlöcher für vier. Gebrauchsspuren: die kakaobraune Verschmutzung mit zwei Schlieren und der cremeweiße Schildschatten mit zwei Bohrlöchern."),
        text("Base rails, chip and everything omitted at 1:100.", "Fußriegel, Abplatzung und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    for tag, x in TRESTLES:
        k.box("sleeper-" + tag, "rack", "sunflower", TIMBER, x, 0.06, 0.0, 0.065, 0.06, 0.48)
        for side, sign, _ in SIDES:
            k.bar("post-%s-%s" % (tag, side), "rack", "sunflower", TIMBER, (x, 0.15, sign * 0.115), (x, 0.745, sign * 0.045), 0.050)
    k.box("ridge", "rack", "sunflower", TIMBER, 0.45, 0.795, 0.0, 0.40, 0.045, 0.08)
    plate(k, "stock-near-1", "stack-a", "shade", SOILED, 0.30, 0.012, 0.30, 0.062)
    plate(k, "stock-far-1", "stack-b", "cream", SAWN, 0.30, 0.050, 0.30, 0.050)
    plate(k, "stock-far-2", "stack-b", "shade", SOILED, 0.30, -0.052, 0.30, 0.048)
    plate(k, "slab", "slab", "cream", SAWN, 0.0, 0.0, 0.30, 0.050)
    plate(k, "soiling", "slab", "shade", SOILED, 0.100, -0.054, 0.190, 0.004, 0.02, 0.88)
    plate(k, "sign-ghost", "slab", "cream", SAWN, 0.110, -0.062, 0.120, 0.004, 0.20, 0.70)
    k.own_bead("drill-hole-1", "slab", "ink", SAWN, (0.45, 0.110, -0.069), (0.045, 0.045, 0.003))
    return (
        text("The confetti: two cream and two cocoa stone bars leaning on a yellow A, the front one with a cocoa bib, a cream patch and one black dot.", "Das Konfetti: zwei cremeweiße und zwei kakaobraune Steinriegel an einem gelben A, der vordere mit kakaobraunem Lätzchen, cremeweißem Fleck und einem schwarzen Punkt."),
        text("Slabs 96 to 124 mm thick (each stands for two to three), posts 100 mm, sleepers 130 mm wide and 120 mm high, sign ghost 500 by 240 mm, the drill hole a dot of 90 mm; pen 0.04 (0.1 mm contour, the thinnest that prints): the rack is 1.8 mm long on paper.", "Platten 96 bis 124 mm dick (jede steht für zwei bis drei), Pfosten 100 mm, Schwellen 130 mm breit und 120 mm hoch, Schildschatten 500 mal 240 mm, das Bohrloch ein Punkt von 90 mm; Stift 0,04 (0,1 mm Kontur, die dünnste druckbare): der Bock ist auf dem Papier 1,8 mm lang."),
        text("Each pack is one cream and one cocoa bar, the seat wedges are merged into the raised sleepers, the four drill holes into one dot. The one trace of use that survives is the cream ghost of the sign on the soiled face.", "Jedes Paket ist ein cremeweißer und ein kakaobrauner Riegel, die Sitzkeile sind mit den erhöhten Schwellen verschmolzen, die vier Bohrlöcher zu einem Punkt. Als einzige Gebrauchsspur bleibt der cremeweiße Schildschatten auf der verschmutzten Sichtfläche."),
        text("Laths, streaks and everything omitted at 1:200.", "Latten, Schlieren und alles bei 1:200 Weggelassene."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for solid in k.solids:
        id = solid["id"]
        if solid["bone"] == "slab" and id != "slab":
            k.near[id].update(e=0.15 + (0.02 if id.startswith(("sign", "chip")) else 0.04 if id.startswith("drill") else 0.0), f=0.5, p=0.4)
        elif id.startswith(("stock", "slab")):
            k.near[id].update(f=0.45)
        elif id.startswith("lath"):
            k.near[id].update(p=0.3)
        elif id.startswith("post"):
            k.near[id].update(p=-0.1)
        elif id == "ridge":
            k.near[id].update(f=0.4)
        elif id.endswith("-near") and id.startswith("wedge"):
            k.near[id].update(e=0.1)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
