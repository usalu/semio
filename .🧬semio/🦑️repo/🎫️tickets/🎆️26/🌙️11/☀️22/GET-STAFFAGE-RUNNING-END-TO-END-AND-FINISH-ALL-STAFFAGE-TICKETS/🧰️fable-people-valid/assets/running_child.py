"""🏃 Running child. 1:50: the plan drew the left shoe 10 mm shorter at the heel than the side elevation and the body (the traced outline left the sole out), so elevation and plan disagreed on the length of the child (670 against 656 mm). The plan now takes the left shoe from its body solids, upper and sole."""
from parts import from_body, note


def apply(doc):
    from_body(doc, 50, "plan", "shoe-l", ["shoe-l", "sole-l"], "left shoe with its sole from the body")
    note(doc, 50, "retained", "In plan the left shoe is its body solids, upper and sole, as long as the side elevation draws it.", "Im Grundriss ist der linke Schuh sein Körper, Schaft und Sohle, so lang, wie ihn die Seitenansicht zeichnet.")
