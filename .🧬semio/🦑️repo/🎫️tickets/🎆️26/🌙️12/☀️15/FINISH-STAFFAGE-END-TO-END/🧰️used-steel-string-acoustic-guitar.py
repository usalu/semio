"""🎸 used-steel-string-acoustic-guitar at 1:500: the closed case as shell, lid and handle (realistic) and the five styled sheets. Run: python3 🧰️used-steel-string-acoustic-guitar.py [real] [styles]"""
from b07_bench import *

CAT, SLUG = "🪑️objects", "used-steel-string-acoustic-guitar"


def real():
    parts = [
        (E("shell", "case", 0.22, [[-0.223, 0], [0.223, 0], [0.223, 0.108], [-0.223, 0.108]], -0.553, 0.553, regions=["case-bottom", "case-lining", "case-hardware"], material="tolex-ply"), (2.0, 2.0, 1.0)),
        (E("lid", "lid", 0.26, [[0.004, -0.012], [0.449, -0.012], [0.449, 0.063], [0.004, 0.063]], -0.553, 0.553, region="case-lid", material="tolex-ply"), (2.1, 2.1, 2.0)),
        (E("handle", "handle", 0.16, [[-0.0175, -0.049], [0.0575, -0.049], [0.0575, 0.026], [-0.0175, 0.026]], -0.086, 0.046, region="case-handle", material="handle-vinyl"), (1.5, 3.0, 1.5)),
    ]
    decisions = {
        "silhouette": text("A bar of 2.2 mm by 0.9 mm in plan and 0.37 mm high: the closed case lying on the floor as its shell of 446 by 1106 by 108 mm, the lid of 75 mm on its hinge and the handle block that stands 33 mm out of the front, the true views of the 1:500 body. The three parts are swept profiles, so the lid opens and the handle turns up in the three views alike.",
                           "Ein Balken von 2,2 mm mal 0,9 mm in der Draufsicht und 0,37 mm hoch: der geschlossene, liegende Koffer als seine Schale von 446 mal 1106 mal 108 mm, der Deckel von 75 mm an seinem Scharnier und der Griffblock, der vorne 33 mm vorsteht, die wahren Ansichten des 1:500-Körpers. Die drei Teile sind gezogene Profile, Deckel und Griff bewegen sich deshalb in den drei Ansichten gleich."),
        "retained": text("Shell, lid and handle, each on its own bone.", "Schale, Deckel und Griff, je am eigenen Knochen."),
        "merged": text("Lining and hardware join the shell; the waisted outline of the case is its bounding bar, as in the body.", "Futter und Beschläge gehen in der Schale auf; der taillierte Umriss des Koffers ist sein umschreibender Balken, wie im Körper."),
        "omitted": text("The guitar inside the case, the latches, the hinges, the strap and the waist of the case.", "Die Gitarre im Koffer, die Schlösser, die Scharniere, der Gurt und die Taille des Koffers."),
        "thinElements": text("Nothing is thickened: lid and handle are 75 mm (0.15 mm on paper); the handle shows 33 mm (0.07 mm) beyond the shell and is carried by the body pen of 0.2 mm.", "Nichts ist verdickt: Deckel und Griff messen 75 mm (0,15 mm auf Papier); der Griff zeigt 33 mm (0,07 mm) neben der Schale und wird vom Körperstift von 0,2 mm getragen."),
        "hatching": text("None.", "Keine."),
        "styles": text("Shell 0.22, lid 0.26, handle 0.16; one body pen of 0.2 mm, the pen of the finer scales.", "Schale 0,22, Deckel 0,26, Griff 0,16; ein Körperstift von 0,2 mm, der Stift der feineren Maßstäbe."),
        "overlays": text("The shell carries the case bottom with lining and hardware, the lid and the handle their own regions; the guitar regions have no shape at this scale.", "Die Schale trägt den Kofferboden mit Futter und Beschlägen, Deckel und Griff ihre eigenen Regionen; die Gitarrenregionen haben in diesem Maßstab keine Form."),
    }
    return realistic(CAT, SLUG, PENS_20, views(parts), decisions)


def styles():
    return all_styles(CAT, SLUG, goofy=0.04, retro=0.004)


run(real, styles)
