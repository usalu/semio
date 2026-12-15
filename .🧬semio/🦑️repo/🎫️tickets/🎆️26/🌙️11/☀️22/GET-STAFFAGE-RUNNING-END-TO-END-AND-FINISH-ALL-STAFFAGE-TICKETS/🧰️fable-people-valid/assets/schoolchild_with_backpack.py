"""🎒 Schoolchild with backpack. Structure 1:50, 1:100 and 1:200: each shoulder strap of the load path ran on from the top of the pack over the shoulder and 38 mm further into the air in front of the chest (up to 47 mm outside the body). It now runs from the top of the pack to the point where the strap of the body ends, on the front of the shoulder over the clavicle that carries it."""
from parts import move, say

FRONT = [0.19425, -0.10857, 0.0666]


def apply(doc):
    for scale in (50, 100, 200):
        for side, sign in (("l", 1), ("r", -1)):
            move(doc, scale, "structure", f"sk-strap-{side}", {"p1": [FRONT[0], FRONT[1], sign * FRONT[2]]}, "strap ends on the shoulder")
        say(doc, scale, 2, "Each shoulder strap runs from the top of the pack to the front of the shoulder, where the strap of the body ends, over the clavicle that carries it.", "Jeder Schultergurt läuft von der Oberkante des Rucksacks bis vorn auf die Schulter, wo der Gurt des Körpers endet, über dem Schlüsselbein, das ihn trägt.")
