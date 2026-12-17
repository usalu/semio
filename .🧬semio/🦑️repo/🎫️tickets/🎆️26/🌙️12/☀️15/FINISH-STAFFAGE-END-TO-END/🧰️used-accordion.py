"""🪗 used-accordion at 1:500: the open case with its lid on the floor and the instrument as three blocks (realistic) and the five styled sheets. Run: python3 🧰️used-accordion.py [real] [styles]"""
import sys
from b07_bench import *

CAT, SLUG = "🪑️objects", "used-accordion"


def real():
    tolex = {"material": "case-tolex"}
    parts = [
        # the standing case: frame, back and lining as one block, 500 x 510 mm, 245 mm deep
        (E("case", "case", 0.22, [[0, 0], [0.5, 0], [0.5, 0.51], [0, 0.51]], -0.11, 0.135, regions=["case-shell", "case-lining"], **tolex), (3.0, 3.0, 3.0)),
        # the lid lying open on the floor in front of the case
        (E("lid", "lid", 0.24, [[0, -0.012], [0.5, -0.012], [0.5, 0.063], [0, 0.063]], -0.6205, -0.1095, region="case-lid", **tolex), (6.0, 3.2, 1.0)),
        (E("handle", "handle", 0.3, [[0, -0.04], [0.13, -0.04], [0.13, 0.035], [0, 0.035]], -0.025, 0.05, region="case-shell", material="leather"), (3.2, 3.1, 4.0)),
        # the instrument: treble side with keyboard and grille, bellows, bass side with buttons and strap
        (E("treble", "treble", 0.38, [[-0.14, -0.238], [0, -0.238], [0, 0.228], [-0.14, 0.228]], -0.095, 0.095, regions=["treble-casing", "grille"], material="celluloid"), (5.1, 2.0, 2.0)),
        # the keyboard: the light strip of 35 mm along the treble side
        (E("keyboard", "treble", 0.8, [[-0.14, -0.2145], [-0.105, -0.2145], [-0.105, 0.2145], [-0.14, 0.2145]], -0.09, 0.035, region="keyboard", material="key-plastic"), (5.2, 2.05, 2.05)),
        (E("bellows", "bellows-1", 0.13, [[0, -0.22], [0.2, -0.22], [0.2, 0.22], [0, 0.22]], -0.0875, 0.0875, region="bellows", material="bellows-card"), (5.0, 2.1, 2.1)),
        (E("bass", "bass", 0.38, [[0, -0.238], [0.168, -0.238], [0.168, 0.228], [0, 0.228]], -0.095, 0.095, regions=["bass-casing", "bass-buttons", "straps"], material="celluloid"), (5.1, 2.2, 2.2)),
    ]
    decisions = {
        "silhouette": text("A box of 1.0 by 1.0 mm with a flat strip beside it: the open case as one block of 500 by 510 by 245 mm, its lid lying on the floor in front (500 by 511 mm, 75 mm high), the handle block on top and, inside the case, the instrument as three blocks (treble side, bellows, bass side), the true views of the 1:500 body. Every part is a profile swept across the asset, so the three views agree in every pose: the lid stands up and closes the case, the instrument lifts out and the bellows opens.",
                           "Eine Kiste von 1,0 mal 1,0 mm mit einem flachen Streifen daneben: der offene Koffer als ein Block von 500 mal 510 mal 245 mm, sein Deckel davor auf dem Boden (500 mal 511 mm, 75 mm hoch), der Griffblock obenauf und im Koffer das Instrument als drei Blöcke (Diskantseite, Balg, Bassseite), die wahren Ansichten des 1:500-Körpers. Jedes Teil ist ein Profil, quer über das Asset gezogen, die drei Ansichten stimmen deshalb in jeder Pose überein: der Deckel stellt sich auf und schliesst den Koffer, das Instrument hebt sich heraus und der Balg öffnet sich."),
        "retained": text("Case, lid, handle, treble side with its keyboard strip, bellows and bass side, each on its own bone.", "Koffer, Deckel, Griff, Diskantseite mit ihrem Tastaturstreifen, Balg und Bassseite, je am eigenen Knochen."),
        "merged": text("Case frame, back and lining are one block; the grille joins the treble side, the keys are one light strip of 35 mm, buttons and strap join the bass side; the four bellows segments are one block on the first segment.", "Kofferrahmen, Rückwand und Futter sind ein Block; das Verdeck geht in der Diskantseite auf, die Tasten sind ein heller Streifen von 35 mm, Knöpfe und Riemen gehen in der Bassseite auf; die vier Balgsegmente sind ein Block am ersten Segment."),
        "omitted": text("The hollow of the case, the single keys, the grille, the bass buttons, the straps and the folds of the bellows.", "Die Höhlung des Koffers, die einzelnen Tasten, das Verdeck, die Bassknöpfe, die Riemen und die Falten des Balgs."),
        "thinElements": text("Nothing is thickened: the thinnest drawn parts are the keyboard strip (35 mm, 0.07 mm on paper), the lid (75 mm, 0.15 mm) and the handle (75 mm); the rim of the case that shows around the instrument is 17 to 36 mm (0.03 to 0.07 mm) and is carried by the body pen of 0.2 mm.", "Nichts ist verdickt: die dünnsten gezeichneten Teile sind der Tastaturstreifen (35 mm, 0,07 mm auf Papier), der Deckel (75 mm, 0,15 mm) und der Griff (75 mm); der Kofferrand, der um das Instrument sichtbar bleibt, misst 17 bis 36 mm (0,03 bis 0,07 mm) und wird vom Körperstift von 0,2 mm getragen."),
        "hatching": text("None.", "Keine."),
        "styles": text("Case 0.22, lid 0.24, handle 0.3, casings 0.38, keyboard 0.8, bellows 0.13; one body pen of 0.2 mm.", "Koffer 0,22, Deckel 0,24, Griff 0,3, Gehäuse 0,38, Tastatur 0,8, Balg 0,13; ein Körperstift von 0,2 mm."),
        "overlays": text("Each block carries the regions of the parts it merges: the case shell and lining, the treble casing with the grille, the strip the keyboard, the bass casing with buttons and straps.", "Jeder Block trägt die Regionen der Teile, die er zusammenfasst: Kofferschale und Futter, Diskantgehäuse mit Verdeck, der Streifen die Tastatur, Bassgehäuse mit Knöpfen und Riemen."),
    }
    return realistic(CAT, SLUG, {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, views(parts), decisions)


def styles():
    out = {}
    out["goofy"] = styled(CAT, SLUG, "goofy", pen=0.026, drop_below=0.03)
    out["aquarell"] = styled(CAT, SLUG, "aquarell", ground=pool_like(CAT, SLUG), drop_below=0.03)
    out["manga"] = styled(CAT, SLUG, "manga", drop_below=0.03)
    out["futuristic"] = styled(CAT, SLUG, "futuristic", pen=0.08, drop_below=0.03)
    out["retro"] = styled(CAT, SLUG, "retro", pen=0.005, drop_below=0.03)
    return out


if __name__ == "__main__":
    what = sys.argv[1:] or ["real", "styles"]
    if "real" in what:
        print("realistic", real())
    if "styles" in what:
        print(styles())
