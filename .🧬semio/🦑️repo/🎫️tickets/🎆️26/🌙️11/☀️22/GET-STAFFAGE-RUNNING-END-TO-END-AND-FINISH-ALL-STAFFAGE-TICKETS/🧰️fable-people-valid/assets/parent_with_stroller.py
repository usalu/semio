"""👶 Parent with stroller: the skeletons of parent and child and the frame of the stroller meet at their joints.
Structure 1:50, parent: occipital condyles on the cranium, temporomandibular joints, zygomatic arches on the facial bones, scapular spine on the neck of the scapula, patellae on the femoral condyles. sacroiliac joints. Child: first ribs on the clavicles, sacroiliac joints, pubis on the ilia. Every scale: the fingers of the parent close round the push bar; the arms of the child hang on a shoulder girdle where clavicle and scapula are not drawn.
Stroller 1:100: the seat mounts and canopy hinges of 1:50 carry the seat rails and the hood bow; 1:200: one hinge per side carries the hood bow on the push bar, and the basket fills the width between the legs it is strapped to. Body 1:100: the sleeves of the child reach its mittens. Views: mounts, hinges, sleeve ends (1:100) and basket (1:200) are drawn from the body."""
from parts import R, add, carry, from_body, joint, move, note, pair, say, section


def apply(doc):
    pair(doc, 50, "joint-occipital-condyle-{s}", "head", [0.011, 0, 0.0135], [0.01482, -0.00041, 0.01298])
    pair(doc, 50, "joint-temporomandibular-{s}", "head", [0.02502, -0.02339, 0.06184], [0.02142, -0.02301, 0.0589])
    pair(doc, 50, "joint-zygomaticomaxillary-{s}", "head", [0.02806, -0.07438, 0.04749], [0.02884, -0.0753, 0.05171])
    pair(doc, 50, "joint-scapula-neck-{s}", "clavicle-{s}", [0.14266, -0.01772, 0.06905], [0.14304, -0.02104, 0.06869])
    pair(doc, 50, "joint-sacroiliac-{s}", "pelvis", [0.1, 0.05094, 0.04852], [0.09277, 0.06337, 0.08036], r=0.008)
    pair(doc, 50, "joint-child-costoclavicular-{s}", "child", [-0.00202, 0.20631, 0.02463], [-0.0087, 0.21951, 0.02114])
    pair(doc, 50, "joint-child-sacroiliac-{s}", "child", [-0.04, 0.00673, 0.02125], [-0.03531, 0.00824, 0.03754])
    pair(doc, 50, "joint-child-pubic-ramus-{s}", "child", [0.01025, -0.01583, 0.0305], [-0.00361, -0.00521, 0.04235])
    pair(doc, 100, "joint-occipital-condyle-{s}", "head", [0.011, 0, 0.0135], [0.01482, -0.00041, 0.01298])
    pair(doc, 100, "joint-temporomandibular-{s}", "head", [0.02711, -0.02012, 0.03963], [0.02275, -0.0207, 0.04313])
    for scale in (50, 100):
        joint(doc, scale, "joint-patellofemoral-l", "shank-l", [-0.01234, 0.0282, 0], [-0.01169, 0.03634, 0], R[scale])
        joint(doc, scale, "joint-patellofemoral-r", "shank-r", [-0.01113, 0.02595, 0], [-0.01051, 0.03627, 0], R[scale])
        joint(doc, scale, "joint-push-bar-phalanges-l", "stroller", [0.00311, -0.01159, 0.40237], [0.00461, -0.02032, 0.40054], R[scale], member="hand-l")
        joint(doc, scale, "joint-push-bar-phalanges-r", "stroller", [0.00311, -0.01159, -0.01737], [0.00461, -0.02032, -0.01554], R[scale], member="hand-r")
    pair(doc, 100, "child-shoulder-girdle-{s}", "child-upper-arm-{s}", [0.01008, -0.00356, -0.0558], [0.01008, -0.00079, -0.00595], part="member")
    pair(doc, 200, "child-shoulder-girdle-{s}", "child-upper-arm-{s}", [0.01912, -0.00939, -0.05301], [0.01912, -0.00079, -0.00595], part="member")
    pair(doc, 500, "child-shoulder-girdle-{s}", "child-upper-arm-{s}", [0.02135, -0.00597, -0.05347], [0.02135, -0.00494, -0.03717], part="member")
    for side, z0, z1, zh in (("l", 0.3795, 0.4185, 0.3875), ("r", 0.0055, -0.0335, -0.0025)):
        add(doc, 100, "body", {"id": f"seat-mount-{side}", "kind": "capsule", "bone": "stroller", "material": "rubber", "role": "body", "tone": 0.3, "p0": [0.36, -0.53, z0], "p1": [0.36, -0.5, z1], "r0": 0.012, "r1": 0.012}, after=f"seat-rail-{side}")
        add(doc, 100, "body", {"id": f"canopy-hinge-{side}", "kind": "revolve", "bone": "stroller", "material": "rubber", "role": "body", "tone": 0.3, "profile": [[-0.008, 0], [-0.008, 0.022], [0.008, 0.022], [0.008, 0]], "axis": [0, 0, 1], "origin": [0.19, -0.225, zh]}, after=f"seat-mount-{side}")
        add(doc, 100, "thermal", {"id": f"th-seat-mount-{side}", "of": f"seat-mount-{side}", "region": "stroller-frame"}, after=f"th-seat-rail-{side}")
        add(doc, 100, "thermal", {"id": f"th-canopy-hinge-{side}", "of": f"canopy-hinge-{side}", "region": "stroller-frame"}, after=f"th-seat-mount-{side}")
        carry(doc, 100, f"m-seat-mount-{side}", f"seat-mount-{side}", "stroller", part="member")
        carry(doc, 100, f"m-canopy-hinge-{side}", f"canopy-hinge-{side}", "stroller-hood")
    move(doc, 200, "body", "basket", {"size": [0.43, 0.15, 0.404]}, "basket between the legs")
    for side in ("l", "r"):
        sections = doc.get(doc.solid(100, "body", f"child-arm-{side}-distal"))["sections"]
        a, b = sections[0]["at"], sections[1]["at"]
        length = sum((q - p) ** 2 for p, q in zip(a, b)) ** 0.5
        if abs(length - 0.10479) < 1e-4:
            section(doc, 100, "body", f"child-arm-{side}-distal", 1, at=[round(q + (q - p) / length * 0.006, 5) for p, q in zip(a, b)])
    for view, after, z in (("elevation", {"l": "fittings-l", "r": "fittings-r"}, {"l": 1.21, "r": 5.31}), ("front", {"l": "stroller-rubber", "r": "stroller-rubber"}, {"l": 4.21, "r": 4.22}), ("plan", {"l": "fittings-l", "r": "fittings-r"}, {"l": 2.51, "r": 2.61})):
        for side in ("l", "r"):
            from_body(doc, 100, view, f"child-arm-{side}-distal", [f"child-arm-{side}-distal"], "sleeve to the mitten from the body")
            last = after[side]
            for k, part in enumerate(("seat-mount", "canopy-hinge")):
                ident = f"{part}-{side}"
                if not doc.has(("asset", "representations", "100", "geometry", view), ident):
                    doc.insert(doc.shape(100, view, last), {"id": ident, "bone": "stroller", "role": "body", "z": round(z[side] + 0.001 * k, 3), "filled": True, "tone": 0.3, "region": "stroller-frame", "material": "rubber", "kind": "body", "of": [ident]}, "fitting from the body")
                last = ident
        from_body(doc, 200, view, "basket", ["basket"], "basket between the legs from the body")
    note(doc, 100, "retained", "Seat mounts, canopy hinges and the ends of the child's sleeves are drawn from their body solids.", "Sitzhalter, Verdeckgelenke und die Ärmelenden des Kindes sind aus ihren Körpern gezeichnet.")
    note(doc, 200, "retained", "The basket is drawn from its body solid, as wide as the legs it is strapped to.", "Der Korb ist aus seinem Körper gezeichnet, so breit wie die Beine, an denen er hängt.")
    pair(doc, 100, "joint-sacroiliac-{s}", "pelvis", [0.1, 0.05094, 0.04852], [0.09277, 0.06337, 0.08036], r=0.008)
    carry(doc, 200, "m-seat-sling", "seat-sling", "stroller", part="member")
    carry(doc, 500, "m-seat", "seat", "stroller", part="member")
    for side, zs, zh in (("l", 0.3825, 0.4175), ("r", 0.0025, -0.0325)):
        joint(doc, 200, f"m-seat-mount-{side}", "stroller", [0.339, -0.53637, zs], [0.339, -0.53637, zh], R[200], into=0.006)
        joint(doc, 500, f"m-seat-mount-{side}", "stroller", [0.2, -0.278, zs], [0.2, -0.278, zh + (0.0005 if side == "l" else -0.0005)], R[500], into=0.01)
    for side, z in (("l", 0.36625), ("r", 0.01875)):
        joint(doc, 200, f"m-canopy-hinge-{side}", "stroller", [0.19044, -0.20555, z], [0.20385, -0.20283, z], R[200], member="stroller-hood", into=0.006)
    joint(doc, 200, "joint-child-seat", "child", [-0.07859, 0.00323, 0], [-0.05449, 0.00812, 0], R[200], into=0.006)
    say(doc, 100, 0, "The seat mounts and canopy hinges of 1:50 stay, since they carry the seat rails on the joint hubs and the hood on the rails; the sleeves of the child reach its mittens.", "Die Sitzhalter und Verdeckgelenke von 1:50 bleiben, denn sie tragen die Sitzholme an den Gelenknaben und das Verdeck an den Holmen; die Ärmel des Kinds reichen bis zu seinen Fäustlingen.")
    say(doc, 200, 0, "The basket fills the width between the front legs it is strapped to.", "Der Korb füllt die Breite zwischen den Vorderbeinen, an denen er festgeschnallt ist.")
    say(doc, 100, 2, "Occipital condyles, jaw joints, sacroiliac joints and patellae are closed by joint solids; the fingers close round the push bar; the arms of the child hang on a shoulder girdle; seat mounts and canopy hinges carry rails and hood bow.", "Hinterhauptkondylen, Kiefergelenke, Kreuzdarmbeingelenke und Kniescheiben sind durch Gelenkkörper geschlossen; die Finger schließen sich um den Schiebebügel; die Arme des Kinds hängen an einem Schultergürtel; Sitzhalter und Verdeckgelenke tragen Holme und Verdeckbügel.")
    for scale in (200, 500):
        say(doc, scale, 2, "The seat is a member: it hangs in its two mounts, carries the child and the hood bow, and the arms of the child hang on a shoulder girdle.", "Der Sitz ist ein Bauteil: Er hängt in seinen zwei Haltern, trägt das Kind und den Verdeckbügel, und die Arme des Kinds hängen an einem Schultergürtel.")
    say(doc, 50, 2, "The sacroiliac joints of the parent and the fingers round the push bar are joint solids as well.", "Auch die Kreuzdarmbeingelenke des Elternteils und die Finger um den Schiebebügel sind Gelenkkörper.")
    for scale in (50, 100):
        carry(doc, scale, "m-seat-sling", "seat-sling", "stroller", part="member")
    joint(doc, 50, "joint-child-seat", "child", [-0.07989, -0.01941, 0], [-0.04866, -0.013, 0], 0.008)
    joint(doc, 100, "joint-child-seat", "child", [-0.08274, 0.00279, 0], [-0.04753, 0.00998, 0], 0.008)
    for scale in (50, 100, 200):
        say(doc, scale, 2, "The child sits: its pelvis bears on the seat through one joint for the soft tissue between.", "Das Kind sitzt: Sein Becken liegt über ein Gelenk für das Weichgewebe dazwischen auf dem Sitz.")
