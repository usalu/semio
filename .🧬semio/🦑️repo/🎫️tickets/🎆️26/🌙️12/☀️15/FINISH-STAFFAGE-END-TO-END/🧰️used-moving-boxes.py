"""📦 used-moving-boxes at 1:500: a stack on a flat sheet with the top box loose (realistic) and the five styled sheets. Run: python3 🧰️used-moving-boxes.py [real] [styles]"""
from b07_bench import *

CAT, SLUG = "🪑️objects", "used-moving-boxes"


def real():
    parts = [
        # the flattened box on the floor, 960 x 700 mm, 14 mm
        (E("flat-box", "flat-box", 0.5, [[0, 0], [0.96, 0], [0.96, 0.014], [0, 0.014]], -0.35, 0.35, region="flat-box", material="kraft-board-worn"), (2.0, 2.0, 1.0)),
        # the two lower boxes as one block 614 x 344 x 696 mm
        (E("stack", "box-1", 0.63, [[0, 0], [0.614, 0], [0.614, 0.696], [0, 0.696]], -0.172, 0.172, region="stacked-boxes", material="kraft-board-worn"), (3.0, 3.0, 2.0)),
        # the top box, the one that is carried
        (E("box-3", "box-3", 0.7, [[0, 0], [0.614, 0], [0.614, 0.354], [0, 0.354]], -0.172, 0.172, region="carried-box", material="kraft-board"), (3.1, 3.1, 3.0)),
    ]
    decisions = {
        "silhouette": text("A tower on a sheet, 1.9 mm long and 2.1 mm high on paper: the flattened box as a line of 960 by 700 mm on the floor, the two lower boxes as one block of 614 by 344 by 696 mm and the top box of 354 mm on its own bone, the true views of the 1:500 body. The one joint that stays is the one that opens: the top box is lifted off, carried and set down.",
                           "Ein Turm auf einem Blatt, auf Papier 1,9 mm lang und 2,1 mm hoch: der flachgelegte Karton als Strich von 960 mal 700 mm auf dem Boden, die zwei unteren Kartons als ein Block von 614 mal 344 mal 696 mm und der oberste Karton von 354 mm an seinem eigenen Knochen, die wahren Ansichten des 1:500-Körpers. Die eine Fuge, die bleibt, ist jene, die sich öffnet: der oberste Karton wird abgehoben, getragen und abgestellt."),
        "retained": text("Flat box, stack and the carried box.", "Flacher Karton, Stapel und der getragene Karton."),
        "merged": text("The two lower boxes are one block on the lowest box; their joint is not drawn.", "Die zwei unteren Kartons sind ein Block am untersten Karton; ihre Fuge ist nicht gezeichnet."),
        "omitted": text("The four lid flaps of the top box, the tape, the hand holes and the joint between the lower boxes.", "Die vier Deckelklappen des obersten Kartons, das Klebeband, die Grifflöcher und die Fuge zwischen den unteren Kartons."),
        "thinElements": text("Nothing is thickened: the flattened box is 14 mm (0.03 mm on paper) and reads as the line of the body pen of 0.2 mm, 0.23 mm with its own thickness.", "Nichts ist verdickt: der flachgelegte Karton misst 14 mm (0,03 mm auf Papier) und liest sich als Linie des Körperstifts von 0,2 mm, mit seiner eigenen Dicke 0,23 mm."),
        "hatching": text("None.", "Keine."),
        "styles": text("Flat box 0.5, stack 0.63, top box 0.7; one body pen of 0.2 mm.", "Flacher Karton 0,5, Stapel 0,63, oberster Karton 0,7; ein Körperstift von 0,2 mm."),
        "overlays": text("Stack, carried box and flat box carry their three regions.", "Stapel, getragener Karton und flacher Karton tragen ihre drei Regionen."),
    }
    return realistic(CAT, SLUG, PENS_20, views(parts), decisions)


def styles():
    return all_styles(CAT, SLUG, goofy=0.026, retro=0.005)


run(real, styles)
