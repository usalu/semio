"""🦮 Person with guide dog. Body 1:50: the pad of the left middle finger on the harness handle lies on its finger (it floated 3.6 mm off it)."""
from parts import move


def apply(doc):
    move(doc, 50, "body", "hand-l-grip-pad", {"p0": [-0.00569, 0.01577, 0.00114], "p1": [0.01071, 0.01295, 0.00137]}, "pad on the finger")
