"""🏃 Runner with blade prosthesis. Body 1:50: the pad on the left forearm lies on the forearm (it floated 2.7 mm off it)."""
from parts import move


def apply(doc):
    move(doc, 50, "body", "forearm-l-pad", {"p0": [0.15716, -0.00808, -0.03657], "p1": [0.13284, 0.00662, -0.03778]}, "pad on the forearm")
