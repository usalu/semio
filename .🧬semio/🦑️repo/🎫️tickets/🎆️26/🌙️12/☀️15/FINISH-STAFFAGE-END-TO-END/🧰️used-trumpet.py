"""🎺 used-trumpet at 1:500: the open case tray with its lid and handle, the two mutes and the trumpet as tubes, valve block and bell (realistic) and the five styled sheets. Run: python3 🧰️used-trumpet.py [real] [styles]"""
from b07_bench import *

CAT, SLUG = "🪑️objects", "used-trumpet"


def real():
    shell = {"material": "case-ply-tolex"}
    brass = {"material": "brass-lacquer"}
    parts = [
        # the tray: 640 x 330 mm, 120 mm high, filled
        (E("tray", "case", 0.12, [[0, 0.025], [0.64, 0.025], [0.64, 0.355], [0, 0.355]], -0.1, 0.02, sweep="v", regions=["case-shell", "case-lining", "accessories"], **shell), (2.0, 2.0, 1.0)),
        (E("handle", "case", 0.15, [[0.245, -0.055], [0.395, -0.055], [0.395, 0.02], [0.245, 0.02]], -0.201, -0.126, region="case-hardware", material="handle-pvc"), (2.5, 1.95, 2.5)),
        # the lid standing open behind the tray: 640 x 330 mm, the 49 mm of its rims
        (E("lid", "lid", 0.14, [[0, -0.335], [0.64, -0.335], [0.64, -0.005], [0, -0.005]], 0, 0.049, sweep="v", regions=["case-shell", "case-lining"], **shell), (1.0, 1.9, 3.0)),
        (R("straight-mute", "straight-mute", 0.82, [[0.004, 0], [0.004, 0.049], [0.135, 0.02], [0.135, 0]], region="straight-mute", material="aluminium-spun"), (1.5, 1.5, 2.1)),
        (R("cup-mute", "cup-mute", 0.2, [[0.002, 0], [0.002, 0.053], [0.09, 0.053], [0.13, 0.02], [0.13, 0]], region="cup-mute", material="fibre-painted"), (1.6, 1.52, 2.2)),
        # the trumpet: leadpipe and main tube as one flat plate, the valve block, the bell with its tail as one turned horn
        (E("tubes", "trumpet", 0.72, [[0, -0.007], [0.41, 0.007], [0.41, 0.053], [0.135, 0.053], [0.135, 0.0397], [0, 0.007]], -0.0068, 0.0068, sweep="v", regions=["trumpet-brass", "worn-brass", "mouthpiece"], **brass), (1.7, 1.7, 2.0)),
        (E("valves", "trumpet", 0.72, [[0.1865, -0.0125], [0.2615, -0.0125], [0.2615, 0.0625], [0.1865, 0.0625]], -0.116, -0.006, region="trumpet-brass", **brass), (1.9, 1.6, 2.3)),
        (R("bell", "bell", 0.78, [[0.029, 0], [0.029, 0.0075], [0.3, 0.0078], [0.37, 0.0138], [0.415, 0.0236], [0.446, 0.0383], [0.4774, 0.0615], [0.4774, 0]], region="trumpet-brass", **brass), (1.8, 1.8, 2.4)),
    ]
    decisions = {
        "silhouette": text("A tray of 1.3 mm by 0.7 mm with its lid standing behind it: the open case as a filled tray of 640 by 330 by 120 mm with the handle block on its front, the lid of 640 by 330 by 49 mm leaning open, and in the tray the two mutes as turned cones and the trumpet as a flat tube plate, a valve block and a turned bell of 123 mm, the true views of the 1:500 body. Everything is a swept or turned profile on its own bone, so the lid closes, the case turns on edge to be carried and the trumpet is lifted and turned to be played in the three views alike.",
                           "Eine Schale von 1,3 mm mal 0,7 mm mit dem dahinter stehenden Deckel: der offene Koffer als gefüllte Schale von 640 mal 330 mal 120 mm mit dem Griffblock an der Vorderseite, der Deckel von 640 mal 330 mal 49 mm offen angelehnt, und in der Schale die zwei Dämpfer als gedrehte Kegel und die Trompete als flache Rohrplatte, Ventilblock und gedrehter Schallbecher von 123 mm, die wahren Ansichten des 1:500-Körpers. Alles ist ein gezogenes oder gedrehtes Profil am eigenen Knochen, der Deckel schliesst, der Koffer stellt sich zum Tragen auf die Kante und die Trompete wird zum Spielen gehoben und gedreht, in den drei Ansichten gleich."),
        "retained": text("Tray, handle, lid, both mutes, tube plate, valve block and bell.", "Schale, Griff, Deckel, beide Dämpfer, Rohrplatte, Ventilblock und Schallbecher."),
        "merged": text("Walls, bottom and bed lining are one filled tray; the lid is the block of its 49 mm rims, the 10 mm top sheet behind them is not drawn; leadpipe and main tube one plate that closes the 25 mm between them; the bell tail joins the bell as one horn.", "Wände, Boden und Bettfutter sind eine gefüllte Schale; der Deckel ist der Block seiner 49 mm hohen Ränder, die 10 mm starke Decke dahinter ist nicht gezeichnet; Mundrohr und Hauptrohr eine Platte, die die 25 mm dazwischen schliesst; das Schallrohr geht mit dem Becher in einem Horn auf."),
        "omitted": text("The hollow of the tray, the latches, the oil bottle, the cloth, the mouthpiece, the valve slides, the buttons and the braces.", "Die Höhlung der Schale, die Schlösser, die Ölflasche, das Tuch, das Mundstück, die Ventilzüge, die Drücker und die Stützen."),
        "thinElements": text("Nothing is thickened: the tube plate is 14 mm thick and the bell tail 15 mm (0.03 mm on paper); the body pen of 0.2 mm alone carries them to the 0.2 mm print feature.", "Nichts ist verdickt: die Rohrplatte ist 14 mm dick und das Schallrohr 15 mm (0,03 mm auf Papier); allein der Körperstift von 0,2 mm trägt sie auf das Druckmerkmal von 0,2 mm."),
        "hatching": text("None.", "Keine."),
        "styles": text("Tray 0.12, handle 0.15, lid 0.14, straight mute 0.82, cup mute 0.2, brass 0.72 and 0.78; one body pen of 0.2 mm, the pen of the finer scales.", "Schale 0,12, Griff 0,15, Deckel 0,14, Spitzdämpfer 0,82, Cup-Dämpfer 0,2, Messing 0,72 und 0,78; ein Körperstift von 0,2 mm, der Stift der feineren Maßstäbe."),
        "overlays": text("The tray carries shell, lining and accessories, the handle the hardware, the tube plate the brass with the worn brass and the mouthpiece, each mute its region.", "Die Schale trägt Schale, Futter und Zubehör, der Griff die Beschläge, die Rohrplatte das Messing mit dem abgegriffenen Messing und dem Mundstück, jeder Dämpfer seine Region."),
    }
    return realistic(CAT, SLUG, PENS_20, views(parts), decisions)


def styles():
    return all_styles(CAT, SLUG, goofy=0.04, retro=0.0035, futuristic={"merged": {"flare": ["flare"] + [f"flare-{n}" for n in range(1, 5)], "pipe": ["pipe", "pipe-1"]}})


run(real, styles)
