"""🏢 Goofy reclaimed aluminium facade element: every number placed by hand (rest-pose metres: ahead, up, left; the element stands upright at rest and leans in the stored pose).

Usage: python3 reclaimed-facade-element.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-facade-element.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-facade-element"
CAP, GLASS, SHEET, TRAY, HOOK, EPDM, STEEL, RUBBER, PAD = "anodised-aluminium", "float-glass", "coated-aluminium-sheet", "galvanised-steel", "bracket-aluminium", "epdm", "stillage-steel", "rubber-strip", "pad-softwood"
SIDES = (("rear", 0.03, "pad-a"), ("front", 1.32, "pad-b"))


def character(k):
    for tag, x, pad in SIDES:
        k.box("runner-" + tag, "stillage", "cherry", STEEL, x, 0.04, 0.35, 0.04, 0.04, 0.60)
        k.bar("post-" + tag, "stillage", "cherry", STEEL, (x, 0.115, 0.118), (x, 2.565, 0.290), 0.036)
        k.bar("rubber-" + tag, "stillage", "ink", RUBBER, (x, 0.47, 0.101), (x, 2.53, 0.245), 0.014)
        k.bar("brace-" + tag, "stillage", "cherry", STEEL, (x, 1.880, 0.275), (x, 0.115, 0.890), 0.030)
        k.box("pad-" + tag, pad, "sunflower", PAD, x, 0.12, -0.047, 0.04, 0.04, 0.125)
    k.box("beam-sole", "stillage", "cherry", STEEL, 0.675, 0.04, -0.035, 0.605, 0.04, 0.04)
    k.box("beam-back", "stillage", "cherry", STEEL, 0.675, 0.04, 0.910, 0.605, 0.04, 0.04)
    k.bar("top-rail", "stillage", "cherry", STEEL, (0.07, 2.630, 0.290), (1.28, 2.630, 0.290), 0.032)
    k.box("mullion-rear", "element", "cream", CAP, 0.035, 1.91, 0.0, 0.035, 1.75, 0.075)
    k.box("mullion-front", "element", "cream", CAP, 1.315, 1.91, 0.0, 0.035, 1.75, 0.075)
    k.box("transom-sill", "element", "cream", CAP, 0.675, 0.195, 0.0, 0.62, 0.035, 0.070)
    k.box("transom-middle", "element", "cream", CAP, 0.675, 1.250, 0.0, 0.62, 0.050, 0.070)
    k.box("transom-head", "element", "cream", CAP, 0.675, 3.625, 0.0, 0.62, 0.035, 0.070)
    k.box("glass", "element", "sky", GLASS, 0.675, 2.450, -0.047, 0.61, 1.155, 0.016)
    k.box("spandrel", "element", "grass", SHEET, 0.675, 0.715, -0.045, 0.61, 0.490, 0.016)
    k.box("tray", "element", "sky", TRAY, 0.675, 0.715, 0.030, 0.60, 0.480, 0.012)
    for tag, x, _ in SIDES:
        k.bar("hook-" + tag, "element", "sky", HOOK, (x, 3.500, 0.060), (x, 3.500, 0.170), 0.028)
        k.bar("hook-nose-" + tag, "element", "sky", HOOK, (x, 3.490, 0.170), (x, 3.405, 0.170), 0.025, 0.020)
    k.bend("gasket-head", "element", "ink", EPDM, [(0.20, 3.670, 0.010, 0.0125), (0.42, 3.676, 0.010, 0.0125), (0.68, 3.670, 0.010, 0.0125), (0.95, 3.675, 0.010, 0.0125)])
    k.bend("gasket-loose", "element", "ink", EPDM, [(0.035, 3.600, -0.085, 0.012), (0.045, 3.480, -0.085, 0.012), (0.075, 3.360, -0.085, 0.013), (0.100, 3.260, -0.085, 0.012), (0.140, 3.210, -0.085, 0.012)])
    k.egg("sealant-front", "element", "shade", CAP, "y", [(2.00, 1.352, 0.006, 0.018), (2.30, 1.352, 0.006, 0.030), (2.70, 1.352, 0.006, 0.022), (3.05, 1.352, 0.006, 0.032), (3.30, 1.352, 0.006, 0.016)], cz=-0.025)
    k.egg("sealant-rear", "element", "shade", CAP, "y", [(0.50, -0.002, 0.006, 0.016), (0.80, -0.002, 0.006, 0.028), (1.20, -0.002, 0.006, 0.024), (1.60, -0.002, 0.006, 0.018)], cz=-0.025)
    k.bead("hole-rear", "element", "ink", CAP, (0.450, 1.250, -0.074), (0.016, 0.016, 0.004))
    k.bead("hole-front", "element", "ink", CAP, (0.900, 1.250, -0.074), (0.016, 0.016, 0.004))
    k.bar("scratch-long", "element", "cream", SHEET, (0.300, 0.960, -0.050), (0.640, 0.800, -0.050), 0.022, 0.010)
    k.bar("scratch-short", "element", "cream", SHEET, (0.720, 0.380, -0.050), (0.900, 0.440, -0.050), 0.020, 0.010)
    k.bead("dent", "element", "shade", SHEET, (0.980, 0.560, -0.0625), (0.090, 0.070, 0.004))
    k.egg("streak-long", "element", "shade", SHEET, "y", [(0.560, 0.250, 0.022, 0.003), (0.610, 0.250, 0.045, 0.004), (0.680, 0.250, 0.042, 0.004), (0.760, 0.250, 0.028, 0.004), (0.950, 0.248, 0.026, 0.004), (1.200, 0.250, 0.030, 0.003)], cz=-0.0625)
    k.egg("streak-short", "element", "shade", SHEET, "y", [(0.900, 1.120, 0.020, 0.003), (0.940, 1.120, 0.040, 0.004), (0.990, 1.120, 0.038, 0.004), (1.050, 1.120, 0.026, 0.004), (1.200, 1.120, 0.028, 0.003)], cz=-0.0625)
    return (
        text("The character: a tall cream frame with a sky pane over a grass-green spandrel leans against a cherry stillage on two yellow pads, two blue hooks behind its head and a black gasket worm dangling from the top corner.", "Die Figur: ein hoher cremeweißer Rahmen mit himmelblauer Scheibe über einer grasgrünen Brüstung lehnt an einem kirschroten Gestell auf zwei gelben Klötzen, zwei blaue Haken hinter dem Kopf und ein schwarzer Dichtungswurm baumelt von der oberen Ecke."),
        text("Frame 70 mm wide instead of 40 mm and the middle transom 100 mm instead of 60 mm, hooks as hoses of 56 mm instead of 16 mm plate, gasket cords 25 mm instead of 12 mm, rubber strips 28 mm instead of 10 mm, stillage posts and braces as hoses of 60 to 72 mm; the outer box is the realistic one.", "Rahmen 70 mm statt 40 mm breit und der Mittelriegel 100 mm statt 60 mm, Haken als Schläuche von 56 mm statt 16-mm-Platte, Dichtungsschnüre 25 mm statt 12 mm, Gummistreifen 28 mm statt 10 mm, Gestellpfosten und Streben als Schläuche von 60 bis 72 mm; der Außenkasten ist der realistische."),
        text("Cap, thermal break and inner profile are one soap bar per member, the insulating glass one pane, the spandrel a green sheet with the galvanised tray behind. Traces of use: the black gasket cord lying loose on the head and the one hanging in front of the top corner; two cocoa run-off streaks with drops, two cream scratches down to the bare metal and a cocoa dent on the spandrel; cocoa sealant residue along both mullion edges; two blind fixing holes in ink in the middle transom.", "Deckschale, thermische Trennung und Innenprofil sind je Stab ein Seifenstück, das Isolierglas eine Scheibe, die Brüstung ein grünes Blech mit der verzinkten Wanne dahinter. Gebrauchsspuren: die schwarze Dichtungsschnur lose auf dem Kopfriegel und die vor der oberen Ecke hängende; zwei kakaobraune Ablaufspuren mit Tropfen, zwei cremeweiße Kratzer bis aufs blanke Metall und eine kakaobraune Delle auf der Brüstung; kakaobraune Dichtstoffreste entlang beider Pfostenkanten; zwei blinde Befestigungslöcher in Tusche im Mittelriegel."),
        text("Thermal break as a stripe, glazing gaskets, spacer and second pane, mineral wool, jacking bolts, interlock leg and the notch of the hooks.", "Thermische Trennung als Streifen, Glasdichtungen, Abstandhalter und zweite Scheibe, Mineralwolle, Justierschrauben, Kopplungssteg und die Kerbe der Haken."),
    )


def toy(k):
    k.pen = 0.12
    for tag, x, pad in SIDES:
        k.box("runner-" + tag, "stillage", "cherry", STEEL, x, 0.04, 0.35, 0.04, 0.04, 0.60)
        k.bar("post-" + tag, "stillage", "cherry", STEEL, (x, 0.120, 0.122), (x, 2.560, 0.294), 0.040)
        k.bar("brace-" + tag, "stillage", "cherry", STEEL, (x, 1.870, 0.280), (x, 0.120, 0.885), 0.035)
        k.box("pad-" + tag, pad, "sunflower", PAD, x, 0.12, -0.047, 0.04, 0.04, 0.125)
    k.box("beam-sole", "stillage", "cherry", STEEL, 0.675, 0.04, -0.035, 0.605, 0.04, 0.04)
    k.box("beam-back", "stillage", "cherry", STEEL, 0.675, 0.04, 0.910, 0.605, 0.04, 0.04)
    k.bar("top-rail", "stillage", "cherry", STEEL, (0.07, 2.630, 0.294), (1.28, 2.630, 0.294), 0.036)
    k.box("mullion-rear", "element", "cream", CAP, 0.045, 1.91, 0.0, 0.045, 1.75, 0.075)
    k.box("mullion-front", "element", "cream", CAP, 1.305, 1.91, 0.0, 0.045, 1.75, 0.075)
    k.box("transom-sill", "element", "cream", CAP, 0.675, 0.205, 0.0, 0.60, 0.045, 0.070)
    k.box("transom-middle", "element", "cream", CAP, 0.675, 1.250, 0.0, 0.60, 0.060, 0.070)
    k.box("transom-head", "element", "cream", CAP, 0.675, 3.615, 0.0, 0.60, 0.045, 0.070)
    k.box("glass", "element", "sky", GLASS, 0.675, 2.440, -0.047, 0.585, 1.130, 0.016)
    k.box("spandrel", "element", "grass", SHEET, 0.675, 0.720, -0.045, 0.585, 0.470, 0.016)
    for tag, x, _ in SIDES:
        k.bar("hook-" + tag, "element", "sky", HOOK, (x, 3.470, 0.060), (x, 3.470, 0.180), 0.030, 0.042)
    k.bend("gasket-loose", "element", "ink", EPDM, [(0.045, 3.580, -0.093, 0.020), (0.055, 3.440, -0.093, 0.020), (0.095, 3.300, -0.093, 0.021), (0.135, 3.190, -0.093, 0.020), (0.190, 3.130, -0.093, 0.020)])
    k.egg("sealant-front", "element", "shade", CAP, "y", [(1.95, 1.353, 0.007, 0.026), (2.30, 1.353, 0.007, 0.044), (2.70, 1.353, 0.007, 0.034), (3.05, 1.353, 0.007, 0.046), (3.32, 1.353, 0.007, 0.024)], cz=-0.020)
    k.bead("hole-rear", "element", "ink", CAP, (0.450, 1.250, -0.074), (0.022, 0.022, 0.005))
    k.bead("hole-front", "element", "ink", CAP, (0.900, 1.250, -0.074), (0.022, 0.022, 0.005))
    k.bar("scratch-long", "element", "cream", SHEET, (0.300, 0.980, -0.052), (0.660, 0.800, -0.052), 0.030, 0.014)
    k.bead("dent", "element", "shade", SHEET, (0.980, 0.540, -0.0625), (0.110, 0.085, 0.005))
    k.egg("streak-long", "element", "shade", SHEET, "y", [(0.520, 0.260, 0.030, 0.004), (0.580, 0.260, 0.064, 0.005), (0.670, 0.260, 0.060, 0.005), (0.770, 0.260, 0.042, 0.005), (0.950, 0.258, 0.040, 0.005), (1.185, 0.260, 0.044, 0.004)], cz=-0.0625)
    return (
        text("The toy: the cream frame with sky pane and green spandrel against the cherry stillage, every main part of the 1:50 figure with calmer outlines.", "Das Spielzeug: der cremeweiße Rahmen mit himmelblauer Scheibe und grüner Brüstung am kirschroten Gestell, jedes Hauptteil der 1:50-Figur mit ruhigeren Umrissen."),
        text("Frame 90 mm wide and middle transom 120 mm, hooks one hose each swelling to a knob of 84 mm, gasket cord 40 mm, blind holes 44 mm, streak 80 mm wide with a drop of 128 mm, dent 220 mm, scratch 64 mm at its fat end so that each survives the contour; pen 0.12 (0.3 mm contour) so that the cherry hoses keep their colour.", "Rahmen 90 mm breit und Mittelriegel 120 mm, die Haken je ein Schlauch, der zu einem Knauf von 84 mm anschwillt, Dichtungsschnur 40 mm, blinde Löcher 44 mm, Ablaufspur 80 mm breit mit einem Tropfen von 128 mm, Delle 220 mm, Kratzer am dicken Ende 64 mm, damit jedes die Kontur übersteht; Stift 0,12 (0,3 mm Kontur), damit die kirschroten Schläuche ihre Farbe behalten."),
        text("Rubber strips merged into the posts, the hook nose into its arm, the tray into the spandrel. Traces of use: the gasket cord hanging in front of the top corner, one run-off streak, one scratch and the dent on the spandrel, sealant residue on one mullion edge, the two blind holes.", "Gummistreifen mit den Pfosten verschmolzen, die Hakennase mit ihrem Arm, die Wanne mit der Brüstung. Gebrauchsspuren: die vor der oberen Ecke hängende Dichtungsschnur, eine Ablaufspur, ein Kratzer und die Delle auf der Brüstung, Dichtstoffrest an einer Pfostenkante, die beiden blinden Löcher."),
        text("Gasket cord on the head, second streak and scratch, sealant on the rear edge and everything omitted at 1:50.", "Dichtungsschnur auf dem Kopfriegel, zweite Ablaufspur und zweiter Kratzer, Dichtstoff an der hinteren Kante und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.08
    for tag, x, pad in (("rear", 0.04, "pad-a"), ("front", 1.31, "pad-b")):
        k.box("runner-" + tag, "stillage", "cherry", STEEL, x, 0.045, 0.35, 0.05, 0.045, 0.60)
        k.bar("post-" + tag, "stillage", "cherry", STEEL, (x, 0.135, 0.130), (x, 2.555, 0.305), 0.050)
        k.bar("brace-" + tag, "stillage", "cherry", STEEL, (x, 1.860, 0.290), (x, 0.135, 0.875), 0.045)
        k.box("pad-" + tag, pad, "sunflower", PAD, x, 0.122, -0.047, 0.05, 0.038, 0.125)
    k.bar("top-rail", "stillage", "cherry", STEEL, (0.09, 2.625, 0.300), (1.26, 2.620, 0.305), 0.045)
    k.box("mullion-rear", "element", "cream", CAP, 0.060, 1.91, 0.0, 0.060, 1.75, 0.075)
    k.box("mullion-front", "element", "cream", CAP, 1.290, 1.91, 0.0, 0.060, 1.75, 0.075)
    k.box("transom-sill", "element", "cream", CAP, 0.675, 0.220, 0.0, 0.57, 0.060, 0.070)
    k.box("transom-middle", "element", "cream", CAP, 0.675, 1.250, 0.0, 0.57, 0.070, 0.070)
    k.box("transom-head", "element", "cream", CAP, 0.675, 3.600, 0.0, 0.57, 0.060, 0.070)
    k.box("glass", "element", "sky", GLASS, 0.675, 2.430, -0.047, 0.555, 1.110, 0.018)
    k.box("spandrel", "element", "grass", SHEET, 0.675, 0.730, -0.045, 0.555, 0.450, 0.018)
    k.bar("hook-rear", "element", "sky", HOOK, (0.050, 3.460, 0.050), (0.050, 3.460, 0.170), 0.042, 0.055)
    k.bar("hook-front", "element", "sky", HOOK, (1.300, 3.460, 0.050), (1.300, 3.460, 0.170), 0.042, 0.055)
    k.bend("gasket-loose", "element", "ink", EPDM, [(0.070, 3.550, -0.105, 0.030), (0.085, 3.380, -0.105, 0.030), (0.140, 3.220, -0.105, 0.031), (0.215, 3.110, -0.105, 0.030)])
    k.egg("streak-long", "element", "shade", SHEET, "y", [(0.440, 0.290, 0.045, 0.005), (0.520, 0.290, 0.090, 0.006), (0.640, 0.290, 0.086, 0.006), (0.780, 0.290, 0.062, 0.006), (0.950, 0.288, 0.058, 0.006), (1.170, 0.290, 0.062, 0.005)], cz=-0.066)
    return (
        text("The pictogram: a cream ladder of two fields, sky above and green below, leaning on a cherry triangle.", "Das Piktogramm: eine cremeweiße Leiter aus zwei Feldern, oben himmelblau und unten grün, an ein kirschrotes Dreieck gelehnt."),
        text("Frame 120 mm wide (three times) and middle transom 140 mm, hooks swelling to knobs of 110 mm, gasket cord 60 mm, streak 120 mm wide with a drop of 180 mm, stillage hoses 1.4 times the 1:50 radius so that each survives the contour; pen 0.08 (0.2 mm contour), because with the full pen side view and plan were all ink.", "Rahmen 120 mm breit (dreifach) und Mittelriegel 140 mm, die Haken schwellen zu Knäufen von 110 mm, Dichtungsschnur 60 mm, Ablaufspur 120 mm breit mit einem Tropfen von 180 mm, Gestellschläuche mit 1,4-fachem Radius von 1:50, damit jedes die Kontur übersteht; Stift 0,08 (0,2 mm Kontur), weil Seitenansicht und Grundriss mit vollem Stift ganz Tusche waren."),
        text("The stillage is two runners, two posts, two braces and the top rail; frame, pane and spandrel of four sections each. Traces of use: the gasket cord hanging in front of the top corner and one run-off streak on the spandrel.", "Das Gestell besteht aus zwei Kufen, zwei Pfosten, zwei Streben und dem oberen Riegel; Rahmen, Scheibe und Brüstung aus je vier Schnitten. Gebrauchsspuren: die vor der oberen Ecke hängende Dichtungsschnur und eine Ablaufspur auf der Brüstung."),
        text("Cross beams, blind holes, dent, scratch, sealant and everything omitted at 1:100.", "Querträger, blinde Löcher, Delle, Kratzer, Dichtstoff und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.05
    for tag, x in (("rear", 0.05), ("front", 1.30)):
        k.box("runner-" + tag, "stillage", "cherry", STEEL, x, 0.08, 0.35, 0.06, 0.08, 0.60)
        k.bar("post-" + tag, "stillage", "cherry", STEEL, (x, 0.225, 0.160), (x, 2.530, 0.322), 0.065)
        k.bar("brace-" + tag, "stillage", "cherry", STEEL, (x, 1.820, 0.320), (x, 0.220, 0.850), 0.060)
    k.box("mullion-rear", "element", "cream", CAP, 0.080, 1.91, 0.0, 0.080, 1.75, 0.075)
    k.box("mullion-front", "element", "cream", CAP, 1.270, 1.91, 0.0, 0.080, 1.75, 0.075)
    k.box("transom-middle", "element", "cream", CAP, 0.675, 1.250, 0.0, 0.53, 0.090, 0.070)
    k.box("glass", "element", "sky", GLASS, 0.675, 2.480, -0.040, 0.535, 1.180, 0.030)
    k.box("spandrel", "element", "grass", SHEET, 0.675, 0.680, -0.040, 0.535, 0.520, 0.030)
    k.bead("hook-rear", "element", "sky", HOOK, (0.080, 3.450, 0.130), (0.080, 0.090, 0.100))
    k.bead("hook-front", "element", "sky", HOOK, (1.270, 3.450, 0.130), (0.080, 0.090, 0.100))
    k.bend("gasket-loose", "element", "ink", EPDM, [(0.110, 3.500, -0.125, 0.050), (0.130, 3.260, -0.125, 0.050), (0.230, 3.020, -0.125, 0.050)])
    return (
        text("The confetti: a sky field over a green field between two cream bars, a black worm at the top corner, leaning on two cherry props.", "Das Konfetti: ein himmelblaues über einem grünen Feld zwischen zwei cremeweißen Stäben, ein schwarzer Wurm an der oberen Ecke, an zwei kirschrote Stützen gelehnt."),
        text("Mullions 160 mm wide (four times) and middle transom 180 mm, hooks as balls of 180 mm, gasket cord a hose of 100 mm (eight times), stillage hoses 1.8 to 2 times the 1:50 radius, runners 160 mm high so that every colour survives the contour; pen 0.05 (0.125 mm contour), because the figure is 2.7 mm wide on paper.", "Pfosten 160 mm breit (vierfach) und Mittelriegel 180 mm, Haken als Kugeln von 180 mm, Dichtungsschnur ein Schlauch von 100 mm (achtfach), Gestellschläuche mit 1,8- bis 2-fachem Radius von 1:50, Kufen 160 mm hoch, damit jede Farbe die Kontur übersteht; Stift 0,05 (0,125 mm Kontur), weil die Figur auf dem Papier 2,7 mm breit ist."),
        text("Head and sill transom merged into pane and spandrel, which run to the top and bottom edge; pads merged into the runners; each hook one ball. The one trace of use that survives is the black gasket cord hanging in front of the top corner.", "Kopf- und Fußriegel mit Scheibe und Brüstung verschmolzen, die bis an die obere und untere Kante reichen; Klötze mit den Kufen verschmolzen; jeder Haken eine Kugel. Als einzige Gebrauchsspur bleibt die schwarze Dichtungsschnur vor der oberen Ecke."),
        text("Top rail, run-off streak and every smaller part.", "Oberer Riegel, Ablaufspur und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    upright = {solid["id"]: k.centre[solid["id"]][2] for solid in k.solids if solid["bone"] == "element"}
    k.carried()
    for id, z in upright.items():
        proud = 0.055 if id.startswith(("mullion", "transom")) else 0.0
        k.near[id].update(e=k.centre[id][2] - z + proud, p=2.0 + z - k.centre[id][1] + (0.05 if id == "gasket-head" else 0.0))
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-23")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
