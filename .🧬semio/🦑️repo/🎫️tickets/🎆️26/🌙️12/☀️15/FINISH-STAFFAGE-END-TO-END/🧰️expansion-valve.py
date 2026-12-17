"""🔩 Thermostatic expansion valve at 1:200 and 1:500, realistic. 0.98 mm by 0.6 mm and 0.39 mm by 0.24 mm on paper.

1:200: the valve column with outlet bar and spindle stub in one outline, the element with its coil disc as one stepped cap, the bulb on its
suction pipe as one stepped block, the capillary lead as one line. 1:500: valve and cap in one outline, the sensor block beside it.
Every number of the realistic drawings is typed by hand here; the styled drawings restate each rendition's own body (see 🧰️b04_kit.py).
Usage: python3 🧰️expansion-valve.py [--png <dir>] [--write]
"""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
kit = import_module("🧰️b04_kit")

BRASS = {"bone": "body", "role": "body", "filled": True, "tone": 0.5, "material": "brass"}
STEEL = {"bone": "head", "role": "body", "filled": True, "tone": 0.55, "material": "stainless-steel"}
SENSOR = {"id": "sensor", "bone": "bulb", "role": "body", "filled": True, "tone": 0.42, "regions": ["bulb", "suction-line"], "material": "copper", "penMm": 0.18}
LEAD = {"id": "capillary", "bone": "head", "role": "body", "filled": False, "tone": 0.1, "region": "capillary", "material": "stainless-steel"}
# the bulb bar (15 mm) on the suction pipe (16 mm), in the frame of the bulb bone (turned 180°, origin at the right end of the bulb)
SENSOR_SIDE = [[0.057, 0.02325], [-0.007, 0.02325], [-0.007, 0.00725], [0.0, 0.00725], [0.0, -0.00775], [0.05, -0.00775], [0.05, 0.00725], [0.057, 0.00725]]

g200 = {
    "elevation": [
        {**SENSOR, "z": 3.0, "kind": "poly", "points": SENSOR_SIDE, "closed": True},
        {"id": "valve", **BRASS, "regions": ["body", "inlet", "outlet"], "z": 3.2, "kind": "poly", "closed": True, "points": [
            [-0.0075, -0.071], [0.0075, -0.071], [0.0075, -0.043], [0.011, -0.04], [0.0115, -0.027], [0.0115, -0.0075], [0.082, -0.0075], [0.082, 0.0075], [0.0115, 0.0075],
            [0.0115, 0.012], [0.008, 0.0155], [-0.008, 0.0155], [-0.0115, 0.0115], [-0.0353, -0.0026], [-0.0268, -0.0174], [-0.0115, -0.0086], [-0.0115, -0.027], [-0.011, -0.04], [-0.0075, -0.043]]},
        {"id": "element", **STEEL, "regions": ["head", "capillary"], "z": 3.5, "kind": "poly", "closed": True, "points": [
            [-0.0015, -0.008], [0.005, -0.021], [0.011, -0.021], [0.015, -0.012], [0.015, -0.03], [0.035, -0.03], [0.035, 0.03], [0.015, 0.03], [0.015, 0.012], [0.011, 0.021], [0.005, 0.021], [-0.0015, 0.008]]},
        {**LEAD, "z": 3.8, "kind": "poly", "points": [[0.02, 0.0], [0.0125, 0.0239], [-0.0025, 0.0346], [-0.0138, 0.0487], [-0.01475, 0.057]], "closed": False},
    ],
    "front": [
        {**SENSOR, "z": 3.0, "kind": "rect", "x": 0.016, "y": 0.048, "w": 0.016, "h": 0.031},
        {"id": "valve", **BRASS, "regions": ["body", "inlet", "outlet"], "z": 3.2, "kind": "poly", "closed": True, "points": [
            [-0.0075, 0.0], [0.0075, 0.0], [0.0075, 0.028], [0.011, 0.031], [0.0115, 0.044], [0.0115, 0.083], [0.008, 0.0865], [-0.008, 0.0865], [-0.0115, 0.083], [-0.0115, 0.044], [-0.011, 0.031], [-0.0075, 0.028]]},
        {"id": "element", **STEEL, "regions": ["head", "capillary"], "z": 3.5, "kind": "poly", "closed": True, "points": [
            [-0.008, 0.0845], [0.008, 0.0845], [0.021, 0.091], [0.021, 0.097], [0.012, 0.101], [0.03, 0.101], [0.03, 0.121], [-0.03, 0.121], [-0.03, 0.101], [-0.012, 0.101], [-0.021, 0.097], [-0.021, 0.091]]},
        {**LEAD, "z": 3.8, "kind": "poly", "points": [[0.029, 0.106], [0.0277, 0.097], [0.0258, 0.0835], [0.024, 0.079]], "closed": False},
    ],
    "plan": [
        {**SENSOR, "z": 3.0, "kind": "rect", "x": -0.114, "y": 0.016, "w": 0.064, "h": 0.016},
        {"id": "valve", **BRASS, "regions": ["body", "inlet", "outlet"], "z": 3.2, "kind": "poly", "closed": True, "points": [
            [-0.035, -0.0085], [-0.008, -0.0085], [-0.004, -0.0115], [0.004, -0.0115], [0.0115, -0.0075], [0.082, -0.0075], [0.082, 0.0075], [0.0115, 0.0075], [0.004, 0.0115], [-0.004, 0.0115], [-0.008, 0.0085], [-0.035, 0.0085]]},
        {"id": "element", **STEEL, "regions": ["head", "capillary"], "z": 3.5, "kind": "ellipse", "cx": 0.0, "cy": 0.0, "rx": 0.03, "ry": 0.03},
        {**LEAD, "z": 3.8, "kind": "poly", "points": [[0.0, 0.029], [-0.0239, 0.0279], [-0.0346, 0.0258], [-0.0487, 0.0241], [-0.057, 0.024]], "closed": False},
    ],
}

WHOLE = {"id": "valve", **BRASS, "regions": ["body", "inlet", "outlet", "head", "capillary"], "z": 3.2}
g500 = {
    "elevation": [
        {**SENSOR, "z": 3.0, "kind": "poly", "points": SENSOR_SIDE, "closed": True},
        {**WHOLE, "kind": "poly", "closed": True, "points": [
            [-0.008, -0.071], [0.008, -0.071], [0.008, -0.027], [0.0115, -0.027], [0.0115, -0.0075], [0.082, -0.0075], [0.082, 0.0075], [0.0115, 0.0075], [0.0115, 0.0135], [0.021, 0.02], [0.021, 0.026], [0.012, 0.03],
            [0.03, 0.03], [0.03, 0.05], [-0.03, 0.05], [-0.03, 0.03], [-0.012, 0.03], [-0.021, 0.026], [-0.021, 0.02], [-0.0115, 0.0135], [-0.0115, 0.0115], [-0.0353, -0.0026], [-0.0268, -0.0174], [-0.0115, -0.0086], [-0.0115, -0.027], [-0.008, -0.027]]},
    ],
    "front": [
        {**SENSOR, "z": 3.0, "kind": "rect", "x": 0.016, "y": 0.048, "w": 0.016, "h": 0.031},
        {**WHOLE, "kind": "poly", "closed": True, "points": [
            [-0.008, 0.0], [0.008, 0.0], [0.008, 0.044], [0.0115, 0.044], [0.0115, 0.0845], [0.021, 0.091], [0.021, 0.097], [0.012, 0.101], [0.03, 0.101], [0.03, 0.121],
            [-0.03, 0.121], [-0.03, 0.101], [-0.012, 0.101], [-0.021, 0.097], [-0.021, 0.091], [-0.0115, 0.0845], [-0.0115, 0.044], [-0.008, 0.044]]},
    ],
    "plan": [
        {**SENSOR, "z": 3.0, "kind": "rect", "x": -0.114, "y": 0.016, "w": 0.064, "h": 0.016},
        {**WHOLE, "kind": "poly", "closed": True, "points": [
            [0.082, -0.0075], [0.082, 0.0075], [0.029, 0.0075], [0.0212, 0.0212], [0.0115, 0.0277], [0.0, 0.03], [-0.0115, 0.0277], [-0.0212, 0.0212], [-0.0277, 0.0115], [-0.0288, 0.0085], [-0.035, 0.0085],
            [-0.035, -0.0085], [-0.0288, -0.0085], [-0.0277, -0.0115], [-0.0212, -0.0212], [-0.0115, -0.0277], [0.0, -0.03], [0.0115, -0.0277], [0.0212, -0.0212], [0.029, -0.0075]]},
    ],
}

t200 = kit.decisions(
    silhouette=("A valve 0.6 mm tall and 0.98 mm wide on paper: a column with the outlet bar to the right and the inclined spindle stub to the left in one outline, the element under its wider coil disc as one stepped cap, and the bulb on its pipe as one stepped block at the left. Front: column, cap and the sensor block beside them. Plan: the cap disc over the valve outline with bar and stub, the sensor bar and the lead.",
                "Ein Ventil, auf Papier 0,6 mm hoch und 0,98 mm breit: eine Säule mit dem Ausgangsstab nach rechts und dem geneigten Spindelstumpf nach links in einem Umriss, das Element unter seiner breiteren Windungsscheibe als gestufte Kappe und links der Fühler auf seinem Rohr als gestufter Block. Vorderansicht: Säule, Kappe und daneben der Fühlerblock. Grundriss: die Kappenscheibe über dem Ventilumriss mit Stab und Stumpf, der Fühlerstab und die Zuleitung."),
    retained=("Valve column with flare nut step, outlet bar, spindle stub, element with coil disc, sensor block and capillary lead.",
              "Ventilsäule mit Absatz der Bördelmutter, Ausgangsstab, Spindelstumpf, Element mit Windungsscheibe, Fühlerblock und Kapillarzuleitung."),
    merged=("Liquid line, flare nut, body barrel, outlet bar and spindle stub are one brass outline; element and capillary coil one cap; bulb and suction line one block.",
            "Flüssigkeitsleitung, Bördelmutter, Körperzylinder, Ausgangsstab und Spindelstumpf sind ein Messingumriss; Element und Kapillarwindungen eine Kappe; Fühler und Saugleitung ein Block."),
    omitted=("The separate tones of copper and brass, hexagon edges, flare, chamfers, band, nib, rim and bores. In the plan the element and the inlet lie hidden under the coil disc.",
             "Die getrennten Töne von Kupfer und Messing, Sechskantkanten, Bördel, Fasen, Band, Füllnippel, Rand und Bohrungen. Im Grundriss liegen Element und Eingang verdeckt unter der Windungsscheibe."),
    thinElements=("Liquid line and outlet pipe are drawn 15 mm thick, the bulb 15 mm; the sensor block carries its own 0.18 mm pen so that it prints to the end of the range; the capillary lead is one 0.18 mm line.",
                  "Flüssigkeitsleitung und Ausgangsrohr sind 15 mm dick gezeichnet, der Fühler 15 mm; der Fühlerblock trägt einen eigenen 0,18-mm-Stift, damit er bis zum Ende des Bereichs druckt; die Kapillarzuleitung ist eine 0,18-mm-Linie."),
    hatching=("None.", "Keine."),
    styles=("Brass carries the middle tone, the steel cap a lighter one and the sensor block a darker one; body pen 0.18 mm, no detail pen, ground 0.25 mm.",
            "Messing trägt den mittleren Ton, die Stahlkappe einen helleren und der Fühlerblock einen dunkleren; Körperstift 0,18 mm, kein Detailstift, Boden 0,25 mm."),
    overlays=("Body, inlet and outlet share the valve outline, head and capillary the cap (the capillary also has its lead line), bulb and suction line the sensor block.",
              "Körper, Eingang und Ausgang teilen sich den Ventilumriss, Kopf und Kapillare die Kappe (die Kapillare hat zudem ihre Zuleitungslinie), Fühler und Saugleitung den Fühlerblock."),
)
t500 = kit.decisions(
    silhouette=("A valve 0.24 mm tall and 0.39 mm wide on paper, a sign of two shapes: the column with outlet bar, spindle stub and the wide cap on top in one outline, and the sensor block at the left. Front: the column under its cap and the sensor block beside it. Plan: the cap disc with bar and stub, and the sensor bar.",
                "Ein Ventil, auf Papier 0,24 mm hoch und 0,39 mm breit, ein Zeichen aus zwei Flächen: die Säule mit Ausgangsstab, Spindelstumpf und der breiten Kappe darauf in einem Umriss und links der Fühlerblock. Vorderansicht: die Säule unter ihrer Kappe und daneben der Fühlerblock. Grundriss: die Kappenscheibe mit Stab und Stumpf und der Fühlerstab."),
    retained=("The valve outline with its cap, outlet bar and stub, and the sensor block.", "Der Ventilumriss mit Kappe, Ausgangsstab und Stumpf sowie der Fühlerblock."),
    merged=("Liquid line, body, outlet, spindle stub, element and coil are one outline; bulb and suction line one block.",
            "Flüssigkeitsleitung, Körper, Ausgang, Spindelstumpf, Element und Windungen sind ein Umriss; Fühler und Saugleitung ein Block."),
    omitted=("The capillary lead (0.1 mm long on paper), the flare nut step, all material tones but two, every edge and bore.",
             "Die Kapillarzuleitung (auf Papier 0,1 mm lang), der Absatz der Bördelmutter, alle Materialtöne bis auf zwei, jede Kante und Bohrung."),
    thinElements=("The 16 mm liquid line stays at its width inside the valve outline; the sensor block carries its own 0.18 mm pen so that its 31 mm print to the end of the range.",
                  "Die 16 mm dicke Flüssigkeitsleitung bleibt in ihrer Breite im Ventilumriss; der Fühlerblock trägt einen eigenen 0,18-mm-Stift, damit seine 31 mm bis zum Ende des Bereichs drucken."),
    hatching=("None.", "Keine."),
    styles=("One middle tone for the valve, a darker one for the sensor; body pen 0.15 mm, no detail pen, ground 0.25 mm.",
            "Ein mittlerer Ton für das Ventil, ein dunklerer für den Fühler; Körperstift 0,15 mm, kein Detailstift, Boden 0,25 mm."),
    overlays=("Body, inlet, outlet, head and capillary share the valve outline; bulb and suction line the sensor block.",
              "Körper, Eingang, Ausgang, Kopf und Kapillare teilen sich den Ventilumriss; Fühler und Saugleitung den Fühlerblock."),
)
drawings = {
    200: kit.representation(200, {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, g200, t200, []),
    500: kit.representation(500, {"body": 0.15, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.25}, g500, t500, []),
}
if __name__ == "__main__":
    kit.run("🏗️machinery", "expansion-valve", drawings, 0.00016, sys.argv)
