"""🤕 Person with arm sling. 1:50 and 1:100: the rig closes the right hand to a fist (the finger bones turn 86° at the knuckles and lie back over the palm, the thumb across them), but the body drew a round stub of 24 mm about the axis of the hand, so the finger bones stood up to 27.6 mm outside it. The fingers are now the fist they are: 70 mm deep from the back of the knuckles to the finger pads on the palm side and 80 mm across, with the thumb on its own three bones as on the left hand; the drawing takes both from the body (`kind: body`)."""
from parts import add, say

TURN = [0, -0.70711, 0, 0.70711]
FIST = [([0.05, -0.001, 0.012], 0.03, 0.037), ([0.07, -0.001, 0.02], 0.035, 0.04), ([0.095, -0.001, 0.021], 0.035, 0.04), ([0.106, -0.001, 0.022], 0.03, 0.036), ([0.112, -0.001, 0.022], 0.018, 0.026), ([0.115, -0.001, 0.022], 0.006, 0.01)]
THUMB = [("metacarpal", 0.046, 0.0128, 0.011), ("proximal", 0.033, 0.0105, 0.0097), ("distal", 0.025, 0.0092, 0.0084)]
LIFT = {"elevation": 0.01, "front": 0.01, "plan": 0.01}


def apply(doc):
    for scale in (50, 100):
        path = doc.solid(scale, "body", "fingers-r")
        if doc.get(path)["kind"] != "loft":
            doc.replace(path, {"id": "fingers-r", "kind": "loft", "bone": "hand-r", "material": "skin", "role": "body", "tone": 0.71, "sections": [{"at": at, "rx": rx, "ry": ry, "exponent": 2.4, "rotation": TURN} for at, rx, ry in FIST], "capStart": True, "capEnd": True}, "fist")
        last, after = "fingers-r", "th-fingers-r"
        for name, length, r0, r1 in THUMB:
            ident = f"thumb-r-{name}"
            add(doc, scale, "body", {"id": ident, "kind": "capsule", "bone": f"thumb-{name}-r", "material": "skin", "role": "body", "tone": 0.71, "p0": [0, 0, 0], "p1": [length, 0, 0], "r0": r0, "r1": r1}, after=last)
            add(doc, scale, "thermal", {"id": f"th-{ident}", "of": ident, "region": "hand-skin"}, after=after)
            last, after = ident, f"th-{ident}"
        for view in ("elevation", "front", "plan"):
            path = doc.shape(scale, view, "hand-r")
            shape = doc.get(path)
            if shape["kind"] != "body":
                doc.replace(path, {"id": "hand-r", "bone": "hand-r", "role": "body", "z": shape["z"], "filled": True, "tone": shape["tone"], "region": "hand-skin", "material": "skin", "kind": "body", "of": ["fingers-r"]}, "fist from the body")
            base = ("asset", "representations", str(scale), "geometry", view)
            last = "hand-r"
            for k, (name, _, _, _) in enumerate(THUMB):
                ident = f"thumb-r-{name}"
                if not doc.has(base, ident):
                    doc.insert(doc.shape(scale, view, last), {"id": ident, "bone": f"thumb-{name}-r", "role": "body", "z": round(shape["z"] + LIFT[view] * (k + 1), 4), "filled": True, "tone": shape["tone"], "region": "hand-skin", "material": "skin", "kind": "body", "of": [ident]})
                last = ident
        say(doc, scale, 0, "The right hand is the fist the rig closes: 70 mm from the back of the knuckles to the finger pads over the palm and 80 mm across, the thumb on its three bones across the fingers, so the finger bones lie inside it.", "Die rechte Hand ist die Faust, zu der das Rig sie schliesst: 70 mm vom Rücken der Knöchel bis zu den Fingerkuppen über der Handfläche und 80 mm breit, der Daumen auf seinen drei Knochen quer über den Fingern, sodass die Fingerknochen in ihr liegen.")
