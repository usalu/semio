"""🧹 Person sweeping. Body 1:50: the two drawstrings of the hoodie lie on its chest (they hung 2.1 mm in front of it)."""
from parts import move


def apply(doc):
    for side, sign in (("l", 1), ("r", -1)):
        move(doc, 50, "body", f"drawstring-{side}", {"p0": [0.22987, -0.11522, sign * 0.032], "p1": [0.12873, -0.14348, sign * 0.036]}, "drawstring on the chest")
