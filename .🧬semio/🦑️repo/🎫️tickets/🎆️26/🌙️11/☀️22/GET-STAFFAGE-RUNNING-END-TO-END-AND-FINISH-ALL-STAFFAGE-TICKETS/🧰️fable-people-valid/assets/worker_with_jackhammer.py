"""🔨 Worker with jackhammer. The region of the T-handle declares 0.07 m², the surface of a round handle tube of 34 mm over its 660 mm. 1:50: the two rubber grips, the only solids of the region, are 165 mm long instead of 135 mm (0.052 m² was 25 % short), as long as the hands and their cuffs that hold them. 1:100: the handle, one solid there, is the round tube it is (36 mm) instead of a square bar, whose surface was 39 % over; the three views draw it from the body."""
from parts import from_body, move, note, say

TURN = [-0.7071068, 0, 0, 0.7071068]


def apply(doc):
    for side, sign in (("l", 1), ("r", -1)):
        ends = sorted((sign * 0.165, sign * 0.33))
        profile = [[-0.021, ends[0]], [0.021, ends[0]], [0.021, ends[1]], [-0.021, ends[1]]]
        move(doc, 50, "body", f"grip-{side}", {"profile": profile}, "grip of 165 mm")
        for view in ("elevation", "front", "plan"):
            path = doc.shape(50, view, f"grip-{side}")
            if doc.get(path)["points"] != profile:
                doc.replace(path + ("points",), profile, "grip of 165 mm")
    bar = doc.solid(100, "body", "t-bar")
    old = doc.get(bar)
    if old["kind"] != "loft":
        doc.replace(bar, {"id": "t-bar", "bone": old["bone"], "material": old["material"], "role": old["role"], "tone": old["tone"], "kind": "loft", "sections": [{"at": [0, y, 0], "rx": 0.018, "ry": 0.018, "exponent": 2, "rotation": TURN} for y in (-0.33, 0.33)], "capStart": True, "capEnd": True}, "round handle tube")
    for view in ("elevation", "front", "plan"):
        from_body(doc, 100, view, "t-bar", ["t-bar"], "round handle tube from the body")
    note(doc, 100, "retained", "The T-handle is drawn from its body solid, the round tube.", "Der T-Griff ist aus seinem Körper gezeichnet, dem Rundrohr.")
    say(doc, 50, 0, "The rubber grips of the T-handle are 165 mm long, the width of a gloved hand with its cuff.", "Die Gummigriffe des T-Griffs sind 165 mm lang, so breit wie eine Hand im Handschuh mit Stulpe.")
    say(doc, 100, 0, "The T-handle is the round tube of 36 mm it is.", "Der T-Griff ist das Rundrohr von 36 mm, das er ist.")
