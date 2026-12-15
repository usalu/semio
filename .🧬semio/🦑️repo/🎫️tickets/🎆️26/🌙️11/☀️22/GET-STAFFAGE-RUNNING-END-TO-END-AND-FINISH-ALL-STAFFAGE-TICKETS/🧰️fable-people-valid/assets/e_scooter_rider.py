"""🛴 E-scooter rider. 1:50: the plan drew the right sleeve as a body of revolution about the arm, 10 mm narrower than the sleeve the front elevation and the body show (the left sleeve is traced), so front and plan disagreed on the width of the rider (453 against 444 mm). The plan now takes the right sleeve from the body solid itself."""
from parts import from_body, note


def apply(doc):
    from_body(doc, 50, "plan", "sleeve-r", ["sleeve-r"], "right sleeve from the body")
    note(doc, 50, "retained", "In plan the right sleeve is the body solid itself, as wide as the front elevation draws it.", "Im Grundriss ist der rechte Ärmel der Körper selbst, so breit, wie ihn die Vorderansicht zeichnet.")
