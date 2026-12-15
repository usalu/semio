"""🔭 Surveyor with total station. 1:50: the carrying handle spans from one standard to the other (it floated between them), and the telescope turns on its trunnion axle, which runs through both standards (the telescope hung 15 mm clear of each); the three views draw handle and axle from the body."""
from parts import add, carry, from_body, move, note, say


def apply(doc):
    move(doc, 50, "body", "handle", {"from": -0.08, "to": 0.08}, "handle from standard to standard")
    add(doc, 50, "body", {"id": "trunnion", "bone": "instrument", "material": "instrument-housing", "role": "body", "tone": 0.7, "kind": "capsule", "p0": [0.19, 0, -0.06], "p1": [0.19, 0, 0.06], "r0": 0.012, "r1": 0.012}, after="telescope")
    add(doc, 50, "thermal", {"id": "th-trunnion", "of": "trunnion", "region": "instrument"}, after="th-telescope")
    carry(doc, 50, "st-trunnion", "trunnion", "instrument")
    for view in ("elevation", "front", "plan"):
        from_body(doc, 50, view, "handle", ["handle"], "handle from the body")
        if not doc.has(("asset", "representations", "50", "geometry", view), "trunnion"):
            doc.insert(doc.shape(50, view, "telescope"), {"id": "trunnion", "bone": "instrument", "role": "body", "z": 6.94, "filled": True, "tone": 0.7, "region": "instrument", "material": "instrument-housing", "kind": "body", "of": ["trunnion"]}, "trunnion axle from the body")
    note(doc, 50, "retained", "The carrying handle and the trunnion axle are drawn from their body solids.", "Der Tragegriff und die Kippachse sind aus ihren Körpern gezeichnet.")
    say(doc, 50, 0, "The handle bridges the two standards and the telescope turns on a trunnion axle of 24 mm through both.", "Der Griff überbrückt die beiden Stützen, und das Fernrohr dreht auf einer Kippachse von 24 mm durch beide.")
