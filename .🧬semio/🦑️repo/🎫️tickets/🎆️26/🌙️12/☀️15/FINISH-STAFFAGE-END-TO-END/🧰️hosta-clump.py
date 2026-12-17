"""🌿 Hosta clump at 1:500: the realistic drawing (a low skirt of outer blades, the heart mound above it, the fan of petioles) and the five styled drawings.

Every number of the realistic drawing is placed by hand in metres (ahead, up, left) against the 1:500 body in its summer pose; the styled drawings
state the sections of their own hand-typed 1:500 bodies (see `🧰️b03_board.py`). Run: `python3 🧰️hosta-clump.py look|write [realistic|<style>…]`.
"""
import importlib.util, os, sys
spec = importlib.util.spec_from_file_location("board", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b03_board.py"))
B = importlib.util.module_from_spec(spec)
spec.loader.exec_module(B)
text, poly, decide = B.text, B.poly, B.decide
a = B.Asset("🌳️vegetation", "hosta-clump")
L = lambda bone, pts: [a.local(bone, x, y) for x, y in pts]

FAN = [(-0.05, 0.0), (0.05, 0.0), (0.2, 0.26), (-0.2, 0.26)]
SKIRT_E = [(-0.488, 0.05), (-0.4, 0.15), (-0.27, 0.215), (-0.1, 0.231), (0.1, 0.231), (0.27, 0.215), (0.41, 0.15), (0.496, 0.05), (0.45, 0.036), (0.33, 0.09), (0.16, 0.13), (-0.16, 0.13), (-0.33, 0.09), (-0.44, 0.036)]
HEART_E = [(-0.449, 0.3), (-0.4, 0.36), (-0.3, 0.4), (-0.33, 0.5), (-0.22, 0.56), (-0.13, 0.618), (0.0, 0.57), (0.14, 0.618), (0.26, 0.54), (0.36, 0.5), (0.31, 0.4), (0.4, 0.35), (0.427, 0.29), (0.27, 0.24), (0.0, 0.213), (-0.3, 0.24)]
SKIRT_F = [(-0.492, 0.05), (-0.41, 0.15), (-0.27, 0.215), (-0.1, 0.231), (0.1, 0.231), (0.27, 0.215), (0.41, 0.15), (0.497, 0.05), (0.45, 0.036), (0.33, 0.09), (0.16, 0.13), (-0.16, 0.13), (-0.33, 0.09), (-0.45, 0.036)]
HEART_F = [(-0.431, 0.3), (-0.38, 0.37), (-0.26, 0.41), (-0.3, 0.5), (-0.2, 0.618), (-0.1, 0.56), (0.0, 0.59), (0.13, 0.56), (0.23, 0.618), (0.3, 0.5), (0.28, 0.41), (0.4, 0.36), (0.439, 0.29), (0.3, 0.24), (0.0, 0.213), (-0.29, 0.24)]
SKIRT_P = [(0.496, 0.0), (0.37, 0.12), (0.36, 0.33), (0.19, 0.33), (0.0, 0.497), (-0.14, 0.34), (-0.34, 0.35), (-0.36, 0.15), (-0.488, 0.0), (-0.37, -0.14), (-0.35, -0.34), (-0.16, -0.36), (0.0, -0.492), (0.14, -0.35), (0.34, -0.33), (0.37, -0.14)]
HEART_P = [(0.427, 0.17), (0.25, 0.22), (0.17, 0.439), (0.0, 0.3), (-0.2, 0.38), (-0.24, 0.2), (-0.449, 0.15), (-0.32, 0.0), (-0.42, -0.19), (-0.22, -0.22), (-0.15, -0.431), (0.0, -0.3), (0.2, -0.38), (0.24, -0.2), (0.42, -0.14), (0.31, 0.0)]


def realistic():
    fan = lambda pts: poly("petiole-fan", "root-plate", 0.33, "hosta-petiole", 1.0, pts, region="petioles")
    skirt = lambda pts, z: poly("outer-skirt", "root-plate", 0.4, "hosta-blade", z, pts, region="blades-outer")
    heart = lambda pts, z: poly("heart-mound", "root-plate", 0.53, "hosta-blade", z, pts, region="blades-inner")
    geometry = {
        "elevation": [fan(L("root-plate", FAN)), heart(L("root-plate", HEART_E), 1.01), skirt(L("root-plate", SKIRT_E), 1.02)],
        "front": [fan(FAN), heart(HEART_F, 1.01), skirt(SKIRT_F, 1.02)],
        "plan": [skirt(SKIRT_P, 1.0), heart(HEART_P, 1.01)],
    }
    decisions = {
        "silhouette": text("At 1:500 the clump is 2 mm by 1.2 mm: a low arching skirt of outer blades touching the ground at both ends, a notched heart mound above it and the fan of petioles between; the outline keeps the true 0.98 m spread and the 0.62 m height.", "Bei 1:500 misst der Horst 2 mm mal 1,2 mm: ein flach gebogener Saum äußerer Spreiten, der beidseits den Boden berührt, darüber ein gekerbter Herzhügel und dazwischen der Fächer der Blattstiele; der Umriss hält die wahre Ausladung von 0,98 m und die Höhe von 0,62 m."),
        "retained": text("Retained: the two tiers (outer blades low, heart blades high), the pointed tips as notches of the outlines, the eight-pointed rosette of the plan, the open fan under the heart.", "Beibehalten: die zwei Etagen (äußere Spreiten tief, Herzspreiten hoch), die spitzen Enden als Kerben der Umrisse, die achtzackige Rosette der Draufsicht, der offene Fächer unter dem Herz."),
        "merged": text("Merged: the ten outer blades into one skirt, the fifteen heart blades into one mound, the 25 petioles and four shoot necks into one fan. All three sit on the fixed root plate, so the drawing is the summer mound.", "Zusammengefasst: die zehn äußeren Spreiten zu einem Saum, die fünfzehn Herzspreiten zu einem Hügel, die 25 Blattstiele und vier Sprosshälse zu einem Fächer. Alle drei sitzen auf der festen Wurzelplatte; die Zeichnung ist der Sommerhügel."),
        "omitted": text("Omitted: the single blades and their overlaps, midribs, veins and the sway of each leaf; the fan lies under the blades in plan.", "Weggelassen: die einzelnen Spreiten und ihre Überlappungen, Mittelrippen, Adern und das Schwingen jedes Blatts; der Fächer liegt in der Draufsicht unter den Spreiten."),
        "thinElements": text("No strokes: the petioles (0.012 m, 0.02 mm) are stated only as the filled fan, 0.1 m wide at the foot (0.2 mm, 0.1 mm at 1:1000 inside a 0.15 mm outline).", "Keine Striche: die Blattstiele (0,012 m, 0,02 mm) sind nur als gefüllter Fächer angegeben, am Fuß 0,1 m breit (0,2 mm, 0,1 mm bei 1:1000 in einem Umriss von 0,15 mm)."),
        "hatching": text("No hatching; 0.15 mm outline, 0.25 mm ground line.", "Keine Schraffur; Umriss 0,15 mm, Bodenlinie 0,25 mm."),
        "styles": text("Light line: three outlines. Dark solid: a dark skirt under a lighter heart.", "Helle Linie: drei Umrisse. Dunkel flächig: ein dunkler Saum unter einem helleren Herz."),
        "overlays": text("The skirt maps onto blades-outer, the mound onto blades-inner and the fan onto petioles.", "Der Saum bildet auf blades-outer ab, der Hügel auf blades-inner und der Fächer auf petioles."),
    }
    return B.representation(500, (350, 1000), {"body": 0.15, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, geometry, decisions)


def ground():
    dash = [(-0.5, 0.0), (0.0, 0.006), (0.54, 0.0), (0.5, -0.05), (0.03, -0.06), (-0.46, -0.045)]
    pool = [(-0.25, -0.45), (0.25, -0.58), (0.62, -0.38), (0.64, 0.0), (0.38, 0.25), (0.0, 0.0)]
    return {"elevation": B.ground_wash("ground-pool", "root-plate", B.wash_path(L("root-plate", dash))), "front": B.ground_wash("ground-pool", "root-plate", B.wash_path(dash)), "plan": B.ground_wash("ground-pool", "root-plate", B.wash_path(pool))}


STYLED = {
    "goofy": dict(pen=0.04, decisions=decide(("At 2 mm the hosta is confetti: eight fat green spoons flop out of one knot.", "Bei 2 mm ist die Funkie Konfetti: acht dicke grüne Löffel klappen aus einem Knoten."), ("Eight spoons stand for 25 blades; the thin 0.04 mm pen keeps the green open.", "Acht Löffel stehen für 25 Spreiten; der dünne Stift von 0,04 mm hält das Grün offen."), ("Each leaf is one spoon on an ink joint; the shoots are one knot.", "Jedes Blatt ist ein Löffel an einem Tuschegelenk; die Sprosse sind ein Knoten."), ("Ribs, the heart tier and seventeen leaves.", "Rippen, die Herzetage und siebzehn Blätter."))),
    "aquarell": dict(ground=ground(), decisions=decide(("Green hearts in three values spread around an upright centre, on a blue dash.", "Grüne Herzen in drei Tonwerten breiten sich um eine aufrechte Mitte, auf einem blauen Strich."), ("Thirteen blades keep the true 0.98 m spread; the ground dash is 0.06 m thick so it stays visible.", "Dreizehn Spreiten halten die wahre Ausladung von 0,98 m; der Bodenstrich ist 0,06 m dick, damit er sichtbar bleibt."), ("Five full, five pale and three shadow-blue hearts on single stalks from one crown.", "Fünf volle, fünf blasse und drei schattenblaue Herzen an einzelnen Stielen aus einer Krone."), ("Veins, pencil and twelve leaves.", "Adern, Bleistift und zwölf Blätter."))),
    "manga": dict(decisions=decide(("A sign of the hosta: a rosette of white, black and toned leaves on black petioles.", "Ein Zeichen der Funkie: eine Rosette aus weißen, schwarzen und gerasterten Blättern an schwarzen Stielen."), ("Thirteen leaves are white, six spot black and six toned, so the tiers separate at 2 mm.", "Dreizehn Blätter sind weiß, sechs tiefschwarz und sechs gerastert, damit sich die Etagen bei 2 mm trennen."), ("Every leaf is one lens on one petiole from a black base.", "Jedes Blatt ist eine Linse an einem Stiel aus einer schwarzen Basis."), ("Rib lines and vein hatching.", "Rippenlinien und Aderschraffur."))),
    "futuristic": dict(pen=0.08, decisions=decide(("A glyph of the hosta: eight glass foils on shafts round a dark rosette and one cyan spear.", "Ein Glyph der Funkie: acht Glasfolien an Schäften um eine dunkle Rosette und ein cyanfarbener Speer."), ("The foils alternate holo and visor; the rolled spear is the only lit part.", "Die Folien wechseln zwischen Holo und Visier; der gerollte Speer ist der einzige leuchtende Teil."), ("Each leaf is one extruded foil on one shaft.", "Jedes Blatt ist eine extrudierte Folie an einem Schaft."), ("Thickened edges, joints and seventeen leaves.", "Verdickte Kanten, Gelenke und siebzehn Blätter."))),
    "retro": dict(pen=0.01, decisions=decide(("A pictogram cut from three papers: fifteen teal and mustard blades on mustard stalks from burnt-orange necks.", "Ein Piktogramm aus drei Papieren: fünfzehn petrol- und senffarbene Spreiten an senffarbenen Stielen aus gebrannt-orangen Hälsen."), ("Nine teal and six mustard blades keep the 0.98 m spread.", "Neun petrolfarbene und sechs senffarbene Spreiten halten die Ausladung von 0,98 m."), ("Each blade is one flat cut on one tapered stalk.", "Jede Spreite ist ein flacher Schnitt an einem verjüngten Stiel."), ("Pale midstripes and ten leaves.", "Helle Mittelstreifen und zehn Blätter."))),
}

if __name__ == "__main__":
    B.run(a, {500: realistic()}, {500: {st: B.styled(a, st, 500, valid=(350, 1000), **kw) for st, kw in STYLED.items()}}, sys.argv)
