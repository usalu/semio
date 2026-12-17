"""🪻 Lavender bush at 1:500: the realistic drawing (one cushion dome, five flower tufts, the woody foot) and the five styled drawings.

Every number of the realistic drawing is placed by hand in rest-pose metres (ahead, up, left) against the 1:500 body; the styled drawings state the
sections of their own hand-typed 1:500 bodies (see `🧰️b03_board.py`). Run: `python3 🧰️lavender-bush.py look|write [realistic|<style>…]`.
"""
import importlib.util, os, sys
spec = importlib.util.spec_from_file_location("board", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b03_board.py"))
B = importlib.util.module_from_spec(spec)
spec.loader.exec_module(B)
text, poly, decide = B.text, B.poly, B.decide
a = B.Asset("🌳️vegetation", "lavender-bush")
L = lambda bone, pts: [a.local(bone, x, y) for x, y in pts]

DOME_E = [(-0.3, 0.02), (-0.385, 0.06), (-0.4, 0.12), (-0.39, 0.2), (-0.34, 0.28), (-0.25, 0.34), (-0.14, 0.375), (0.0, 0.385), (0.14, 0.375), (0.25, 0.34), (0.34, 0.28), (0.39, 0.2), (0.4, 0.12), (0.385, 0.06), (0.3, 0.02)]
DOME_F = [(-0.285, 0.02), (-0.366, 0.06), (-0.38, 0.12), (-0.37, 0.2), (-0.323, 0.28), (-0.237, 0.34), (-0.133, 0.375), (0.0, 0.385), (0.133, 0.375), (0.237, 0.34), (0.323, 0.28), (0.37, 0.2), (0.38, 0.12), (0.366, 0.06), (0.285, 0.02)]
FOOT = [(-0.04, 0.0), (0.04, 0.0), (0.04, 0.06), (-0.04, 0.06)]
FOOT_P = [(0.04, 0.0), (0.028, 0.028), (0.0, 0.04), (-0.028, 0.028), (-0.04, 0.0), (-0.028, -0.028), (0.0, -0.04), (0.028, -0.028)]


def tuft(id, bone, z, x0, y0, x1, y1):
    return {"id": id, "bone": bone, "role": "body", "filled": True, "tone": 0.72, "region": "flower-spikes", "material": "lavender-flower", "z": z, "kind": "capsule", "x0": x0, "y0": y0, "x1": x1, "y1": y1, "r0": 0.04, "r1": 0.04}


def realistic():
    foot = lambda pts: poly("woody-foot", "stem-centre", 0.3, "lavender-bark", 1.0, pts, region="stem-bark")
    dome = lambda pts, z: poly("cushion", "cushion-centre", 0.42, "lavender-leaf", z, pts, region="leaf-cushion")
    geometry = {
        "elevation": [foot(L("stem-centre", FOOT)),
                      tuft("tuft-left", "spikes-left", 1.001, 0.0, 0.0, 0.23, 0.0), tuft("tuft-back", "spikes-back", 1.002, 0.0, 0.0, 0.2317, -0.0162), tuft("tuft-centre", "spikes-centre", 1.003, 0.0, 0.0, 0.2, 0.0),
                      tuft("tuft-front", "spikes-front", 1.004, 0.0, 0.0, 0.2317, 0.0162), tuft("tuft-right", "spikes-right", 1.005, 0.0, 0.0, 0.23, 0.0), dome(L("cushion-centre", DOME_E), 1.01)],
        "front": [foot(FOOT),
                  tuft("tuft-back", "spikes-back", 1.001, 0.0, 0.3, 0.0, 0.53), tuft("tuft-left", "spikes-left", 1.002, 0.16, 0.3, 0.212, 0.53), tuft("tuft-right", "spikes-right", 1.003, -0.16, 0.3, -0.212, 0.53),
                  tuft("tuft-centre", "spikes-centre", 1.004, 0.0, 0.36, 0.0, 0.56), tuft("tuft-front", "spikes-front", 1.005, 0.0, 0.3, 0.0, 0.53), dome(DOME_F, 1.01)],
        "plan": [poly("woody-foot", "stem-centre", 0.3, "lavender-bark", 1.0, FOOT_P, region="stem-bark"),
                 {"id": "cushion", "bone": "cushion-centre", "role": "body", "filled": True, "tone": 0.42, "region": "leaf-cushion", "material": "lavender-leaf", "z": 1.01, "kind": "ellipse", "cx": 0.0, "cy": 0.0, "rx": 0.4, "ry": 0.38},
                 tuft("tuft-back", "spikes-back", 1.02, -0.17, 0.0, -0.202, 0.0), tuft("tuft-left", "spikes-left", 1.021, 0.0, 0.16, 0.0, 0.212), tuft("tuft-right", "spikes-right", 1.022, 0.0, -0.16, 0.0, -0.212),
                 tuft("tuft-front", "spikes-front", 1.023, 0.17, 0.0, 0.202, 0.0),
                 {"id": "tuft-centre", "bone": "spikes-centre", "role": "body", "filled": True, "tone": 0.72, "region": "flower-spikes", "material": "lavender-flower", "z": 1.024, "kind": "ellipse", "cx": 0.0, "cy": 0.0, "rx": 0.04, "ry": 0.04}],
    }
    decisions = {
        "silhouette": text("At 1:500 the bush is 1.6 mm by 1.2 mm: one low dome with five blunt flower tufts standing out of it like a crown, on a short woody foot; the outline keeps the true 0.8 m by 0.76 m cushion and the 0.6 m height.", "Bei 1:500 misst der Busch 1,6 mm mal 1,2 mm: eine flache Kuppel, aus der fünf stumpfe Blütenbüschel wie eine Krone ragen, auf kurzem holzigem Fuß; der Umriss hält das wahre Polster von 0,8 m mal 0,76 m und die Höhe von 0,6 m."),
        "retained": text("Retained: the dome of the cushion, one flower tuft per spike bone (front, back, left, right, centre) so every tuft still sways on its own, the foot.", "Beibehalten: die Kuppel des Polsters, ein Blütenbüschel je Ährenknochen (vorn, hinten, links, rechts, Mitte), sodass jedes Büschel weiter für sich schwingt, der Fuß."),
        "merged": text("Merged: the nine lobes into one dome; the three spikes and their stalks of each sector into one tuft 0.08 m thick (0.16 mm, 0.08 mm at 1:1000 inside a 0.15 mm outline).", "Zusammengefasst: die neun Lappen zu einer Kuppel; die drei Ähren samt Stielen jedes Sektors zu einem Büschel von 0,08 m Dicke (0,16 mm, 0,08 mm bei 1:1000 in einem Umriss von 0,15 mm)."),
        "omitted": text("Omitted: the single spikes (0.02 mm), the stalks, the scalloped rim of the cushion and the stems inside it.", "Weggelassen: die einzelnen Ähren (0,02 mm), die Stiele, der gebuchtete Rand des Polsters und die Stämmchen darin."),
        "thinElements": text("Nothing is drawn as a stroke; the tufts are filled bodies at the width of the 1:500 model.", "Nichts ist als Strich gezeichnet; die Büschel sind gefüllte Körper in der Breite des Modells 1:500."),
        "hatching": text("No hatching; 0.15 mm outline, 0.25 mm ground line.", "Keine Schraffur; Umriss 0,15 mm, Bodenlinie 0,25 mm."),
        "styles": text("Light line: a dome outline with five small loops. Dark solid: a grey dome with lighter tufts.", "Helle Linie: ein Kuppelumriss mit fünf kleinen Schlaufen. Dunkel flächig: eine graue Kuppel mit helleren Büscheln."),
        "overlays": text("The dome maps onto leaf-cushion, the five tufts onto flower-spikes and the foot onto stem-bark.", "Die Kuppel bildet auf leaf-cushion ab, die fünf Büschel auf flower-spikes und der Fuß auf stem-bark."),
    }
    return B.representation(500, (350, 1000), {"body": 0.15, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, geometry, decisions)


def ground():
    dash = [(-0.44, 0.0), (0.0, 0.006), (0.47, 0.0), (0.43, -0.05), (0.03, -0.06), (-0.4, -0.045)]
    pool = [(-0.2, -0.36), (0.2, -0.46), (0.5, -0.3), (0.52, 0.0), (0.3, 0.2), (0.0, 0.0)]
    return {"elevation": B.ground_wash("ground-pool", "root-crown", B.wash_path(L("root-crown", dash))), "front": B.ground_wash("ground-pool", "root-crown", B.wash_path(dash)), "plan": B.ground_wash("ground-pool", "root-crown", B.wash_path(pool))}


STYLED = {
    "goofy": dict(pen=0.04, decisions=decide(("At 1.6 mm the lavender is confetti: five green balls, each with one green wand and a fat sky-blue head.", "Bei 1,6 mm ist der Lavendel Konfetti: fünf grüne Bälle, jeder mit einem grünen Stab und einem dicken himmelblauen Kopf."), ("One blue head per cushion, swollen so its colour survives the contour; the thin 0.04 mm pen keeps the balls open.", "Ein blauer Kopf je Polster, geschwollen, damit seine Farbe die Kontur übersteht; der dünne Stift von 0,04 mm hält die Bälle offen."), ("The twin spikes of each cushion became one wand and one head; five ink stems meet in one foot.", "Die Doppelähren jedes Polsters wurden zu einem Stab und einem Kopf; fünf Tuschestämmchen treffen sich in einem Fuß."), ("Leaf lumps and the second spike of every cushion.", "Blattknubbel und die zweite Ähre jedes Polsters."))),
    "aquarell": dict(ground=ground(), decisions=decide(("A pale green blot with a blue shadow side and a short spray of violet tips, on a blue dash.", "Ein blassgrüner Fleck mit blauer Schattenseite und einem kurzen Schopf violetter Spitzen, auf einem blauen Strich."), ("The spray stands 0.2 m above the cushion; the ground dash is 0.06 m thick so it stays visible.", "Der Schopf steht 0,2 m über dem Polster; der Bodenstrich ist 0,06 m dick, damit er sichtbar bleibt."), ("Five washes make the cushion (core, east, west, front, back); eleven stalks carry nine ultramarine and two rose tips.", "Fünf Lasuren bilden das Polster (Kern, Ost, West, vorn, hinten); elf Stiele tragen neun ultramarine und zwei rosa Spitzen."), ("Leaf strokes, the rim of spikes and the pencil.", "Blattstriche, der Ährenkranz und der Bleistift."))),
    "manga": dict(decisions=decide(("A sign of the lavender: a white cushion with black shadow leaves and five black stalks with dark spikes.", "Ein Zeichen des Lavendels: ein weißes Polster mit schwarzen Schattenblättern und fünf schwarzen Stielen mit dunklen Ähren."), ("Back and right leaf masses are spot black, front and left white; one spike is toned.", "Hintere und rechte Blattmasse sind tiefschwarz, vordere und linke weiß; eine Ähre ist gerastert."), ("One stalk and one spike stand for each of the five groups.", "Ein Stiel und eine Ähre stehen für jede der fünf Gruppen."), ("Leaf hatching and single florets.", "Blattschraffur und einzelne Blüten."))),
    "futuristic": dict(pen=0.08, decisions=decide(("A glyph of the lavender: four faceted leaf modules round a stalk and three magenta ears above them.", "Ein Glyph des Lavendels: vier facettierte Blattmodule um einen Stiel und drei magentafarbene Ähren darüber."), ("Each ear is a turned stack of four frusta drawn as one profile; the modules keep the 0.8 m spread.", "Jede Ähre ist ein gedrehter Stapel aus vier Kegelstümpfen, als ein Profil gezeichnet; die Module halten die 0,8 m Ausladung."), ("East and rear modules are visor, west and near holo; each is three plates deep.", "Ost- und Rückmodul sind Visier, West- und Vordermodul Holo; jedes ist drei Platten tief."), ("Single spikes, struts and the planter joint.", "Einzelne Ähren, Streben und das Gelenk am Fuß."))),
    "retro": dict(pen=0.006, decisions=decide(("A pictogram cut from four papers: five teal and mustard cushions on burnt-orange stalks, each with one spike.", "Ein Piktogramm aus vier Papieren: fünf petrol- und senffarbene Polster auf gebrannt-orangen Stielen, jedes mit einer Ähre."), ("One spike per cushion stands 0.2 m above it on a mustard stalk.", "Eine Ähre je Polster steht 0,2 m darüber auf einem senffarbenen Stiel."), ("Cushions are flat ellipses, stalks and spikes single tapers, the foot one brown-black cut.", "Polster sind flache Ellipsen, Stiele und Ähren einzelne Kegel, der Fuß ein braunschwarzer Schnitt."), ("Whorl steps and the second spike of every cushion.", "Quirlstufen und die zweite Ähre jedes Polsters."))),
}

if __name__ == "__main__":
    B.run(a, {500: realistic()}, {500: {st: B.styled(a, st, 500, valid=(350, 1000), **kw) for st, kw in STYLED.items()}}, sys.argv)
