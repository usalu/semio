"""🗄️ Goofy used building automation control cabinet: every number placed by hand (rest-pose metres: ahead to the door, up, left; the hinges are on the left, the lock side with isolator and swing handle on the right).

Usage: python3 used-control-cabinet.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-control-cabinet.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-control-cabinet"
SOFT, PAINT, PLINTH, GALV, DUCT, POLYMER, AMIDE, CABLE, CORE = "softwood", "painted-steel", "plinth-steel", "galvanised-steel", "pvc-duct", "polymer", "polyamide", "pvc-cable", "transformer-core"


def scuff(k, id, rows, z):
    """🩹 A slanted scuff on the right side sheet: rows of (ahead, centre height, half height) of a flat tapering mark."""
    k.egg(id, "cabinet", "shade", PAINT, "x", [(x, y, r, 0.004) for x, y, r in rows], cz=z)


def character(k):
    k.pen = 0.13
    for i, x in enumerate((-0.248, 0.0, 0.248)):
        k.box("bottom-board-%d" % i, "pallet", "sunflower", SOFT, x, 0.018, 0.0, 0.050, 0.018, 0.398)
        for j, z in enumerate((-0.346, 0.0, 0.346)):
            k.box("block-%d-%d" % (i, j), "pallet", "shade", SOFT, x, 0.066, z, 0.047, 0.034, 0.050)
    for i, x in enumerate((-0.246, -0.123, 0.0, 0.123, 0.246)):
        k.box("deck-board-%d" % i, "pallet", "sunflower", SOFT, x, 0.120, 0.0, 0.052, 0.024, 0.398)
    for tag, x in (("front", 0.174), ("back", -0.174)):
        k.box("chock-" + tag, "pallet", "shade", SOFT, x, 0.166, 0.0, 0.022, 0.022, 0.370)
        k.bead("nail-%s-1" % tag, "pallet", "ink", SOFT, (x, 0.188, -0.250), (0.012, 0.006, 0.012))
        k.bead("nail-%s-2" % tag, "pallet", "ink", SOFT, (x + 0.004, 0.188, 0.230), (0.012, 0.006, 0.012))
    k.box("plinth", "cabinet", "shade", PLINTH, -0.002, 0.194, 0.0, 0.146, 0.050, 0.392)
    k.bead("plinth-chip", "cabinet", "sky", GALV, (0.1445, 0.212, -0.290), (0.004, 0.024, 0.042))
    k.box("shell", "cabinet", "cream", PAINT, -0.011, 1.144, 0.0, 0.139, 0.900, 0.398)
    scuff(k, "side-scuff-0", [(-0.095, 0.600, 0.008), (-0.060, 0.612, 0.020), (-0.010, 0.636, 0.022), (0.030, 0.655, 0.014), (0.050, 0.664, 0.006)], -0.399)
    scuff(k, "side-scuff-1", [(-0.060, 0.506, 0.007), (-0.020, 0.522, 0.019), (0.030, 0.546, 0.021), (0.065, 0.562, 0.012), (0.080, 0.569, 0.006)], -0.399)
    for i, (z, lean, tip) in enumerate(((-0.200, 0.006, -0.008), (-0.100, -0.008, 0.004), (0.0, 0.004, 0.009), (0.100, -0.005, -0.007), (0.200, 0.009, 0.003))):
        k.bead("gland-%d" % i, "cabinet", "cream", AMIDE, (-0.070, 2.058, z), (0.026, 0.020, 0.026))
        k.bar("cable-stub-%d" % i, "cabinet", "ink", CABLE, (-0.070, 2.066, z), (-0.070 + lean, 2.094 - 0.003 * (i % 2), z + tip), 0.011)
    for i, (x, z, face) in enumerate(((0.085, -0.300, -1), (0.085, 0.300, 1), (-0.085, -0.300, -1), (-0.085, 0.300, 1))):
        k.wheel("eyebolt-%d" % i, "cabinet", "sky", GALV, (x, 2.068, z), 0.028, 0.028, 0.012)
        k.bead("eyebolt-bore-%d" % i, "cabinet", "ink", GALV, (x, 2.068, z + face * 0.013), (0.010, 0.010, 0.003))
    k.box("mounting-plate", "cabinet", "sky", GALV, 0.129, 1.144, 0.0, 0.003, 0.840, 0.350)
    k.box("duct-right", "cabinet", "shade", DUCT, 0.1335, 1.154, -0.318, 0.003, 0.800, 0.022)
    k.box("duct-left", "cabinet", "shade", DUCT, 0.1335, 1.154, 0.318, 0.003, 0.800, 0.022)
    for i, y in enumerate((0.364, 0.624, 0.904, 1.164, 1.424, 1.684, 1.944)):
        k.box("duct-%d" % i, "cabinet", "shade", DUCT, 0.1335, y, 0.0, 0.003, 0.020, 0.290)
    k.box("terminals-lower", "cabinet", "cream", POLYMER, 0.1335, 0.494, 0.0, 0.003, 0.036, 0.270)
    k.box("terminals-upper", "cabinet", "cream", POLYMER, 0.1335, 0.764, -0.030, 0.003, 0.036, 0.240)
    for i, z in enumerate((-0.250, -0.165, -0.080, 0.005, 0.090)):
        k.box("io-module-%d" % i, "cabinet", "grass", POLYMER, 0.1335, 1.034, z, 0.003, 0.058, 0.034)
    k.box("coupling-relays", "cabinet", "sunflower", POLYMER, 0.1335, 1.034, 0.220, 0.003, 0.045, 0.058)
    for i, z in enumerate((-0.200, 0.0, 0.200)):
        k.box("controller-%d" % i, "cabinet", "ink", POLYMER, 0.1335, 1.294, z, 0.003, 0.060, 0.082)
    k.box("transformer", "cabinet", "cherry", CORE, 0.1345, 1.554, 0.205, 0.004, 0.072, 0.082)
    k.box("power-supply-unit", "cabinet", "sunflower", POLYMER, 0.1335, 1.554, 0.070, 0.003, 0.066, 0.038)
    k.box("fuse-terminals", "cabinet", "cream", POLYMER, 0.1335, 1.554, -0.140, 0.003, 0.040, 0.140)
    k.box("main-switch", "cabinet", "cherry", POLYMER, 0.1335, 1.814, -0.250, 0.003, 0.052, 0.042)
    k.box("residual-current-device", "cabinet", "cream", POLYMER, 0.1335, 1.814, -0.160, 0.003, 0.050, 0.038)
    k.box("circuit-breakers", "cabinet", "cream", POLYMER, 0.1335, 1.814, -0.040, 0.003, 0.050, 0.072)
    k.box("contactors", "cabinet", "ink", POLYMER, 0.1335, 1.814, 0.090, 0.003, 0.044, 0.046)
    k.box("fuse-holders", "cabinet", "sunflower", POLYMER, 0.1335, 1.814, 0.195, 0.003, 0.050, 0.040)
    k.box("document-pocket", "door-inside", "shade", POLYMER, 0.119, 1.229, 0.0, 0.011, 0.165, 0.150)
    k.box("door-leaf", "door", "cream", PAINT, 0.151, 1.144, 0.0, 0.017, 0.892, 0.396)
    k.box("touch-panel", "door-face", "ink", POLYMER, 0.174, 1.714, 0.0, 0.008, 0.086, 0.118)
    k.box("touch-screen", "door-face", "sky", POLYMER, 0.1835, 1.714, 0.0, 0.003, 0.056, 0.088)
    for i, (z, sw) in enumerate(((-0.112, "cherry"), (-0.036, "sunflower"), (0.040, "grass"))):
        k.bead("lamp-%d" % i, "door-face", sw, POLYMER, (0.172, 1.546, z), (0.014, 0.029, 0.029))
        k.bead("label-ghost-%d" % i, "door-face", "shade", PAINT, (0.1685, 1.474, z), (0.003, 0.021, 0.033))
    k.box("label-ghost-plant", "door-face", "shade", PAINT, 0.1685, 1.922, -0.030, 0.003, 0.034, 0.098)
    k.bead("rivet-hole-0", "door-face", "ink", PAINT, (0.1715, 1.922, -0.094), (0.003, 0.011, 0.011))
    k.bead("rivet-hole-1", "door-face", "ink", PAINT, (0.1715, 1.922, 0.034), (0.003, 0.011, 0.011))
    k.box("isolator-plate", "door-face", "sunflower", POLYMER, 0.174, 1.829, -0.268, 0.008, 0.064, 0.064)
    k.bead("isolator-knob", "door-face", "cherry", POLYMER, (0.190, 1.829, -0.268), (0.020, 0.030, 0.030))
    k.bar("swing-handle", "door-face", "ink", POLYMER, (0.180, 1.060, -0.345), (0.180, 1.250, -0.345), 0.022, 0.018)
    return (
        text("The character: a tall shallow cream slab on a cocoa plinth, chocked on a yellow half pallet, with a row of five gland knobs and chopped black cable stubs like hair and four blue lifting eyes on its roof; the door wears a black-framed blue screen, a traffic light of three lamps, a red knob on a yellow plate and a long black handle.", "Die Figur: eine hohe flache cremeweisse Scheibe auf kakaobraunem Sockel, verkeilt auf einer gelben Halbpalette, mit einer Reihe von fünf Verschraubungsknöpfen und abgehackten schwarzen Kabelstummeln wie Haare und vier blauen Kranösen auf dem Dach; die Tür trägt einen schwarz gerahmten blauen Bildschirm, eine Ampel aus drei Leuchten, einen roten Knauf auf gelber Platte und einen langen schwarzen Griff."),
        text("Door 34 mm thick instead of 25 mm, touch panel 0.24 × 0.17 m instead of 0.20 × 0.14 m, lamps 58 mm instead of 30 mm and spread to 76 mm apart, isolator plate 128 mm with a 60 mm knob instead of 70 and 44 mm, swing handle 0.23 m long and 44 mm thick instead of 0.15 m and 30 mm, glands 52 mm instead of 33 mm, cable stubs 22 mm instead of 14 mm, lifting eyes 56 mm instead of 40 mm, pallet boards 36 and 48 mm thick instead of 22 mm, chocks 44 mm. Pen 0.13 (0.325 mm contour) set by hand.", "Tür 34 mm dick statt 25 mm, Touchpanel 0,24 × 0,17 m statt 0,20 × 0,14 m, Leuchten 58 mm statt 30 mm und auf 76 mm Abstand gespreizt, Hauptschalterplatte 128 mm mit 60-mm-Knauf statt 70 und 44 mm, Schwenkgriff 0,23 m lang und 44 mm dick statt 0,15 m und 30 mm, Verschraubungen 52 mm statt 33 mm, Kabelstummel 22 mm statt 14 mm, Kranösen 56 mm statt 40 mm, Palettenbretter 36 und 48 mm dick statt 22 mm, Keile 44 mm. Stift 0,13 (0,325 mm Kontur) von Hand gesetzt."),
        text("The enclosure is one closed soap bar; the mounting plate with its grey ducts and the ordered rows (terminals, green I/O comb, three black stations, red transformer, switchgear) lies as a flat relief on its front behind the door, so the open door shows it. Cross boards merged into the deck boards, the ten I/O modules are five. Traces of use: the chopped cable stubs leaning each its own way, the cocoa ghosts of the removed labels (the plant label with its two rivet holes above the panel, three under the lamps), two cocoa scuffs on the right side sheet, the blue chip of bare steel on the plinth, the chocks nailed to the pallet with black nail heads.", "Das Gehäuse ist ein geschlossenes Seifenstück; die Montageplatte mit ihren grauen Kanälen und den geordneten Reihen (Klemmen, grüner E/A-Kamm, drei schwarze Stationen, roter Trafo, Schaltgeräte) liegt als flaches Relief auf seiner Front hinter der Tür, die offene Tür zeigt sie also. Querbretter mit den Deckbrettern verschmolzen, die zehn E/A-Module sind fünf. Gebrauchsspuren: die abgehackten Kabelstummel, jeder anders geneigt, die kakaobraunen Schatten der entfernten Schilder (das Anlagenschild mit seinen zwei Nietlöchern über dem Panel, drei unter den Leuchten), zwei kakaobraune Schrammen auf dem rechten Seitenblech, die blaue Abplatzung auf blanken Stahl am Sockel, die auf die Palette genagelten Keile mit schwarzen Nagelköpfen."),
        text("DIN rails, plate rails, rear sheet, hinges, the hollow of enclosure and plinth, wiring.", "Hutschienen, Plattenschienen, Rückwand, Bänder, die Höhlung von Gehäuse und Sockel, Verdrahtung."),
    )


def toy(k):
    k.pen = 0.09
    for i, x in enumerate((-0.246, 0.0, 0.246)):
        k.box("bottom-board-%d" % i, "pallet", "sunflower", SOFT, x, 0.025, 0.0, 0.052, 0.025, 0.398)
        for j, z in enumerate((-0.340, 0.0, 0.340)):
            k.box("block-%d-%d" % (i, j), "pallet", "shade", SOFT, x, 0.070, z, 0.048, 0.030, 0.056)
    for i, x in ((0, -0.200), (2, 0.0), (4, 0.200)):
        k.box("deck-board-%d" % i, "pallet", "sunflower", SOFT, x, 0.117, 0.0, 0.097, 0.027, 0.398)
    k.box("chock-front", "pallet", "shade", SOFT, 0.180, 0.170, 0.0, 0.027, 0.026, 0.370)
    k.box("chock-back", "pallet", "shade", SOFT, -0.180, 0.170, 0.0, 0.027, 0.026, 0.370)
    k.box("plinth", "cabinet", "shade", PLINTH, -0.002, 0.194, 0.0, 0.146, 0.050, 0.392)
    k.bead("plinth-chip", "cabinet", "sky", GALV, (0.1445, 0.214, -0.280), (0.004, 0.028, 0.055))
    k.box("shell", "cabinet", "cream", PAINT, -0.014, 1.144, 0.0, 0.136, 0.900, 0.398)
    scuff(k, "side-scuff-0", [(-0.095, 0.560, 0.010), (-0.050, 0.580, 0.028), (0.010, 0.610, 0.030), (0.050, 0.630, 0.018), (0.070, 0.640, 0.008)], -0.399)
    for i, z, lean, tip in ((0, -0.200, 0.008, -0.010), (2, 0.0, -0.008, 0.008), (4, 0.200, 0.006, 0.010)):
        k.bead("gland-%d" % i, "cabinet", "cream", AMIDE, (-0.070, 2.058, z), (0.034, 0.022, 0.034))
        k.bar("cable-stub-%d" % i, "cabinet", "ink", CABLE, (-0.070, 2.066, z), (-0.070 + lean, 2.091, z + tip), 0.014)
    for i, (x, z) in enumerate(((0.085, -0.300), (0.085, 0.300), (-0.085, -0.300), (-0.085, 0.300))):
        k.wheel("eyebolt-%d" % i, "cabinet", "sky", GALV, (x, 2.072, z), 0.032, 0.032, 0.025)
    k.box("mounting-plate", "cabinet", "sky", GALV, 0.123, 1.144, 0.0, 0.003, 0.840, 0.350)
    k.box("duct-right", "cabinet", "shade", DUCT, 0.1275, 1.154, -0.314, 0.003, 0.800, 0.027)
    k.box("duct-left", "cabinet", "shade", DUCT, 0.1275, 1.154, 0.314, 0.003, 0.800, 0.027)
    for i, y in ((0, 0.390), (2, 0.880), (4, 1.424), (6, 1.930)):
        k.box("duct-%d" % i, "cabinet", "shade", DUCT, 0.1275, y, 0.0, 0.003, 0.028, 0.280)
    k.box("terminals-lower", "cabinet", "cream", POLYMER, 0.1275, 0.635, 0.0, 0.003, 0.075, 0.265)
    k.box("io-module-0", "cabinet", "grass", POLYMER, 0.1275, 1.030, -0.075, 0.003, 0.062, 0.200)
    k.box("coupling-relays", "cabinet", "sunflower", POLYMER, 0.1275, 1.030, 0.215, 0.003, 0.050, 0.062)
    for i, z in enumerate((-0.200, 0.0, 0.200)):
        k.box("controller-%d" % i, "cabinet", "ink", POLYMER, 0.1275, 1.262, z, 0.003, 0.064, 0.084)
    k.box("transformer", "cabinet", "cherry", CORE, 0.1285, 1.570, 0.180, 0.004, 0.076, 0.105)
    k.box("fuse-terminals", "cabinet", "cream", POLYMER, 0.1275, 1.570, -0.130, 0.003, 0.046, 0.150)
    k.box("main-switch", "cabinet", "cherry", POLYMER, 0.1275, 1.790, -0.235, 0.003, 0.056, 0.050)
    k.box("circuit-breakers", "cabinet", "cream", POLYMER, 0.1275, 1.790, -0.050, 0.003, 0.054, 0.120)
    k.box("contactors", "cabinet", "ink", POLYMER, 0.1275, 1.790, 0.170, 0.003, 0.050, 0.085)
    k.box("document-pocket", "door-inside", "shade", POLYMER, 0.113, 1.229, 0.0, 0.011, 0.170, 0.160)
    k.box("door-leaf", "door", "cream", PAINT, 0.152, 1.144, 0.0, 0.025, 0.892, 0.396)
    k.box("touch-panel", "door-face", "ink", POLYMER, 0.184, 1.714, 0.0, 0.009, 0.098, 0.130)
    k.box("touch-screen", "door-face", "sky", POLYMER, 0.1945, 1.714, 0.0, 0.003, 0.060, 0.092)
    for i, (z, sw) in enumerate(((-0.122, "cherry"), (-0.036, "sunflower"), (0.050, "grass"))):
        k.bead("lamp-%d" % i, "door-face", sw, POLYMER, (0.180, 1.538, z), (0.015, 0.034, 0.034))
    k.box("label-ghost-1", "door-face", "shade", PAINT, 0.1775, 1.456, -0.036, 0.003, 0.027, 0.120)
    k.box("label-ghost-plant", "door-face", "shade", PAINT, 0.1775, 1.930, -0.030, 0.003, 0.042, 0.112)
    k.bead("rivet-hole-0", "door-face", "ink", PAINT, (0.1805, 1.930, -0.100), (0.003, 0.015, 0.015))
    k.bead("rivet-hole-1", "door-face", "ink", PAINT, (0.1805, 1.930, 0.040), (0.003, 0.015, 0.015))
    k.box("isolator-plate", "door-face", "sunflower", POLYMER, 0.184, 1.826, -0.272, 0.009, 0.078, 0.078)
    k.bead("isolator-knob", "door-face", "cherry", POLYMER, (0.203, 1.826, -0.272), (0.022, 0.036, 0.036))
    k.bar("swing-handle", "door-face", "ink", POLYMER, (0.190, 1.040, -0.340), (0.190, 1.260, -0.340), 0.027, 0.022)
    return (
        text("The toy: the cream slab on its cocoa plinth on the yellow pallet, three gland knobs with chopped black stubs and four blue lifting eyes on the roof; on the door the black-framed blue screen, the traffic light, the red knob on its yellow plate and the black handle.", "Das Spielzeug: die cremeweisse Scheibe auf kakaobraunem Sockel auf der gelben Palette, drei Verschraubungsknöpfe mit abgehackten schwarzen Stummeln und vier blaue Kranösen auf dem Dach; an der Tür der schwarz gerahmte blaue Bildschirm, die Ampel, der rote Knauf auf gelber Platte und der schwarze Griff."),
        text("Door 50 mm thick, touch panel 0.26 × 0.20 m, lamps 68 mm (1.2 times the 1:50 lamp), isolator plate 156 mm with a 72 mm knob, swing handle 54 mm thick, glands 68 mm, stubs 28 mm, lifting eyes 64 mm and 50 mm thick, pallet boards 50 and 54 mm, three deck boards 0.19 m wide, so that every colour survives the 0.225 mm contour of the pen set by hand.", "Tür 50 mm dick, Touchpanel 0,26 × 0,20 m, Leuchten 68 mm (1,2-mal die Leuchte von 1:50), Hauptschalterplatte 156 mm mit 72-mm-Knauf, Schwenkgriff 54 mm dick, Verschraubungen 68 mm, Stummel 28 mm, Kranösen 64 mm und 50 mm dick, Palettenbretter 50 und 54 mm, drei Deckbretter von 0,19 m Breite, damit jede Farbe die 0,225-mm-Kontur des von Hand gesetzten Stifts übersteht."),
        text("Three glands stand for five, three deck boards for five, four ducts for seven; the two terminal strips are one cream band, the I/O comb one green bar, power supply merged into the transformer, the switchgear three blocks; the three small label ghosts are one cocoa strip under the lamps. Traces of use: three chopped stubs, the cocoa ghost of the plant label with two rivet holes, the ghost strip under the lamps, one scuff on the right side sheet, the blue chip on the plinth.", "Drei Verschraubungen stehen für fünf, drei Deckbretter für fünf, vier Kanäle für sieben; die zwei Klemmleisten sind ein cremeweisses Band, der E/A-Kamm ein grüner Balken, das Netzteil mit dem Trafo verschmolzen, die Schaltgeräte drei Blöcke; die drei kleinen Schilderschatten sind ein kakaobrauner Streifen unter den Leuchten. Gebrauchsspuren: drei abgehackte Stummel, der kakaobraune Schatten des Anlagenschilds mit zwei Nietlöchern, der Schattenstreifen unter den Leuchten, eine Schramme auf dem rechten Seitenblech, die blaue Abplatzung am Sockel."),
        text("Nail heads, eye bores, second scuff, two glands, residual-current device, fuse holders, power supply and everything omitted at 1:50.", "Nagelköpfe, Ösenbohrungen, zweite Schramme, zwei Verschraubungen, FI-Schalter, Sicherungshalter, Netzteil und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.06
    for i, x in enumerate((-0.245, 0.0, 0.245)):
        k.box("block-%d-1" % i, "pallet", "shade", SOFT, x, 0.042, 0.0, 0.053, 0.042, 0.398)
    k.box("deck-board-2", "pallet", "sunflower", SOFT, 0.0, 0.108, 0.0, 0.298, 0.036, 0.398)
    k.box("plinth", "cabinet", "shade", PLINTH, -0.004, 0.199, 0.0, 0.144, 0.055, 0.392)
    k.bead("plinth-chip", "cabinet", "sky", GALV, (0.1405, 0.226, -0.260), (0.004, 0.030, 0.075))
    k.box("shell", "cabinet", "cream", PAINT, -0.019, 1.149, 0.0, 0.131, 0.895, 0.398)
    scuff(k, "side-scuff-0", [(-0.110, 0.560, 0.014), (-0.060, 0.585, 0.038), (0.010, 0.615, 0.040), (0.060, 0.640, 0.024), (0.085, 0.652, 0.010)], -0.399)
    for i, z, lean, tip in ((0, -0.210, 0.008, -0.012), (2, 0.0, -0.010, 0.010), (4, 0.210, 0.008, 0.012)):
        k.bead("gland-%d" % i, "cabinet", "cream", AMIDE, (-0.060, 2.056, z), (0.044, 0.024, 0.044))
        k.bar("cable-stub-%d" % i, "cabinet", "ink", CABLE, (-0.060, 2.062, z), (-0.060 + lean, 2.088, z + tip), 0.018)
    k.bead("eyebolt-0", "cabinet", "sky", GALV, (0.060, 2.066, -0.330), (0.038, 0.038, 0.038))
    k.bead("eyebolt-1", "cabinet", "sky", GALV, (0.060, 2.066, 0.330), (0.038, 0.038, 0.038))
    k.box("mounting-plate", "cabinet", "sky", GALV, 0.113, 1.144, 0.0, 0.003, 0.830, 0.345)
    k.box("duct-right", "cabinet", "shade", DUCT, 0.1175, 1.144, -0.300, 0.003, 0.790, 0.037)
    k.box("duct-left", "cabinet", "shade", DUCT, 0.1175, 1.144, 0.300, 0.003, 0.790, 0.037)
    k.box("terminals-lower", "cabinet", "cream", POLYMER, 0.1175, 0.600, 0.0, 0.003, 0.110, 0.235)
    k.box("io-module-0", "cabinet", "grass", POLYMER, 0.1175, 0.970, 0.0, 0.003, 0.085, 0.235)
    k.box("controller-1", "cabinet", "ink", POLYMER, 0.1175, 1.265, 0.0, 0.003, 0.085, 0.235)
    k.box("transformer", "cabinet", "cherry", CORE, 0.1185, 1.560, 0.110, 0.004, 0.095, 0.125)
    k.box("circuit-breakers", "cabinet", "cream", POLYMER, 0.1175, 1.830, -0.040, 0.003, 0.085, 0.195)
    k.box("document-pocket", "door-inside", "shade", POLYMER, 0.103, 1.229, 0.0, 0.011, 0.180, 0.170)
    k.box("door-leaf", "door", "cream", PAINT, 0.155, 1.144, 0.0, 0.036, 0.890, 0.396)
    k.box("touch-panel", "door-face", "ink", POLYMER, 0.198, 1.690, 0.030, 0.010, 0.115, 0.150)
    k.box("touch-screen", "door-face", "sky", POLYMER, 0.2095, 1.690, 0.030, 0.003, 0.064, 0.098)
    for i, (z, sw) in enumerate(((-0.075, "cherry"), (0.030, "sunflower"), (0.135, "grass"))):
        k.bead("lamp-%d" % i, "door-face", sw, POLYMER, (0.194, 1.490, z), (0.016, 0.042, 0.042))
    k.box("label-ghost-plant", "door-face", "shade", PAINT, 0.1915, 1.920, 0.030, 0.003, 0.055, 0.135)
    k.bead("rivet-hole-0", "door-face", "ink", PAINT, (0.1945, 1.920, -0.055), (0.003, 0.021, 0.021))
    k.bead("rivet-hole-1", "door-face", "ink", PAINT, (0.1945, 1.920, 0.115), (0.003, 0.021, 0.021))
    k.box("isolator-plate", "door-face", "sunflower", POLYMER, 0.198, 1.800, -0.268, 0.010, 0.098, 0.098)
    k.bead("isolator-knob", "door-face", "cherry", POLYMER, (0.218, 1.800, -0.268), (0.024, 0.046, 0.046))
    k.bar("swing-handle", "door-face", "ink", POLYMER, (0.206, 1.020, -0.325), (0.206, 1.290, -0.325), 0.034, 0.028)
    return (
        text("The pictogram: a cream slab on a cocoa foot on a yellow board, three hairs and two blue ears on top, on the door a black-framed blue screen, three coloured lamp dots, a red knob on yellow and a black handle.", "Das Piktogramm: eine cremeweisse Scheibe auf kakaobraunem Fuss auf einem gelben Brett, drei Haare und zwei blaue Ohren obenauf, an der Tür ein schwarz gerahmter blauer Bildschirm, drei farbige Leuchtenpunkte, ein roter Knauf auf Gelb und ein schwarzer Griff."),
        text("Door 72 mm thick, touch panel 0.30 × 0.23 m, lamps 84 mm (1.45 times the 1:50 lamp), isolator plate 196 mm with a 92 mm knob, swing handle 68 mm thick and 0.33 m long, glands 88 mm, stubs 36 mm, lifting eyes balls of 76 mm, deck 72 mm on runners of 84 mm, so that every colour survives the 0.15 mm contour of the pen set by hand.", "Tür 72 mm dick, Touchpanel 0,30 × 0,23 m, Leuchten 84 mm (1,45-mal die Leuchte von 1:50), Hauptschalterplatte 196 mm mit 92-mm-Knauf, Schwenkgriff 68 mm dick und 0,33 m lang, Verschraubungen 88 mm, Stummel 36 mm, Kranösen als Kugeln von 76 mm, Deck 72 mm auf Kufen von 84 mm, damit jede Farbe die 0,15-mm-Kontur des von Hand gesetzten Stifts übersteht."),
        text("Bottom boards and blocks are three cocoa runners under one yellow deck; two lifting eyes stand for four; behind the door the plate keeps two ducts and one band per kind (terminals, I/O, stations, transformer, switchgear). Traces of use: three chopped stubs, the cocoa ghost of the plant label with two rivet holes, one scuff on the right side sheet, the blue chip on the plinth.", "Bodenbretter und Klötze sind drei kakaobraune Kufen unter einem gelben Deck; zwei Kranösen stehen für vier; hinter der Tür behält die Platte zwei Kanäle und je ein Band pro Art (Klemmen, E/A, Stationen, Trafo, Schaltgeräte). Gebrauchsspuren: drei abgehackte Stummel, der kakaobraune Schatten des Anlagenschilds mit zwei Nietlöchern, eine Schramme auf dem rechten Seitenblech, die blaue Abplatzung am Sockel."),
        text("Chocks, horizontal ducts, relays, main switch, contactors, fuse terminals, ghost strip under the lamps and everything omitted at 1:100.", "Keile, waagrechte Kanäle, Relais, Hauptschalter, Schütze, Sicherungsklemmen, Schattenstreifen unter den Leuchten und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    for i, x in enumerate((-0.240, 0.0, 0.240)):
        k.box("block-%d-1" % i, "pallet", "shade", SOFT, x, 0.040, 0.0, 0.058, 0.040, 0.398)
    k.box("deck-board-2", "pallet", "sunflower", SOFT, 0.0, 0.097, 0.0, 0.298, 0.047, 0.398)
    k.box("plinth", "cabinet", "shade", PLINTH, -0.010, 0.204, 0.0, 0.138, 0.060, 0.390)
    k.box("shell", "cabinet", "cream", PAINT, -0.030, 1.154, 0.0, 0.120, 0.890, 0.398)
    scuff(k, "side-scuff-0", [(-0.125, 0.570, 0.020), (-0.070, 0.600, 0.055), (0.000, 0.640, 0.058), (0.050, 0.672, 0.036), (0.075, 0.688, 0.015)], -0.399)
    for i, z, lean, tip in ((0, -0.200, 0.010, -0.015), (2, 0.0, -0.012, 0.012), (4, 0.200, 0.010, 0.015)):
        k.bar("cable-stub-%d" % i, "cabinet", "ink", CABLE, (-0.050, 2.030, z), (-0.050 + lean, 2.080, z + tip), 0.028)
    k.bead("eyebolt-0", "cabinet", "sky", GALV, (0.045, 2.054, -0.345), (0.050, 0.050, 0.050))
    k.bead("eyebolt-1", "cabinet", "sky", GALV, (0.045, 2.054, 0.345), (0.050, 0.050, 0.050))
    k.box("mounting-plate", "cabinet", "sky", GALV, 0.092, 1.144, 0.0, 0.004, 0.800, 0.330)
    k.box("document-pocket", "door-inside", "shade", POLYMER, 0.081, 1.229, 0.0, 0.011, 0.190, 0.180)
    k.box("door-leaf", "door", "cream", PAINT, 0.150, 1.144, 0.0, 0.052, 0.888, 0.396)
    k.box("touch-panel", "door-face", "ink", POLYMER, 0.210, 1.590, 0.070, 0.010, 0.135, 0.170)
    k.box("touch-screen", "door-face", "sky", POLYMER, 0.2215, 1.590, 0.070, 0.004, 0.075, 0.110)
    for i, (z, sw) in enumerate(((-0.060, "cherry"), (0.070, "sunflower"), (0.200, "grass"))):
        k.bead("lamp-%d" % i, "door-face", sw, POLYMER, (0.208, 1.330, z), (0.018, 0.056, 0.056))
    k.box("label-ghost-plant", "door-face", "shade", PAINT, 0.2035, 1.900, 0.070, 0.004, 0.068, 0.165)
    k.box("isolator-plate", "door-face", "sunflower", POLYMER, 0.210, 1.700, -0.262, 0.010, 0.120, 0.120)
    k.bead("isolator-knob", "door-face", "cherry", POLYMER, (0.232, 1.700, -0.262), (0.026, 0.066, 0.066))
    k.bar("swing-handle", "door-face", "ink", POLYMER, (0.222, 0.960, -0.310), (0.222, 1.300, -0.310), 0.040, 0.034)
    return (
        text("The confetti: a cream stick on a cocoa foot on a yellow board with three black hairs and two blue ears, on its face a blue screen in black, three lamp dots, a red dot on yellow and a black stroke.", "Das Konfetti: ein cremeweisser Stab auf kakaobraunem Fuss auf einem gelben Brett mit drei schwarzen Haaren und zwei blauen Ohren, im Gesicht ein blauer Bildschirm in Schwarz, drei Leuchtenpunkte, ein roter Punkt auf Gelb und ein schwarzer Strich."),
        text("Door 104 mm thick, touch panel 0.34 × 0.27 m, lamps 112 mm (twice the 1:50 lamp) and 130 mm apart, isolator plate 240 mm with a 132 mm knob (twice), swing handle 80 mm thick and 0.42 m long, stubs 56 mm, lifting eyes balls of 100 mm sunk halfway into the roof, plinth 120 mm, deck 94 mm, label ghost 0.33 × 0.14 m: every colour is at least twice the 0.1 mm contour of the thin pen.", "Tür 104 mm dick, Touchpanel 0,34 × 0,27 m, Leuchten 112 mm (doppelte Leuchte von 1:50) mit 130 mm Abstand, Hauptschalterplatte 240 mm mit 132-mm-Knauf (doppelt), Schwenkgriff 80 mm dick und 0,42 m lang, Stummel 56 mm, Kranösen als halb im Dach versenkte Kugeln von 100 mm, Sockel 120 mm, Deck 94 mm, Schilderschatten 0,33 × 0,14 m: jede Farbe misst mindestens das Doppelte der 0,1-mm-Kontur des dünnen Stifts."),
        text("The pallet is three runners under a deck, the glands merged into the stubs; unlike the realistic 1:500 the blue mounting plate stays behind the door, so the open door shows a blue field. Traces of use: three chopped cable stubs, the cocoa ghost of the plant label, one cocoa scuff on the right side sheet.", "Die Palette ist drei Kufen unter einem Deck, die Verschraubungen mit den Stummeln verschmolzen; anders als im realistischen 1:500 bleibt die blaue Montageplatte hinter der Tür, die offene Tür zeigt also ein blaues Feld. Gebrauchsspuren: drei abgehackte Kabelstummel, der kakaobraune Schatten des Anlagenschilds, eine kakaobraune Schramme auf dem rechten Seitenblech."),
        text("Chocks, glands, plinth chip, rivet holes, ducts, device bands and every smaller part.", "Keile, Verschraubungen, Sockelabplatzung, Nietlöcher, Kanäle, Gerätebänder und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for id, views in (("door-leaf", dict(e=0.36, p=0.90)), ("document-pocket", dict(e=0.37)), ("shell", dict(e=0.38, p=0.90)), ("plinth", dict(e=0.38))):
        k.near[id].update(views)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
