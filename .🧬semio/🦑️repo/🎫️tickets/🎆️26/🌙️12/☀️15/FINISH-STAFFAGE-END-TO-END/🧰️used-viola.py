"""🎻 used-viola at 1:500: the dart case with its lid, the viola as one waisted plate with its neck and the bow (realistic) and the five styled sheets. Run: python3 🧰️used-viola.py [real] [styles]"""
from b07_bench import *

CAT, SLUG = "🪑️objects", "used-viola"
LID = [[0.1282, 0.3911], [0.0574, 0.4406], [0, 0.3761], [0, -0.2198], [0.0768, -0.3417], [0.1508, -0.3539], [0.2198, -0.3249], [0.2663, -0.1886]]


def real():
    fabric = {"material": "case-fabric"}
    bow = {"id": "bow", "bone": "bow-stroke", "role": "body", "filled": True, "tone": 0.42, "region": "bow", "material": "pernambuco", "kind": "loft",
           "sections": [{"at": [-0.065, 0.018, 0], "rx": 0.0072, "ry": 0.0042, "rotation": LIMB}, {"at": [0.66, 0.013, 0], "rx": 0.0056, "ry": 0.0026, "rotation": LIMB}]}
    parts = [
        # the base: the dart outline, 800 mm long, 268 mm at the shoulder, 92 mm high
        (E("base", "case", 0.3, [[0.7426, -0.0646], [0.8, 0], [0.7426, 0.0646], [0.1508, 0.1341], [0.045, 0.1], [0, 0], [0.045, -0.1], [0.1508, -0.1341]], 0, 0.092, sweep="v", regions=["case-cover", "case-lining"], **fabric), (2.0, 2.0, 1.0)),
        # the lid, the same dart on its hinge along the long side, the 48.5 mm of its wall
        (E("lid", "lid", 0.3, LID, 0, 0.0485, sweep="v", region="case-cover", **fabric), (2.1, 2.1, 3.0)),
        # the skin of the lid, 9.5 mm on the wall
        (E("lid-skin", "lid", 0.32, LID, 0.0485, 0.058, sweep="v", region="case-cover", **fabric), (2.15, 2.15, 3.05)),
        # the viola: body with its waist and the neck as one plate, 76 mm thick
        (E("viola", "viola", 0.42, [[0.0085, 0], [0.0241, -0.0767], [0.1109, -0.115], [0.1844, -0.0741], [0.2564, -0.0714], [0.373, -0.0847], [0.4095, -0.0375], [0.672, -0.0375], [0.672, 0.0375], [0.4095, 0.0375], [0.373, 0.0847], [0.2564, 0.0714], [0.1844, 0.0741], [0.1109, 0.115], [0.0241, 0.0767]], -0.035, 0.041, sweep="v", regions=["viola-top", "viola-body", "fittings", "strings"], material="maple"), (1.5, 1.5, 2.0)),
        (bow, (1.6, 1.6, 2.5)),
    ]
    decisions = {
        "silhouette": text("A dart of 1.6 mm with its lid, 0.7 mm high on paper: the base of the case as its plan outline (800 mm long, 268 mm at the shoulder) swept 92 mm up, the lid as the same dart on the hinge of the long side, the viola as one waisted plate with its neck and the bow as one stick, the true views of the 1:500 body. Base, lid and viola are profiles swept along the normal of their bones and the bow is a loft, so the lid opens and the viola and the bow are lifted out in the three views alike.",
                           "Ein Keil von 1,6 mm mit seinem Deckel, auf Papier 0,7 mm hoch: die Kofferschale als ihr Grundrissumriss (800 mm lang, 268 mm an der Schulter), 92 mm hochgezogen, der Deckel als derselbe Keil am Scharnier der Längsseite, die Bratsche als eine taillierte Platte mit ihrem Hals und der Bogen als ein Stab, die wahren Ansichten des 1:500-Körpers. Schale, Deckel und Bratsche sind entlang der Normalen ihrer Knochen gezogene Profile und der Bogen ist ein Loft, Deckel, Bratsche und Bogen bewegen sich deshalb in den drei Ansichten gleich."),
        "retained": text("Base, lid with its skin, viola and bow, each on its own bone.", "Schale, Deckel mit seiner Haut, Bratsche und Bogen, je am eigenen Knochen."),
        "merged": text("Floor, wall and velour bed are one base block; the lid is the block of its 48.5 mm wall with its 9.5 mm skin as a second shape on it; sound box and neck one plate of 15 instead of 26 points; the rounded ends of the dart are cut with eight instead of twelve points.", "Boden, Wand und Samtbett sind ein Schalenblock; der Deckel ist der Block seiner 48,5 mm hohen Wand mit seiner 9,5 mm starken Haut als zweiter Form darauf; Korpus und Hals eine Platte mit 15 statt 26 Punkten; die runden Enden des Keils sind mit acht statt zwölf Punkten geschnitten."),
        "omitted": text("The hollow of the case, the bridge, the fingerboard, the pegs, the strings, the chin rest and the frog of the bow.", "Die Höhlung des Koffers, der Steg, das Griffbrett, die Wirbel, die Saiten, der Kinnhalter und der Frosch des Bogens."),
        "thinElements": text("Nothing is thickened: the bow is 14 by 8 mm (0.03 by 0.02 mm on paper), the lid skin 9.5 mm (0.02 mm) and the viola shows 3 mm above the rim of the base; the body pen of 0.2 mm alone carries them to the 0.2 mm print feature.", "Nichts ist verdickt: der Bogen misst 14 mal 8 mm (0,03 mal 0,02 mm auf Papier), die Deckelhaut 9,5 mm (0,02 mm) und die Bratsche zeigt 3 mm über dem Schalenrand; allein der Körperstift von 0,2 mm trägt sie auf das Druckmerkmal von 0,2 mm."),
        "hatching": text("None.", "Keine."),
        "styles": text("Base and lid wall 0.3, lid skin 0.32, viola and bow 0.42; one body pen of 0.2 mm.", "Schale und Deckelwand 0,3, Deckelhaut 0,32, Bratsche und Bogen 0,42; ein Körperstift von 0,2 mm."),
        "overlays": text("The base carries cover and lining, the lid the cover, the plate the four regions of the viola and the stick the bow.", "Die Schale trägt Bezug und Futter, der Deckel den Bezug, die Platte die vier Regionen der Bratsche und der Stab den Bogen."),
    }
    return realistic(CAT, SLUG, PENS_20, views(parts), decisions)


def styles():
    return all_styles(CAT, SLUG, goofy=0.04, retro=0.004)


run(real, styles)
