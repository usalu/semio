"""🪘 used-djembe-and-cajon at 1:500: a box and a goblet (realistic) and the five styled sheets. Run: python3 🧰️used-djembe-and-cajon.py [real] [styles]"""
from b07_bench import *

CAT, SLUG = "🪑️objects", "used-djembe-and-cajon"


def real():
    parts = [
        # cajon: carcass and playing face as one box 300 x 300 x 480 mm
        (E("cajon", "cajon", 0.6, [[0, -0.15], [0.48, -0.15], [0.48, 0.15], [0, 0.15]], -0.15, 0.15, regions=["cajon-carcass", "cajon-tapa"], material="birch-ply"), (2.0, 2.0, 2.0)),
        # djembe: the goblet with its rope crown as one turned outline, 598 mm high
        (R("goblet", "djembe", 0.38, [[0, 0], [0, 0.113], [0.2, 0.081], [0.322, 0.07], [0.48, 0.1445], [0.55, 0.165], [0.565, 0.165], [0.598, 0.147], [0.598, 0]], regions=["djembe-shell", "djembe-rope"], material="lenke"), (3.0, 3.0, 3.0)),
        # the skin: a light disc sunk flush into the rim, seen from above only
        (R("head", "djembe-head", 0.88, [[-0.012, 0], [-0.012, 0.141], [0, 0.141], [0, 0]], region="djembe-head", material="goatskin"), (2.9, 2.9, 3.5)),
    ]
    decisions = {
        "silhouette": text("A square beside a goblet, 1.5 mm long and 1.2 mm high on paper: the cajon as one box of 300 by 300 by 480 mm and the djembe as one turned goblet of 598 mm (foot 226 mm, waist 140 mm, bowl 330 mm with the rope crown), the true views of the 1:500 body. The box is a swept profile and the goblet a turned one, so the three views agree when the drum tilts to be played and when both are carried.",
                           "Ein Quadrat neben einem Kelch, auf Papier 1,5 mm lang und 1,2 mm hoch: der Cajon als eine Kiste von 300 mal 300 mal 480 mm und die Djembe als ein gedrechselter Kelch von 598 mm (Fuss 226 mm, Taille 140 mm, Kessel 330 mm mit dem Seilkranz), die wahren Ansichten des 1:500-Körpers. Die Kiste ist ein gezogenes, der Kelch ein gedrehtes Profil, die drei Ansichten stimmen deshalb auch überein, wenn die Trommel zum Spielen kippt und wenn beide getragen werden."),
        "retained": text("The cajon box, the goblet and the light skin of the drum, which reads from above.", "Die Cajon-Kiste, der Kelch und das helle Fell der Trommel, das von oben lesbar ist."),
        "merged": text("The 3 mm playing face joins the carcass; the rope crown and its ring join the bowl as a shoulder of 165 mm radius; the skin sits flush in the rim.", "Die 3 mm starke Schlagfläche geht im Korpus auf; der Seilkranz und sein Ring gehen als Schulter von 165 mm Radius im Kessel auf; das Fell sitzt bündig im Rand."),
        "omitted": text("The sound hole, the feet, the ropes, the rings and the bore of the goblet.", "Das Schallloch, die Füsse, die Seile, die Ringe und die Bohrung des Kelchs."),
        "thinElements": text("Nothing is thickened: the thinnest drawn part is the waist of the goblet with 140 mm (0.28 mm on paper); the 1.2 mm skin is not drawn in the elevations and is a disc of 282 mm in plan.", "Nichts ist verdickt: das dünnste gezeichnete Teil ist die Kelchtaille mit 140 mm (0,28 mm auf Papier); das 1,2 mm dünne Fell ist in den Ansichten nicht gezeichnet und in der Draufsicht eine Scheibe von 282 mm."),
        "hatching": text("None.", "Keine."),
        "styles": text("Cajon 0.6, goblet 0.38, skin 0.88; one body pen of 0.2 mm.", "Cajon 0,6, Kelch 0,38, Fell 0,88; ein Körperstift von 0,2 mm."),
        "overlays": text("The box carries carcass and playing face, the goblet shell and rope, the disc the skin.", "Die Kiste trägt Korpus und Schlagfläche, der Kelch Schale und Seil, die Scheibe das Fell."),
    }
    return realistic(CAT, SLUG, PENS_20, views(parts), decisions)


def styles():
    tiers = {"goblet": ["goblet"] + [f"goblet-{n}" for n in range(1, 9)], "ring": ["ring", "ring-1", "ring-2"], "head": ["head", "head-1"]}
    return all_styles(CAT, SLUG, goofy=0.026, retro=0.004, futuristic={"merged": tiers})


run(real, styles)
