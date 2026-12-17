"""🪴 Fiddle-leaf fig at 1:500: the realistic drawing (pot, trunk stroke, two leaf masses) and the five styled drawings.

Every number of the realistic drawing is placed by hand in rest-pose metres (ahead, up, left) against the 1:500 body; the styled drawings state the
sections of their own hand-typed 1:500 bodies (see `🧰️b03_board.py`). Run: `python3 🧰️fiddle-leaf-fig.py look|write [realistic|<style>…]`.
"""
import importlib.util, os, sys
spec = importlib.util.spec_from_file_location("board", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b03_board.py"))
B = importlib.util.module_from_spec(spec)
spec.loader.exec_module(B)
text = B.text
a = B.Asset("🌳️vegetation", "fiddle-leaf-fig")
L = lambda bone, pts: [a.local(bone, x, y) for x, y in pts]


def shape(id, bone, tone, material, z, points, region=None, regions=None, filled=True, pen=None, closed=True, solid=None):
    s = {"id": id, "bone": bone, "role": "body", "filled": filled, "tone": tone}
    if region: s["region"] = region
    if regions: s["regions"] = regions
    s["material"] = material
    if pen: s["penMm"] = pen
    s.update(z=z, kind="poly", points=points, closed=closed)
    if solid: s["solid"] = solid
    return s


POT = [[0, 0], [0, 0.18], [0.03, 0.18], [0.03, 0.125], [0.294, 0.16], [0.294, 0]]
TURNED = {"kind": "revolved", "axisBone": "pot", "axis": "u", "axisX": 0, "mirror": True}
LOW_E = [(-0.37, 0.42), (-0.22, 0.47), (-0.08, 0.44), (0.06, 0.50), (0.20, 0.41), (0.30, 0.50), (0.24, 0.62), (0.33, 0.66), (0.395, 0.80), (0.26, 0.90), (0.22, 1.00), (0.34, 1.12), (0.31, 1.21), (0.10, 1.14), (-0.06, 1.16), (-0.23, 1.14), (-0.14, 1.00), (-0.32, 0.93), (-0.24, 0.80), (-0.14, 0.70), (-0.22, 0.60), (-0.30, 0.55)]
UP_E = [(-0.32, 1.17), (-0.12, 1.14), (-0.02, 1.24), (0.13, 1.27), (0.15, 1.40), (0.12, 1.48), (0.295, 1.56), (0.17, 1.63), (0.16, 1.72), (0.05, 1.797), (-0.06, 1.70), (-0.19, 1.73), (-0.10, 1.60), (-0.26, 1.52), (-0.16, 1.40), (-0.09, 1.30), (-0.30, 1.26)]
LOW_F = [(-0.02, 0.41), (0.20, 0.47), (0.13, 0.60), (0.36, 0.69), (0.16, 0.80), (0.18, 0.90), (0.404, 1.00), (0.17, 1.10), (0.04, 1.206), (-0.10, 1.12), (-0.27, 1.10), (-0.12, 0.98), (-0.33, 0.90), (-0.24, 0.80), (-0.337, 0.70), (-0.17, 0.64), (-0.29, 0.58), (-0.10, 0.50)]
UP_F = [(0.0, 1.14), (0.11, 1.19), (0.337, 1.33), (0.13, 1.40), (0.14, 1.52), (0.21, 1.60), (0.11, 1.72), (0.02, 1.797), (-0.05, 1.70), (-0.22, 1.68), (-0.21, 1.58), (-0.07, 1.50), (-0.286, 1.40), (-0.27, 1.29), (-0.08, 1.30), (-0.03, 1.20)]
LOW_P = [(0.395, 0.08), (0.30, 0.20), (0.16, 0.20), (0.12, 0.36), (0.02, 0.404), (-0.06, 0.24), (-0.20, 0.20), (-0.33, 0.18), (-0.374, 0.06), (-0.26, -0.04), (-0.22, -0.18), (-0.24, -0.31), (-0.12, -0.337), (-0.02, -0.22), (0.10, -0.20), (0.20, -0.32), (0.31, -0.27), (0.27, -0.12), (0.34, -0.03)]
UP_P = [(0.295, 0.07), (0.20, 0.17), (0.08, 0.15), (0.05, 0.30), (-0.02, 0.337), (-0.08, 0.18), (-0.20, 0.15), (-0.321, 0.09), (-0.24, -0.02), (-0.17, -0.12), (-0.21, -0.24), (-0.10, -0.286), (-0.02, -0.17), (0.10, -0.14), (0.17, -0.27), (0.25, -0.22), (0.21, -0.08)]
RING = [(0.18, 0.0), (0.166, 0.069), (0.127, 0.127), (0.069, 0.166), (0.0, 0.18), (-0.069, 0.166), (-0.127, 0.127), (-0.166, 0.069), (-0.18, 0.0), (-0.166, -0.069), (-0.127, -0.127), (-0.069, -0.166), (0.0, -0.18), (0.069, -0.166), (0.127, -0.127), (0.166, -0.069)]


def realistic():
    def trunk(view):
        if view == "elevation":
            return [shape("trunk-1", "trunk-1", 0.4, "ficus-wood", 1.0, [[0, 0], [0.72, 0]], region="trunk-petioles", filled=False, pen=0.13, closed=False), shape("trunk-2", "trunk-2", 0.4, "ficus-wood", 1.001, [[0, 0], [0.5, 0]], region="trunk-petioles", filled=False, pen=0.1, closed=False), shape("trunk-3", "trunk-3", 0.4, "ficus-wood", 1.002, [[0, 0], [0.43, 0]], region="trunk-petioles", filled=False, pen=0.1, closed=False)]
        return [shape("trunk-1", "trunk-1", 0.4, "ficus-wood", 1.0, [[0, 0.03], [0, 0.75]], region="trunk-petioles", filled=False, pen=0.13, closed=False), shape("trunk-2", "trunk-2", 0.4, "ficus-wood", 1.001, [[0, 0.75], [0, 1.25]], region="trunk-petioles", filled=False, pen=0.1, closed=False), shape("trunk-3", "trunk-3", 0.4, "ficus-wood", 1.002, [[0, 1.25], [0, 1.678]], region="trunk-petioles", filled=False, pen=0.1, closed=False)]
    pot = shape("pot", "pot", 0.55, "terracotta", 1.02, POT, regions=["pot-wall", "saucer", "soil-surface"], solid=TURNED)
    geometry = {
        "elevation": trunk("elevation") + [shape("leaves-lower", "trunk-2", 0.45, "ficus-leaf", 1.01, L("trunk-2", LOW_E), region="leaves-lower"), shape("leaves-upper", "trunk-3", 0.52, "ficus-leaf", 1.011, L("trunk-3", UP_E), region="leaves-upper"), pot],
        "front": trunk("front") + [shape("leaves-lower", "trunk-2", 0.45, "ficus-leaf", 1.01, [list(p) for p in LOW_F], region="leaves-lower"), shape("leaves-upper", "trunk-3", 0.52, "ficus-leaf", 1.011, [list(p) for p in UP_F], region="leaves-upper"), pot],
        "plan": [shape("pot", "pot", 0.55, "terracotta", 1.0, [list(p) for p in RING], regions=["pot-wall", "saucer", "soil-surface"]), shape("leaves-lower", "trunk-2", 0.45, "ficus-leaf", 1.01, [list(p) for p in LOW_P], region="leaves-lower"), shape("leaves-upper", "trunk-3", 0.52, "ficus-leaf", 1.011, [list(p) for p in UP_P], region="leaves-upper")],
    }
    decisions = {
        "silhouette": text("At 1:500 (1.8 m is 3.6 mm) the fig is a pot, a bare piece of trunk and two leaf masses whose notched edge still says large single leaves; the outline keeps the true 1.80 m height and the 0.77 m by 0.74 m spread.", "Bei 1:500 (1,8 m sind 3,6 mm) ist die Feige ein Topf, ein kahles Stück Stamm und zwei Blattmassen, deren gekerbter Rand noch große Einzelblätter zeigt; der Umriss hält die wahre Höhe von 1,80 m und die Ausladung von 0,77 m mal 0,74 m."),
        "retained": text("Retained: the turned pot on its saucer, the leaning trunk as three strokes on its three bones, the lower and the upper leaf tier as one mass each, the five-armed star of the plan.", "Beibehalten: der gedrehte Topf auf dem Untersetzer, der geneigte Stamm als drei Striche auf seinen drei Knochen, die untere und die obere Blattetage als je eine Masse, der fünfarmige Stern der Draufsicht."),
        "merged": text("Merged: the eleven lower leaves into one mass on trunk-2 and the eleven upper leaves into one mass on trunk-3, so the gaps between leaves (0.1 m, 0.1 mm at 1:1000) no longer have to print; pot, saucer and soil into one turned outline.", "Zusammengefasst: die elf unteren Blätter zu einer Masse auf trunk-2 und die elf oberen zu einer Masse auf trunk-3, sodass die Lücken zwischen den Blättern (0,1 m, 0,1 mm bei 1:1000) nicht mehr drucken müssen; Topf, Untersetzer und Erde zu einem gedrehten Umriss."),
        "omitted": text("Omitted: the single leaf outlines, the fiddle waist of each blade, the petioles and the trunk in plan (it lies under the crown).", "Weggelassen: die einzelnen Blattumrisse, die Geigentaille jeder Spreite, die Blattstiele und der Stamm in der Draufsicht (er liegt unter der Krone)."),
        "thinElements": text("The 0.036 m trunk is drawn as a stroke of 0.13 and 0.1 mm, wider than true (0.07 mm) so it prints.", "Der 0,036 m dicke Stamm ist als Strich von 0,13 und 0,1 mm gezeichnet, breiter als wahr (0,07 mm), damit er druckt."),
        "hatching": text("No hatching; 0.15 mm outline, 0.25 mm ground line.", "Keine Schraffur; Umriss 0,15 mm, Bodenlinie 0,25 mm."),
        "styles": text("Light line: pot, trunk stroke and two notched leaf outlines. Dark solid: two dark leaf masses over a lighter pot.", "Helle Linie: Topf, Stammstrich und zwei gekerbte Blattumrisse. Dunkel flächig: zwei dunkle Blattmassen über einem helleren Topf."),
        "overlays": text("The two masses map onto leaves-lower and leaves-upper, the strokes onto trunk-petioles; the pot outline merges pot-wall, saucer and soil-surface, shown with their area-weighted value and labelled as merged.", "Die zwei Massen bilden auf leaves-lower und leaves-upper ab, die Striche auf trunk-petioles; der Topfumriss fasst pot-wall, saucer und soil-surface zusammen, zeigt deren flächengewichteten Wert und ist als zusammengefasst beschriftet."),
    }
    return B.representation(500, (350, 1000), {"body": 0.15, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, geometry, decisions)


def ground():
    dash = [(-0.2, 0.0), (0.02, 0.006), (0.23, 0.0), (0.21, -0.05), (0.0, -0.06), (-0.18, -0.045)]
    pool = [(-0.1, -0.15), (0.12, -0.2), (0.3, -0.12), (0.27, 0.04), (0.1, 0.1), (-0.06, 0.02)]
    def g(d):
        return {"id": "ground-pool", "bone": "pot", "role": "ground", "groundProjection": True, "z": 0, "filled": True, "tone": 0.8, "swatch": "shadow-blue", "kind": "path", "d": d}
    return {"elevation": g(B.wash_path(L("pot", dash))), "front": g(B.wash_path(dash)), "plan": g(B.wash_path(pool))}


def decide(essence, proportions, simplified, omitted):
    return {"essence": text(*essence), "proportions": text(*proportions), "simplified": text(*simplified), "omitted": text(*omitted)}


STYLED = {
    "goofy": dict(pen=0.04, decisions=decide(("At 3.6 mm the fig is confetti: ten fat green paddles on an ink stick over a cherry pot with a sunflower lip.", "Bei 3,6 mm ist die Feige Konfetti: zehn dicke grüne Paddel an einem Tuschestab über einem kirschroten Topf mit sonnengelbem Rand."), ("The ten paddles are 0.40 of their length wide, the widest of the four scales; the thin 0.04 mm pen keeps their green open.", "Die zehn Paddel sind 0,40 ihrer Länge breit, am breitesten der vier Maßstäbe; der dünne Stift von 0,04 mm hält ihr Grün offen."), ("Twenty-two leaves became ten; each is one soft body on its own blade bone, the trunk three hoses, the soil one dark lens.", "Aus zweiundzwanzig Blättern wurden zehn; jedes ist ein weicher Körper auf seinem Spreitenknochen, der Stamm drei Schläuche, die Erde eine dunkle Linse."), ("Veins, petioles and twelve inner leaves.", "Adern, Blattstiele und zwölf innere Blätter."))),
    "aquarell": dict(ground=ground(), decisions=decide(("A few wet green touches round a sepia stick over a terracotta blot, standing on a blue dash.", "Wenige nasse grüne Tupfen um einen Sepiastab über einem Terrakottafleck, auf einem blauen Strich stehend."), ("The leaf touches keep their true reach of 0.77 m; the ground dash is 0.06 m thick so it stays visible at 0.1 mm.", "Die Blatttupfen halten ihre wahre Ausladung von 0,77 m; der Bodenstrich ist 0,06 m dick, damit er mit 0,1 mm sichtbar bleibt."), ("Ten leaves remain, seven in full sap green and three pale, with three blue shade touches; pot, saucer and soil are one wash each.", "Zehn Blätter bleiben, sieben in vollem Saftgrün und drei blass, mit drei blauen Schattentupfen; Topf, Untersetzer und Erde sind je eine Lasur."), ("Pencil veins, reserved lights and the inner leaves.", "Bleistiftadern, ausgesparte Lichter und die inneren Blätter."))),
    "manga": dict(decisions=decide(("A sign of the fig: white, toned and black paddles alternate up a black stem over a white pot with a black lip.", "Ein Zeichen der Feige: weiße, gerasterte und schwarze Paddel wechseln an einem schwarzen Stamm über einem weißen Topf mit schwarzem Rand."), ("All twenty-two blades keep their place in the spiral; six are spot black so the crown reads at 3.6 mm.", "Alle zweiundzwanzig Spreiten halten ihren Platz in der Spirale; sechs sind tiefschwarz, damit die Krone bei 3,6 mm lesbar bleibt."), ("Each blade is one waisted soft body of five sections; the stem is three black tapers.", "Jede Spreite ist ein taillierter weicher Körper aus fünf Schnitten; der Stamm besteht aus drei schwarzen Kegeln."), ("Midribs, stalks and the soil disc.", "Mittelrippen, Stiele und die Erdscheibe."))),
    "futuristic": dict(pen=0.08, decisions=decide(("A glyph of the fig: ten folded glass plates round a three-part pylon over a dark faceted planter.", "Ein Glyph der Feige: zehn gefaltete Glasplatten um einen dreiteiligen Pylon über einem dunklen facettierten Pflanzgefäß."), ("The pylon is 0.04 to 0.06 m thick, wider than true, and the plates up to 0.26 m wide so they stay plates at 0.5 mm.", "Der Pylon ist 0,04 bis 0,06 m dick, breiter als wahr, und die Platten sind bis 0,26 m breit, damit sie bei 0,5 mm Platten bleiben."), ("Planter and rim are one turned profile; six holo and four visor plates stand for the crown.", "Gefäß und Rand sind ein gedrehtes Profil; sechs Holo- und vier Visierplatten stehen für die Krone."), ("Five inner plates, leaf ribs and the separate rim.", "Fünf innere Platten, Blattrippen und der eigene Rand."))),
    "retro": dict(pen=0.065, decisions=decide(("A pictogram cut from four papers: teal and mustard lyre blades on a brown-black cane in a burnt-orange pot.", "Ein Piktogramm aus vier Papieren: petrol- und senffarbene Leierblätter an einem braunschwarzen Rohr im gebrannt-orangen Topf."), ("Fourteen blades of the spiral stay, every fifth in mustard; the thin 0.065 mm pen keeps the 3.6 mm figure open.", "Vierzehn Blätter der Spirale bleiben, jedes fünfte in Senf; der dünne Stift von 0,065 mm hält die 3,6 mm große Figur offen."), ("Each blade is one flat taper of six stations on its stalk; saucer, pot and compost are three stacked cuts.", "Jedes Blatt ist ein flacher Zuschnitt aus sechs Stationen an seinem Stiel; Untersetzer, Topf und Erde sind drei gestapelte Schnitte."), ("Cream veins, the glaze band and eight leaves.", "Cremefarbene Adern, das Glasurband und acht Blätter."))),
}

if __name__ == "__main__":
    B.run(a, {500: realistic()}, {500: {st: B.styled(a, st, 500, valid=(350, 1000), **kw) for st, kw in STYLED.items()}}, sys.argv)
