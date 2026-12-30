"""🧺 Goofy used clothes airer: every number placed by hand (basket and linen: rest-pose metres ahead, up, left; the linen lies in the basket at rest and hangs with its low `left` end up; rack, wings and legs: metres in the frame of their bone, along, normal, lateral).

Usage: python3 used-clothes-airer.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-clothes-airer.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import X, Z
from objects_board import Board, text

SLUG = "🪑️objects/used-clothes-airer"
STEEL, RAIL, PLASTIC, BASKET, TAPE, ZINC, PEG, RUST = "steel-coated", "wire-pvc", "pp-yellowed", "pp-basket", "cloth-tape", "zinc-steel", "beech-peg", "rust"
TEA, TERRY, PERCALE = "cotton-woven", "cotton-terry", "cotton-percale"
SIDES = (("right", -1), ("left", 1))
LINEN = {"tea-towel-1": ("cherry", TEA), "tea-towel-2": ("sunflower", TEA), "tea-towel-3": ("cherry", TEA), "guest-towel-1": ("sky", TERRY), "guest-towel-2": ("sky", TERRY), "pillowcase": ("cream", PERCALE)}


def tube(k, id, bone, sw, mat, p, q, r0, r1=None):
    """🌭 A hose between two points of the frame of its bone, tapering from r0 to r1."""
    k.bar(id, bone, sw, mat, k.world(bone, p), k.world(bone, q), r0, r1)


def bow(k, id, bone, u0, u1, w, v, c, r0, r1):
    """🧲 A U of hose in the plane of its bone: from u0 out to the crossbar at u1 and back, half width w, corner cut c, radius r0 at the ends and r1 at the bar."""
    s = 1 if u1 > u0 else -1
    k.own_bend(id, bone, "sky", STEEL, [(u0, v, -w, r0), (u1 - s * c, v, -w, r1), (u1 - s * c * 0.3, v, -w + c * 0.3, r1), (u1, v, -w + c, r1), (u1, v, w - c, r1), (u1 - s * c * 0.3, v, w - c * 0.3, r1), (u1 - s * c, v, w, r1), (u0, v, w, r0)])


def leg(k, bone, u0, u1, w, seam, c, r0, r1):
    """🦵 A leg frame in two hoses, so each side stands at its own depth: the right side with the floor bar as far as the seam under the left foot, and the left side with its corner."""
    s = 1 if u1 > u0 else -1
    k.own_bend(bone + "-right", bone, "sky", STEEL, [(u0, 0.0, -w, r0), (u1 - s * c, 0.0, -w, r1), (u1 - s * c * 0.3, 0.0, -w + c * 0.3, r1), (u1, 0.0, -w + c, r1), (u1, 0.0, seam, r1)])
    k.own_bend(bone + "-left", bone, "sky", STEEL, [(u0, 0.0, w, r0), (u1 - s * c, 0.0, w, r1), (u1 - s * c * 0.3, 0.0, w - c * 0.3, r1), (u1, 0.0, w - c, r1), (u1, 0.0, seam, r1)])


def dip(k, id, bone, u0, u1, w, v0, v1, c, r0, r1):
    """🛷 A U of hose whose arms run at depth v0 and whose crossbar at u1 lies at depth v1, so that folded the arms vanish in the side band and only the bar crosses the rails."""
    s = 1 if u1 > u0 else -1
    k.own_bend(id, bone, "sky", STEEL, [(u0, v0, -w, r0), (u1 - s * c, v0, -w, r0), (u1 - s * c * 0.3, v1, -w + c * 0.3, r1), (u1, v1, -w + c, r1), (u1, v1, w - c, r1), (u1 - s * c * 0.3, v1, w - c * 0.3, r1), (u1 - s * c, v0, w, r0), (u0, v0, w, r0)])


def wall(k, id, rows):
    """🧱 One leaning wall of the basket: rows of (up, centre ahead, centre left, half ahead, half left)."""
    q = k.rotation("basket", X, Z)
    sections = [{"at": k.point("basket", (x, y, z)), "rx": rx, "ry": rz, "exponent": 7, "rotation": q} for y, x, z, rx, rz in rows]
    mid = tuple(sum(r[i] for r in rows) / len(rows) for i in (1, 0, 2))
    k._both(id, "basket", "grass", BASKET, "body", sections, mid, None)


def cloth(k, id, y, x, rows, exponent=4):
    """🧻 One piece of linen lying at height y about x: rows of (left, half length, half thickness) from the edge that hangs over the rail to the hem."""
    sw, mat = LINEN[id]
    k.egg(id, id, sw, mat, "z", [(z, x, rx, ry) for z, rx, ry in rows], exponent=exponent, cz=y)


def character(k):
    k.pen = 0.05
    k.box("basket-floor", "basket", "grass", BASKET, -0.160, 0.009, 0.0665, 0.275, 0.009, 0.186)
    wall(k, "basket-wall-front", [(0.006, 0.106, 0.0665, 0.011, 0.180), (0.090, 0.124, 0.0665, 0.012, 0.192), (0.180, 0.137, 0.0665, 0.012, 0.202), (0.250, 0.143, 0.0665, 0.011, 0.206)])
    wall(k, "basket-wall-back", [(0.006, -0.426, 0.0665, 0.011, 0.180), (0.090, -0.444, 0.0665, 0.012, 0.192), (0.180, -0.457, 0.0665, 0.012, 0.202), (0.250, -0.463, 0.0665, 0.011, 0.206)])
    wall(k, "basket-wall-right", [(0.006, -0.160, -0.1100, 0.270, 0.011), (0.090, -0.160, -0.1240, 0.288, 0.012), (0.180, -0.160, -0.1340, 0.300, 0.012), (0.250, -0.160, -0.1385, 0.305, 0.010)])
    wall(k, "basket-wall-left", [(0.006, -0.160, 0.2430, 0.270, 0.011), (0.090, -0.160, 0.2570, 0.288, 0.012), (0.180, -0.160, 0.2670, 0.300, 0.012), (0.250, -0.160, 0.2715, 0.305, 0.010)])
    k.bar("basket-rim-front", "basket", "grass", BASKET, (0.142, 0.255, -0.120), (0.142, 0.255, 0.253), 0.016)
    k.bar("basket-rim-back", "basket", "grass", BASKET, (-0.462, 0.255, -0.120), (-0.462, 0.255, 0.253), 0.016)
    k.bar("basket-rim-right", "basket", "grass", BASKET, (-0.445, 0.255, -0.136), (0.125, 0.255, -0.136), 0.016)
    k.bar("basket-rim-left", "basket", "grass", BASKET, (-0.445, 0.255, 0.269), (0.125, 0.255, 0.269), 0.016)
    k.bead("rim-chip", "basket", "cream", BASKET, (-0.035, 0.260, 0.276), (0.034, 0.014, 0.010))
    k.bead("grip-hole", "basket", "ink", BASKET, (0.150, 0.195, 0.0665), (0.006, 0.017, 0.055))
    for tag, z in (("1", -0.020), ("2", 0.0665), ("3", 0.153)):
        k.bead("vent-" + tag, "basket", "ink", BASKET, (0.133, 0.100, z), (0.006, 0.034, 0.010))
    cloth(k, "tea-towel-1", 0.034, -0.160, [(-0.120, 0.225, 0.010), (-0.106, 0.240, 0.017), (-0.085, 0.244, 0.013), (0.020, 0.248, 0.009), (0.140, 0.252, 0.009), (0.236, 0.246, 0.011)])
    cloth(k, "guest-towel-1", 0.053, -0.240, [(-0.040, 0.135, 0.010), (-0.026, 0.148, 0.019), (-0.004, 0.150, 0.015), (0.080, 0.146, 0.012), (0.160, 0.150, 0.012), (0.218, 0.146, 0.014)])
    cloth(k, "pillowcase", 0.069, -0.190, [(-0.075, 0.185, 0.010), (-0.061, 0.198, 0.018), (-0.038, 0.200, 0.014), (0.060, 0.204, 0.013), (0.170, 0.208, 0.014), (0.232, 0.200, 0.010)])
    cloth(k, "tea-towel-2", 0.086, -0.160, [(-0.120, 0.225, 0.010), (-0.106, 0.240, 0.017), (-0.085, 0.244, 0.013), (0.020, 0.250, 0.009), (0.140, 0.246, 0.009), (0.236, 0.252, 0.011)])
    cloth(k, "tea-towel-3", 0.104, -0.160, [(-0.120, 0.225, 0.010), (-0.106, 0.240, 0.017), (-0.085, 0.244, 0.013), (0.020, 0.246, 0.009), (0.140, 0.252, 0.009), (0.236, 0.246, 0.011)])
    for tag, id, y in (("1", "tea-towel-1", 0.034), ("3", "tea-towel-3", 0.104)):
        k.egg("stripe-" + tag, id, "cream", TEA, "z", [(0.166, -0.160, 0.253, 0.0115), (0.174, -0.160, 0.255, 0.0125), (0.196, -0.160, 0.255, 0.0125), (0.204, -0.160, 0.252, 0.0125)], exponent=4, cz=y)
    cloth(k, "guest-towel-2", 0.121, -0.090, [(-0.100, 0.135, 0.010), (-0.086, 0.148, 0.019), (-0.064, 0.150, 0.015), (0.020, 0.146, 0.012), (0.100, 0.150, 0.012), (0.158, 0.146, 0.014)])
    for side, s in SIDES:
        tube(k, "rack-side-" + side, "airer", "sky", STEEL, (-0.495, 0.0, s * 0.262), (0.495, 0.0, s * 0.262), 0.016)
    for end, s in (("a", -1), ("b", 1)):
        tube(k, "rack-end-" + end, "airer", "sky", STEEL, (s * 0.508, 0.0, -0.246), (s * 0.508, 0.0, 0.246), 0.016)
    k.own_bend("rack-rail-sag", "airer", "cream", RAIL, [(-0.495, 0.000, -0.216, 0.009), (-0.300, -0.012, -0.214, 0.010), (-0.120, -0.034, -0.210, 0.011), (0.040, -0.040, -0.208, 0.011), (0.220, -0.026, -0.211, 0.010), (0.380, -0.008, -0.215, 0.009), (0.495, 0.000, -0.216, 0.009)])
    for tag, w in (("2", -0.144), ("3", -0.072), ("4", 0.0), ("5", 0.072), ("6", 0.144), ("7", 0.216)):
        tube(k, "rack-rail-" + tag, "airer", "cream", RAIL, (-0.495, 0.0, w), (0.495, 0.0, w), 0.010)
    k.own_bead("rust-end", "airer", "cherry", RUST, (0.508, 0.0, 0.108), (0.021, 0.021, 0.058))
    k.own_bead("rust-rail", "airer", "cherry", RUST, (0.455, 0.0, 0.144), (0.034, 0.014, 0.014))
    for tag, u, w in (("1", 0.270, 0.216), ("2", 0.325, 0.216), ("3", -0.100, -0.144)):
        tube(k, "peg-" + tag, "airer", "shade", PEG, (u, 0.014, w), (u, -0.066, w), 0.009, 0.013)
    for side, s in SIDES:
        k.own_bead("pivot-" + side, "airer", "sunflower", PLASTIC, (-0.360, -0.010, s * 0.250), (0.030, 0.032, 0.030))
    for wing, q, rails in (("wing-a", 0.014, (-0.180, -0.108, -0.036, 0.036, 0.108)), ("wing-b", -0.014, (-0.180, -0.108, -0.036, 0.036, 0.108, 0.180))):
        bow(k, wing + "-bow", wing, 0.015, 0.362, 0.250, q, 0.045, 0.013, 0.013)
        tube(k, wing + "-rod", wing, "sky", STEEL, (0.030, q, -0.240), (0.030, q, 0.240), 0.009)
        for i, w in enumerate(rails, 1):
            tube(k, "%s-rail-%d" % (wing, i), wing, "cream", RAIL, (0.036, q, w), (0.356, q, w), 0.009)
        for side, s in SIDES:
            k.own_wheel(wing + "-hinge-" + side, wing, "sunflower", PLASTIC, (0.008, 0.0, s * 0.258), 0.030, 0.026)
    leg(k, "leg-a", 0.0, 1.1100, 0.240, 0.145, 0.050, 0.013, 0.015)
    leg(k, "leg-b", 0.5289, -0.5510, 0.214, 0.125, 0.050, 0.013, 0.015)
    tube(k, "leg-a-foot-right", "leg-a", "ink", TAPE, (1.1060, 0.0, -0.190), (1.1060, 0.0, -0.100), 0.023)
    tube(k, "leg-a-foot-left", "leg-a", "sunflower", PLASTIC, (1.1100, 0.0, 0.110), (1.1100, 0.0, 0.180), 0.020)
    tube(k, "tape-wrap", "leg-a", "ink", TAPE, (0.300, 0.0, -0.240), (0.370, 0.0, -0.240), 0.019)
    for side, s in SIDES:
        tube(k, "leg-b-foot-" + side, "leg-b", "sunflower", PLASTIC, (-0.5510, 0.0, s * 0.090), (-0.5510, 0.0, s * 0.160), 0.020)
        k.own_bead("rivet-" + side, "leg-a", "cream", ZINC, (0.5589, 0.0, s * 0.230), (0.020, 0.020, 0.034))
        k.own_bead("catch-" + side, "leg-b", "sunflower", PLASTIC, (0.542, 0.010, s * 0.234), (0.026, 0.020, 0.032))
    return (
        text("The character: a pack of sky-blue sausage tubes with cream rails and fat yellow knuckles stands on its long edge and leans against a bulging green laundry basket, from which cherry, blue and yellow cloths peep; set up, it is a long flat tray of rails with two wings on a big blue X, hung with thick bright towels like a row of flags.", "Die Figur: ein Paket aus himmelblauen Wurstrohren mit cremeweißen Stäben und dicken gelben Gelenkknöpfen steht auf seiner Längskante und lehnt an einem bauchigen grünen Wäschekorb, aus dem kirschrote, blaue und gelbe Tücher schauen; aufgestellt ist es ein langes flaches Tablett aus Stäben mit zwei Flügeln auf einem großen blauen X, behängt mit dicken bunten Tüchern wie mit einer Fahnenreihe."),
        text("Rack tubes 32 mm instead of 20 mm, rails 20 mm instead of 4.5 mm and therefore seven on the rack and six on a wing, hinge knuckles 60 mm across, cloths 18 to 38 mm thick with a swollen roll over the rail, basket wall 24 mm with a 32 mm rim roll, the sagging rail hangs 40 mm instead of 14 mm; the outer box is the realistic one. Pen 0.05 (0.125 mm contour), because the rails are the figure.", "Gestellrohre 32 mm statt 20 mm, Stäbe 20 mm statt 4,5 mm und darum sieben am Gestell und sechs an einem Flügel, Gelenkknöpfe 60 mm breit, Tücher 18 bis 38 mm dick mit geschwollenem Wulst über dem Stab, Korbwand 24 mm mit einem Randwulst von 32 mm, der durchhängende Stab hängt 40 mm statt 14 mm; der Außenkasten ist der realistische. Stift 0,05 (0,125 mm Kontur), weil die Stäbe die Figur sind."),
        text("Each wing is one bent hose, each leg frame two that meet under a foot; the wing rails lie in the gaps of the rack rails, so the folded pack stays striped. The basket is hollow: a floor, four leaning walls and a rim roll. Traces of use: the black tape foot and tape winding on the front leg, the missing sixth rail of the left wing, the sagging outer rail, cherry rust on the rack end and one rail, three cocoa pegs left hanging and the cream chip in the rim.", "Jeder Flügel ist ein gebogener Schlauch, jeder Beinrahmen zwei, die sich unter einem Fuß treffen; die Flügelstäbe liegen in den Lücken der Gestellstäbe, so bleibt das geklappte Paket gestreift. Der Korb ist hohl: ein Boden, vier schräge Wände und ein Randwulst. Gebrauchsspuren: der schwarze Fuß aus Klebeband und die Bandwicklung am vorderen Bein, der fehlende sechste Stab des linken Flügels, der durchhängende Außenstab, kirschroter Rost am Gestellende und an einem Stab, drei vergessene kakaobraune Klammern und die cremeweiße Kerbe im Rand."),
        text("Four of the eleven rack rails and four of the ten rails of a wing, the cable tie, slots in the long sides of the basket, the weave of the terry.", "Vier der elf Gestellstäbe und vier der zehn Stäbe eines Flügels, der Kabelbinder, Schlitze in den Längsseiten des Korbs, die Struktur des Frottees."),
    )


def toy(k):
    k.pen = 0.04
    k.box("basket-floor", "basket", "grass", BASKET, -0.160, 0.010, 0.0665, 0.275, 0.010, 0.186)
    wall(k, "basket-wall-front", [(0.006, 0.098, 0.0665, 0.017, 0.180), (0.110, 0.124, 0.0665, 0.018, 0.196), (0.230, 0.138, 0.0665, 0.020, 0.212), (0.270, 0.138, 0.0665, 0.018, 0.208)])
    wall(k, "basket-wall-back", [(0.006, -0.418, 0.0665, 0.017, 0.180), (0.110, -0.444, 0.0665, 0.018, 0.196), (0.230, -0.458, 0.0665, 0.020, 0.212), (0.270, -0.458, 0.0665, 0.018, 0.208)])
    wall(k, "basket-wall-right", [(0.006, -0.160, -0.1020, 0.270, 0.017), (0.110, -0.160, -0.1220, 0.292, 0.018), (0.230, -0.160, -0.1315, 0.312, 0.020), (0.270, -0.160, -0.1315, 0.308, 0.018)])
    wall(k, "basket-wall-left", [(0.006, -0.160, 0.2350, 0.270, 0.017), (0.110, -0.160, 0.2550, 0.292, 0.018), (0.230, -0.160, 0.2645, 0.312, 0.020), (0.270, -0.160, 0.2645, 0.308, 0.018)])
    k.bead("grip-hole", "basket", "ink", BASKET, (0.156, 0.185, 0.0665), (0.007, 0.024, 0.065))
    cloth(k, "guest-towel-1", 0.022, -0.240, [(-0.042, 0.135, 0.012), (-0.026, 0.148, 0.021), (0.000, 0.150, 0.016), (0.100, 0.146, 0.015), (0.216, 0.148, 0.018)])
    cloth(k, "tea-towel-1", 0.036, -0.160, [(-0.106, 0.220, 0.012), (-0.092, 0.236, 0.022), (-0.066, 0.240, 0.016), (0.060, 0.244, 0.013), (0.226, 0.240, 0.015)])
    cloth(k, "tea-towel-2", 0.041, -0.160, [(-0.106, 0.220, 0.012), (-0.092, 0.236, 0.022), (-0.066, 0.240, 0.016), (0.060, 0.246, 0.013), (0.226, 0.242, 0.015)])
    cloth(k, "pillowcase", 0.074, -0.190, [(-0.077, 0.185, 0.012), (-0.061, 0.198, 0.023), (-0.034, 0.200, 0.017), (0.080, 0.206, 0.016), (0.226, 0.198, 0.014)])
    cloth(k, "tea-towel-3", 0.087, -0.160, [(-0.106, 0.220, 0.012), (-0.092, 0.236, 0.022), (-0.066, 0.240, 0.016), (0.060, 0.244, 0.013), (0.226, 0.240, 0.015)])
    k.egg("stripe-3", "tea-towel-3", "cream", TEA, "z", [(0.140, -0.160, 0.246, 0.0165), (0.150, -0.160, 0.248, 0.0180), (0.182, -0.160, 0.248, 0.0180), (0.192, -0.160, 0.246, 0.0180)], exponent=4, cz=0.087)
    cloth(k, "guest-towel-2", 0.112, -0.090, [(-0.102, 0.135, 0.012), (-0.086, 0.148, 0.023), (-0.060, 0.150, 0.016), (0.040, 0.146, 0.015), (0.156, 0.148, 0.018)])
    for side, s in SIDES:
        tube(k, "rack-side-" + side, "airer", "sky", STEEL, (-0.490, 0.0, s * 0.258), (0.490, 0.0, s * 0.258), 0.020)
    for end, s in (("a", -1), ("b", 1)):
        tube(k, "rack-end-" + end, "airer", "sky", STEEL, (s * 0.505, 0.0, -0.240), (s * 0.505, 0.0, 0.240), 0.020)
    k.own_bend("rack-rail-sag", "airer", "cream", RAIL, [(-0.490, 0.000, -0.200, 0.013), (-0.260, -0.022, -0.198, 0.014), (0.000, -0.048, -0.194, 0.015), (0.260, -0.022, -0.198, 0.014), (0.490, 0.000, -0.200, 0.013)])
    for tag, w in (("2", -0.100), ("3", 0.0), ("4", 0.100), ("5", 0.200)):
        tube(k, "rack-rail-" + tag, "airer", "cream", RAIL, (-0.490, 0.0, w), (0.490, 0.0, w), 0.014)
    k.own_bead("rust-end", "airer", "cherry", RUST, (0.505, 0.0, 0.100), (0.027, 0.027, 0.070))
    for side, s in SIDES:
        k.own_bead("pivot-" + side, "airer", "sunflower", PLASTIC, (-0.360, -0.010, s * 0.246), (0.036, 0.036, 0.036))
    for wing, q, rails in (("wing-a", 0.016, (-0.150, -0.045, 0.060)), ("wing-b", -0.016, (-0.150, -0.050, 0.050, 0.150))):
        bow(k, wing + "-bow", wing, 0.015, 0.358, 0.246, q, 0.055, 0.017, 0.017)
        tube(k, wing + "-rod", wing, "sky", STEEL, (0.038, q, -0.236), (0.038, q, 0.236), 0.014)
        for i, w in enumerate(rails, 1):
            tube(k, "%s-rail-%d" % (wing, i), wing, "cream", RAIL, (0.048, q, w), (0.350, q, w), 0.014)
        for side, s in SIDES:
            k.own_wheel(wing + "-hinge-" + side, wing, "sunflower", PLASTIC, (0.014, 0.0, s * 0.250), 0.037, 0.032)
    leg(k, "leg-a", 0.0, 1.1040, 0.236, 0.138, 0.060, 0.016, 0.019)
    leg(k, "leg-b", 0.5289, -0.5450, 0.206, 0.118, 0.060, 0.016, 0.019)
    tube(k, "leg-a-foot-right", "leg-a", "ink", TAPE, (1.0980, 0.0, -0.185), (1.0980, 0.0, -0.095), 0.029)
    tube(k, "leg-a-foot-left", "leg-a", "sunflower", PLASTIC, (1.1040, 0.0, 0.100), (1.1040, 0.0, 0.175), 0.026)
    for side, s in SIDES:
        tube(k, "leg-b-foot-" + side, "leg-b", "sunflower", PLASTIC, (-0.5450, 0.0, s * 0.085), (-0.5450, 0.0, s * 0.150), 0.026)
        k.own_bead("rivet-" + side, "leg-a", "cream", ZINC, (0.5589, 0.0, s * 0.224), (0.026, 0.026, 0.040))
        k.own_bead("catch-" + side, "leg-b", "sunflower", PLASTIC, (0.540, 0.006, s * 0.226), (0.032, 0.024, 0.036))
    return (
        text("The toy: the striped blue and cream pack with four yellow knuckles leans on the green basket full of cloths; opened, five fat rails, two wings and a blue X with yellow feet, one of them black.", "Das Spielzeug: das blau-cremeweiß gestreifte Paket mit vier gelben Knöpfen lehnt am grünen Korb voller Tücher; aufgeklappt fünf fette Stäbe, zwei Flügel und ein blaues X mit gelben Füßen, einer davon schwarz."),
        text("Rack tubes 40 mm, rails 28 mm, leg hoses 32 mm swelling to 38 mm at the floor bar, knuckles 74 mm, feet 52 mm, basket walls 36 to 40 mm thick with a swollen edge, cloths 26 to 46 mm; pen 0.04 (0.1 mm contour).", "Gestellrohre 40 mm, Stäbe 28 mm, Beinschläuche 32 mm, an der Bodenstange auf 38 mm geschwollen, Knöpfe 74 mm, Füße 52 mm, Korbwände 36 bis 40 mm dick mit geschwollener Kante, Tücher 26 bis 46 mm; Stift 0,04 (0,1 mm Kontur)."),
        text("Five rails stand for eleven on the rack, four for ten on a wing; the rim is merged into the basket walls. Traces of use: the black tape foot, the missing rail of the left wing, the sagging outer rail and the rust on the rack end.", "Fünf Stäbe stehen für elf am Gestell, vier für zehn an einem Flügel; der Rand ist mit den Korbwänden verschmolzen. Gebrauchsspuren: der schwarze Fuß aus Klebeband, der fehlende Stab des linken Flügels, der durchhängende Außenstab und der Rost am Gestellende."),
        text("Pegs, tape winding, rust on the rail, basket slots and rim chip, the stripe of the first towel and everything omitted at 1:50.", "Klammern, Bandwicklung, Rost am Stab, Korbschlitze und Kerbe im Rand, der Streifen des ersten Tuchs und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.04
    k.box("basket-floor", "basket", "grass", BASKET, -0.160, 0.011, 0.0665, 0.272, 0.011, 0.184)
    wall(k, "basket-wall-front", [(0.006, 0.090, 0.0665, 0.024, 0.178), (0.130, 0.120, 0.0665, 0.026, 0.202), (0.235, 0.130, 0.0665, 0.028, 0.214), (0.272, 0.130, 0.0665, 0.025, 0.208)])
    wall(k, "basket-wall-back", [(0.006, -0.410, 0.0665, 0.024, 0.178), (0.130, -0.440, 0.0665, 0.026, 0.202), (0.235, -0.450, 0.0665, 0.028, 0.214), (0.272, -0.450, 0.0665, 0.025, 0.208)])
    wall(k, "basket-wall-right", [(0.006, -0.160, -0.0950, 0.268, 0.024), (0.130, -0.160, -0.1150, 0.298, 0.026), (0.235, -0.160, -0.1235, 0.316, 0.028), (0.272, -0.160, -0.1235, 0.308, 0.025)])
    wall(k, "basket-wall-left", [(0.006, -0.160, 0.2280, 0.268, 0.024), (0.130, -0.160, 0.2480, 0.298, 0.026), (0.235, -0.160, 0.2565, 0.316, 0.028), (0.272, -0.160, 0.2565, 0.308, 0.025)])
    cloth(k, "guest-towel-1", 0.027, -0.240, [(-0.044, 0.130, 0.014), (-0.026, 0.146, 0.027), (0.006, 0.148, 0.019), (0.214, 0.148, 0.021)])
    cloth(k, "tea-towel-1", 0.027, -0.160, [(-0.092, 0.210, 0.014), (-0.074, 0.226, 0.027), (-0.044, 0.230, 0.020), (0.214, 0.232, 0.020)])
    cloth(k, "tea-towel-2", 0.028, -0.160, [(-0.092, 0.210, 0.014), (-0.074, 0.226, 0.027), (-0.044, 0.230, 0.020), (0.214, 0.232, 0.020)])
    cloth(k, "pillowcase", 0.036, -0.190, [(-0.080, 0.180, 0.014), (-0.062, 0.194, 0.027), (-0.030, 0.196, 0.021), (0.214, 0.200, 0.021)])
    cloth(k, "tea-towel-3", 0.098, -0.160, [(-0.092, 0.210, 0.014), (-0.074, 0.226, 0.027), (-0.044, 0.230, 0.020), (0.214, 0.232, 0.020)])
    cloth(k, "guest-towel-2", 0.130, -0.090, [(-0.084, 0.130, 0.014), (-0.066, 0.146, 0.027), (-0.036, 0.148, 0.020), (0.154, 0.148, 0.022)])
    for side, s in SIDES:
        k.own("rack-side-" + side, "airer", "sky", STEEL, [(-0.478, 0.0, 0.038, 0.040), (-0.462, 0.0, 0.046, 0.048), (0.462, 0.0, 0.046, 0.048), (0.478, 0.0, 0.038, 0.040)], w=s * 0.231, exponent=4)
    for end, s in (("a", -1), ("b", 1)):
        tube(k, "rack-end-" + end, "airer", "sky", STEEL, (s * 0.500, 0.0, -0.205), (s * 0.500, 0.0, 0.205), 0.042)
    for tag, w in (("1", -0.110), ("2", 0.0), ("3", 0.110)):
        tube(k, "rack-rail-" + tag, "airer", "cream", RAIL, (-0.480, 0.0, w), (0.480, 0.0, w), 0.031)
    for wing, q, d, rails in (("wing-a", -0.010, 0.010, (0.0, 0.110)), ("wing-b", 0.010, -0.010, (-0.110, 0.0, 0.110))):
        dip(k, wing + "-bow", wing, 0.015, 0.350, 0.234, q, d, 0.050, 0.027, 0.026)
        for i, w in enumerate(rails, 1):
            tube(k, "%s-rail-%d" % (wing, i), wing, "cream", RAIL, (0.056, q, w), (0.330, q, w), 0.028)
        for side, s in SIDES:
            k.own_wheel(wing + "-hinge-" + side, wing, "sunflower", PLASTIC, (0.022, q, s * 0.234), 0.052, 0.042)
    dip(k, "leg-a-bow", "leg-a", 0.0, 1.0940, 0.222, 0.020, 0.022, 0.048, 0.028, 0.042)
    dip(k, "leg-b-bow", "leg-b", 0.5120, -0.5250, 0.222, 0.020, 0.0, 0.042, 0.023, 0.025)
    k.own_bead("leg-a-foot-right", "leg-a", "ink", TAPE, (1.0940, 0.022, -0.120), (0.046, 0.046, 0.062))
    k.own_bead("leg-a-foot-left", "leg-a", "sunflower", PLASTIC, (1.0940, 0.022, 0.120), (0.046, 0.046, 0.056))
    for side, s in SIDES:
        k.own_bead("leg-b-foot-" + side, "leg-b", "sunflower", PLASTIC, (-0.5250, 0.0, s * 0.110), (0.040, 0.038, 0.035))
    return (
        text("The pictogram: a fat blue frame with three cream bars and yellow ball knuckles leaning on a green tub; opened, a flat grid with two wings on an X with ball feet, one of them black.", "Das Piktogramm: ein fetter blauer Rahmen mit drei cremeweißen Balken und gelben Kugelgelenken lehnt an einem grünen Kübel; aufgeklappt ein flaches Gitter mit zwei Flügeln auf einem X mit Kugelfüßen, einer davon schwarz."),
        text("Side bands of the rack 96 mm wide and 92 mm thick, end tubes 84 mm, rails 62 mm on the rack and 56 mm on the wings (true 4.5 mm), leg hoses 46 to 56 mm with the front floor bar swollen to 84 mm, knuckles 104 mm, ball feet 76 to 92 mm, basket walls 50 to 56 mm, cloths 40 to 54 mm; pen 0.04 (0.1 mm contour).", "Seitenbänder des Gestells 96 mm breit und 92 mm dick, Endrohre 84 mm, Stäbe 62 mm am Gestell und 56 mm an den Flügeln (wahr 4,5 mm), Beinschläuche 46 bis 56 mm, die vordere Bodenstange auf 84 mm geschwollen, Knöpfe 104 mm, Kugelfüße 76 bis 92 mm, Korbwände 50 bis 56 mm, Tücher 40 bis 54 mm; Stift 0,04 (0,1 mm Kontur)."),
        text("Three rails stand for eleven and for ten. Folded, the legs and the arms of the wings vanish inside the side bands and the wing rails inside the rack rails, so the pack is one frame with few contours; only the crossbars of the wings and of the inner leg cross the rails. Pivots, rivets and catches are merged into the hoses. Traces of use: the black tape foot and the missing rail of the left wing.", "Drei Stäbe stehen für elf und für zehn. Zusammengeklappt verschwinden die Beine und die Arme der Flügel in den Seitenbändern und die Flügelstäbe in den Gestellstäben, so ist das Paket ein Rahmen mit wenigen Konturen; nur die Querstangen der Flügel und des inneren Beins kreuzen die Stäbe. Lager, Nieten und Rasten sind mit den Schläuchen verschmolzen. Gebrauchsspuren: der schwarze Fuß aus Klebeband und der fehlende Stab des linken Flügels."),
        text("Sag, rust, towel stripes, grip hole and everything omitted at 1:100.", "Durchhang, Rost, Tuchstreifen, Griffloch und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("basket-floor", "basket", "grass", BASKET, -0.160, 0.015, 0.0665, 0.268, 0.015, 0.180)
    wall(k, "basket-wall-front", [(0.006, 0.075, 0.0665, 0.036, 0.175), (0.140, 0.105, 0.0665, 0.040, 0.202), (0.272, 0.112, 0.0665, 0.040, 0.208)])
    wall(k, "basket-wall-back", [(0.006, -0.395, 0.0665, 0.036, 0.175), (0.140, -0.425, 0.0665, 0.040, 0.202), (0.272, -0.432, 0.0665, 0.040, 0.208)])
    wall(k, "basket-wall-right", [(0.006, -0.160, -0.0830, 0.265, 0.034), (0.140, -0.160, -0.1000, 0.300, 0.038), (0.272, -0.160, -0.1060, 0.308, 0.038)])
    wall(k, "basket-wall-left", [(0.006, -0.160, 0.2160, 0.265, 0.034), (0.140, -0.160, 0.2330, 0.300, 0.038), (0.272, -0.160, 0.2390, 0.308, 0.038)])
    cloth(k, "guest-towel-1", 0.038, -0.240, [(-0.050, 0.130, 0.020), (-0.020, 0.150, 0.034), (0.210, 0.150, 0.032)])
    cloth(k, "tea-towel-1", 0.038, -0.160, [(-0.085, 0.200, 0.020), (-0.055, 0.222, 0.034), (0.205, 0.225, 0.030)])
    cloth(k, "tea-towel-2", 0.036, -0.160, [(-0.085, 0.200, 0.020), (-0.055, 0.222, 0.034), (0.205, 0.225, 0.030)])
    cloth(k, "pillowcase", 0.040, -0.190, [(-0.080, 0.170, 0.020), (-0.050, 0.190, 0.034), (0.205, 0.195, 0.032)])
    cloth(k, "tea-towel-3", 0.110, -0.160, [(-0.085, 0.200, 0.020), (-0.055, 0.222, 0.034), (0.205, 0.225, 0.030)])
    cloth(k, "guest-towel-2", 0.160, -0.090, [(-0.080, 0.130, 0.020), (-0.050, 0.150, 0.034), (0.150, 0.150, 0.032)])
    for side, s in SIDES:
        k.own("rack-side-" + side, "airer", "sky", STEEL, [(-0.532, 0.0, 0.052, 0.072), (-0.505, 0.0, 0.060, 0.080), (0.505, 0.0, 0.060, 0.080), (0.532, 0.0, 0.052, 0.072)], w=s * 0.198, exponent=5)
        k.own("rack-stripe-" + side, "airer", "cream", RAIL, [(-0.516, 0.0, 0.042, 0.062), (-0.495, 0.0, 0.048, 0.066), (0.495, 0.0, 0.048, 0.066), (0.516, 0.0, 0.042, 0.062)], w=s * 0.064, exponent=5)
    for wing, q in (("wing-a", -0.010), ("wing-b", 0.010)):
        k.own(wing + "-flap", wing, "sky", STEEL, [(0.018, q, 0.034, 0.225), (0.040, q, 0.041, 0.245), (0.335, q, 0.041, 0.245), (0.362, q, 0.034, 0.215)], exponent=6)
        k.own(wing + "-field", wing, "cream", RAIL, [(0.085, q, 0.042, 0.105), (0.105, q, 0.046, 0.115), (0.265, q, 0.046, 0.115), (0.285, q, 0.042, 0.105)], exponent=6)
    dip(k, "leg-a-bow", "leg-a", 0.0, 1.0820, 0.198, 0.020, 0.022, 0.060, 0.046, 0.054)
    dip(k, "leg-b-bow", "leg-b", 0.5000, -0.5150, 0.198, 0.020, 0.002, 0.075, 0.040, 0.046)
    k.own_bead("leg-a-foot-right", "leg-a", "ink", TAPE, (1.0840, 0.030, -0.075), (0.058, 0.058, 0.060))
    return (
        text("The confetti: a green tub and, leaning on it, a board striped blue, cream, cream and blue with a blue handle of legs and one black foot; opened, a flat striped table with two flaps on a blue X and six bright cloths below it.", "Das Konfetti: ein grüner Kübel und daran gelehnt ein blau, creme, creme und blau gestreiftes Brett mit einem blauen Bügel aus Beinen und einem schwarzen Fuß; aufgeklappt ein flacher gestreifter Tisch mit zwei Klappen auf einem blauen X und sechs bunte Tücher darunter."),
        text("Rack stripes 160 mm (blue) and 132 mm (cream) wide and 96 to 120 mm thick, wing flaps 82 mm thick with a cream field of 200 by 230 mm, leg hoses 80 to 108 mm, basket walls 72 to 80 mm, cloths 60 to 68 mm, the black foot a ball of 116 by 120 mm; pen 0.04 (0.1 mm contour).", "Gestellstreifen 160 mm (blau) und 132 mm (cremeweiß) breit und 96 bis 120 mm dick, Flügelklappen 82 mm dick mit einem cremeweißen Feld von 200 mal 230 mm, Beinschläuche 80 bis 108 mm, Korbwände 72 bis 80 mm, Tücher 60 bis 68 mm, der schwarze Fuß eine Kugel von 116 mal 120 mm; Stift 0,04 (0,1 mm Kontur)."),
        text("The grid is closed: four broad stripes stand for tubes and rails of the rack, one flap with a cream field for each wing. Folded, flaps and legs lie inside the board, because every further contour would drown its colours; in the stored plan the slivers of cream, thinner than two contours, are merged into the lower blue stripe. Trace of use: the black tape foot.", "Das Gitter ist geschlossen: vier breite Streifen stehen für Rohre und Stäbe des Gestells, eine Klappe mit cremeweißem Feld für jeden Flügel. Zusammengeklappt liegen Klappen und Beine im Brett, weil jede weitere Kontur seine Farben ertränken würde; im Grundriss des Pakets sind die cremeweißen Splitter, dünner als zwei Konturen, mit dem unteren blauen Streifen verschmolzen. Gebrauchsspur: der schwarze Fuß aus Klebeband."),
        text("Knuckles, yellow feet, the missing rail and everything omitted at 1:200.", "Gelenkknöpfe, gelbe Füße, der fehlende Stab und alles bei 1:200 Weggelassene."),
    )


def layer(k, solid):
    """🥞 How much nearer the elevation of 1:50 and 1:100 paints a part than its place says: the folded pack is a stack of legs, rack and wings that all lean by 15 degrees."""
    id, bone = solid["id"], solid["bone"]
    if bone.startswith("wing"):
        return 1.30 if "hinge" in id else 0.95 if "rod" in id or "bow" in id else 0.71
    if bone == "airer":
        return 0.46 if id.startswith("rust") else 0.44 if id.startswith("rack-end") or id.startswith("rack-side") else 0.38 if id.startswith(("pivot", "peg")) else 0.40
    if bone.startswith("leg"):
        return 0.20 if id.endswith(("leg-a-right", "leg-a-left", "leg-b-right", "leg-b-left")) else 0.28
    return 0.0


PACK = {
    "e": ("leg-b-bow", "leg-b-foot", "leg-a-bow", "leg-a-foot", "wing-a-flap", "wing-b-flap", "wing-a-field", "wing-b-field", "wing-a-rail", "wing-b-rail", "rack-stripe", "rack-rail", "wing-a-bow", "wing-b-bow", "rack-end", "rack-side", "wing-a-hinge", "wing-b-hinge"),
    "f": ("wing-a-flap", "wing-a-field", "wing-a-rail", "wing-a-bow", "wing-a-hinge", "rack-end-a", "leg-b-bow", "leg-b-foot", "basket", "wing-b-flap", "wing-b-field", "rack-stripe", "rack-rail", "rack-side", "wing-b-rail", "wing-b-bow", "rack-end-b", "wing-b-hinge", "leg-a-bow", "leg-a-foot"),
    "p": ("leg-b-bow", "leg-b-foot", "leg-a-bow", "leg-a-foot", "wing-a-flap", "wing-b-flap", "wing-a-field", "wing-b-field", "wing-a-rail", "wing-b-rail", "wing-a-bow", "wing-b-bow", "rack-stripe", "rack-side-right", "rack-rail", "rack-end", "wing-a-hinge-right", "wing-b-hinge-right", "rack-side-left", "wing-a-hinge-left", "wing-b-hinge-left"),
}


def stack(k, id):
    """🗂️ The paint order of the folded pack at 1:200 and 1:500, far to near and named part by part: legs, wing arms and wing rails lie inside the side bands and rack rails, so those cover them; in the front view the parts named before the basket pass behind it."""
    ahead, up, left = k.centre[id]
    for view, place in (("e", -left), ("f", ahead), ("p", up)):
        order = PACK[view]
        rank = max(i for i, name in enumerate(order) if id.startswith(name))
        behind = "basket" in order and rank < order.index("basket")
        k.near[id][view] = (-3.0 if behind else 3.0) + 0.05 * rank + 0.01 * place - place


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for solid in k.solids:
        id = solid["id"]
        if scale > 100 and solid["bone"].startswith(("airer", "wing", "leg")):
            stack(k, id)
            continue
        k.near[id].update(e=layer(k, solid))
        if id.startswith("stripe"):
            k.near[id].update(e=0.02, f=0.02, p=0.004)
        elif id.startswith(("grip", "vent", "rim-chip")):
            k.near[id].update(f=0.05, p=0.05)
        elif id.startswith("basket-rim"):
            k.near[id].update(e=0.02, f=0.02)
        elif id.startswith("rust"):
            k.near[id].update(f=0.05, p=0.05)
        elif "foot" in id or "wrap" in id:
            k.near[id].update(f=0.8, p=0.05)
        elif "hinge" in id:
            k.near[id].update(f=0.1, p=0.05)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
