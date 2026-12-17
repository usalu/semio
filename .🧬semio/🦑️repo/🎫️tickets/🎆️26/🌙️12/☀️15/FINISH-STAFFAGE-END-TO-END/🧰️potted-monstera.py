"""🪴 Potted monstera at 1:500: the realistic drawing (pot, pole stroke, the two leaf ranks as one mass each) and the five styled drawings.

Every number of the realistic drawing is placed by hand in rest-pose metres (ahead, up, left) against the 1:500 body; the styled drawings state the
sections of their own hand-typed 1:500 bodies (see `🧰️b03_board.py`). Run: `python3 🧰️potted-monstera.py look|write [realistic|<style>…]`.
"""
import importlib.util, os, sys
spec = importlib.util.spec_from_file_location("board", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b03_board.py"))
B = importlib.util.module_from_spec(spec)
spec.loader.exec_module(B)
text, poly, decide = B.text, B.poly, B.decide
a = B.Asset("🌳️vegetation", "potted-monstera")
L = lambda bone, pts: [a.local(bone, x, y) for x, y in pts]

POT = [[0, 0], [0, 0.198], [0.036, 0.198], [0.036, 0.145], [0.306, 0.18], [0.306, 0]]
TURNED = {"kind": "revolved", "axisBone": "pot", "axis": "u", "axisX": 0, "mirror": True}
RING = [(0.198, 0.0), (0.183, 0.076), (0.14, 0.14), (0.076, 0.183), (0.0, 0.198), (-0.076, 0.183), (-0.14, 0.14), (-0.183, 0.076), (-0.198, 0.0), (-0.183, -0.076), (-0.14, -0.14), (-0.076, -0.183), (0.0, -0.198), (0.076, -0.183), (0.14, -0.14), (0.183, -0.076)]
REAR_E = [(-0.16, 1.53), (-0.03, 1.608), (-0.07, 1.42), (-0.02, 1.22), (-0.06, 1.08), (-0.15, 0.98), (-0.16, 0.86), (-0.10, 0.72), (-0.14, 0.60), (-0.22, 0.50), (-0.38, 0.37), (-0.55, 0.339), (-0.54, 0.52), (-0.623, 0.72), (-0.60, 0.90), (-0.50, 1.02), (-0.42, 1.12), (-0.45, 1.30), (-0.33, 1.42)]
FORE_E = [(0.02, 1.52), (0.20, 1.44), (0.30, 1.36), (0.42, 1.20), (0.53, 1.10), (0.50, 0.95), (0.56, 0.80), (0.618, 0.58), (0.57, 0.47), (0.44, 0.58), (0.33, 0.68), (0.22, 0.80), (0.18, 0.92), (0.21, 1.02), (0.13, 1.10), (0.24, 1.22), (0.16, 1.36)]
REAR_F = [(-0.02, 1.42), (-0.18, 1.42), (-0.30, 1.30), (-0.44, 1.12), (-0.54, 1.00), (-0.40, 0.92), (-0.48, 0.80), (-0.50, 0.62), (-0.561, 0.42), (-0.42, 0.339), (-0.30, 0.50), (-0.22, 0.62), (-0.17, 0.74), (-0.16, 0.90), (-0.10, 1.00), (-0.24, 1.10), (-0.20, 1.24), (-0.06, 1.34)]
FORE_F = [(0.10, 1.608), (0.20, 1.52), (0.36, 1.40), (0.38, 1.22), (0.49, 1.10), (0.57, 0.98), (0.59, 0.80), (0.608, 0.60), (0.54, 0.47), (0.38, 0.58), (0.24, 0.68), (0.14, 0.80), (0.13, 0.94), (0.15, 1.06), (0.05, 1.18), (0.01, 1.30), (0.12, 1.40), (0.05, 1.50)]
FORE_P = [(0.10, 0.12), (0.22, 0.07), (0.33, 0.00), (0.45, 0.05), (0.60, 0.25), (0.618, 0.40), (0.55, 0.56), (0.40, 0.608), (0.24, 0.55), (0.13, 0.42), (0.12, 0.28)]
REAR_P = [(-0.02, -0.02), (0.02, -0.20), (-0.02, -0.34), (-0.12, -0.48), (-0.30, -0.561), (-0.48, -0.52), (-0.60, -0.40), (-0.623, -0.25), (-0.55, -0.12), (-0.40, -0.06), (-0.28, -0.10), (-0.16, -0.02), (-0.10, 0.18), (-0.03, 0.20)]
LEAVES = ["leaves-lower", "leaves-upper"]


def realistic():
    def strokes(view):
        e = view == "elevation"
        return [poly("moss-pole", "moss-pole", 0.34, "coir", 1.0, [[0, 0], [1.38, 0]] if e else [[0, 0.03], [0, 1.41]], region="moss-pole", filled=False, pen=0.14, closed=False),
                poly("stem-1", "stem-1", 0.42, "monstera-stem", 1.001, [[0, 0], [0.79, 0]] if e else [[0, 0.032], [0, 0.822]], region="stems-petioles", filled=False, pen=0.1, closed=False),
                poly("stem-2", "stem-2", 0.42, "monstera-stem", 1.002, [[0, 0], [0.56, 0]] if e else [[0, 0.822], [0, 1.382]], region="stems-petioles", filled=False, pen=0.1, closed=False)]
    pot = poly("pot", "pot", 0.78, "glazed-stoneware", 1.02, POT, regions=["pot-wall", "saucer", "soil-surface"], solid=TURNED)
    geometry = {
        "elevation": strokes("elevation") + [poly("leaves-rear", "stem-1", 0.43, "monstera-leaf", 1.01, L("stem-1", REAR_E), regions=LEAVES), poly("leaves-fore", "stem-2", 0.54, "monstera-leaf", 1.011, L("stem-2", FORE_E), regions=LEAVES), pot],
        "front": strokes("front") + [poly("leaves-rear", "stem-1", 0.43, "monstera-leaf", 1.01, REAR_F, regions=LEAVES), poly("leaves-fore", "stem-2", 0.54, "monstera-leaf", 1.011, FORE_F, regions=LEAVES), pot],
        "plan": [poly("pot", "pot", 0.78, "glazed-stoneware", 1.0, RING, regions=["pot-wall", "saucer", "soil-surface"]), poly("leaves-rear", "stem-1", 0.43, "monstera-leaf", 1.01, REAR_P, regions=LEAVES), poly("leaves-fore", "stem-2", 0.54, "monstera-leaf", 1.011, FORE_P, regions=LEAVES)],
    }
    decisions = {
        "silhouette": text("At 1:500 (1.6 m is 3.2 mm) the monstera is a pot, a pole stroke and its two leaf ranks as one hanging mass each, apart at the pole; the outline keeps the true 1.61 m height and the 1.24 m by 1.17 m spread.", "Bei 1:500 (1,6 m sind 3,2 mm) ist die Monstera ein Topf, ein Stabstrich und ihre zwei Blattreihen als je eine hängende Masse, am Stab getrennt; der Umriss hält die wahre Höhe von 1,61 m und die Ausladung von 1,24 m mal 1,17 m."),
        "retained": text("Retained: the turned pot on its saucer, the moss pole and the stem as strokes on their bones, the two ranks of leaves on either side of the pole, the diagonal pair of lobes of the plan.", "Beibehalten: der gedrehte Topf auf dem Untersetzer, Moosstab und Stamm als Striche auf ihren Knochen, die zwei Blattreihen beidseits des Stabs, das diagonale Lappenpaar der Draufsicht."),
        "merged": text("Merged: the nine blades into two masses (the rank behind the pole on stem-1, the rank ahead of it on stem-2), each listing leaves-lower and leaves-upper; pot, saucer and soil into one turned outline.", "Zusammengefasst: die neun Spreiten zu zwei Massen (die Reihe hinter dem Stab auf stem-1, die Reihe davor auf stem-2), jede mit leaves-lower und leaves-upper; Topf, Untersetzer und Erde zu einem gedrehten Umriss."),
        "omitted": text("Omitted: the single blade outlines with their slits and holes, the petioles (0.02 m, 0.04 mm) and the aerial roots; pole and stem in plan lie under the leaves.", "Weggelassen: die einzelnen Spreitenumrisse mit Schlitzen und Löchern, die Blattstiele (0,02 m, 0,04 mm) und die Luftwurzeln; Stab und Stamm liegen in der Draufsicht unter den Blättern."),
        "thinElements": text("The 0.07 m pole is a stroke of its true 0.14 mm; the 0.03 m stem is a stroke of 0.1 mm, wider than true so it prints.", "Der 0,07 m dicke Stab ist ein Strich seiner wahren 0,14 mm; der 0,03 m dicke Stamm ist ein Strich von 0,1 mm, breiter als wahr, damit er druckt."),
        "hatching": text("No hatching; 0.15 mm outline, 0.25 mm ground line.", "Keine Schraffur; Umriss 0,15 mm, Bodenlinie 0,25 mm."),
        "styles": text("Light line: pot, pole stroke and two leaf outlines. Dark solid: two leaf masses in two greens over a light pot.", "Helle Linie: Topf, Stabstrich und zwei Blattumrisse. Dunkel flächig: zwei Blattmassen in zwei Grüntönen über einem hellen Topf."),
        "overlays": text("Each leaf mass merges leaves-lower and leaves-upper, shown with their area-weighted value and labelled as merged; the strokes map onto moss-pole and stems-petioles, the pot outline merges pot-wall, saucer and soil-surface.", "Jede Blattmasse fasst leaves-lower und leaves-upper zusammen, zeigt deren flächengewichteten Wert und ist als zusammengefasst beschriftet; die Striche bilden auf moss-pole und stems-petioles ab, der Topfumriss fasst pot-wall, saucer und soil-surface zusammen."),
    }
    return B.representation(500, (350, 1000), {"body": 0.15, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, geometry, decisions)


def ground():
    dash = [(-0.26, 0.0), (0.0, 0.007), (0.29, 0.0), (0.26, -0.055), (0.02, -0.065), (-0.23, -0.05)]
    pool = [(-0.12, -0.17), (0.14, -0.24), (0.36, -0.15), (0.33, 0.05), (0.12, 0.12), (-0.08, 0.03)]
    return {"elevation": B.ground_wash("ground-pool", "pot", B.wash_path(L("pot", dash))), "front": B.ground_wash("ground-pool", "pot", B.wash_path(dash)), "plan": B.ground_wash("ground-pool", "pot", B.wash_path(pool))}


STYLED = {
    "goofy": dict(pen=0.04, decisions=decide(("At 3.2 mm the monstera is confetti: five fat winged leaves swing from a sunflower pole over a sky-blue pot.", "Bei 3,2 mm ist die Monstera Konfetti: fünf dicke Flügelblätter schwingen an einem sonnengelben Stab über einem himmelblauen Topf."), ("Each leaf is a rib with two swollen wings; the thin 0.04 mm pen keeps the green open.", "Jedes Blatt ist eine Rippe mit zwei geschwollenen Flügeln; der dünne Stift von 0,04 mm hält das Grün offen."), ("Nine leaves became five; the vine is two hoses, pot and rim two soft bodies, the soil one lens.", "Aus neun Blättern wurden fünf; die Ranke besteht aus zwei Schläuchen, Topf und Rand aus zwei weichen Körpern, die Erde aus einer Linse."), ("Slits, holes, aerial roots and four leaves.", "Schlitze, Löcher, Luftwurzeln und vier Blätter."))),
    "aquarell": dict(ground=ground(), decisions=decide(("Loose green lobes hang in two ranks from a burnt-sienna pole over a pot left as bare paper, on a blue dash.", "Lose grüne Lappen hängen in zwei Reihen an einem siennabraunen Stab über einem papierweiss belassenen Topf, auf einem blauen Strich."), ("The lobes keep the true spread of 1.24 m; the ground dash is 0.065 m thick so it stays visible at 0.13 mm.", "Die Lappen halten die wahre Ausladung von 1,24 m; der Bodenstrich ist 0,065 m dick, damit er mit 0,13 mm sichtbar bleibt."), ("Every blade is a central touch with split lobes to either side, nine on stalks; four blades are pale.", "Jede Spreite ist ein mittlerer Tupfen mit gespaltenen Lappen beidseits, neun an Stielen; vier Spreiten sind blass."), ("Pencil veins, holes and aerial roots.", "Bleistiftadern, Löcher und Luftwurzeln."))),
    "manga": dict(decisions=decide(("A sign of the monstera: six white blades with black lobes climb a toned stake over a white pot between black dish and lip.", "Ein Zeichen der Monstera: sechs weiße Spreiten mit schwarzen Lappen klettern an einem gerasterten Stab über einem weißen Topf zwischen schwarzem Teller und Rand."), ("One lobe of every blade is spot black, so the split still reads at 3.2 mm.", "Ein Lappen jeder Spreite ist tiefschwarz, damit die Spaltung bei 3,2 mm lesbar bleibt."), ("Each blade is a white spine with four lobes on a black petiole.", "Jede Spreite ist ein weißer Mittelteil mit vier Lappen an einem schwarzen Stiel."), ("Holes, aerial roots and three leaves.", "Löcher, Luftwurzeln und drei Blätter."))),
    "futuristic": dict(pen=0.08, decisions=decide(("A glyph of the monstera: six oblique glass plates on ribs round a stake over a dark vessel with a cyan lip.", "Ein Glyph der Monstera: sechs schräge Glasplatten an Rippen um einen Stab über einem dunklen Gefäß mit cyanfarbenem Rand."), ("Vessel and lip are turned profiles of three and two frusta; the plates keep the 1.2 m spread of the ranks.", "Gefäß und Rand sind gedrehte Profile aus drei und zwei Kegelstümpfen; die Platten halten die 1,2 m Ausladung der Reihen."), ("Three holo and three visor plates stand for the nine blades; ribs carry them from the vine.", "Drei Holo- und drei Visierplatten stehen für die neun Spreiten; Rippen tragen sie von der Ranke."), ("Notches, holes and aerial roots.", "Kerben, Löcher und Luftwurzeln."))),
    "retro": dict(pen=0.009, decisions=decide(("A pictogram cut from four papers: teal and mustard incised blades on mustard stalks round a brown-black pole in a burnt-orange cylinder.", "Ein Piktogramm aus vier Papieren: petrol- und senffarbene eingeschnittene Spreiten an senffarbenen Stielen um einen braunschwarzen Stab im gebrannt-orangen Zylinder."), ("Eight blades stay, two of them mustard; each keeps its incised outline as one flat plate.", "Acht Spreiten bleiben, zwei davon senffarben; jede behält ihren eingeschnittenen Umriss als eine flache Platte."), ("Saucer, cylinder and compost are three stacked cuts, the vine two tapers.", "Untersetzer, Zylinder und Erde sind drei gestapelte Schnitte, die Ranke zwei Kegel."), ("Central ribs, pot bands and one leaf.", "Mittelrippen, Topfbänder und ein Blatt."))),
}

if __name__ == "__main__":
    B.run(a, {500: realistic()}, {500: {st: B.styled(a, st, 500, valid=(350, 1000), **kw) for st, kw in STYLED.items()}}, sys.argv)
