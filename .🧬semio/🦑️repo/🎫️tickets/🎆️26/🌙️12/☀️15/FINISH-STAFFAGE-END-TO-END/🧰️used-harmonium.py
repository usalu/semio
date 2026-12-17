"""🎹 used-harmonium at 1:500: the case with its cheeks, the key band, lid, music desk, crest and treadles (realistic) and the five styled sheets. Run: python3 🧰️used-harmonium.py [real] [styles]"""
from b07_bench import *

CAT, SLUG = "🪑️objects", "used-harmonium"
WOOD = {"material": "veneered-softwood"}


def real():
    crest = {
        "elevation": P("crest", "case", 0.38, [[0, 0.98], [0.075, 0.98], [0.075, 1.15], [0, 1.15]], region="case", **WOOD),
        "front": P("crest", "case", 0.38, [[-0.56, 0.98], [-0.56, 1.05], [0, 1.15], [0.56, 1.05], [0.56, 0.98]], region="case", **WOOD),
        "plan": P("crest", "case", 0.38, [[0, -0.56], [0.075, -0.56], [0.075, 0.56], [0, 0.56]], region="case", **WOOD),
    }
    parts = [
        # the case between and with its two side cheeks: the side outline with the key shelf, 1200 mm wide
        (E("case", "case", 0.42, [[0, 0], [0.525, 0], [0.53, 0.745], [0.46, 0.765], [0.42, 0.825], [0.42, 0.98], [0, 0.98]], -0.6, 0.6, regions=["case", "bellows"], **WOOD), (3.0, 3.0, 3.0)),
        # the keys: the light band ahead of the stop rail, between the cheeks
        (E("keys", "case", 0.88, [[0.42, 0.655], [0.525, 0.655], [0.525, 0.735], [0.42, 0.735]], -0.525, 0.525, region="keys", material="celluloid"), (2.1, 3.4, 3.1)),
        (E("treadle-left", "treadle-l", 0.5, [[0, -0.075], [0.34, -0.075], [0.34, 0], [0, 0]], 0.025, 0.185, region="treadles", material="beech"), (2.2, 3.3, 1.0)),
        (E("treadle-right", "treadle-r", 0.5, [[0, -0.075], [0.34, -0.075], [0.34, 0], [0, 0]], -0.185, -0.025, region="treadles", material="beech"), (2.2, 3.3, 1.0)),
        (E("lid", "lid", 0.4, [[0, -0.065], [0.4, -0.065], [0.4, 0.01], [0, 0.01]], -0.6, 0.6, region="case", **WOOD), (3.2, 2.5, 3.5)),
        (E("desk", "desk", 0.44, [[0, -0.085], [0.22, -0.085], [0.22, -0.01], [0, -0.01]], -0.35, 0.35, region="case", **WOOD), (3.1, 2.3, 3.7)),
        (crest, (2.0, 2.0, 4.0)),
    ]
    decisions = {
        "silhouette": text("An upright block with a gable, 2.4 mm wide, 1.1 mm deep and 2.3 mm high on paper: the case as its side outline with the key shelf swept over the full 1200 mm, the lid slab and the music desk on it, the crest board as a low gable in the front view, the keys as one light band between the cheeks and the two treadles in the knee hole, the true views of the 1:500 body. Lid, desk and treadles are swept profiles on their own bones and turn in the three views alike.",
                           "Ein aufrechter Block mit Giebel, auf Papier 2,4 mm breit, 1,1 mm tief und 2,3 mm hoch: das Gehäuse als sein Seitenumriss mit dem Tastenvorsprung, über die vollen 1200 mm gezogen, darauf die Deckelplatte und das Notenpult, das Kopfbrett als flacher Giebel in der Vorderansicht, die Tasten als ein helles Band zwischen den Wangen und die zwei Tretschemel im Knieraum, die wahren Ansichten des 1:500-Körpers. Deckel, Pult und Schemel sind gezogene Profile an ihren eigenen Knochen und drehen in den drei Ansichten gleich."),
        "retained": text("Case, key band, lid, music desk, crest and both treadles.", "Gehäuse, Tastenband, Deckel, Notenpult, Kopfbrett und beide Tretschemel."),
        "merged": text("Side cheeks, back, bottom, action, reservoir, knee board, cheek blocks and stop rail are one case block; the knee hole is closed; the keys are one band of 105 by 80 mm.", "Seitenwangen, Rückwand, Boden, Spielwerk, Magazinbalg, Kniebrett, Backenklötze und Registerleiste sind ein Gehäuseblock; der Knieraum ist geschlossen; die Tasten sind ein Band von 105 mal 80 mm."),
        "omitted": text("The fall, the stop knobs, the exhausters with their straps, the knee hole and the mouldings.", "Die Tastenklappe, die Registerknöpfe, die Schöpfbälge mit ihren Riemen, der Knieraum und die Profile."),
        "thinElements": text("Nothing is thickened: lid, desk, crest and treadles are 75 mm (0.15 mm on paper); the strips of the case and the crest that show beside the lid are 30 mm (0.06 mm) and are carried by the body pen of 0.2 mm.", "Nichts ist verdickt: Deckel, Pult, Kopfbrett und Schemel messen 75 mm (0,15 mm auf Papier); die Streifen von Gehäuse und Kopfbrett, die neben dem Deckel sichtbar sind, messen 30 mm (0,06 mm) und werden vom Körperstift von 0,2 mm getragen."),
        "hatching": text("None.", "Keine."),
        "styles": text("Case 0.42, keys 0.88, treadles 0.5, lid 0.4, desk 0.44, crest 0.38; one body pen of 0.2 mm.", "Gehäuse 0,42, Tasten 0,88, Schemel 0,5, Deckel 0,4, Pult 0,44, Kopfbrett 0,38; ein Körperstift von 0,2 mm."),
        "overlays": text("The case block carries case and bellows, the band the keys, the treadles their region.", "Der Gehäuseblock trägt Gehäuse und Bälge, das Band die Tasten, die Schemel ihre Region."),
    }
    return realistic(CAT, SLUG, PENS_20, views(parts), decisions)


def styles():
    return all_styles(CAT, SLUG, goofy=0.026, retro=0.005)


run(real, styles)
