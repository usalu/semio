"""☕ Barista: the cup and the jug are held. 1:200 body: the two mitten hands close round cup and jug handle (as the 1:500 hands already do), and the three views draw them from the body. Structure 1:50, 1:100 and 1:200: one joint per vessel for the fingers that carry it, from the hand bones to the wall of the vessel. Drawing 1:500: the cup, 0.065 mm wide at 1:1000, takes the 0.18 mm pen."""
from parts import from_body, grip, joint, note, pen, say


def apply(doc):
    grip(doc, 200, "hand-l", -0.007, 0.023)
    grip(doc, 200, "hand-r", 0.0125, 0.0285)
    for view in ("elevation", "front", "plan"):
        for side in ("l", "r"):
            from_body(doc, 200, view, f"palm-{side}", [f"hand-{side}"], "closed mitten from the body")
    note(doc, 200, "retained", "Both hands are drawn from their body solids, closed round cup and jug handle.", "Beide Hände sind aus ihren Körpern gezeichnet, um Tasse und Kännchenhenkel geschlossen.")
    say(doc, 200, 0, "The hands are mittens closed round the cup and the handle of the jug: thicker towards the palm, where the bent fingers lie.", "Die Hände sind um Tasse und Kännchenhenkel geschlossene Fäustlinge: zur Handfläche hin dicker, wo die gebeugten Finger liegen.")
    joint(doc, 50, "joint-st-cup-thumb-proximal-l", "hand-l", [0.05, 0.03359, -0.0253], [0.05032, 0.02987, -0.02698], 0.004)
    joint(doc, 100, "joint-st-cup-metacarpus-l", "hand-l", [0.07341, 0.02532, -0.00533], [0.07332, 0.02896, -0.02374], 0.008)
    joint(doc, 100, "joint-st-milk-jug-metacarpus-r", "hand-r", [0.05695, -0.03232, 0.00231], [0.05695, -0.05025, 0.037], 0.008)
    joint(doc, 200, "joint-st-cup-hand-bones-l", "hand-l", [0.07343, 0.02473, -0.01087], [0.07332, 0.02896, -0.02374], 0.015, into=0.006)
    joint(doc, 200, "joint-st-milk-jug-hand-bones-r", "hand-r", [0.09556, 0.00101, 0.01509], [0.08125, 0.00037, 0.04436], 0.015, into=0.006)
    for scale in (50, 100, 200):
        say(doc, scale, 2, "Each vessel hangs on its hand through one joint that stands for the fingers closed round it.", "Jedes Gefäß hängt über ein Gelenk an seiner Hand, das für die darum geschlossenen Finger steht.")
    pen(doc, 500, "cup", 0.18)
    note(doc, 500, "thinElements", "The cup, 0.065 mm wide at 1:1000, is drawn with a 0.18 mm pen so that it prints to the end of the band.", "Die Tasse, bei 1:1000 0,065 mm breit, ist mit einem Stift von 0,18 mm gezeichnet, damit sie bis zum Ende des Bands druckt.")
