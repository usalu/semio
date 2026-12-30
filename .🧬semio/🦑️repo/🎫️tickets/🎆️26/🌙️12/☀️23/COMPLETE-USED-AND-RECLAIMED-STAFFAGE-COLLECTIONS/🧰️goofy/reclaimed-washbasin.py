"""🚰 Goofy reclaimed washbasin: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 reclaimed-washbasin.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-washbasin.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-washbasin"
CHINA, CHROME, WOOD = "vitreous-china", "chrome-brass", "softwood"


def character(k):
    k.pen = 0.12
    k.box("deck", "pallet", "sunflower", WOOD, 0.40, 0.109, 0.0, 0.40, 0.035, 0.30)
    k.box("runner-rear", "pallet", "shade", WOOD, 0.052, 0.040, 0.0, 0.052, 0.040, 0.295)
    k.box("runner-mid", "pallet", "shade", WOOD, 0.400, 0.040, 0.0, 0.052, 0.040, 0.295)
    k.box("runner-front", "pallet", "shade", WOOD, 0.748, 0.040, 0.0, 0.052, 0.040, 0.295)
    k.egg("pedestal", "pedestal", "cream", CHINA, "y", [(0.144, 0.130, 0.078, 0.100), (0.160, 0.130, 0.086, 0.108), (0.220, 0.130, 0.080, 0.100), (0.340, 0.128, 0.058, 0.072), (0.480, 0.128, 0.051, 0.065), (0.600, 0.132, 0.058, 0.075), (0.700, 0.140, 0.078, 0.100), (0.770, 0.150, 0.098, 0.125), (0.803, 0.155, 0.105, 0.132), (0.814, 0.155, 0.099, 0.126)])
    k.bead("chip", "pedestal", "shade", CHINA, (0.150, 0.186, -0.101), (0.032, 0.023, 0.007))
    k.box("chock-rear", "pallet", "shade", WOOD, 0.026, 0.169, 0.0, 0.025, 0.025, 0.14)
    k.box("chock-front", "pallet", "shade", WOOD, 0.240, 0.169, 0.0, 0.025, 0.025, 0.14)
    k.bar("trap-outlet", "trap", "sky", CHROME, (0.050, 0.216, 0.21), (0.270, 0.216, 0.21), 0.024)
    k.bead("trap-flange", "trap", "sky", CHROME, (0.030, 0.216, 0.21), (0.014, 0.046, 0.046))
    k.egg("trap-bottle", "trap", "sky", CHROME, "y", [(0.144, 0.290, 0.036, 0.036), (0.156, 0.290, 0.050, 0.050), (0.255, 0.290, 0.052, 0.052), (0.270, 0.290, 0.030, 0.030), (0.300, 0.290, 0.028, 0.028), (0.308, 0.290, 0.040, 0.040), (0.321, 0.290, 0.036, 0.036)], cz=0.21)
    k.bar("waste", "basin", "sky", CHROME, (0.575, 0.172, 0.0), (0.575, 0.230, 0.0), 0.030)
    k.egg("belly", "basin", "cream", CHINA, "y", [(0.222, 0.575, 0.050, 0.060), (0.235, 0.575, 0.095, 0.115), (0.270, 0.575, 0.140, 0.175), (0.310, 0.572, 0.165, 0.205), (0.350, 0.570, 0.175, 0.220), (0.385, 0.570, 0.175, 0.225)])
    k.box("batten-rear", "pallet", "shade", WOOD, 0.490, 0.189, 0.0, 0.038, 0.045, 0.280)
    k.box("batten-front", "pallet", "shade", WOOD, 0.660, 0.189, 0.0, 0.038, 0.045, 0.280)
    k.bead("grain-rear", "pallet", "cream", WOOD, (0.490, 0.189, -0.275), (0.024, 0.030, 0.006))
    k.bead("grain-front", "pallet", "cream", WOOD, (0.660, 0.189, -0.275), (0.024, 0.030, 0.006))
    k.egg("rim", "basin", "cream", CHINA, "x", [(0.300, 0.376, 0.028, 0.285), (0.312, 0.376, 0.035, 0.298), (0.550, 0.376, 0.035, 0.300), (0.620, 0.376, 0.035, 0.291), (0.675, 0.376, 0.035, 0.262), (0.715, 0.376, 0.035, 0.226), (0.748, 0.376, 0.034, 0.182), (0.772, 0.376, 0.031, 0.130), (0.790, 0.376, 0.022, 0.066)], exponent=4)
    k.box("ledge", "basin", "cream", CHINA, 0.362, 0.419, 0.0, 0.044, 0.012, 0.268)
    k.bead("well", "basin", "shade", CHINA, (0.575, 0.410, 0.0), (0.155, 0.004, 0.205))
    k.bead("strainer", "basin", "sky", CHROME, (0.575, 0.412, 0.0), (0.032, 0.004, 0.032))
    k.bead("lime", "basin", "grass", CHINA, (0.495, 0.4125, -0.072), (0.082, 0.004, 0.022))
    k.bar("sealant", "basin", "shade", CHINA, (0.300, 0.404, -0.250), (0.300, 0.404, 0.150), 0.015)
    k.bend("craze", "basin", "ink", CHINA, [(0.699, 0.350, -0.159, 0.008), (0.661, 0.310, -0.177, 0.009), (0.675, 0.270, -0.125, 0.009), (0.634, 0.240, -0.108, 0.008)])
    for tag, z, head in (("hot", -0.10, "cherry"), ("cold", 0.10, "sunflower")):
        k.bar(tag + "-tap-body", "basin", "sky", CHROME, (0.355, 0.435, z), (0.355, 0.500, z), 0.032, 0.024)
        k.bar(tag + "-tap-nose", "basin", "sky", CHROME, (0.368, 0.478, z), (0.445, 0.463, z), 0.020, 0.026)
        k.bar(tag + "-tap-head-along", "basin", head, CHROME, (0.312, 0.535, z), (0.398, 0.535, z), 0.017)
        k.bar(tag + "-tap-head-across", "basin", head, CHROME, (0.355, 0.535, z - 0.043), (0.355, 0.535, z + 0.043), 0.017)
    k.bend("chain", "basin", "ink", CHROME, [(0.368, 0.439, 0.0, 0.008), (0.405, 0.420, 0.06, 0.008), (0.432, 0.419, 0.15, 0.008), (0.462, 0.421, 0.225, 0.008)])
    k.bead("plug", "basin", "ink", CHROME, (0.470, 0.427, 0.243), (0.027, 0.016, 0.027))
    return (
        text("The character: a pot-bellied cream basin with two cross-head taps waits on a sunny half pallet beside its waisted pedestal, the trap lying unscrewed behind.", "Die Figur: ein dickbäuchiges cremeweißes Becken mit zwei Kreuzgriffhähnen wartet auf einer sonnengelben Halbpalette neben seiner taillierten Säule, der Siphon liegt abgeschraubt dahinter."),
        text("Belly 0.35 m across instead of 0.28 m, rim 70 mm thick instead of 50 mm, pedestal waist drawn in to 0.10 m and cradle flared to 0.21 m with a slight lean; taps, trap, battens and chocks swollen by a factor of 1.3 to 1.5. Thin pen (0.3 mm contour) because the figure is 16 mm on paper.", "Bauch 0,35 m statt 0,28 m breit, Rand 70 mm statt 50 mm dick, Säulentaille auf 0,10 m eingezogen und Auflager auf 0,21 m ausgestellt mit leichter Neigung; Hähne, Siphon, Kanthölzer und Keile um den Faktor 1,3 bis 1,5 geschwollen. Dünner Stift (0,3 mm Kontur), weil die Figur 16 mm auf dem Papier misst."),
        text("The pallet is one deck on three grey runners; the bowl is a cocoa oval lying on the rim; each tap is a tapered pillar, a nose and a cross of two hoses. Traces of use: green lime streak from the hot tap to the waste, ink craze line down the belly, cocoa chip at the pedestal foot, cocoa rest of sealant on the wall edge, black plug on its chain, the brass showing on the cold tap, cream end grain on the grey battens.", "Die Palette ist ein Deck auf drei grauen Kufen; die Mulde ist ein kakaobraunes Oval auf dem Rand; jeder Hahn ist ein konischer Standkörper, ein Auslauf und ein Kreuz aus zwei Schläuchen. Gebrauchsspuren: grüne Kalkspur vom Warmwasserhahn zum Ablauf, Haarriss in Tusche über den Bauch, kakaobrauner Abplatzer am Säulenfuß, kakaobrauner Dichtstoffrest an der Wandkante, schwarzer Stopfen an der Kette, durchscheinendes Messing am Kaltwasserhahn, cremeweißes Hirnholz an den grauen Kanthölzern."),
        text("Tap tails, overflow, soap recesses, single pallet blocks and boards, union nut and the hollow of the pedestal.", "Hahnschäfte, Überlauf, Seifenmulden, einzelne Palettenklötze und Bretter, Überwurfmutter und die Höhlung der Säule."),
    )


def toy(k):
    k.box("deck", "pallet", "sunflower", WOOD, 0.40, 0.109, 0.0, 0.40, 0.035, 0.30)
    k.box("runner-rear", "pallet", "shade", WOOD, 0.055, 0.040, 0.0, 0.055, 0.040, 0.295)
    k.box("runner-mid", "pallet", "shade", WOOD, 0.400, 0.040, 0.0, 0.055, 0.040, 0.295)
    k.box("runner-front", "pallet", "shade", WOOD, 0.745, 0.040, 0.0, 0.055, 0.040, 0.295)
    k.egg("pedestal", "pedestal", "cream", CHINA, "y", [(0.144, 0.130, 0.080, 0.102), (0.200, 0.130, 0.086, 0.108), (0.360, 0.128, 0.058, 0.072), (0.520, 0.129, 0.052, 0.066), (0.690, 0.139, 0.076, 0.098), (0.790, 0.154, 0.105, 0.132), (0.814, 0.155, 0.099, 0.126)])
    k.bead("chip", "pedestal", "shade", CHINA, (0.152, 0.190, -0.102), (0.036, 0.026, 0.008))
    k.box("chock-rear", "pallet", "shade", WOOD, 0.027, 0.171, 0.0, 0.027, 0.027, 0.14)
    k.box("chock-front", "pallet", "shade", WOOD, 0.241, 0.171, 0.0, 0.027, 0.027, 0.14)
    k.bar("trap-outlet", "trap", "sky", CHROME, (0.045, 0.216, 0.21), (0.270, 0.216, 0.21), 0.026)
    k.egg("trap-bottle", "trap", "sky", CHROME, "y", [(0.144, 0.290, 0.038, 0.038), (0.158, 0.290, 0.052, 0.052), (0.255, 0.290, 0.054, 0.054), (0.275, 0.290, 0.032, 0.032), (0.305, 0.290, 0.040, 0.040), (0.321, 0.290, 0.034, 0.034)], cz=0.21)
    k.bar("waste", "basin", "sky", CHROME, (0.575, 0.174, 0.0), (0.575, 0.230, 0.0), 0.032)
    k.egg("belly", "basin", "cream", CHINA, "y", [(0.222, 0.575, 0.055, 0.065), (0.240, 0.575, 0.105, 0.128), (0.280, 0.574, 0.148, 0.185), (0.330, 0.571, 0.172, 0.214), (0.385, 0.570, 0.175, 0.225)])
    k.box("batten-rear", "pallet", "shade", WOOD, 0.490, 0.189, 0.0, 0.040, 0.045, 0.280)
    k.box("batten-front", "pallet", "shade", WOOD, 0.660, 0.189, 0.0, 0.040, 0.045, 0.280)
    k.egg("rim", "basin", "cream", CHINA, "x", [(0.300, 0.376, 0.029, 0.287), (0.315, 0.376, 0.035, 0.299), (0.555, 0.376, 0.035, 0.299), (0.625, 0.376, 0.035, 0.289), (0.682, 0.376, 0.035, 0.256), (0.722, 0.376, 0.035, 0.217), (0.752, 0.376, 0.034, 0.174), (0.776, 0.376, 0.031, 0.120), (0.790, 0.376, 0.024, 0.068)], exponent=4)
    k.bead("well", "basin", "shade", CHINA, (0.575, 0.410, 0.0), (0.155, 0.004, 0.205))
    k.bead("lime", "basin", "grass", CHINA, (0.497, 0.4125, -0.072), (0.085, 0.004, 0.026))
    k.bend("craze", "basin", "ink", CHINA, [(0.699, 0.350, -0.159, 0.011), (0.660, 0.305, -0.178, 0.011), (0.672, 0.262, -0.122, 0.010)])
    for tag, z, head in (("hot", -0.10, "cherry"), ("cold", 0.10, "sunflower")):
        k.bar(tag + "-tap-body", "basin", "sky", CHROME, (0.355, 0.425, z), (0.355, 0.495, z), 0.034, 0.026)
        k.bar(tag + "-tap-nose", "basin", "sky", CHROME, (0.368, 0.476, z), (0.444, 0.462, z), 0.022, 0.028)
        k.bead(tag + "-tap-head", "basin", head, CHROME, (0.355, 0.535, z), (0.048, 0.022, 0.048))
    k.bend("chain", "basin", "ink", CHROME, [(0.370, 0.420, 0.0, 0.010), (0.410, 0.420, 0.08, 0.010), (0.458, 0.421, 0.215, 0.010)])
    k.bead("plug", "basin", "ink", CHROME, (0.470, 0.428, 0.243), (0.030, 0.018, 0.030))
    return (
        text("The toy: belly basin, waisted pedestal and lying trap on the yellow pallet, every main part of the 1:50 figure with calmer outlines.", "Das Spielzeug: Bauchbecken, taillierte Säule und liegender Siphon auf der gelben Palette, jedes Hauptteil der 1:50-Figur mit ruhigeren Umrissen."),
        text("Proportions of 1:50; tap heads are one flat knob 0.10 m across, chip, chocks, craze line and chain swollen by 1.1 to 1.3 so that they survive the 0.2 mm contour.", "Proportionen wie 1:50; die Hahngriffe sind je ein flacher Knauf von 0,10 m, Abplatzer, Keile, Haarriss und Kette um 1,1 bis 1,3 geschwollen, damit sie die 0,2-mm-Kontur überstehen."),
        text("Ledge merged into the rim, wall flange into the outlet tube, each cross head into one knob; pedestal of seven, belly of five, rim of nine sections. Traces of use: lime streak, craze line, chip at the pedestal foot, plug on its chain, brass on the cold tap.", "Ablage mit dem Rand verschmolzen, Wandrosette mit dem Abgangsrohr, jedes Kreuz zu einem Knauf; Säule aus sieben, Bauch aus fünf, Rand aus neun Schnitten. Gebrauchsspuren: Kalkspur, Haarriss, Abplatzer am Säulenfuß, Stopfen an der Kette, Messing am Kaltwasserhahn."),
        text("End grain of the battens, sealant, strainer, tap tails, overflow and single pallet boards.", "Hirnholz der Kanthölzer, Dichtstoff, Sieb, Hahnschäfte, Überlauf und einzelne Palettenbretter."),
    )


def pictogram(k):
    k.box("deck", "pallet", "sunflower", WOOD, 0.40, 0.072, 0.0, 0.40, 0.072, 0.30)
    k.egg("pedestal", "pedestal", "cream", CHINA, "y", [(0.144, 0.130, 0.086, 0.108), (0.250, 0.130, 0.080, 0.100), (0.480, 0.129, 0.054, 0.068), (0.740, 0.146, 0.092, 0.118), (0.814, 0.155, 0.104, 0.130)])
    k.bead("chip", "pedestal", "shade", CHINA, (0.152, 0.200, -0.102), (0.045, 0.034, 0.009))
    k.bar("trap-outlet", "trap", "sky", CHROME, (0.055, 0.216, 0.21), (0.270, 0.216, 0.21), 0.032)
    k.bar("trap-bottle", "trap", "sky", CHROME, (0.290, 0.196, 0.21), (0.290, 0.276, 0.21), 0.052, 0.045)
    k.egg("belly", "basin", "cream", CHINA, "y", [(0.224, 0.575, 0.060, 0.072), (0.250, 0.575, 0.120, 0.148), (0.300, 0.573, 0.160, 0.200), (0.345, 0.570, 0.176, 0.222), (0.385, 0.570, 0.176, 0.226)])
    k.box("batten-rear", "pallet", "shade", WOOD, 0.486, 0.189, 0.0, 0.045, 0.045, 0.280)
    k.box("batten-front", "pallet", "shade", WOOD, 0.664, 0.189, 0.0, 0.045, 0.045, 0.280)
    k.egg("rim", "basin", "cream", CHINA, "x", [(0.300, 0.373, 0.032, 0.290), (0.320, 0.373, 0.038, 0.300), (0.560, 0.373, 0.038, 0.300), (0.630, 0.373, 0.038, 0.287), (0.690, 0.373, 0.038, 0.250), (0.732, 0.373, 0.037, 0.205), (0.765, 0.373, 0.035, 0.148), (0.790, 0.373, 0.027, 0.072)], exponent=4)
    k.bead("well", "basin", "shade", CHINA, (0.578, 0.410, 0.0), (0.152, 0.004, 0.200))
    k.bead("lime", "basin", "grass", CHINA, (0.500, 0.4125, -0.075), (0.092, 0.004, 0.034))
    for tag, z, head in (("hot", -0.10, "cherry"), ("cold", 0.10, "sunflower")):
        k.bar(tag + "-tap-body", "basin", "sky", CHROME, (0.357, 0.425, z), (0.357, 0.480, z), 0.038, 0.032)
        k.bead(tag + "-tap-head", "basin", head, CHROME, (0.357, 0.530, z), (0.052, 0.032, 0.052))
    k.bead("plug", "basin", "ink", CHROME, (0.470, 0.430, 0.243), (0.034, 0.021, 0.034))
    return (
        text("The pictogram: a cream belly under a D-shaped rim with two knobbed taps, a waisted column and a blue trap on a yellow slab.", "Das Piktogramm: ein cremeweißer Bauch unter einem D-förmigen Rand mit zwei Knaufhähnen, eine taillierte Säule und ein blauer Siphon auf einer gelben Platte."),
        text("Taps 0.076 m thick with knobs 0.10 m across (1.6 times the 1:50 taps), trap hoses 1.3 times, rim 76 mm, battens 0.09 m, chip 0.09 m and plug 0.07 m so that each survives the 0.15 mm contour.", "Hähne 0,076 m dick mit Knäufen von 0,10 m (1,6-mal die Hähne von 1:50), Siphonschläuche 1,3-mal, Rand 76 mm, Kanthölzer 0,09 m, Abplatzer 0,09 m und Stopfen 0,07 m, damit jedes die 0,15-mm-Kontur übersteht."),
        text("Pallet is one slab; tap nose merged into the pillar, bottle trap is one hose; pedestal and belly of five, rim of eight sections (the round nose needs them). Traces of use: lime streak, chip at the pedestal foot, the plug, brass on the cold tap.", "Die Palette ist eine Platte; der Auslauf ist mit dem Standkörper verschmolzen, der Flaschensiphon ist ein Schlauch; Säule und Bauch aus fünf, Rand aus acht Schnitten (die runde Nase braucht sie). Gebrauchsspuren: Kalkspur, Abplatzer am Säulenfuß, der Stopfen, Messing am Kaltwasserhahn."),
        text("Runners, chocks, waste, chain, craze line, sealant, end grain and strainer.", "Kufen, Keile, Ablaufventil, Kette, Haarriss, Dichtstoff, Hirnholz und Sieb."),
    )


def confetti(k):
    k.box("deck", "pallet", "sunflower", WOOD, 0.40, 0.072, 0.0, 0.40, 0.072, 0.30)
    k.egg("pedestal", "pedestal", "cream", CHINA, "y", [(0.144, 0.130, 0.090, 0.112), (0.300, 0.130, 0.076, 0.094), (0.520, 0.131, 0.062, 0.078), (0.814, 0.155, 0.105, 0.132)])
    k.bar("trap-bottle", "trap", "sky", CHROME, (0.290, 0.199, 0.21), (0.290, 0.270, 0.21), 0.055, 0.050)
    k.box("spacer", "pallet", "shade", WOOD, 0.575, 0.194, 0.0, 0.130, 0.050, 0.280)
    k.bead("belly", "basin", "cream", CHINA, (0.573, 0.313, 0.0), (0.178, 0.090, 0.226))
    k.egg("rim", "basin", "cream", CHINA, "x", [(0.300, 0.368, 0.036, 0.292), (0.330, 0.368, 0.043, 0.300), (0.565, 0.368, 0.043, 0.300), (0.640, 0.368, 0.043, 0.284), (0.700, 0.368, 0.043, 0.242), (0.742, 0.368, 0.042, 0.192), (0.772, 0.368, 0.038, 0.132), (0.792, 0.368, 0.030, 0.070)], exponent=4)
    k.bead("well", "basin", "shade", CHINA, (0.580, 0.410, 0.0), (0.150, 0.004, 0.196))
    k.bead("lime", "basin", "grass", CHINA, (0.505, 0.413, -0.078), (0.105, 0.005, 0.052))
    k.bead("hot-tap-body", "basin", "sky", CHROME, (0.360, 0.466, -0.10), (0.056, 0.056, 0.056))
    k.bead("cold-tap-body", "basin", "sky", CHROME, (0.360, 0.466, 0.10), (0.056, 0.056, 0.056))
    return (
        text("The confetti: a cream bowl with two blue tap balls and a cream column on a yellow slab, the blue trap beside them.", "Das Konfetti: eine cremeweiße Schale mit zwei blauen Hahnkugeln und eine cremeweiße Säule auf einer gelben Platte, daneben der blaue Siphon."),
        text("Each tap is one ball 0.11 m across (twice the 1:50 pillar), trap one hose 0.11 m thick (1.5 times), rim 86 mm, lime streak 0.10 m wide (2.4 times) so that every colour survives the 0.1 mm contour.", "Jeder Hahn ist eine Kugel von 0,11 m (doppelter Standkörper von 1:50), der Siphon ein Schlauch von 0,11 m (1,5-mal), Rand 86 mm, Kalkspur 0,10 m breit (2,4-mal), damit jede Farbe die 0,1-mm-Kontur übersteht."),
        text("Pallet one slab, battens one grey block, belly one ball, pedestal of four and rim of eight sections (the round nose needs them), each tap one ball. The one trace of use that survives is the green lime streak from the hot tap into the bowl.", "Palette eine Platte, Kanthölzer ein grauer Klotz, Bauch eine Kugel, Säule aus vier und Rand aus acht Schnitten (die runde Nase braucht sie), jeder Hahn eine Kugel. Als einzige Gebrauchsspur bleibt die grüne Kalkspur vom Warmwasserhahn in die Mulde."),
        text("Tap heads, outlet tube, chip, plug and every smaller part.", "Hahngriffe, Abgangsrohr, Abplatzer, Stopfen und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.near["pedestal"].update(p=0.25 - k.centre["pedestal"][1])
    if "chip" in k.near:
        k.near["chip"].update(p=0.26 - k.centre["chip"][1])
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-23")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
