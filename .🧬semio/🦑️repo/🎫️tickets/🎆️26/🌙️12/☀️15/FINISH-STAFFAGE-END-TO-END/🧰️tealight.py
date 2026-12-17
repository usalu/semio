"""🕯️ tealight at 1:500: a cup dot with its flame drop (realistic) and the five styled sheets. Run: python3 🧰️tealight.py [real] [styles]"""
import sys
from b07_bench import *

CAT, SLUG = "🪑️objects", "tealight"
AL, FL = {"material": "aluminium-cup"}, {"material": "flame", "region": "flame"}


def real():
    cup = {
        "elevation": {"id": "cup", "bone": "cup", "role": "body", "filled": True, "tone": 0.5, "regions": ["cup", "wax", "wick"], **AL, "kind": "rect", "x": 0, "y": -0.0185, "w": 0.016, "h": 0.037},
        "front": {"id": "cup", "bone": "cup", "role": "body", "filled": True, "tone": 0.5, "regions": ["cup", "wax", "wick"], **AL, "kind": "rect", "x": -0.0185, "y": 0, "w": 0.037, "h": 0.016},
        "plan": {"id": "cup", "bone": "cup", "role": "body", "filled": True, "tone": 0.5, "region": "cup", **AL, "kind": "ellipse", "cx": 0, "cy": 0, "rx": 0.0185, "ry": 0.0185},
    }
    wax = {"plan": {"id": "wax-top", "bone": "wick", "role": "body", "filled": True, "tone": 0.85, "regions": ["wax", "wick"], **AL, "kind": "ellipse", "cx": 0, "cy": 0, "rx": 0.0172, "ry": 0.0172}}
    flame = {
        "elevation": P("flame", "flame-body", 0.9, [[0, 0], [0.0045, 0.0039], [0.0095, 0.0036], [0.022, 0], [0.0095, -0.0036], [0.0045, -0.0039]], **FL),
        "front": P("flame", "flame-body", 0.9, [[0, 0.0185], [0.0039, 0.023], [0.0036, 0.028], [0, 0.0405], [-0.0036, 0.028], [-0.0039, 0.023]], **FL),
        "plan": {"id": "flame", "bone": "flame-body", "role": "body", "filled": True, "tone": 0.9, **FL, "kind": "ellipse", "cx": 0, "cy": 0, "rx": 0.0039, "ry": 0.0039},
    }
    geometry = views([(flame, (3.3, 3.3, 3.6)), (cup, (3.5, 3.5, 3.5)), (wax, (None, None, 3.55))])
    decisions = {
        "silhouette": text("A dot with a spark: the cup as one bar of 37 mm by 16 mm (the mean of its 36 to 38 mm cone) and the flame as one six-point drop of 8 mm by 22 mm above it, both in true size; on paper the pen is the drawing, 0.07 mm of cup under a 0.2 mm line. Plan view: the cup disc, the wax disc on the wick bone and the flame disc, so the sunk flame of the unlit pose disappears behind the wax.",
                           "Ein Punkt mit einem Funken: das Schälchen als ein Balken von 37 mm mal 16 mm (das Mittel seines Kegels von 36 auf 38 mm) und die Flamme als ein Tropfen mit sechs Punkten von 8 mm mal 22 mm darüber, beide in wahrer Grösse; auf dem Papier ist der Stift die Zeichnung, 0,07 mm Schälchen unter einer Linie von 0,2 mm. Draufsicht: die Schälchenscheibe, die Wachsscheibe am Dochtknochen und die Flammenscheibe, die versenkte Flamme der gelöschten Pose verschwindet so hinter dem Wachs."),
        "retained": text("Cup and flame as the two masses of every view; the flame keeps its own bones, so lighting, flicker and lean still move it.", "Schälchen und Flamme als die zwei Massen jeder Ansicht; die Flamme behält ihre Knochen, Anzünden, Flackern und Neigen bewegen sie weiter."),
        "merged": text("The cone of the cup becomes a straight bar; wax and wick join the cup; the flame drop loses four of its ten points.", "Der Kegel des Schälchens wird ein gerader Balken; Wachs und Docht gehen im Schälchen auf; der Flammentropfen verliert vier seiner zehn Punkte."),
        "omitted": text("The taper of the cup, the rounded foot of the flame, the tongue, the wax line and the wick.", "Die Verjüngung des Schälchens, der gerundete Flammenfuss, die Zunge, die Wachslinie und der Docht."),
        "thinElements": text("Nothing is thickened: cup 0.074 mm by 0.032 mm and flame 0.016 mm on paper; the body pen of 0.2 mm alone carries both to the 0.2 mm print feature of the office laser.", "Nichts ist verdickt: Schälchen 0,074 mm mal 0,032 mm und Flamme 0,016 mm auf Papier; allein der Körperstift von 0,2 mm trägt beide auf das Druckmerkmal von 0,2 mm des Bürolasers."),
        "hatching": text("None.", "Keine."),
        "styles": text("Cup 0.5, wax 0.85, flame 0.9; one body pen of 0.2 mm.", "Schälchen 0,5, Wachs 0,85, Flamme 0,9; ein Körperstift von 0,2 mm."),
        "overlays": text("Cup bar and flame carry the same regions as at 1:200.", "Schälchenbalken und Flamme tragen dieselben Regionen wie bei 1:200."),
    }
    return realistic(CAT, SLUG, {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, geometry, decisions)


def styles():
    out = {}
    out["goofy"] = styled(CAT, SLUG, "goofy", pen=0.004)
    out["aquarell"] = styled(CAT, SLUG, "aquarell", ground=pool_like(CAT, SLUG))
    out["manga"] = styled(CAT, SLUG, "manga")
    out["futuristic"] = styled(CAT, SLUG, "futuristic", pen=0.08, merged={"cup": ["cup", "cup-1"], "wax": ["wax"], "wick": ["wick"], "glow": ["glow", "glow-1"], "tip": ["tip", "tip-1"]})
    out["retro"] = styled(CAT, SLUG, "retro", pen=0.0006)
    return out


if __name__ == "__main__":
    what = sys.argv[1:] or ["real", "styles"]
    if "real" in what:
        print("realistic", real())
    if "styles" in what:
        print(styles())
