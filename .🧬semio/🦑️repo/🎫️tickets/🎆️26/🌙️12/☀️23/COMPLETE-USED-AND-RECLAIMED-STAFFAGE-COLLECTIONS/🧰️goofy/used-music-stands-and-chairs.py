"""🎼 Goofy used music stands and chairs: every number placed by hand in the frame of its bone (chair: metres up, back, left; stand, inner tube, strut: metres along the tube, up, left; desk: metres from the hinge towards the ledge, below the sheet, left; leg: metres from the sleeve along the leg, off the tube, sideways).

Usage: python3 used-music-stands-and-chairs.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-music-stands-and-chairs.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-music-stands-and-chairs"
FRAME, PLY, PAD, PLASTIC, NICKEL, ENAMEL, PAPER = "painted-steel", "beech-plywood", "upholstery", "black-plastic", "nickel-steel", "lacquered-steel", "paper"
SIDES = (("right", -1), ("left", 1))
PAD_SWATCH = {1: "cherry", 2: "sky", 3: "cherry", 4: "sky"}
DESK_SWATCH = {1: "grass", 2: "sunflower", 3: "grass", 4: "sunflower"}
NEAR = (
    (("tripod", "cap", "strut", "sleeve"), dict(e=-0.1, f=-0.1, p=-0.02)),
    (("inner",), dict(e=-0.1, f=-0.1, p=-0.06)),
    (("tube",), dict(p=-0.01)),
    (("booklet",), dict(e=0.05)),
    (("plate",), dict(e=0.1, p=0.02)),
    (("ledge",), dict(e=0.21, p=0.05)),
    (("ear",), dict(p=0.05)),
    (("chip",), dict(p=0.1)),
    (("wear",), dict(f=0.05)),
)


TUCKED = {
    100: ("chair-leg-2", "chair-leg-4"),
    200: ("chair-leg-2", "chair-leg-4", "back-1", "back-4", "tube-1", "tube-2", "inner-1", "inner-2", "plate-1", "plate-2", "tripod-1", "tripod-2"),
    500: ("chair-leg-2", "chair-leg-3", "chair-leg-4", "seat-2", "seat-3", "back-1", "back-4", "tube-1", "tube-2", "inner-1", "inner-2", "plate-1", "plate-2", "tripod-1", "tripod-2"),
}


def tube(k, id, bone, sw, mat, p, q, r0, r1=None):
    """🌭 A hose between two points of the frame of its bone, tapering from r0 to r1."""
    k.bar(id, bone, sw, mat, k.world(bone, p), k.world(bone, q), r0, r1)


def character(k):
    k.pen = 0.10
    for n in (1, 2, 3, 4):
        chair = "chair-%d" % n
        k.own("seat-%d" % n, chair, PAD_SWATCH[n], PAD, [(0.410, 0.0, 0.185, 0.165), (0.420, 0.0, 0.205, 0.185), (0.460, 0.0, 0.205, 0.185), (0.470, 0.0, 0.185, 0.165)], exponent=5)
        k.own("back-%d" % n, chair, PAD_SWATCH[n], PAD, [(0.550, 0.222, 0.012, 0.150), (0.580, 0.225, 0.0195, 0.180), (0.820, 0.249, 0.0195, 0.180), (0.850, 0.252, 0.012, 0.150)], exponent=5)
        k.own_bead("wear-%d" % n, chair, "cream", PAD, (0.442, -0.207, (0.05, -0.04, 0.02, -0.06)[n - 1]), (0.020, 0.003, 0.090))
        for side, s in SIDES:
            tube(k, "chair-leg-%d-front-%s" % (n, side), chair, "ink", FRAME, (0.008, -0.185, s * 0.205), (0.440, -0.185, s * 0.205), 0.008)
            tube(k, "chair-leg-%d-back-%s" % (n, side), chair, "ink", FRAME, (0.008, 0.200, s * 0.205), (0.560, 0.222, s * 0.195), 0.008)
    k.own_bead("label-1", "chair-1", "cream", PLY, (0.720, 0.262, 0.060), (0.020, 0.004, 0.050))
    for i in (1, 2, 3, 4):
        tube(k, "tube-%d" % i, "stand-%d" % i, "cream", NICKEL, (0.0, 0.0, 0.0), (0.300, 0.0, 0.0), 0.016)
        tube(k, "inner-%d" % i, "inner-%d" % i, "ink", NICKEL, (0.030, 0.004, 0.0), (0.515, 0.004, 0.0), 0.007)
        tube(k, "inner-sheath-%d" % i, "stand-%d" % i, "cream", NICKEL, (0.280, 0.004, 0.0), (0.490, 0.004, 0.0), 0.0095)
        k.own_bead("sleeve-%d" % i, "sleeve-%d" % i, "shade", NICKEL, (0.0, 0.0, 0.0), (0.020, 0.019, 0.019))
        k.own("plate-%d" % i, "desk-%d" % i, DESK_SWATCH[i], ENAMEL, [(-0.040, -0.002, 0.016, 0.214), (-0.028, -0.002, 0.0185, 0.228), (0.278, -0.002, 0.0185, 0.228), (0.290, -0.002, 0.016, 0.214)], exponent=7)
        tube(k, "ledge-%d" % i, "ledge-%d" % i, "ink", ENAMEL, (-0.008, -0.0025, -0.215), (-0.008, -0.0025, 0.215), 0.007)
        for j in "abc":
            tube(k, "tripod-%d-%s" % (i, j), "leg-%d-%s" % (i, j), "ink", NICKEL, (0.020, -0.014, 0.0), (0.325, -0.014, 0.0), 0.005)
            k.own_bead("cap-%d-%s" % (i, j), "leg-%d-%s" % (i, j), "ink", PLASTIC, (0.330, -0.014, 0.0), (0.009, 0.008, 0.008))
            tube(k, "strut-%d-%s" % (i, j), "strut-%d-%s" % (i, j), "ink", NICKEL, (0.010, -0.014, 0.0), (0.140, -0.014, 0.0), 0.004)
    k.own_bead("ear-1-left", "desk-1", DESK_SWATCH[1], ENAMEL, (-0.008, -0.020, 0.205), (0.030, 0.014, 0.035))
    k.own_bead("ear-2-right", "desk-2", DESK_SWATCH[2], ENAMEL, (-0.008, -0.020, -0.205), (0.030, 0.018, 0.035))
    k.own_bead("ear-3-left", "desk-3", DESK_SWATCH[3], ENAMEL, (-0.008, -0.020, 0.205), (0.030, 0.009, 0.035))
    k.own_bead("ear-3-right", "desk-3", DESK_SWATCH[3], ENAMEL, (-0.008, -0.020, -0.205), (0.030, 0.009, 0.035))
    k.own_bead("ear-4-left", "desk-4", DESK_SWATCH[4], ENAMEL, (-0.008, -0.020, 0.205), (0.030, 0.022, 0.035))
    for i in (2, 4):
        k.own("booklet-%d" % i, "desk-%d" % i, "cream", PAPER, [(0.190, -0.004, 0.011, 0.130), (0.210, -0.004, 0.015, 0.150), (0.325, -0.004, 0.015, 0.150), (0.335, -0.004, 0.011, 0.130)], exponent=5)
    k.own_bead("chip-4", "desk-4", "cream", ENAMEL, (0.120, -0.0215, -0.100), (0.030, 0.003, 0.045))
    return (
        text("The character: four fat seat cushions stepped like stairs, cherry and sky in turn, with a fan of four raked back cushions behind them, thin ink legs beside the cushions, and on the top seat a pile of four thick desk plates in grass and sunflower that overhangs the front, each with its cream tube and folded tripod.", "Die Figur: vier dicke Sitzkissen, wie Stufen versetzt, abwechselnd kirschrot und himmelblau, dahinter ein Fächer aus vier geneigten Lehnenkissen, dünne Tuschebeine neben den Kissen, und auf dem obersten Sitz ein Stapel aus vier dicken Pultplatten in Grasgrün und Sonnengelb, der vorne übersteht, jede mit ihrem cremeweißen Rohr und eingeklapptem Dreibein."),
        text("Seat cushions 60 mm thick and 370 mm wide so that the legs stand free beside them, back cushions 39 mm thick and touching, desk plates 37 mm thick instead of 1 mm so that they fill the pitch of the pile, outer tubes 32 mm instead of 20 mm, chair legs 16 mm; pen 0.10 (0.25 mm contour); the outer box is the realistic one.", "Sitzkissen 60 mm dick und 370 mm breit, damit die Beine frei daneben stehen, Lehnenkissen 39 mm dick und aneinander anliegend, Pultplatten 37 mm dick statt 1 mm, sodass sie den Stapelabstand füllen, Außenrohre 32 mm statt 20 mm, Stuhlbeine 16 mm; Stift 0,10 (0,25 mm Kontur); der Außenkasten ist der realistische."),
        text("Board and pad of seat and back are one cushion each, the back uprights end under the back cushion, the folded legs and struts lie inside the fat tube and show only their black foot caps, the head is merged into the plate, the ledge is an ink lip. Traces of use: the bent top corners of the desk plates as swollen ears (stand 1 left, 2 right, 3 both, 4 left and largest), cream worn patches on the four seat fronts, booklets left in stands 2 and 4 as cream tongues, one cream chip in the enamel of the top plate and the inventory label on the back of chair 1.", "Brett und Polster von Sitz und Lehne sind je ein Kissen, die Lehnenholme enden unter dem Lehnenkissen, die eingeklappten Beine und Streben liegen im dicken Rohr und zeigen nur ihre schwarzen Fußkappen, der Kopf ist mit der Platte verschmolzen, die Leiste ist eine Tuschelippe. Gebrauchsspuren: die verbogenen oberen Ecken der Pultplatten als geschwollene Ohren (Ständer 1 links, 2 rechts, 3 beide, 4 links und am größten), cremeweiße abgewetzte Stellen an den vier Sitzvorderkanten, liegen gelassene Hefte in Ständer 2 und 4 als cremeweiße Zungen, ein cremeweißer Abplatzer im Lack der obersten Platte und das Inventarschild hinten an Stuhl 1."),
        text("Glides, stacking buffers, stretchers, rails, wing screws, clamps, end pieces, perforation of the desk sheets and the top strips.", "Gleiter, Stapelpuffer, Stege, Zargen, Flügelschrauben, Klemmen, Endstücke, Lochung der Pultbleche und die oberen Leisten."),
    )


def toy(k):
    k.pen = 0.07
    for n in (1, 2, 3, 4):
        chair = "chair-%d" % n
        k.own("seat-%d" % n, chair, PAD_SWATCH[n], PAD, [(0.395, 0.0, 0.185, 0.165), (0.407, 0.0, 0.205, 0.185), (0.458, 0.0, 0.205, 0.185), (0.470, 0.0, 0.185, 0.165)], exponent=5)
        k.own("back-%d" % n, chair, PAD_SWATCH[n], PAD, [(0.550, 0.222, 0.012, 0.150), (0.580, 0.225, 0.0195, 0.180), (0.820, 0.249, 0.0195, 0.180), (0.850, 0.252, 0.012, 0.150)], exponent=5)
    k.own_bead("wear-2", "chair-2", "cream", PAD, (0.433, -0.207, -0.040), (0.026, 0.003, 0.100))
    k.own_bead("wear-4", "chair-4", "cream", PAD, (0.433, -0.207, 0.030), (0.026, 0.003, 0.100))
    for n in (1, 3):
        for side, s in SIDES:
            tube(k, "chair-leg-%d-front-%s" % (n, side), "chair-%d" % n, "ink", FRAME, (0.011, -0.185, s * 0.207), (0.440, -0.185, s * 0.207), 0.011)
            tube(k, "chair-leg-%d-back-%s" % (n, side), "chair-%d" % n, "ink", FRAME, (0.011, 0.200, s * 0.207), (0.540, 0.220, s * 0.198), 0.011)
    for n in (2, 4):
        for side, s in SIDES:
            tube(k, "chair-leg-%d-front-%s" % (n, side), "chair-%d" % n, "ink", FRAME, (0.011, -0.145, s * 0.207), (0.400, -0.145, s * 0.207), 0.011)
            tube(k, "chair-leg-%d-back-%s" % (n, side), "chair-%d" % n, "ink", FRAME, (0.011, 0.243, s * 0.206), (0.560, 0.264, s * 0.196), 0.011)
    for i, below in ((1, -0.006), (2, -0.014), (3, -0.022), (4, -0.030)):
        tube(k, "tube-%d" % i, "stand-%d" % i, "cream", NICKEL, (0.0, 0.0, 0.0), (0.300, 0.0, 0.0), 0.018)
        tube(k, "inner-%d" % i, "inner-%d" % i, "ink", NICKEL, (0.030, 0.008, 0.0), (0.515, 0.008, 0.0), 0.008)
        tube(k, "inner-sheath-%d" % i, "stand-%d" % i, "cream", NICKEL, (0.280, 0.008, 0.0), (0.490, 0.008, 0.0), 0.011)
        k.own_bead("sleeve-%d" % i, "sleeve-%d" % i, "shade", NICKEL, (0.0, 0.0, 0.0), (0.022, 0.020, 0.020))
        k.own("plate-%d" % i, "desk-%d" % i, DESK_SWATCH[i], ENAMEL, [(-0.040, below, 0.019, 0.214), (-0.026, below, 0.0225, 0.228), (0.276, below, 0.0225, 0.228), (0.290, below, 0.019, 0.214)], exponent=7)
        tube(k, "ledge-%d" % i, "ledge-%d" % i, "ink", ENAMEL, (-0.010, -below - 0.0045, -0.213), (-0.010, -below - 0.0045, 0.213), 0.009)
        for j in "abc":
            tube(k, "tripod-%d-%s" % (i, j), "leg-%d-%s" % (i, j), "ink", NICKEL, (0.020, -0.014, 0.0), (0.270, -0.014, 0.0), 0.006)
    k.own_bead("ear-2-right", "desk-2", DESK_SWATCH[2], ENAMEL, (-0.006, -0.034, -0.203), (0.034, 0.022, 0.037))
    k.own_bead("ear-4-left", "desk-4", DESK_SWATCH[4], ENAMEL, (-0.006, -0.052, 0.203), (0.034, 0.026, 0.037))
    k.own("booklet-4", "desk-4", "cream", PAPER, [(0.190, -0.030, 0.013, 0.130), (0.212, -0.030, 0.018, 0.150), (0.328, -0.030, 0.018, 0.150), (0.340, -0.030, 0.013, 0.130)], exponent=5)
    k.own_bead("chip-4", "desk-4", "cream", ENAMEL, (0.120, -0.0535, -0.100), (0.040, 0.003, 0.055))
    return (
        text("The toy: the stair of four cherry and sky seat cushions, the fan of four back cushions, and the overhanging pile of four grass and sunflower desk plates on cream tubes; every chair stands on its own ink legs, those of the second and fourth hidden in the stack behind those of the chair below.", "Das Spielzeug: die Treppe aus vier kirschroten und himmelblauen Sitzkissen, der Fächer aus vier Lehnenkissen und der überstehende Stapel aus vier grasgrünen und sonnengelben Pultplatten auf cremeweißen Rohren; jeder Stuhl steht auf eigenen Tuschebeinen, die des zweiten und vierten liegen im Stapel hinter denen des Stuhls darunter."),
        text("Seat cushions 75 mm thick, desk plates 45 mm each so that the pile grows to 180 mm, outer tubes 36 mm, chair legs 22 mm, the two ears and the chip larger; pen 0.07 (0.175 mm contour).", "Sitzkissen 75 mm dick, Pultplatten je 45 mm, sodass der Stapel auf 180 mm wächst, Außenrohre 36 mm, Stuhlbeine 22 mm, die zwei Ohren und der Abplatzer größer; Stift 0,07 (0,175 mm Kontur)."),
        text("The legs of the second and fourth chair stand 40 mm further in under their seat so that in the stack they lie on the legs of the chair below and only their tops show, the folded tripods lie wholly inside their tubes. Traces of use: the two strongly bent corners as ears (stand 2 right, stand 4 left), worn seat fronts on chairs 2 and 4, one booklet in the top stand and the chip in its enamel.", "Die Beine des zweiten und vierten Stuhls stehen 40 mm weiter innen unter ihrem Sitz, sodass sie im Stapel auf den Beinen des Stuhls darunter liegen und nur ihre Enden zu sehen sind, die eingeklappten Dreibeine liegen ganz in ihren Rohren. Gebrauchsspuren: die zwei stark verbogenen Ecken als Ohren (Ständer 2 rechts, Ständer 4 links), abgewetzte Sitzvorderkanten an Stuhl 2 und 4, ein Heft im obersten Ständer und der Abplatzer in dessen Lack."),
        text("Struts, foot caps, inventory label, the slightly bent corners, the second booklet and everything omitted at 1:50.", "Streben, Fußkappen, Inventarschild, die leicht verbogenen Ecken, das zweite Heft und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.05
    for n in (1, 2, 3, 4):
        k.own("seat-%d" % n, "chair-%d" % n, PAD_SWATCH[n], PAD, [(0.390, 0.0, 0.180, 0.160), (0.405, 0.0, 0.205, 0.185), (0.455, 0.0, 0.205, 0.185), (0.470, 0.0, 0.180, 0.160)], exponent=5)
    k.own("back-2", "chair-2", PAD_SWATCH[2], PAD, [(0.500, 0.243, 0.030, 0.150), (0.540, 0.246, 0.040, 0.180), (0.820, 0.270, 0.040, 0.180), (0.850, 0.272, 0.030, 0.150)], exponent=5)
    k.own("back-3", "chair-3", PAD_SWATCH[3], PAD, [(0.500, 0.203, 0.030, 0.150), (0.540, 0.206, 0.040, 0.180), (0.900, 0.236, 0.040, 0.180), (0.930, 0.238, 0.030, 0.150)], exponent=5)
    k.own("back-1", "chair-1", PAD_SWATCH[1], PAD, [(0.600, 0.2045, 0.018, 0.140), (0.630, 0.207, 0.026, 0.168), (0.880, 0.228, 0.026, 0.168), (0.910, 0.2305, 0.018, 0.140)], exponent=5)
    k.own("back-4", "chair-4", PAD_SWATCH[4], PAD, [(0.490, 0.249, 0.018, 0.140), (0.520, 0.2515, 0.026, 0.168), (0.800, 0.2745, 0.026, 0.168), (0.830, 0.277, 0.018, 0.140)], exponent=5)
    k.own_bead("wear-2", "chair-2", "cream", PAD, (0.430, -0.207, -0.040), (0.030, 0.004, 0.110))
    k.own_bead("wear-4", "chair-4", "cream", PAD, (0.430, -0.207, 0.030), (0.030, 0.004, 0.110))
    for n in (1, 3):
        for side, s in SIDES:
            tube(k, "chair-leg-%d-front-%s" % (n, side), "chair-%d" % n, "ink", FRAME, (0.0125, -0.185, s * 0.209), (0.440, -0.185, s * 0.209), 0.0125)
            tube(k, "chair-leg-%d-back-%s" % (n, side), "chair-%d" % n, "ink", FRAME, (0.0125, 0.195, s * 0.209), ((0.610, 0.460)[n // 2], 0.195, s * 0.209), 0.0125)
    for n in (2, 4):
        for side, s in SIDES:
            tube(k, "chair-leg-%d-front-%s" % (n, side), "chair-%d" % n, "ink", FRAME, (0.0125, -0.145, s * 0.209), (0.400, -0.145, s * 0.209), 0.0125)
            tube(k, "chair-leg-%d-back-%s" % (n, side), "chair-%d" % n, "ink", FRAME, (0.0125, 0.235, s * 0.209), (0.510, 0.235, s * 0.209), 0.0125)
    for i, below in ((1, -0.0205), (2, 0.0165)):
        tube(k, "tube-%d" % i, "stand-%d" % i, "cream", NICKEL, (0.0, 0.021, 0.0), (0.450, 0.021, 0.0), 0.016)
        tube(k, "inner-%d" % i, "inner-%d" % i, "ink", NICKEL, (0.030, 0.021, 0.0), (0.510, 0.021, 0.0), 0.008)
        k.own("plate-%d" % i, "desk-%d" % i, DESK_SWATCH[i], ENAMEL, [(-0.032, below, 0.020, 0.206), (-0.018, below, 0.026, 0.222), (0.268, below, 0.026, 0.222), (0.282, below, 0.020, 0.206)], exponent=7)
        for j, off, side in (("a", 0.007, 0.0), ("b", -0.0245, 0.0182), ("c", -0.0245, -0.0182)):
            tube(k, "tripod-%d-%s" % (i, j), "leg-%d-%s" % (i, j), "ink", NICKEL, (0.020, off, side), (0.270, off, side), 0.008)
    for i, below, rise in ((3, 0.0535, -0.0335), (4, 0.0165, 0.0035)):
        tube(k, "tube-%d" % i, "stand-%d" % i, "cream", NICKEL, (0.0, rise, 0.0), (0.275, rise, 0.0), 0.037)
        tube(k, "inner-%d" % i, "inner-%d" % i, "ink", NICKEL, (0.030, rise, 0.0), (0.510, rise, 0.0), 0.012)
        tube(k, "inner-sheath-%d" % i, "stand-%d" % i, "cream", NICKEL, (0.250, rise, 0.0), (0.490, rise, 0.0), 0.018)
        k.own_bead("sleeve-%d" % i, "sleeve-%d" % i, "shade", NICKEL, (0.0, rise, 0.0), (0.026, 0.026, 0.026))
        k.own("plate-%d" % i, "desk-%d" % i, DESK_SWATCH[i], ENAMEL, [(-0.040, below, 0.030, 0.216), (-0.022, below, 0.037, 0.232), (0.272, below, 0.037, 0.232), (0.290, below, 0.030, 0.216)], exponent=7)
        tube(k, "ledge-%d" % i, "ledge-%d" % i, "ink", ENAMEL, (-0.012, -below - 0.0045, -0.212), (-0.012, -below - 0.0045, 0.212), 0.012)
        for j in "abc":
            tube(k, "tripod-%d-%s" % (i, j), "leg-%d-%s" % (i, j), "ink", NICKEL, (0.020, -0.014, 0.0), (0.270, -0.014, 0.0), 0.008)
    k.own_bead("ear-4-left", "desk-4", DESK_SWATCH[4], ENAMEL, (0.0, -0.022, 0.198), (0.040, 0.034, 0.042))
    k.own("booklet-4", "desk-4", "cream", PAPER, [(0.200, 0.0165, 0.018, 0.140), (0.225, 0.0165, 0.025, 0.160), (0.335, 0.0165, 0.025, 0.160), (0.350, 0.0165, 0.018, 0.140)], exponent=5)
    return (
        text("The pictogram: four seat slabs in cherry and sky stacked without a gap, two fat raked backs for the fan, two thick desk plates in grass and sunflower on two fat cream tubes, and ink legs; laid out, every chair has its own seat, back and legs and every stand its plate, tube and tripod.", "Das Piktogramm: vier Sitzplatten in Kirschrot und Himmelblau, lückenlos gestapelt, zwei dicke geneigte Lehnen für den Fächer, zwei dicke Pultplatten in Grasgrün und Sonnengelb auf zwei dicken cremeweißen Rohren und Tuschebeine; aufgestellt hat jeder Stuhl eigenen Sitz, Lehne und Beine und jedes Pult Platte, Rohr und Dreibein."),
        text("Seat slabs 80 mm thick (the whole stack pitch), backs 80 mm thick, the third back 430 mm high so that it reaches the top of the fan, plates and tubes 74 mm thick, each standing for two stands, chair legs 25 mm, the ear 68 mm high; pen 0.05 (0.125 mm contour).", "Sitzplatten 80 mm dick (der ganze Stapelabstand), Lehnen 80 mm dick, die dritte Lehne 430 mm hoch, sodass sie die Oberkante des Fächers erreicht, Platten und Rohre 74 mm dick, je für zwei Ständer, Stuhlbeine 25 mm, das Ohr 68 mm hoch; Stift 0,05 (0,125 mm Kontur)."),
        text("In the stack the thinner backs of chairs 1 and 4 lie inside the fat sky back of chair 2 and the fat cherry back of chair 3, the legs of chairs 2 and 4 on those of the chair below; stands 1 and 2 are thin (plate 52 mm, tube 32 mm, tripod) and lie wholly inside the grass plate and the fat tube of stand 3; the back legs of chairs 2 to 4 end under the seat or the back, those of chair 1 reach its back. Traces of use: the bent corner of the top plate as one ear, worn seat fronts on chairs 2 and 4 and one booklet.", "Im Stapel liegen die dünneren Lehnen von Stuhl 1 und 4 in der dicken himmelblauen Lehne von Stuhl 2 und der dicken kirschroten von Stuhl 3, die Beine von Stuhl 2 und 4 auf denen des Stuhls darunter; Ständer 1 und 2 sind dünn (Platte 52 mm, Rohr 32 mm, Dreibein) und liegen ganz in der grasgrünen Platte und im dicken Rohr von Ständer 3; die Hinterbeine von Stuhl 2 bis 4 enden unter Sitz oder Lehne, die von Stuhl 1 reichen bis zu seiner Lehne. Gebrauchsspuren: die verbogene Ecke der obersten Platte als ein Ohr, abgewetzte Sitzvorderkanten an Stuhl 2 und 4 und ein Heft."),
        text("Sleeves and ledges of stands 1 and 2, the second ear, the chip and everything omitted at 1:100.", "Hülsen und Leisten von Ständer 1 und 2, das zweite Ohr, der Abplatzer und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    k.own("seat-1", "chair-1", PAD_SWATCH[1], PAD, [(0.390, 0.0, 0.175, 0.160), (0.415, 0.0, 0.205, 0.190), (0.525, 0.0, 0.205, 0.190), (0.550, 0.0, 0.175, 0.160)], exponent=5)
    k.own("seat-4", "chair-4", PAD_SWATCH[4], PAD, [(0.310, 0.0, 0.175, 0.160), (0.335, 0.0, 0.205, 0.190), (0.445, 0.0, 0.205, 0.190), (0.470, 0.0, 0.175, 0.160)], exponent=5)
    k.own("back-2", "chair-2", PAD_SWATCH[2], PAD, [(0.500, 0.235, 0.040, 0.150), (0.560, 0.238, 0.050, 0.180), (0.820, 0.260, 0.050, 0.180), (0.850, 0.262, 0.040, 0.150)], exponent=5)
    k.own("back-3", "chair-3", PAD_SWATCH[3], PAD, [(0.560, 0.170, 0.045, 0.150), (0.620, 0.173, 0.055, 0.180), (0.900, 0.195, 0.055, 0.180), (0.930, 0.197, 0.045, 0.150)], exponent=5)
    k.own("seat-2", "chair-2", PAD_SWATCH[2], PAD, [(0.330, 0.035, 0.150, 0.160), (0.345, 0.035, 0.165, 0.185), (0.445, 0.035, 0.165, 0.185), (0.460, 0.035, 0.150, 0.160)], exponent=5)
    k.own("seat-3", "chair-3", PAD_SWATCH[3], PAD, [(0.415, -0.040, 0.150, 0.160), (0.430, -0.040, 0.165, 0.185), (0.510, -0.040, 0.165, 0.185), (0.525, -0.040, 0.150, 0.160)], exponent=5)
    k.own("back-1", "chair-1", PAD_SWATCH[1], PAD, [(0.610, 0.1955, 0.022, 0.135), (0.640, 0.198, 0.032, 0.165), (0.890, 0.219, 0.032, 0.165), (0.920, 0.2215, 0.022, 0.135)], exponent=5)
    k.own("back-4", "chair-4", PAD_SWATCH[4], PAD, [(0.530, 0.212, 0.025, 0.135), (0.560, 0.2145, 0.035, 0.165), (0.800, 0.2335, 0.035, 0.165), (0.830, 0.236, 0.025, 0.135)], exponent=5)
    for side, s in SIDES:
        tube(k, "chair-leg-1-front-" + side, "chair-1", "ink", FRAME, (0.020, -0.183, s * 0.215), (0.400, -0.183, s * 0.215), 0.020)
        tube(k, "chair-leg-1-back-" + side, "chair-1", "ink", FRAME, (0.020, 0.183, s * 0.215), (0.400, 0.183, s * 0.215), 0.020)
        tube(k, "chair-leg-2-front-" + side, "chair-2", "ink", FRAME, (0.014, -0.143, s * 0.215), (0.330, -0.143, s * 0.215), 0.014)
        tube(k, "chair-leg-2-back-" + side, "chair-2", "ink", FRAME, (0.014, 0.223, s * 0.215), (0.330, 0.223, s * 0.215), 0.014)
        tube(k, "chair-leg-3-front-" + side, "chair-3", "ink", FRAME, (0.014, -0.103, s * 0.150), (0.420, -0.103, s * 0.150), 0.014)
        tube(k, "chair-leg-3-back-" + side, "chair-3", "ink", FRAME, (0.014, 0.110, s * 0.150), (0.420, 0.110, s * 0.150), 0.014)
        tube(k, "chair-leg-4-front-" + side, "chair-4", "ink", FRAME, (0.014, -0.063, s * 0.150), (0.320, -0.063, s * 0.150), 0.014)
        tube(k, "chair-leg-4-back-" + side, "chair-4", "ink", FRAME, (0.014, 0.150, s * 0.150), (0.320, 0.150, s * 0.150), 0.014)
    for i, rise, below, legs in ((1, 0.040, -0.032, (("a", 0.026, 0.0), ("b", -0.034, 0.0347), ("c", -0.034, -0.0347))), (2, 0.020, 0.005, (("a", 0.006, 0.0), ("b", -0.024, 0.0173), ("c", -0.024, -0.0173)))):
        tube(k, "tube-%d" % i, "stand-%d" % i, "cream", NICKEL, (0.0, rise, 0.0), (0.440, rise, 0.0), 0.018)
        tube(k, "inner-%d" % i, "inner-%d" % i, "ink", NICKEL, (0.030, rise, 0.0), (0.500, rise, 0.0), 0.010)
        k.own("plate-%d" % i, "desk-%d" % i, DESK_SWATCH[i], ENAMEL, [(-0.030, below, 0.027, 0.200), (-0.012, below, 0.035, 0.216), (0.262, below, 0.035, 0.216), (0.280, below, 0.027, 0.200)], exponent=7)
        for j, off, side in legs:
            tube(k, "tripod-%d-%s" % (i, j), "leg-%d-%s" % (i, j), "ink", NICKEL, (0.030, off, side), (0.250, off, side), 0.010)
    for i, below, rise in ((3, 0.042, -0.022), (4, -0.031, 0.051)):
        tube(k, "tube-%d" % i, "stand-%d" % i, "cream", NICKEL, (0.012, rise, 0.0), (0.270, rise, 0.0), 0.055)
        tube(k, "inner-%d" % i, "inner-%d" % i, "ink", NICKEL, (0.030, rise, 0.0), (0.500, rise, 0.0), 0.020)
        tube(k, "inner-sheath-%d" % i, "stand-%d" % i, "cream", NICKEL, (0.240, rise, 0.0), (0.490, rise, 0.0), 0.028)
        k.own("plate-%d" % i, "desk-%d" % i, DESK_SWATCH[i], ENAMEL, [(-0.040, below, 0.045, 0.214), (-0.015, below, 0.055, 0.232), (0.265, below, 0.055, 0.232), (0.290, below, 0.045, 0.214)], exponent=7)
        for j in "abc":
            tube(k, "tripod-%d-%s" % (i, j), "leg-%d-%s" % (i, j), "ink", NICKEL, (0.030, -0.014, 0.0), (0.250, -0.014, 0.0), 0.012)
    k.own_bead("ear-4-left", "desk-4", DESK_SWATCH[4], ENAMEL, (0.010, -0.080, 0.185), (0.050, 0.045, 0.055))
    return (
        text("The confetti: a cherry and a sky seat block on four fat ink legs, a sky and a cherry back leaning behind them, and on top a grass and a sunflower desk plate on two fat cream tubes, the upper plate with one swollen ear; laid out, every chair has its own seat, back and legs and every stand its plate, tube and tripod.", "Das Konfetti: ein kirschroter und ein himmelblauer Sitzblock auf vier dicken Tuschebeinen, dahinter eine himmelblaue und eine kirschrote Lehne, und obenauf eine grasgrüne und eine sonnengelbe Pultplatte auf zwei dicken cremeweißen Rohren, die obere Platte mit einem geschwollenen Ohr; aufgestellt hat jeder Stuhl eigenen Sitz, Lehne und Beine und jedes Pult Platte, Rohr und Dreibein."),
        text("Seat blocks 160 mm thick, each standing for two seats, backs 100 and 110 mm thick, plates and tubes 110 mm thick so that the pile grows upwards to 220 mm, chair legs 40 mm, the ear 90 by 110 mm; pen 0.04 (0.1 mm contour, the thinnest that prints).", "Sitzblöcke 160 mm dick, je für zwei Sitze, Lehnen 100 und 110 mm dick, Platten und Rohre 110 mm dick, sodass der Stapel nach oben auf 220 mm wächst, Stuhlbeine 40 mm, das Ohr 90 mal 110 mm; Stift 0,04 (0,1 mm Kontur, die dünnste druckbare)."),
        text("In the stack the thinner seats of chairs 2 and 3 lie inside the cherry seat block of chair 1 and the sky one of chair 4, the thinner backs of chairs 1 and 4 inside the fat backs of chairs 2 and 3; the 28 mm legs of chair 2 lie in the fat legs of chair 1, those of chairs 3 and 4 stand under their seats and show only as short stubs under the stack; stands 1 and 2 are thin (plate 70 mm, tube 36 mm, tripod) and lie wholly inside the grass plate and the fat tube of stand 3. Trace of use: the bent corner of the top desk plate as one swollen ear.", "Im Stapel liegen die dünneren Sitze von Stuhl 2 und 3 im kirschroten Sitzblock von Stuhl 1 und im himmelblauen von Stuhl 4, die dünneren Lehnen von Stuhl 1 und 4 in den dicken Lehnen von Stuhl 2 und 3; die 28 mm dicken Beine von Stuhl 2 liegen in den dicken Beinen von Stuhl 1, die von Stuhl 3 und 4 stehen unter ihren Sitzen und zeigen sich nur als kurze Stummel unter dem Stapel; Ständer 1 und 2 sind dünn (Platte 70 mm, Rohr 36 mm, Dreibein) und liegen ganz in der grasgrünen Platte und im dicken Rohr von Ständer 3. Gebrauchsspur: die verbogene Ecke der obersten Pultplatte als ein geschwollenes Ohr."),
        text("Worn seat fronts, booklet, sleeves, ledges and everything omitted at 1:200.", "Abgewetzte Sitzvorderkanten, Heft, Hülsen, Leisten und alles bei 1:200 Weggelassene."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for solid in k.solids:
        for prefixes, offsets in NEAR:
            if solid["id"].startswith(prefixes):
                k.near[solid["id"]].update(offsets)
        if solid["id"].startswith(TUCKED.get(scale, ())):
            k.near[solid["id"]] = {view: k.near[solid["id"]].get(view, 0.0) - 0.6 for view in "efp"}
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
