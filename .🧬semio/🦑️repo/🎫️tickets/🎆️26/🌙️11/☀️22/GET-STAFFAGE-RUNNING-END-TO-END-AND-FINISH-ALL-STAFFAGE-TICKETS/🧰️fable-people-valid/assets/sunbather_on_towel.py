"""🏖️ Sunbather on towel. The skeleton of the bare feet and of the hands lay up to 85 mm outside the flesh.
Feet: the bare foot is a flat wedge whose sole passes 38 mm under the ankle, yet its bones were those of a shod foot, 20 to 29 mm lower, and the forefoot bone of the rig ran 57 mm beyond the ball where the toes end after 26 mm. The forefoot bone is 26 mm long, the mass of the foot lies 12 mm above the bone axis, heel bone, tarsus, metatarsals and toe bones lie on the middle line of the wedge at 1:50 and 1:100, and the coarse members end with the foot.
Legs and back: the bare leg ended 29 mm above the ankle joint, so the end of the shin bone and the inner ankle bone stood bare between leg and foot: 1:50 and 1:100 have the ankle (body solid `ankle`, drawn from the body in all three views). At 1:50 eleven spinous processes ended up to 17 mm outside the back and are as long as the back is deep, and the upper angle of each shoulder blade follows the rib cage forward by 14 mm.
Hands: the finger bones were one board of 171 by 96 mm over fingers and thumb, whose corner beside the thumb held no finger. At 1:100 each finger and the thumb is one straight ray on its own bones (the fingers lie straight in every pose), at 1:200 a plate in the mitten hand and a thumb ray that ends where the mitten ends."""
from parts import add, move, say

TURN = [0, -0.70711, 0, 0.70711]
SLOPE = [0, 0, -0.2577, -0.96623]
LIFT = 0.0175
HEADS = {1: (0.159, 0.035), 2: (0.163, 0.036), 3: (0.1597, 0.035), 4: (0.1536, 0.033), 5: (0.1448, 0.038)}
TIPS = {"t1-spinous": [0.30724, 0.032, 0], "t2-spinous": [0.28441, 0.04522, 0], "t3-spinous": [0.26285, 0.05968, 0], "t4-spinous": [0.23814, 0.07191, 0], "t11-spinous": [0.03275, 0.06178, 0], "t12-spinous": [0.00774, 0.05626, 0], "l1-spinous": [0.14335, 0.04804, 0], "l2-spinous": [0.11334, 0.04424, 0], "l3-spinous": [0.08558, 0.04243, 0], "l4-spinous": [0.05772, 0.04433, 0], "l5-spinous": [0.02778, 0.04824, 0]}
ANKLE = ((0.37, -0.002, 0.0335, 0.0345), (0.39, -0.002, 0.033, 0.034), (0.404, -0.003, 0.031, 0.031), (0.413, -0.004, 0.024, 0.024), (0.417, -0.004, 0.012, 0.012))
BLADE = (0.014, 0.014, 0.013, 0.008)
RAYS = (("thumb", "thumb-metacarpal", ("thumb-proximal", "thumb-distal")), ("index", "index-proximal", ("index-middle", "index-distal")), ("middle", "middle-proximal", ("middle-middle", "middle-distal")), ("ring", "ring-proximal", ("ring-middle", "ring-distal")), ("little", "little-proximal", ("little-middle", "little-distal")))


def in_toe(u, v):
    """🦶️ A point of the foot frame in the frame of the forefoot bone, which leaves the foot at 0.17251 m turned by 29.867°."""
    c, s = 0.86718, 0.49798
    return round((u - 0.17251) * c + v * s, 5), round(-(u - 0.17251) * s + v * c, 5)


def lifted(doc, scale, ident, rise):
    """⬆️ The sections of a loft raised across the bone."""
    return [{**section, "at": [section["at"][0], round(section["at"][1] + rise, 5), section["at"][2]]} for section in doc.get(doc.solid(scale, "structure", ident))["sections"]]


def apply(doc):
    bones = ("asset", "rig", "bones")
    length = {bone["id"]: bone["lengthM"] for bone in doc.get(bones)}
    fresh = doc.get(bones + (doc.index(bones, "toe-l"),))["lengthM"] != 0.026
    for ident, tip in TIPS.items():
        move(doc, 50, "structure", ident, {"p1": tip}, "spinous process ends under the skin of the back")
    for side, sign in (("l", 1), ("r", -1)):
        for scale in (50, 100):
            add(doc, scale, "body", {"id": f"ankle-{side}", "kind": "loft", "bone": f"shank-{side}", "material": "skin", "role": "body", "tone": 0.62, "sections": [{"at": [x, y, 0], "rx": rx, "ry": ry, "exponent": 2, "rotation": TURN} for x, y, rx, ry in ANKLE], "capStart": True, "capEnd": True}, after=f"shank-{side}")
            add(doc, scale, "thermal", {"id": f"th-ankle-{side}", "of": f"ankle-{side}", "region": "leg-skin"}, after=f"th-shank-{side}")
            for view in ("elevation", "front", "plan"):
                if not doc.has(("asset", "representations", str(scale), "geometry", view), f"ankle-{side}"):
                    leg = doc.shape(scale, view, f"shank-{side}")
                    doc.insert(leg, {"id": f"ankle-{side}", "bone": f"shank-{side}", "role": "body", "z": round(doc.get(leg)["z"] - 0.0001, 5), "filled": True, "tone": 0.74, "region": "leg-skin", "material": "skin", "kind": "body", "of": [f"ankle-{side}"]}, "ankle from the body")
        blade = doc.solid(50, "structure", f"scapula-{side}")
        if abs(doc.get(blade)["sections"][0]["at"][2]) == 0.11268:
            doc.set(blade, "sections", [{**section, "at": [section["at"][0], section["at"][1], round(section["at"][2] - sign * (BLADE[k] if k < len(BLADE) else 0), 5)]} for k, section in enumerate(doc.get(blade)["sections"])], "upper angle of the shoulder blade under the skin")
        toe = bones + (doc.index(bones, f"toe-{side}"),)
        foot = bones + (doc.index(bones, f"foot-{side}"),)
        if fresh:
            doc.replace(toe + ("lengthM",), 0.026, "forefoot as long as the toes")
            doc.replace(toe + ("mass", "comX"), 0.013, "mass at the middle of the forefoot")
            doc.replace(foot + ("mass", "comY"), 0.012, "mass of the foot inside the foot")
        for scale in (50, 100):
            move(doc, scale, "structure", f"mass-foot-{side}", {"transform": {"translation": [0.0742, 0.012, 0], "rotation": SLOPE}}, "mass of the foot inside the foot")
            move(doc, scale, "structure", f"calcaneus-{side}", {"radii": [0.03, 0.0135, 0.016], "transform": {"translation": [-0.018, -0.03, 0.004 * sign], "rotation": SLOPE}}, "heel bone inside the heel")
            if fresh:
                move(doc, scale, "structure", f"tarsus-{side}", {"sections": lifted(doc, scale, f"tarsus-{side}", LIFT)}, "tarsus on the middle line of the foot")
            x, y = in_toe(0.156, 0.035)
            move(doc, scale, "structure", f"joint-toes-{side}", {"p0": [x, y, -0.032], "p1": [x, y, 0.032]}, "toe joints at the metatarsal heads")
        move(doc, 50, "structure", f"joint-ankle-{side}", {"r0": 0.008, "r1": 0.008}, "ankle joint inside the ankle")
        for n, (u, v) in HEADS.items():
            bar = doc.get(doc.solid(50, "structure", f"metatarsal-{side}-{n}"))
            move(doc, 50, "structure", f"metatarsal-{side}-{n}", {"p0": [bar["p0"][0], round(-0.00282 + LIFT, 5), bar["p0"][2]], "p1": [u, v, bar["p1"][2]]}, "metatarsal on the middle line of the foot")
            toe_bar = doc.get(doc.solid(50, "structure", f"toe-bones-{side}-{n}"))
            x, y = in_toe(u, v)
            r = min(toe_bar["r0"], 0.0045)
            move(doc, 50, "structure", f"toe-bones-{side}-{n}", {"p0": [x, y, toe_bar["p0"][2]], "p1": [0.0185, 0.0368, toe_bar["p1"][2]], "r0": r, "r1": r}, "toe bone inside its toe")
        plate = doc.get(doc.solid(100, "structure", f"metatarsus-{side}"))["sections"]
        move(doc, 100, "structure", f"metatarsus-{side}", {"sections": [{**section, "at": [u, v, 0]} for section, (u, v) in zip(plate, ((0.072, 0.013), (0.1208, 0.03), (0.152, 0.0345), (0.1543, 0.0352), (0.1556, 0.0356)))]}, "metatarsus on the middle line of the foot")
        move(doc, 100, "structure", f"toe-bones-{side}", {"sections": [{"at": [x, y, 0], "rx": rx, "ry": ry, "exponent": 2.6, "rotation": TURN} for x, y, rx, ry in ((0.0004, 0.0392, 0.038, 0.008), (0.016, 0.0372, 0.034, 0.0075), (0.0195, 0.037, 0.02668, 0.00589), (0.0215, 0.0369, 0.00788, 0.00174))]}, "toe plate inside the toes")
        soles = doc.get(doc.solid(200, "structure", f"foot-bones-{side}"))["sections"]
        move(doc, 200, "structure", f"foot-bones-{side}", {"sections": [{**section, "at": [u, v, 0]} for section, (u, v) in zip(soles, ((-0.01551, 0), (-0.01, 0), (0.08, -0.002), (0.16, 0.026), (0.166, 0.028)))]}, "forefoot bones inside the forefoot")
        move(doc, 200, "structure", f"toe-bones-{side}", {"p0": [0.15, 0.022, 0], "p1": [0.166, 0.028, 0], "r0": 0.015, "r1": 0.015}, "toe member ends with the foot")
        move(doc, 500, "structure", f"toe-bones-{side}", {"p1": [0.185, 0.0147, 0]}, "toe member ends with the foot")
        if doc.has(("asset", "volumes", "100", "structure"), f"finger-bones-{side}"):
            path = doc.solid(100, "structure", f"finger-bones-{side}")
            board = doc.get(path)
            rays = [ray(board, name, first, others, side, length, 0.0075) for name, first, others in RAYS]
            doc.replace(path, rays[0], "thumb ray")
            for item in reversed(rays[1:]):
                doc.insert(path, item, "finger ray")
        path = doc.solid(200, "structure", f"finger-bones-{side}")
        board = doc.get(path)
        if board["kind"] != "loft":
            z = -0.004 * sign
            doc.replace(path, {"id": board["id"], "kind": "loft", "bone": board["bone"], "material": board["material"], "role": board["role"], "tone": board["tone"], "sections": [{"at": [x, y, z], "rx": 0.015, "ry": ry, "exponent": 2.6, "rotation": TURN} for x, y, ry in ((0.085, 0.004, 0.036), (0.115, 0.003, 0.034), (0.165, 0.001, 0.024), (0.176, 0.001, 0.015))], "capStart": True, "capEnd": True, "member": board["member"], "members": [bone for bone in board["members"] if "thumb" not in bone], "part": "member"}, "finger plate inside the mitten")
            doc.insert(path, {**ray(board, *RAYS[0], side, length, 0.015), "p1": [0.05, 0, 0]}, "thumb ray inside the mitten")
    for scale in (50, 100):
        say(doc, scale, 0, "The bare leg reaches the foot: the ankle is its own solid from the end of the calf to the ankle joint, 62 mm across.", "Das nackte Bein reicht bis zum Fuss: der Knöchel ist ein eigener Körper vom Ende der Wade bis zum Sprunggelenk, 62 mm breit.")
    say(doc, 50, 2, "The spinous processes end under the skin of the back and the upper angle of each shoulder blade follows the rib cage. The bones of each bare foot lie on the middle line of its flat wedge: heel bone under the ankle, tarsus and metatarsals 17.5 mm higher than in a shod foot, the five toe bones inside the toes, which end 26 mm beyond the ball.", "Die Dornfortsätze enden unter der Rückenhaut, und der obere Winkel jedes Schulterblatts folgt dem Brustkorb. Die Knochen jedes nackten Fusses liegen auf der Mittellinie seines flachen Keils: Fersenbein unter dem Knöchel, Fusswurzel und Mittelfussknochen 17,5 mm höher als im beschuhten Fuss, die fünf Zehenknochen in den Zehen, die 26 mm hinter dem Ballen enden.")
    say(doc, 100, 2, "Heel bone, tarsus, metatarsus and toe plate lie on the middle line of the bare foot; each finger and the thumb is one straight ray on its own bones.", "Fersenbein, Fusswurzel, Mittelfuss und Zehenplatte liegen auf der Mittellinie des nackten Fusses; jeder Finger und der Daumen ist ein gerader Strahl auf seinen eigenen Knochen.")
    say(doc, 200, 2, "The foot and toe members end with the bare foot; the finger bones are a plate inside the mitten hand and the thumb is its own ray.", "Fuss- und Zehenglied enden mit dem nackten Fuss; die Fingerknochen sind eine Platte in der Fäustlingshand, und der Daumen ist ein eigener Strahl.")
    say(doc, 500, 2, "The toe member ends with the bare foot.", "Das Zehenglied endet mit dem nackten Fuss.")


def ray(board, name, first, others, side, length, r):
    """🖐️ One finger as a straight capsule from its knuckle to its tip."""
    return {"id": f"ray-{name}-{side}", "kind": "capsule", "bone": f"{first}-{side}", "material": board["material"], "role": board["role"], "tone": board["tone"], "p0": [-0.004, 0, 0], "p1": [round(length[f"{first}-{side}"] + sum(length[f"{rest}-{side}"] for rest in others), 5), 0, 0], "r0": r, "r1": r, "member": f"{first}-{side}", "members": [f"{rest}-{side}" for rest in others], "part": "member"}
