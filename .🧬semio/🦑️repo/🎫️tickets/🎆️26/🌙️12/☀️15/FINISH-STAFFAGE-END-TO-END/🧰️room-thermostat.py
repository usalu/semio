"""🌡️ room-thermostat at 1:200 and 1:500: the realistic drawings and the five styled drawings of each scale, every number set by hand for this thermostat.

Paper size: 0.45 mm square at 1:200, 0.18 mm at 1:500. What reads: a square on the wall with a round dial, and nothing else.
Frame of the bone `housing`: u up (the face runs from -0.015 to 0.075), v across the face, w its 15 mm of depth; the dial stands proud at w < 0. Run: `python3 🧰️room-thermostat.py`.
"""
import importlib.util
import os

_spec = importlib.util.spec_from_file_location("pen", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b10_pen.py"))
pen = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(pen)
both, mark, part, sections, poly, rect, order = pen.both, pen.mark, pen.part, pen.sections, pen.poly, pen.rect, pen.order
CAT, SLUG = "🔌️appliances", "room-thermostat"
PROUD = {"kind": "extruded", "sweep": "w", "z0": -0.0135, "z1": 0}
FACE = ["casing", "display", "led"]

# ───────────────────────── realistic 1:200 ─────────────────────────
KNOB = {**part("dial", "dial", 0.45, "abs-plastic", region="dial"), "z": 3.2, "kind": "ellipse", "cx": 0, "cy": 0, "rx": 0.021, "ry": 0.021, "solid": PROUD}
pen.realistic(CAT, SLUG, 200, {"body": 0.15, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, {
    "elevation": [
        {**part("housing", "housing", 0.9, "abs-plastic", regions=FACE), "z": 3, **poly([[-0.015, -0.039], [-0.009, -0.045], [0.069, -0.045], [0.075, -0.039], [0.075, 0.039], [0.069, 0.045], [-0.009, 0.045], [-0.015, 0.039]])},
        KNOB,
    ],
    "front": [{**part("housing", "housing", 0.9, "abs-plastic", regions=FACE), "z": 3, **rect(-0.0015, -0.045, 0.015, 0.09)}, KNOB],
    "plan": [{**part("housing", "housing", 0.9, "abs-plastic", regions=FACE), "z": 3, **rect(-0.045, -0.0015, 0.09, 0.015)}, KNOB],
}, {
    "silhouette": both(
        "The 1:200 model, 0.45 mm square on paper: the housing with its 6 mm chamfers and the dial as a grey disc of 0.21 mm on it. Front and top view: the 15 mm slab with the dial 12 mm proud of it.",
        "Das Modell 1:200, auf Papier 0,45 mm im Quadrat: das Gehäuse mit seinen 6-mm-Fasen und der Drehknopf als graue Scheibe von 0,21 mm darauf. Vorder- und Draufsicht: die 15-mm-Platte mit dem Drehknopf 12 mm davor."),
    "retained": both("Housing of 90 by 90 by 15 mm and the dial of 42 mm on its own bone, so the three setpoint poses still turn it.", "Gehäuse von 90 mal 90 mal 15 mm und der Drehknopf von 42 mm an seinem eigenen Knochen, sodass die drei Sollwertposen ihn weiter drehen."),
    "merged": both("Display and lamp merge into the housing, which lists their regions.", "Anzeige und Lampe gehen im Gehäuse auf, das ihre Regionen listet."),
    "omitted": both("Display glass (21 by 36 mm, 9 mm from the dial), the lamp of 7 mm and the pointer of the dial.", "Anzeigeglas (21 mal 36 mm, 9 mm vom Drehknopf), die Lampe von 7 mm und der Zeiger des Drehknopfs."),
    "thinElements": both(
        "The housing is 15 mm deep, 0.075 mm on paper, and reaches 0.225 mm with the 0.15 mm body pen; the 12 mm the dial stands proud are 0.06 mm and reach 0.21 mm with the pen.",
        "Das Gehäuse ist 15 mm tief, auf Papier 0,075 mm, und erreicht mit dem 0,15-mm-Körperstift 0,225 mm; die 12 mm, die der Drehknopf vorsteht, sind 0,06 mm und erreichen mit dem Stift 0,21 mm."),
    "hatching": both("None.", "Keine."),
    "styles": both("Housing 0.9, dial 0.45; one body pen of 0.15 mm.", "Gehäuse 0,9, Drehknopf 0,45; ein Körperstift von 0,15 mm."),
    "overlays": both("The housing carries casing, display and lamp, the dial its own region.", "Das Gehäuse trägt Gehäuse, Anzeige und Lampe, der Drehknopf seine eigene Region."),
})

# ───────────────────────── realistic 1:500 ─────────────────────────
DOT = {**part("dial", "dial", 0.45, "abs-plastic", region="dial"), "z": 3.2, **poly([[0.021, 0.0], [0.0182, 0.0105], [0.0105, 0.0182], [0.0, 0.021], [-0.0105, 0.0182], [-0.0182, 0.0105], [-0.021, 0.0], [-0.0182, -0.0105], [-0.0105, -0.0182], [0.0, -0.021], [0.0105, -0.0182], [0.0182, -0.0105]], **PROUD)}
pen.realistic(CAT, SLUG, 500, {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, {
    "elevation": [{**part("housing", "housing", 0.9, "abs-plastic", regions=FACE), "z": 3, **rect(-0.015, -0.045, 0.09, 0.09)}, DOT],
    "front": [{**part("housing", "housing", 0.9, "abs-plastic", regions=FACE), "z": 3, **rect(-0.0015, -0.045, 0.015, 0.09)}, DOT],
    "plan": [{**part("housing", "housing", 0.9, "abs-plastic", regions=FACE), "z": 3, **rect(-0.045, -0.0015, 0.09, 0.015)}, DOT],
}, {
    "silhouette": both(
        "The 1:500 model, 0.18 mm square on paper: a plain square with the dial as a twelve-sided dot of 0.084 mm. Front and top view: a slab of 0.03 mm with the dial 0.024 mm proud; the body pen makes both a short dash.",
        "Das Modell 1:500, auf Papier 0,18 mm im Quadrat: ein schlichtes Quadrat mit dem Drehknopf als zwölfeckigem Punkt von 0,084 mm. Vorder- und Draufsicht: eine Platte von 0,03 mm mit dem Drehknopf 0,024 mm davor; der Körperstift macht aus beiden einen kurzen Strich."),
    "retained": both("The square of 90 mm, its depth of 15 mm and the dial on its own bone.", "Das Quadrat von 90 mm, seine Tiefe von 15 mm und der Drehknopf an seinem eigenen Knochen."),
    "merged": both("Chamfers, display and lamp merge into the square, which lists their regions.", "Fasen, Anzeige und Lampe gehen im Quadrat auf, das ihre Regionen listet."),
    "omitted": both("Chamfers, display glass, lamp and pointer.", "Fasen, Anzeigeglas, Lampe und Zeiger."),
    "thinElements": both(
        "Every part is below the feature width on its own: the 15 mm of depth are 0.03 mm and the 12 mm of the dial 0.024 mm on paper; both are carried by the 0.18 mm body pen to 0.21 and 0.204 mm.",
        "Jedes Teil liegt für sich unter der Merkmalsbreite: die 15 mm Tiefe sind auf Papier 0,03 mm und die 12 mm des Drehknopfs 0,024 mm; beide werden vom 0,18-mm-Körperstift auf 0,21 und 0,204 mm getragen."),
    "hatching": both("None.", "Keine."),
    "styles": both("Housing 0.9, dial 0.45; one body pen of 0.18 mm.", "Gehäuse 0,9, Drehknopf 0,45; ein Körperstift von 0,18 mm."),
    "overlays": both("The housing carries casing, display and lamp, the dial its own region.", "Das Gehäuse trägt Gehäuse, Anzeige und Lampe, der Drehknopf seine eigene Region."),
})

# ───────────────────────── goofy ─────────────────────────
UPV = [-0.5, 0.5, 0.5, -0.5]
for K, P, shell, knob, words in (
    (200, {"penMm": 0.06},
     [([-0.015, 0.0, 0.001], 0.0436, 0.0121, 7), ([-0.0006, 0.0, 0.001], 0.045, 0.0125, 7), ([0.0606, 0.0, 0.001], 0.045, 0.0125, 7), ([0.075, 0.0, 0.001], 0.0436, 0.0121, 7)],
     [([-0.0195, 0.0, -0.01], 0.0044, 0.0009), ([-0.0158, 0.0, -0.01], 0.0119, 0.0023), ([-0.0098, 0.0, -0.01], 0.0165, 0.0032), ([-0.003, 0.0, -0.01], 0.018, 0.0035), ([0.0038, 0.0, -0.01], 0.0165, 0.0032), ([0.0098, 0.0, -0.01], 0.0119, 0.0023), ([0.0135, 0.0, -0.01], 0.0044, 0.0009)],
     ("the 0.06 mm pen of a small figure", "dem 0,06-mm-Stift der kleinen Figur", "seven", "sieben", "30 mm")),
    (500, {"penMm": 0.04},
     [([-0.015, 0.0, 0.001], 0.0445, 0.0124, 7), ([0.075, 0.0, 0.001], 0.0445, 0.0124, 7)],
     [([-0.0192, 0.0, -0.01], 0.0056, 0.0011), ([-0.0132, 0.0, -0.01], 0.0144, 0.0028), ([-0.003, 0.0, -0.01], 0.018, 0.0035), ([0.0072, 0.0, -0.01], 0.0144, 0.0028), ([0.0132, 0.0, -0.01], 0.0056, 0.0011)],
     ("the 0.04 mm pen of a small figure", "dem 0,04-mm-Stift der kleinen Figur", "five", "fünf", "50 mm")),
):
    g = {
        "shell": mark("shell", "housing", "cream", 0.95, **P, **sections(shell, UPV)),
        "knob": mark("knob", "dial", "sunflower", 0.85, **P, **sections(knob, UPV)),
    }
    pen.styled(CAT, SLUG, "goofy", K, {
        "elevation": order(g, [("shell", 1), ("knob", 2)]),
        "front": order(g, [("knob", 2), ("shell", 3)]),
        "plan": order(g, [("knob", 2), ("shell", 3)]),
    }, {
        "essence": both("A cream cushion with a sunflower button.", "Ein cremefarbenes Kissen mit einem sonnengelben Knopf."),
        "proportions": both(f"Cushion 90 mm square and 25 mm fat, button 36 mm; both with {words[0]}.", f"Kissen 90 mm im Quadrat und 25 mm dick, Knopf 36 mm; beide mit {words[1]}."),
        "simplified": both(f"The button is a pebble of {words[2]} sections.", f"Der Knopf ist ein Kiesel aus {words[3]} Schnitten."),
        "omitted": both(f"The sky display strip, the cherry lamp and the pointer, each thinner than the {words[4]} the small contour covers.", f"Der himmelblaue Anzeigestreifen, die kirschrote Lampe und der Zeiger, jeder dünner als die {words[4]}, die die kleine Kontur deckt."),
    })

# ───────────────────────── aquarell ─────────────────────────
W = [0.5, -0.5, 0.5, -0.5]


def pool(d):
    return {**mark("ground-pool", "housing", "shadow-blue", 0.8, role="ground"), "groundProjection": True, "kind": "path", "d": d}


for K, case, dial, pools, words in (
    (200,
     [([-0.015, 0.0, 0.0], 0.041, 0.012, 9), ([-0.011, 0.0, 0.0], 0.045, 0.0135, 10), ([0.071, 0.0, 0.0], 0.045, 0.0135, 10), ([0.075, 0.0, 0.0], 0.041, 0.012, 9)],
     [([-0.019, 0.0, -0.011], 0.001, 0.001), ([-0.0159, 0.0, -0.011], 0.0101, 0.0017), ([-0.01, 0.0, -0.011], 0.0157, 0.0026), ([-0.001, 0.0, -0.011], 0.018, 0.003), ([0.0076, 0.0, -0.011], 0.0158, 0.0026), ([0.0138, 0.0, -0.011], 0.0103, 0.0017), ([0.017, 0.0, -0.011], 0.001, 0.001)],
     ("M0.03,0.04C0.0306,0.012 0.0303,-0.016 0.03,-0.04C0.0291,-0.014 0.029,0.014 0.03,0.04Z",
      "M-0.013,0.0C-0.004,0.0005 0.005,0.0003 0.013,0.0C0.004,-0.001 -0.006,-0.0011 -0.013,0.0Z",
      "M-0.041,-0.003C-0.03,-0.0125 0.0,-0.0145 0.02,-0.0101C0.034,-0.007 0.0425,-0.003 0.041,0.0016C0.034,0.0115 0.0,0.0145 -0.028,0.0084C-0.037,0.005 -0.0435,0.001 -0.041,-0.003Z"),
     ("seven", "sieben")),
    (500,
     [([-0.015, 0.0, 0.0], 0.0445, 0.0133, 10), ([0.075, 0.0, 0.0], 0.0445, 0.0133, 10)],
     [([-0.019, 0.0, -0.011], 0.001, 0.001), ([-0.0136, 0.0, -0.011], 0.0129, 0.0021), ([-0.001, 0.0, -0.011], 0.018, 0.003), ([0.0116, 0.0, -0.011], 0.0129, 0.0021), ([0.017, 0.0, -0.011], 0.001, 0.001)],
     ("M0.03,0.04C0.0305,0.0 0.0302,-0.02 0.03,-0.04C0.0292,-0.01 0.029,0.02 0.03,0.04Z",
      "M-0.013,0.0C0.0,0.0005 0.008,0.0003 0.013,0.0C0.002,-0.001 -0.008,-0.0011 -0.013,0.0Z",
      "M-0.041,-0.003C-0.02,-0.014 0.02,-0.012 0.041,0.0016C0.03,0.013 -0.01,0.014 -0.028,0.0084C-0.038,0.005 -0.0435,0.001 -0.041,-0.003Z"),
     ("five", "fünf")),
):
    a = {
        "wall-case": mark("wall-case", "housing", "paper", 0.91, **sections(case, W)),
        "setpoint-dial": mark("setpoint-dial", "dial", "shadow-blue", 0.77, **sections(dial, W)),
    }
    wash = [("wall-case", 3), ("setpoint-dial", 5)]
    pen.styled(CAT, SLUG, "aquarell", K, {
        "elevation": order(a, wash) + [pool(pools[0])],
        "front": order(a, wash) + [pool(pools[1])],
        "plan": order(a, wash) + [pool(pools[2])],
    }, {
        "essence": both("A square of bare paper in its pencil line with one blue drop for the dial.", "Ein Quadrat blankes Papier in seiner Bleistiftlinie mit einem blauen Tropfen für den Drehknopf."),
        "proportions": both("Case 90 mm square and 27 mm deep, the drop 36 mm across.", "Gehäuse 90 mm im Quadrat und 27 mm tief, der Tropfen 36 mm breit."),
        "simplified": both(f"The drop is a pebble of {words[0]} sections; the blue stroke below is a dash of three placed points.", f"Der Tropfen ist ein Kiesel aus {words[1]} Schnitten; der blaue Strich darunter ist ein Strich aus drei gesetzten Punkten."),
        "omitted": both("The display wash with its three segments, the red lamp, the marker and every graphite stroke: the realistic drawing of this scale has dropped display and lamp too.", "Die Anzeigelasur mit ihren drei Segmenten, die rote Lampe, die Marke und jeder Graphitstrich: auch die realistische Zeichnung dieses Maßstabs hat Anzeige und Lampe weggelassen."),
    })

# ───────────────────────── manga ─────────────────────────


def ink(ident, bone, swatch, tone, rows, rotation):
    return {"kind": "loft", "id": ident, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": tone, "swatch": swatch, "sections": sections(rows, rotation)["sections"]}


for K, dial, words in (
    (200, ("white", 1.0), ("The dial is 34 mm, 0.17 mm on paper, and stays a white disc in its contour; the 5 mm mount turns spot black.", "Der Drehknopf misst 34 mm, auf Papier 0,17 mm, und bleibt eine weiße Scheibe in ihrer Kontur; die 5 mm starke Montageplatte wird tiefschwarz.")),
    (500, ("black", 0.04), ("The dial is 0.07 mm on paper, where a white disc would close up, and is a black dot; the 5 mm mount turns spot black.", "Der Drehknopf misst auf Papier 0,07 mm, wo eine weiße Scheibe zuliefe, und ist ein schwarzer Punkt; die 5 mm starke Montageplatte wird tiefschwarz.")),
):
    m = {
        "mount": ink("mount", "housing", "black", 0.04, [([-0.014, 0.0, -0.0107], 0.044, 0.0027, 8.0), ([0.074, 0.0, -0.0107], 0.044, 0.0027, 8.0)], UPV),
        "plate": ink("plate", "housing", "white", 1.0, [([-0.015, 0.0, -0.0005], 0.045, 0.0085, 7.0), ([0.075, 0.0, -0.0005], 0.045, 0.0085, 7.0)], UPV),
        "dial": ink("dial", "dial", dial[0], dial[1], [([0.0, 0.0, 0.008], 0.017, 0.017, 2.0), ([0.0, 0.0, 0.0135], 0.016, 0.016, 2.0)], [0.0, 0.0, -0.70711, 0.70711]),
    }
    pen.styled(CAT, SLUG, "manga", K, {
        "elevation": order(m, [("mount", -0.008), ("plate", 0.008), ("dial", 0.0135)]),
        "front": order(m, [("dial", 0.017), ("mount", 0.044), ("plate", 0.045)]),
        "plan": order(m, [("dial", 0.003), ("mount", 0.044), ("plate", 0.045)]),
    }, {
        "essence": both("A sign: a white square with one round mark.", "Ein Zeichen: ein weißes Quadrat mit einer runden Marke."),
        "proportions": both("Plate 90 mm square and 17 mm deep, dial 34 mm.", "Platte 90 mm im Quadrat und 17 mm tief, Drehknopf 34 mm."),
        "simplified": both(*words),
        "omitted": both("The display band, the index line, the call lamp and all screentone.", "Das Anzeigeband, der Indexstrich, die Ruflampe und jeder Rasterton."),
    })

# ───────────────────────── futuristic ─────────────────────────
for K, F, pad, knob, light, words in (
    (200, {"penMm": 0.09},
     [[-0.005, 0.045], [-0.015, 0.035], [-0.015, -0.035], [-0.005, -0.045], [0.065, -0.045], [0.075, -0.035], [0.075, 0.035], [0.065, 0.045]],
     [[-0.012, 0.021], [-0.021, 0.012], [-0.021, -0.012], [-0.012, -0.021], [0.012, -0.021], [0.021, -0.012], [0.021, 0.012], [0.012, 0.021]],
     [[-0.02, 0.004], [-0.02, -0.004], [0.0, -0.004], [0.0, 0.004]],
     ("10 mm", "9 mm", "20 by 8 mm", "0.09 mm", "20 mal 8 mm", "0,09 mm")),
    (500, {"penMm": 0.07},
     [[-0.002, 0.045], [-0.015, 0.032], [-0.015, -0.032], [-0.002, -0.045], [0.062, -0.045], [0.075, -0.032], [0.075, 0.032], [0.062, 0.045]],
     [[-0.011, 0.021], [-0.021, 0.011], [-0.021, -0.011], [-0.011, -0.021], [0.011, -0.021], [0.021, -0.011], [0.021, 0.011], [0.011, 0.021]],
     [[-0.021, 0.006], [-0.021, -0.006], [0.003, -0.006], [0.003, 0.006]],
     ("13 mm", "10 mm", "24 by 12 mm", "0.07 mm", "24 mal 12 mm", "0,07 mm")),
):
    f = {
        "wall-pad": mark("wall-pad", "housing", "hull", 0.26, **F, **poly(pad, kind="extruded", sweep="w", z0=-0.002, z1=0.014)),
        "dial": mark("dial", "dial", "hull-lift", 0.42, **F, **poly(knob, kind="extruded", sweep="w", z0=-0.013, z1=0.002)),
        "witness": mark("witness", "dial", "cyan", 0.86, **F, **poly(light, kind="extruded", sweep="w", z0=-0.013, z1=-0.011)),
    }
    pen.styled(CAT, SLUG, "futuristic", K, {
        "elevation": order(f, [("wall-pad", 29.99), ("dial", 30.1), ("witness", 30.13)]),
        "front": order(f, [("witness", 30.03), ("dial", 30.21), ("wall-pad", 30.45)]),
        "plan": order(f, [("witness", 29.86), ("dial", 30.07), ("wall-pad", 30.45)]),
    }, {
        "essence": both("A navy chamfered pad with an octagonal dial and one cyan witness mark.", "Ein marineblaues gefastes Feld mit achteckigem Drehknopf und einer cyanfarbenen Zeigermarke."),
        "proportions": both(f"Pad chamfers of {words[0]}, dial chamfers of {words[1]}; the witness is widened from 15 by 5 mm to {words[2]}; pens thinned to {words[3]}.", f"Feldfasen von {words[0]}, Knopffasen von {words[1]}; die Zeigermarke ist von 15 mal 5 mm auf {words[4]} verbreitert; Stifte auf {words[5]} verdünnt."),
        "simplified": both("Pad and dial lose their rear and face tiers and are one plate each over the full depth of the tiers; every plate has the role body.", "Feld und Drehknopf verlieren ihre hinteren und vorderen Stufen und sind je eine Platte über die volle Tiefe der Stufen; jede Platte hat die Rolle Körper."),
        "omitted": both("The visor display with its tiers, seams and every construction line.", "Die Visieranzeige mit ihren Stufen, Fugen und jede Konstruktionslinie."),
    })

# ───────────────────────── retro ─────────────────────────
C = {"penMm": 0.0009}
for K, box, disc, ink_of_dial, words in (
    (200,
     [[-0.007, 0.045], [-0.015, 0.037], [-0.015, -0.037], [-0.007, -0.045], [0.067, -0.045], [0.075, -0.037], [0.075, 0.037], [0.067, 0.045]],
     [[0.0, -0.021], [0.008, -0.0194], [0.0149, -0.0149], [0.0194, -0.008], [0.021, 0.0], [0.0194, 0.008], [0.0149, 0.0149], [0.008, 0.0194], [0.0, 0.021], [-0.008, 0.0194], [-0.0149, 0.0149], [-0.0194, 0.008], [-0.021, 0.0], [-0.0194, -0.008], [-0.0149, -0.0149], [-0.008, -0.0194]],
     ("mustard-flat", 0.68),
     ("The dial keeps the mustard of its cap as the one accent; base and cap are one disc of sixteen cuts.", "Der Drehknopf behält das Senfgelb seiner Kappe als den einen Akzent; Sockel und Kappe sind eine Scheibe aus sechzehn Schnitten.")),
    (500,
     [[-0.006, 0.045], [-0.015, 0.036], [-0.015, -0.036], [-0.006, -0.045], [0.066, -0.045], [0.075, -0.036], [0.075, 0.036], [0.066, 0.045]],
     [[0.0, -0.021], [0.0105, -0.0182], [0.0182, -0.0105], [0.021, 0.0], [0.0182, 0.0105], [0.0105, 0.0182], [0.0, 0.021], [-0.0105, 0.0182], [-0.0182, 0.0105], [-0.021, 0.0], [-0.0182, -0.0105], [-0.0105, -0.0182]],
     ("cream", 0.92),
     ("The 42 mm dial is below the 100 mm an accent needs at 1:500, so its mustard goes to the cream of the mass; base and cap are one disc of twelve cuts.", "Der 42-mm-Drehknopf liegt unter den 100 mm, die ein Akzent bei 1:500 braucht, sein Senfgelb geht also an das Creme der Masse; Sockel und Kappe sind eine Scheibe aus zwölf Schnitten.")),
):
    r = {
        "enclosure": mark("enclosure", "housing", "cream", 0.92, **C, **poly(box, kind="extruded", sweep="w", z0=-0.0015, z1=0.0135)),
        "dial-cap": mark("dial-cap", "dial", ink_of_dial[0], ink_of_dial[1], **C, **poly(disc, kind="extruded", sweep="w", z0=-0.013, z1=-0.0015)),
    }
    cut = [("enclosure", 1.08), ("dial-cap", 1.19)]
    pen.styled(CAT, SLUG, "retro", K, {"elevation": order(r, cut), "front": order(r, cut), "plan": order(r, cut)}, {
        "essence": both("A cut-out: a cream square with clipped corners and a round dial.", "Ein Scherenschnitt: ein cremefarbenes Quadrat mit gekappten Ecken und rundem Drehknopf."),
        "proportions": both("Enclosure 90 mm square and 15 mm deep, dial 42 mm and 11.5 mm proud.", "Gehäuse 90 mm im Quadrat und 15 mm tief, Drehknopf 42 mm und 11,5 mm vorstehend."),
        "simplified": both(*words),
        "omitted": both("The teal display with its segments, the orange heat-call lamp, the index and the five ticks.", "Die petrolfarbene Anzeige mit ihren Segmenten, die orange Heizruflampe, der Index und die fünf Teilstriche."),
    })
# ───────────────────────── volumes 1:200 and 1:500, where `volumes-feature` demands it ─────────────────────────
# With the drawings authored, no solid may be thinner than the thinnest drawing of its bone (housing 15 mm, dial 13.5 mm): display and lamp name their layers as at 1:100, members and screw supports grow to the depth of the housing.
pen.volume(CAT, SLUG, 200, "thermal", "th-led", "layer", None, "lens")
pen.volume(CAT, SLUG, 200, "structure", "member-housing", "size", [0.075, 0.02, 0.006], [0.075, 0.02, 0.015])
pen.volume(CAT, SLUG, 200, "structure", "member-housing", "transform.translation", [0.03, 0, 0.0105], [0.03, 0, 0.006])
for screw, u in (("support-wall-screw-top", 0.06), ("support-wall-screw-bottom", 0)):
    pen.volume(CAT, SLUG, 200, "structure", screw, "size", [0.014, 0.014, 0.009], [0.015, 0.015, 0.015])
    pen.volume(CAT, SLUG, 200, "structure", screw, "transform.translation", [u, 0, 0.009], [u, 0, 0.006])
    pen.volume(CAT, SLUG, 500, "structure", screw, "size", [0.012, 0.018, 0.006], [0.015, 0.018, 0.015])
    pen.volume(CAT, SLUG, 500, "structure", screw, "transform.translation", [u, 0, 0.0105], [u, 0, 0.006])
pen.volume(CAT, SLUG, 200, "structure", "member-dial", "profile", [[0.005, 0], [0.003536, 0.003536], [0, 0.005], [-0.003536, 0.003536], [-0.005, 0], [-0.003536, -0.003536], [0, -0.005], [0.003536, -0.003536]], [[0.0075, 0], [0.0053, 0.0053], [0, 0.0075], [-0.0053, 0.0053], [-0.0075, 0], [-0.0053, -0.0053], [0, -0.0075], [0.0053, -0.0053]])
pen.volume(CAT, SLUG, 500, "thermal", "th-display", "layer", None, "glass")
pen.volume(CAT, SLUG, 500, "thermal", "th-led", "layer", None, "lens")
pen.volume(CAT, SLUG, 500, "structure", "member-housing", "size", [0.06, 0.012, 0.012], [0.06, 0.015, 0.015])
pen.volume(CAT, SLUG, 500, "structure", "member-housing", "transform.translation", [0.03, 0, 0.0075], [0.03, 0, 0.006])
pen.volume(CAT, SLUG, 500, "structure", "member-dial", "size", [0.008, 0.008, 0.014], [0.014, 0.014, 0.014])
print("room-thermostat 1:200 and 1:500 written")
