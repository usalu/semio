"""🎛️ thermostatic-radiator-valve at 1:200 and 1:500: the realistic drawings and the five styled drawings of each scale, every number set by hand for this valve.

Paper size: 0.53 mm tall at 1:200, 0.21 mm at 1:500. What reads: a pipe stub from below, a tail to the radiator and the round head on the crossing.
Frame of the bone `body`: u along the outlet, v up (the inlet hangs to v = -0.08), w lateral; the head lies along -w to -0.093. Run: `python3 🧰️thermostatic-radiator-valve.py`.
"""
import importlib.util
import os

_spec = importlib.util.spec_from_file_location("pen", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b10_pen.py"))
pen = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(pen)
both, mark, part, sections, poly, rect, order = pen.both, pen.mark, pen.part, pen.sections, pen.poly, pen.rect, pen.order
CAT, SLUG = "🔌️appliances", "thermostatic-radiator-valve"


def brass(points):
    return {**part("body", "body", 0.6, "brass", region="body"), "z": 3, **poly(points)}


def cap(points):
    return {**part("head", "head", 0.8, "abs-plastic", regions=["head", "knob"]), "z": 3.1, **poly(points)}


ROUND = {**part("head", "head", 0.8, "abs-plastic", regions=["head", "knob"]), "z": 3.1, "kind": "ellipse", "cx": 0, "cy": 0, "rx": 0.0265, "ry": 0.0265}

# ───────────────────────── realistic 1:200 ─────────────────────────
pen.realistic(CAT, SLUG, 200, {"body": 0.15, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, {
    "elevation": [
        brass([[-0.008, -0.08], [0.008, -0.08], [0.008, -0.047], [0.0135, -0.044], [0.0135, -0.0155], [0.032, -0.0155], [0.036, -0.01], [0.058, -0.01], [0.058, 0.01], [0.036, 0.01], [0.032, 0.0155], [0.02, 0.0155], [0.0145, 0.01], [0.01, 0.014], [-0.01, 0.014], [-0.0145, 0.01], [-0.0145, -0.008], [-0.0135, -0.018], [-0.0135, -0.044], [-0.008, -0.047]]),
        ROUND,
    ],
    "front": [
        brass([[-0.008, -0.08], [0.008, -0.08], [0.008, -0.047], [0.0135, -0.044], [0.0135, -0.018], [0.0145, -0.008], [0.0145, 0.01], [0.01, 0.014], [-0.01, 0.014], [-0.0145, 0.01], [-0.0145, -0.008], [-0.0135, -0.018], [-0.0135, -0.044], [-0.008, -0.047]]),
        cap([[-0.009, -0.017], [-0.009, 0.017], [-0.025, 0.02], [-0.036, 0.0265], [-0.071, 0.0256], [-0.088, 0.021], [-0.093, 0.014], [-0.093, -0.014], [-0.088, -0.021], [-0.071, -0.0256], [-0.036, -0.0265], [-0.025, -0.02]]),
    ],
    "plan": [
        brass([[-0.0145, -0.006], [-0.0145, 0.006], [-0.0103, 0.0103], [-0.004, 0.0145], [0.004, 0.0145], [0.012, 0.0125], [0.02, 0.0155], [0.032, 0.0155], [0.036, 0.01], [0.058, 0.01], [0.058, -0.01], [0.036, -0.01], [0.032, -0.0155], [0.02, -0.0155], [0.012, -0.0125], [0.004, -0.0145], [-0.004, -0.0145], [-0.0103, -0.0103]]),
        cap([[-0.017, -0.009], [0.017, -0.009], [0.02, -0.025], [0.0265, -0.036], [0.0256, -0.071], [0.021, -0.088], [0.014, -0.093], [-0.014, -0.093], [-0.021, -0.088], [-0.0256, -0.071], [-0.0265, -0.036], [-0.02, -0.025]]),
    ],
}, {
    "silhouette": both(
        "The 1:200 model, 0.53 mm tall on paper: one brass outline for inlet pipe, nut, valve body and outlet with its union nut, and the head as a disc of 0.27 mm on the crossing. Front and top view: the head as a tapered barrel of 0.42 mm beside the body.",
        "Das Modell 1:200, auf Papier 0,53 mm hoch: eine Messingkontur für Zulaufrohr, Mutter, Ventilkörper und Abgang mit seiner Überwurfmutter, und der Kopf als Scheibe von 0,27 mm auf der Kreuzung. Vorder- und Draufsicht: der Kopf als verjüngtes Fass von 0,42 mm neben dem Körper."),
    "retained": both("Inlet of 16 mm, inlet nut of 27 mm, the union nut of the outlet, the tail of 20 mm and the head of 53 mm with its 84 mm of length.", "Zulauf von 16 mm, Zulaufmutter von 27 mm, die Überwurfmutter des Abgangs, der Anschluss von 20 mm und der Kopf von 53 mm mit seinen 84 mm Länge."),
    "merged": both("Pipe, nuts, valve body and outlet are one outline; collar, scale ring and knob are one head shape that lists both regions.", "Rohr, Muttern, Ventilkörper und Abgang sind eine Kontur; Kragen, Skalenring und Knauf sind eine Kopfform, die beide Regionen listet."),
    "omitted": both("The steps of the collar, the ribs of the knob, the setting numbers and the index.", "Die Absätze des Kragens, die Rippen des Knaufs, die Einstellziffern und der Index."),
    "thinElements": both(
        "The 16 mm pipe is 0.08 mm on paper and reaches 0.23 mm with the 0.15 mm body pen; the tail of 20 mm reaches 0.25 mm.",
        "Das 16-mm-Rohr ist auf Papier 0,08 mm und erreicht mit dem 0,15-mm-Körperstift 0,23 mm; der Anschluss von 20 mm erreicht 0,25 mm."),
    "hatching": both("None.", "Keine."),
    "styles": both("Brass 0.6, head 0.8; one body pen of 0.15 mm.", "Messing 0,6, Kopf 0,8; ein Körperstift von 0,15 mm."),
    "overlays": both("The brass outline carries the body region, the head shape head and knob.", "Die Messingkontur trägt die Region des Körpers, die Kopfform Kopf und Knauf."),
})

# ───────────────────────── realistic 1:500 ─────────────────────────
pen.realistic(CAT, SLUG, 500, {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, {
    "elevation": [
        brass([[-0.0075, -0.08], [0.0075, -0.08], [0.0075, -0.046], [0.0145, -0.044], [0.0145, -0.014], [0.033, -0.014], [0.035, -0.01], [0.058, -0.01], [0.058, 0.01], [0.035, 0.01], [0.033, 0.014], [-0.0145, 0.014], [-0.0145, -0.044], [-0.0075, -0.046]]),
        ROUND,
    ],
    "front": [
        brass([[-0.0075, -0.08], [0.0075, -0.08], [0.0075, -0.046], [0.014, -0.044], [0.014, 0.014], [-0.014, 0.014], [-0.014, -0.044], [-0.0075, -0.046]]),
        cap([[-0.009, -0.019], [-0.009, 0.019], [-0.03, 0.019], [-0.034, 0.0265], [-0.084, 0.0265], [-0.093, 0.018], [-0.093, -0.018], [-0.084, -0.0265], [-0.034, -0.0265], [-0.03, -0.019]]),
    ],
    "plan": [
        brass([[-0.0145, -0.006], [-0.0145, 0.006], [-0.006, 0.014], [0.033, 0.014], [0.035, 0.01], [0.058, 0.01], [0.058, -0.01], [0.035, -0.01], [0.033, -0.014], [-0.006, -0.014]]),
        cap([[-0.019, -0.009], [0.019, -0.009], [0.019, -0.03], [0.0265, -0.034], [0.0265, -0.084], [0.018, -0.093], [-0.018, -0.093], [-0.0265, -0.084], [-0.0265, -0.034], [-0.019, -0.03]]),
    ],
}, {
    "silhouette": both(
        "The 1:500 model, 0.21 mm tall on paper: a brass key shape of pipe, block and tail with the head as a dot of 0.11 mm on it. Front and top view: the head as a stepped barrel of 0.17 mm beside the block.",
        "Das Modell 1:500, auf Papier 0,21 mm hoch: eine Schlüsselform aus Messing aus Rohr, Block und Anschluss mit dem Kopf als Punkt von 0,11 mm darauf. Vorder- und Draufsicht: der Kopf als gestuftes Fass von 0,17 mm neben dem Block."),
    "retained": both("Pipe from below, tail to the radiator, the block of 29 mm and the head of 53 mm with its neck.", "Rohr von unten, Anschluss zum Heizkörper, der Block von 29 mm und der Kopf von 53 mm mit seinem Hals."),
    "merged": both("Both nuts and the valve body are one block of 29 mm; the outlet with its union is one bar of 28 mm with the tail; collar and knob are one head.", "Beide Muttern und der Ventilkörper sind ein Block von 29 mm; der Abgang mit seiner Überwurfmutter ist ein Balken von 28 mm mit dem Anschluss; Kragen und Knauf sind ein Kopf."),
    "omitted": both("Nut flats, the rounding of the valve body, ribs, numbers and index.", "Mutterflächen, die Rundung des Ventilkörpers, Rippen, Ziffern und Index."),
    "thinElements": both(
        "The 15 mm pipe is 0.03 mm on paper and the 20 mm tail 0.04 mm; the 0.18 mm body pen carries them to 0.21 and 0.22 mm.",
        "Das 15-mm-Rohr ist auf Papier 0,03 mm und der 20-mm-Anschluss 0,04 mm; der 0,18-mm-Körperstift trägt sie auf 0,21 und 0,22 mm."),
    "hatching": both("None.", "Keine."),
    "styles": both("Brass 0.6, head 0.8; one body pen of 0.18 mm.", "Messing 0,6, Kopf 0,8; ein Körperstift von 0,18 mm."),
    "overlays": both("The brass shape carries the body region, the head shape head and knob.", "Die Messingform trägt die Region des Körpers, die Kopfform Kopf und Knauf."),
})

# ───────────────────────── goofy ─────────────────────────
DOWN = [-0.707107, 0.0, 0.0, -0.707107]
AXIAL = [0.0, 0.0, 0.0, -1.0]
for K, P, inlet, outlet, valve, words in (
    (200, {"penMm": 0.06},
     [([0.0, -0.079, 0.0], 0.0041, 0.0041), ([0.0, -0.076, 0.0], 0.0075, 0.0075), ([0.0, -0.071, 0.0], 0.009, 0.009), ([0.0, 0.0, 0.0], 0.009, 0.009), ([0.0, 0.005, 0.0], 0.0075, 0.0075), ([0.0, 0.008, 0.0], 0.0041, 0.0041)],
     [([-0.008, 0.0, 0.0], 0.0041, 0.0041), ([-0.005, 0.0, 0.0], 0.0075, 0.0075), ([0.0, 0.0, 0.0], 0.009, 0.009), ([0.049, 0.0, 0.0], 0.009, 0.009), ([0.054, 0.0, 0.0], 0.0075, 0.0075), ([0.057, 0.0, 0.0], 0.0041, 0.0041)],
     [([0.0, -0.0182, 0.0], 0.0053, 0.0048), ([0.0, -0.0133, 0.0], 0.0136, 0.0121), ([0.0, -0.0067, 0.0], 0.0178, 0.0159), ([0.0, 0.0, 0.0], 0.019, 0.017), ([0.0, 0.0067, 0.0], 0.0178, 0.0159), ([0.0, 0.0133, 0.0], 0.0136, 0.0121), ([0.0, 0.0182, 0.0], 0.0053, 0.0048)],
     ("0.06 mm", "0,06 mm", "six", "seven", "sechs", "sieben")),
    (500, {"penMm": 0.04},
     [([0.0, -0.078, 0.0], 0.0057, 0.0057), ([0.0, -0.071, 0.0], 0.009, 0.009), ([0.0, 0.0, 0.0], 0.009, 0.009), ([0.0, 0.007, 0.0], 0.0057, 0.0057)],
     [([-0.007, 0.0, 0.0], 0.0057, 0.0057), ([0.0, 0.0, 0.0], 0.009, 0.009), ([0.049, 0.0, 0.0], 0.009, 0.009), ([0.056, 0.0, 0.0], 0.0057, 0.0057)],
     [([0.0, -0.0181, 0.0], 0.0059, 0.0053), ([0.0, -0.0114, 0.0], 0.0152, 0.0136), ([0.0, 0.0, 0.0], 0.019, 0.017), ([0.0, 0.0114, 0.0], 0.0152, 0.0136), ([0.0, 0.0181, 0.0], 0.0059, 0.0053)],
     ("0.04 mm", "0,04 mm", "four", "five", "vier", "fünf")),
):
    g = {
        "inlet": mark("inlet", "body", "sunflower", 0.85, **P, **sections(inlet)),
        "outlet": mark("outlet", "body", "sunflower", 0.85, **P, **sections(outlet)),
        "valve": mark("valve", "body", "sunflower", 0.85, **P, **sections(valve, DOWN)),
        "collar": mark("collar", "head", "shade", 0.4, **P, **sections([([0.0, 0.0, -0.033], 0.02, 0.02), ([0.0, 0.0, -0.012], 0.022, 0.022)], AXIAL)),
        "handwheel": mark("handwheel", "knob", "cream", 0.95, **P, **sections([([0.0, 0.0, -0.093], 0.02, 0.02), ([0.0, 0.0, -0.087], 0.0265, 0.0265), ([0.0, 0.0, -0.034], 0.0265, 0.0265)], AXIAL)),
    }
    pen.styled(CAT, SLUG, "goofy", K, {
        "elevation": order(g, [("inlet", 1), ("outlet", 2), ("valve", 3), ("collar", 4), ("handwheel", 10)]),
        "front": order(g, [("inlet", 3), ("valve", 4), ("collar", 5), ("handwheel", 6), ("outlet", 11)]),
        "plan": order(g, [("inlet", 1), ("outlet", 6), ("valve", 7), ("collar", 8), ("handwheel", 9)]),
    }, {
        "essence": both("Two sunflower sausages meeting in a ball, with a cream drum on a dark collar.", "Zwei sonnengelbe Würste, die sich in einer Kugel treffen, mit einer cremefarbenen Trommel auf dunklem Kragen."),
        "proportions": both(f"Sausages 18 mm fat, ball 38 mm, drum 53 mm; every shape with the {words[0]} pen of a small figure.", f"Würste 18 mm dick, Kugel 38 mm, Trommel 53 mm; jede Form mit dem {words[1]}-Stift der kleinen Figur."),
        "simplified": both(f"Each sausage is {words[2]} sections, the ball {words[3]}.", f"Jede Wurst hat {words[4]} Schnitte, die Kugel {words[5]}."),
        "omitted": both("The flutes of the drum and the cherry index.", "Die Riefen der Trommel und der kirschrote Index."),
    })

# ───────────────────────── aquarell ─────────────────────────
STAND = [-0.707107, 0.0, 0.0, 0.707107]


def pool(d):
    return {**mark("ground-pool", "body", "shadow-blue", 0.8, role="ground"), "groundProjection": True, "kind": "path", "d": d}


for K, elbow, nut, pools, words in (
    (200,
     [([0.0, -0.015, -0.003], 0.001, 0.001), ([0.0, -0.0124, -0.003], 0.009, 0.0123), ([0.0, -0.0075, -0.003], 0.0139, 0.0191), ([0.0, 0.0, -0.003], 0.016, 0.022), ([0.0, 0.0072, -0.003], 0.0141, 0.0194), ([0.0, 0.0123, -0.003], 0.0091, 0.0125), ([0.0, 0.015, -0.003], 0.001, 0.001)],
     True,
     ("M-0.03,0.0C-0.004,0.0005 0.03,0.0003 0.054,0.0C0.03,-0.001 -0.01,-0.0011 -0.03,0.0Z",
      "M-0.072,0.0C-0.04,0.0005 0.0,0.0003 0.032,0.0C0.0,-0.001 -0.04,-0.0011 -0.072,0.0Z",
      "M-0.03,-0.032C-0.026,-0.055 -0.012,-0.071 -0.003,-0.072C0.02,-0.074 0.05,-0.04 0.054,-0.0138C0.052,0.01 0.04,0.028 0.025,0.032C0.005,0.036 -0.027,0.01 -0.03,-0.032Z"),
     ("The elbow is a pebble of seven sections; the nut stays a second touch of ochre on the pipe.", "Der Bogen ist ein Kiesel aus sieben Schnitten; die Mutter bleibt ein zweiter Ockertupfer auf dem Rohr.", "Grooves, index and every graphite stroke.", "Rillen, Index und jeder Graphitstrich.")),
    (500,
     [([0.0, -0.015, -0.003], 0.001, 0.001), ([0.0, -0.0105, -0.003], 0.0114, 0.0157), ([0.0, 0.0, -0.003], 0.016, 0.022), ([0.0, 0.0105, -0.003], 0.0114, 0.0157), ([0.0, 0.015, -0.003], 0.001, 0.001)],
     False,
     ("M-0.03,0.0C0.0,0.0005 0.03,0.0003 0.054,0.0C0.02,-0.001 -0.01,-0.0011 -0.03,0.0Z",
      "M-0.072,0.0C-0.03,0.0005 0.01,0.0003 0.032,0.0C-0.01,-0.001 -0.05,-0.0011 -0.072,0.0Z",
      "M-0.03,-0.032C-0.02,-0.065 -0.008,-0.072 -0.003,-0.072C0.03,-0.07 0.052,-0.035 0.054,-0.0138C0.05,0.015 0.035,0.03 0.025,0.032C0.0,0.032 -0.028,0.005 -0.03,-0.032Z"),
     ("The elbow is a pebble of five sections; the nut goes into the pipe wash.", "Der Bogen ist ein Kiesel aus fünf Schnitten; die Mutter geht in der Rohrlasur auf.", "The inlet nut, grooves, index and every graphite stroke.", "Die Zulaufmutter, Rillen, Index und jeder Graphitstrich.")),
):
    a = {
        "pipe": mark("pipe", "body", "yellow-ochre", 0.8, **sections([([0.0, -0.08, 0.0], 0.01, 0.01), ([0.0, -0.02, 0.0], 0.011, 0.011)], STAND)),
        "inlet-nut": mark("inlet-nut", "body", "yellow-ochre", 0.8, **sections([([0.0, -0.043, 0.0], 0.014, 0.014, 5), ([0.0, -0.029, 0.0], 0.014, 0.014, 5)], STAND)),
        "elbow": mark("elbow", "body", "yellow-ochre", 0.8, **sections(elbow, STAND)),
        "tail": mark("tail", "body", "yellow-ochre", 0.8, **sections([([0.006, 0.0, 0.0], 0.013, 0.013), ([0.031, 0.0, 0.0], 0.014, 0.014), ([0.056, 0.0, 0.0], 0.009, 0.009)])),
        "collar": mark("collar", "head", "neutral-tint", 0.8, **sections([([0.0, 0.0, -0.024], 0.018, 0.018), ([0.0, 0.0, -0.041], 0.023, 0.023)])),
        "ribbed-knob": mark("ribbed-knob", "knob", "paper", 0.8, **sections([([0.0, 0.0, -0.037], 0.024, 0.024), ([0.001, 0.0, -0.055], 0.026, 0.026), ([0.0, 0.0, -0.076], 0.025, 0.025), ([0.0, 0.0, -0.092], 0.022, 0.022)])),
    }
    wash = [("pipe", 2)] + ([("inlet-nut", 3)] if nut else []) + [("elbow", 4), ("tail", 4), ("collar", 5), ("ribbed-knob", 6)]
    pen.styled(CAT, SLUG, "aquarell", K, {
        "elevation": order(a, wash) + [pool(pools[0])],
        "front": order(a, wash) + [pool(pools[1])],
        "plan": order(a, wash) + [pool(pools[2])],
    }, {
        "essence": both("An ochre drop with a stem below and a stub to the side, and a knob of bare paper on a grey collar.", "Ein Ockertropfen mit einem Stiel nach unten und einem Stummel zur Seite, und ein Knauf aus blankem Papier auf grauem Kragen."),
        "proportions": both("Pipe 20 mm, elbow 44 mm across its depth, knob 52 mm.", "Rohr 20 mm, Bogen 44 mm über seine Tiefe, Knauf 52 mm."),
        "simplified": both(words[0], words[1]),
        "omitted": both(words[2], words[3]),
    })

# ───────────────────────── manga ─────────────────────────


def ink(ident, bone, swatch, rows, rotation):
    return {"kind": "loft", "id": ident, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": 1.0 if swatch == "white" else 0.04, "swatch": swatch, "sections": sections(rows, rotation)["sections"]}


UPRIGHT = [0.70711, 0.0, 0.0, 0.70711]
HALF = [0.5, 0.5, 0.5, 0.5]
FLAT = [0.0, 0.0, 0.0, 1.0]
for K, light, words in (
    (200, "white", ("Riser, tail and neck are thinner than 40 mm and are black strokes at true width; valve, union and wheel stay white in their contours.", "Steigrohr, Anschluss und Hals sind dünner als 40 mm und schwarze Striche in wahrer Breite; Ventil, Überwurf und Rad bleiben weiß in ihren Konturen.")),
    (500, "black", ("The whole fitting is spot black, since a white valve of 0.07 mm would close up; only the wheel stays white.", "Die ganze Armatur ist tiefschwarz, da ein weißes Ventil von 0,07 mm zuliefe; nur das Rad bleibt weiß.")),
):
    m = {
        "riser": ink("riser", "body", "black", [([0.0, -0.08, 0.0], 0.009, 0.009, 2.0), ([0.0, -0.025, 0.0], 0.009, 0.009, 2.0)], UPRIGHT),
        "valve": ink("valve", "body", light, [([0.0, -0.028, 0.0], 0.016, 0.015, 3.0), ([0.0, 0.006, 0.0], 0.017, 0.017, 3.0), ([0.0, 0.015, 0.0], 0.013, 0.013, 3.0)], UPRIGHT),
        "tail": ink("tail", "body", "black", [([0.008, 0.0, 0.0], 0.009, 0.009, 2.0), ([0.058, 0.0, 0.0], 0.009, 0.009, 2.0)], HALF),
        "union": ink("union", "body", light, [([0.021, 0.0, 0.0], 0.016, 0.016, 5.0), ([0.036, 0.0, 0.0], 0.016, 0.016, 5.0)], HALF),
        "neck": ink("neck", "head", "black", [([0.0, 0.0, -0.036], 0.016, 0.016, 2.0), ([0.0, 0.0, -0.009], 0.016, 0.016, 2.0)], FLAT),
        "wheel": ink("wheel", "knob", "white", [([0.0, 0.0, -0.093], 0.022, 0.022, 2.0), ([0.0, 0.0, -0.083], 0.0265, 0.0265, 2.0), ([0.0, 0.0, -0.041], 0.025, 0.025, 2.0), ([0.0, 0.0, -0.033], 0.017, 0.017, 2.0)], FLAT),
    }
    pen.styled(CAT, SLUG, "manga", K, {
        "elevation": order(m, [("wheel", -0.033), ("neck", -0.009), ("riser", 0.009), ("tail", 0.009), ("union", 0.016), ("valve", 0.017)]),
        "front": order(m, [("riser", 0.009), ("neck", 0.016), ("valve", 0.017), ("wheel", 0.0265), ("union", 0.036), ("tail", 0.058)]),
        "plan": order(m, [("riser", -0.025), ("tail", 0.009), ("valve", 0.015), ("union", 0.016), ("neck", 0.016), ("wheel", 0.0265)]),
    }, {
        "essence": both("A sign: a black key of pipe and tail with a white wheel.", "Ein Zeichen: ein schwarzer Schlüssel aus Rohr und Anschluss mit weißem Rad."),
        "proportions": both("Riser and tail 18 mm, valve 34 mm, wheel 53 mm, all at the sizes of the body.", "Steigrohr und Anschluss 18 mm, Ventil 34 mm, Rad 53 mm, alle in den Maßen des Körpers."),
        "simplified": both(*words),
        "omitted": both("The ten flutes, the index and all screentone.", "Die zehn Riefen, der Index und jeder Rasterton."),
    })

# ───────────────────────── futuristic ─────────────────────────
for K, F, supply, branch, regulator, light, words in (
    (200, {"penMm": 0.09},
     [[-0.015, -0.073], [-0.008, -0.08], [0.009, -0.08], [0.016, -0.073], [0.016, 0.005], [0.009, 0.012], [-0.008, 0.012], [-0.015, 0.005]],
     [[-0.011, -0.01], [-0.007, -0.014], [0.054, -0.014], [0.058, -0.01], [0.058, 0.011], [0.054, 0.015], [-0.007, 0.015], [-0.011, 0.011]],
     [[-0.026, -0.016], [-0.016, -0.026], [0.017, -0.026], [0.027, -0.016], [0.027, 0.017], [0.017, 0.027], [-0.016, 0.027], [-0.026, 0.017]],
     [[-0.008, 0.011], [0.008, 0.011], [0.008, 0.023], [-0.008, 0.023]],
     ("16 by 12 mm", "0.09 mm", "16 mal 12 mm", "0,09 mm")),
    (500, {"penMm": 0.07},
     [[-0.015, -0.072], [-0.007, -0.08], [0.008, -0.08], [0.016, -0.072], [0.016, 0.004], [0.008, 0.012], [-0.007, 0.012], [-0.015, 0.004]],
     [[-0.011, -0.009], [-0.006, -0.014], [0.053, -0.014], [0.058, -0.009], [0.058, 0.01], [0.053, 0.015], [-0.006, 0.015], [-0.011, 0.01]],
     [[-0.026, -0.015], [-0.015, -0.026], [0.016, -0.026], [0.027, -0.015], [0.027, 0.016], [0.016, 0.027], [-0.015, 0.027], [-0.026, 0.016]],
     [[-0.012, 0.01], [0.012, 0.01], [0.012, 0.024], [-0.012, 0.024]],
     ("24 by 14 mm", "0.07 mm", "24 mal 14 mm", "0,07 mm")),
):
    def plate(ident, bone, swatch, tone, points, z0, z1):
        return mark(ident, bone, swatch, tone, **F, **poly(points, kind="extruded", sweep="w", z0=z0, z1=z1))

    f = {
        "supply": plate("supply", "body", "hull", 0.26, supply, -0.015, 0.016),
        "branch": plate("branch", "body", "hull-lift", 0.42, branch, -0.019, 0.015),
        "collar": plate("collar", "head", "hull-deep", 0.14, [[-0.022, -0.016], [-0.016, -0.022], [0.016, -0.022], [0.022, -0.016], [0.022, 0.016], [0.016, 0.022], [-0.016, 0.022], [-0.022, 0.016]], -0.038, -0.012),
        "regulator": plate("regulator", "knob", "hull-lift", 0.42, regulator, -0.093, -0.035),
        "marker": plate("marker", "knob", "cyan", 0.86, light, -0.093, -0.083),
    }
    pen.styled(CAT, SLUG, "futuristic", K, {
        "elevation": order(f, [("supply", 30.1), ("branch", 30.14), ("collar", 30.33), ("regulator", 30.8), ("marker", 30.91)]),
        "front": order(f, [("marker", 30.06), ("supply", 30.16), ("collar", 30.22), ("regulator", 30.27), ("branch", 30.58)]),
        "plan": order(f, [("supply", 30.12), ("branch", 30.15), ("marker", 30.21), ("collar", 30.22), ("regulator", 30.27)]),
    }, {
        "essence": both("A navy chamfered supply bar crossed by a lighter branch, an octagonal regulator on a dark collar and one cyan marker.", "Ein marineblauer gefaster Zulaufbalken, gekreuzt von einem helleren Abzweig, ein achteckiger Regler auf dunklem Kragen und eine cyanfarbene Marke."),
        "proportions": both(f"Supply 31 mm wide, regulator 53 mm; the marker is widened from 12 by 10 mm to {words[0]}; pens thinned to {words[1]}.", f"Zulauf 31 mm breit, Regler 53 mm; die Marke ist von 12 mal 10 mm auf {words[2]} verbreitert; Stifte auf {words[3]} verdünnt."),
        "simplified": both("Every module loses its rear and face tiers and is one plate over the full depth of the tiers; every plate has the role body.", "Jedes Modul verliert seine hinteren und vorderen Stufen und ist eine Platte über die volle Tiefe der Stufen; jede Platte hat die Rolle Körper."),
        "omitted": both("Tier edges, seams and every construction line.", "Stufenkanten, Fugen und jede Konstruktionslinie."),
    })

# ───────────────────────── retro ─────────────────────────
C = {"penMm": 0.0007}
HANG = [0.5, 0.5, 0.5, -0.5]
for K, ball, collar, grip, nuts, words in (
    (200,
     [([0.0, -0.0146, -0.004], 0.0049, 0.0036), ([0.0, -0.0113, -0.004], 0.0132, 0.0099), ([0.0, -0.006, -0.004], 0.0183, 0.0138), ([0.0, 0.0, -0.004], 0.02, 0.015), ([0.0, 0.006, -0.004], 0.0183, 0.0138), ([0.0, 0.0113, -0.004], 0.0132, 0.0099), ([0.0, 0.0146, -0.004], 0.0049, 0.0036)],
     [[0.0205, 0.0], [0.0189, 0.0078], [0.0145, 0.0145], [0.0078, 0.0189], [0.0, 0.0205], [-0.0078, 0.0189], [-0.0145, 0.0145], [-0.0189, 0.0078], [-0.0205, 0.0], [-0.0189, -0.0078], [-0.0145, -0.0145], [-0.0078, -0.0189], [0.0, -0.0205], [0.0078, -0.0189], [0.0145, -0.0145], [0.0189, -0.0078]],
     [[0.0265, 0.0], [0.0245, 0.0101], [0.0187, 0.0187], [0.0101, 0.0245], [0.0, 0.0265], [-0.0101, 0.0245], [-0.0187, 0.0187], [-0.0245, 0.0101], [-0.0265, 0.0], [-0.0245, -0.0101], [-0.0187, -0.0187], [-0.0101, -0.0245], [0.0, -0.0265], [0.0101, -0.0245], [0.0187, -0.0187], [0.0245, -0.0101]],
     True,
     ("Neck into the vertical tail, scale band and sensor cap into the grip: seven shapes; both nuts keep the burnt orange as the accent.", "Hals in das senkrechte Rohr, Skalenband und Fühlerkappe in den Griff: sieben Formen; beide Muttern behalten das gebrannte Orange als Akzent.", "Grooves, the setting marks and the indicator.", "Rillen, die Einstellmarken und der Zeiger.")),
    (500,
     [([0.0, -0.0143, -0.004], 0.0062, 0.0047), ([0.0, -0.009, -0.004], 0.016, 0.012), ([0.0, 0.0, -0.004], 0.02, 0.015), ([0.0, 0.009, -0.004], 0.016, 0.012), ([0.0, 0.0143, -0.004], 0.0062, 0.0047)],
     [[0.0205, 0.0], [0.0177, 0.0103], [0.0103, 0.0177], [0.0, 0.0205], [-0.0103, 0.0177], [-0.0177, 0.0103], [-0.0205, 0.0], [-0.0177, -0.0103], [-0.0103, -0.0177], [0.0, -0.0205], [0.0103, -0.0177], [0.0177, -0.0103]],
     [[0.0265, 0.0], [0.023, 0.0132], [0.0132, 0.023], [0.0, 0.0265], [-0.0132, 0.023], [-0.023, 0.0132], [-0.0265, 0.0], [-0.023, -0.0132], [-0.0132, -0.023], [0.0, -0.0265], [0.0132, -0.023], [0.023, -0.0132]],
     False,
     ("Neck into the vertical tail, scale band and sensor cap into the grip, both nuts into their pipes: five shapes; the orange of the nuts, below 100 mm, goes to the mustard of the mass.", "Hals in das senkrechte Rohr, Skalenband und Fühlerkappe in den Griff, beide Muttern in ihre Rohre: fünf Formen; das Orange der Muttern, unter 100 mm, geht an das Senfgelb der Masse.", "Both nuts, grooves, the setting marks and the indicator.", "Beide Muttern, Rillen, die Einstellmarken und der Zeiger.")),
):
    r = {
        "vertical-tail": mark("vertical-tail", "body", "mustard-flat", 0.68, **C, **sections([([0.0, -0.08, 0.0], 0.0105, 0.0105), ([0.0, -0.034, 0.0], 0.0105, 0.0105), ([0.0, -0.017, 0.0], 0.012, 0.012), ([0.0, -0.007, 0.0], 0.015, 0.015)], HANG)),
        "inlet-nut": mark("inlet-nut", "body", "burnt-orange-flat", 0.5, **C, **sections([([0.0, -0.046, 0.0], 0.0139, 0.012, 5), ([0.0, -0.032, 0.0], 0.0139, 0.012, 5)], HANG)),
        "ball-body": mark("ball-body", "body", "mustard-flat", 0.68, **C, **sections(ball, HANG)),
        "outlet-pipe": mark("outlet-pipe", "body", "mustard-flat", 0.68, **C, **sections([([0.004, 0.0, 0.0], 0.013, 0.013), ([0.02, 0.0, 0.0], 0.013, 0.013), ([0.028, 0.0, 0.0], 0.0105, 0.0105), ([0.058, 0.0, 0.0], 0.0105, 0.0105)], HALF)),
        "tail-union": mark("tail-union", "body", "burnt-orange-flat", 0.5, **C, **sections([([0.017, 0.0, 0.0], 0.015, 0.0173, 6), ([0.031, 0.0, 0.0], 0.015, 0.0173, 6)], HALF)),
        "fixed-collar": mark("fixed-collar", "head", "teal-flat", 0.4, **C, **poly(collar, kind="extruded", sweep="w", z0=-0.036, z1=-0.018)),
        "ribbed-grip": mark("ribbed-grip", "knob", "cream", 0.92, **C, **poly(grip, kind="extruded", sweep="w", z0=-0.093, z1=-0.035)),
    }
    cut = [("vertical-tail", 1.04)] + ([("inlet-nut", 1.07)] if nuts else []) + [("outlet-pipe", 1.08), ("ball-body", 1.11)] + ([("tail-union", 1.12)] if nuts else []) + [("fixed-collar", 1.15), ("ribbed-grip", 1.18)]
    pen.styled(CAT, SLUG, "retro", K, {"elevation": order(r, cut), "front": order(r, cut), "plan": order(r, cut)}, {
        "essence": both("A cut-out: a mustard fitting with a cream grip on a teal collar.", "Ein Scherenschnitt: eine senfgelbe Armatur mit cremefarbenem Griff auf petrolfarbenem Kragen."),
        "proportions": both("Tail 21 mm, ball 30 by 40 mm, collar 41 mm, grip 53 mm and 58 mm long.", "Rohr 21 mm, Kugel 30 mal 40 mm, Kragen 41 mm, Griff 53 mm und 58 mm lang."),
        "simplified": both(words[0], words[1]),
        "omitted": both(words[2], words[3]),
    })
# ───────────────────────── volumes 1:200 and 1:500, where `volumes-feature` demands it ─────────────────────────
# With the drawings authored, no solid may be thinner than min(the smallest feature, the thinnest drawing of its bone): 29 mm on the body and 30 mm on head and knob at 1:200; 28 mm on the body, 53 mm on the head and 75 mm on the knob at 1:500. The structural solids grow to these limits.
RING = lambda u0, u1, r: [[u0, 0.0065], [u0, r], [u1, r], [u1, 0.0065], [u0, 0.0065]]
pen.volume(CAT, SLUG, 200, "structure", "member-inlet", "profile", RING(-0.08, 0.0, 0.009), RING(-0.08, 0.0, 0.0145))
pen.volume(CAT, SLUG, 200, "structure", "member-outlet", "profile", RING(0.0, 0.058, 0.0095), RING(0.0, 0.058, 0.0145))
pen.volume(CAT, SLUG, 200, "structure", "member-head-sleeve", "profile", [[-0.009, 0.008], [-0.009, 0.0115], [-0.048, 0.0115], [-0.048, 0.008], [-0.009, 0.008]], [[-0.009, 0.008], [-0.009, 0.015], [-0.048, 0.015], [-0.048, 0.008], [-0.009, 0.008]])
pen.volume(CAT, SLUG, 200, "structure", "support-pipe-joint", "size", [0.015, 0.015, 0.015], [0.029, 0.029, 0.029])
pen.volume(CAT, SLUG, 200, "structure", "support-radiator-union", "size", [0.012, 0.015, 0.015], [0.029, 0.029, 0.029])
pen.volume(CAT, SLUG, 200, "structure", "support-radiator-union", "transform.translation", [0.051, 0.0, 0.0], [0.0435, 0.0, 0.0])
pen.volume(CAT, SLUG, 200, "structure", "mass-valve", "radii", [0.008, 0.008, 0.008], [0.0145, 0.0145, 0.0145])
pen.volume(CAT, SLUG, 500, "structure", "member-inlet", "size", [0.015, 0.08, 0.015], [0.028, 0.08, 0.028])
pen.volume(CAT, SLUG, 500, "structure", "member-outlet", "size", [0.0505, 0.013, 0.013], [0.0505, 0.028, 0.028])
pen.volume(CAT, SLUG, 500, "structure", "member-head-sleeve", "size", [0.018, 0.018, 0.0525], [0.053, 0.053, 0.053])
pen.volume(CAT, SLUG, 500, "structure", "member-handwheel-hub", "size", [0.024, 0.024, 0.036], [0.075, 0.075, 0.075])
pen.volume(CAT, SLUG, 500, "structure", "support-pipe-joint", "size", [0.016, 0.012, 0.016], [0.028, 0.028, 0.028])
pen.volume(CAT, SLUG, 500, "structure", "support-radiator-union", "size", [0.012, 0.016, 0.016], [0.028, 0.028, 0.028])
pen.volume(CAT, SLUG, 500, "structure", "support-radiator-union", "transform.translation", [0.051, 0.0, 0.0], [0.044, 0.0, 0.0])
pen.volume(CAT, SLUG, 500, "structure", "mass-valve", "radii", [0.009, 0.009, 0.009], [0.014, 0.014, 0.014])
print("thermostatic-radiator-valve 1:200 and 1:500 written")
