"""🖥️ tower-server at 1:500: the realistic drawing and the five styled drawings, every number set by hand for this server.

Paper size: 0.9 mm square in the side view, 0.4 mm wide from the front. What reads: an upright block on a low plinth with a dark front slab.
Frame of the bone `case`: u up, v to the rear (the bezel is at v = -0.225), w to the left. Run: `python3 🧰️tower-server.py`.
"""
import importlib.util
import os

_spec = importlib.util.spec_from_file_location("pen", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b10_pen.py"))
pen = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(pen)
both, mark, part, sections, poly, rect, order = pen.both, pen.mark, pen.part, pen.sections, pen.poly, pen.rect, pen.order
CAT, SLUG, K = "🔌️appliances", "tower-server", 500

# ───────────────────────── realistic ─────────────────────────
SHELL = ["side-panel", "rear-panel", "psu-vent", "cpu-grille"]
LID = {**part("cover", "cover", 0.5, "chassis-steel", region="side-panel"), "kind": "path", "d": "M -0.012 0 L 0.363 0 L 0.363 0.438 L -0.012 0.438 Z", "solid": {"kind": "extruded", "sweep": "w", "z0": -0.1, "z1": -0.07}}
real = {
    "elevation": [
        {**part("plinth", "case", 0.15, "rubber-foot", region="feet"), "z": 3, **rect(0.0, -0.2, 0.012, 0.4)},
        {**part("case", "case", 0.5, "chassis-steel", regions=SHELL), "z": 3.1, **rect(0.012, -0.15, 0.438, 0.375)},
        {**part("bezel", "case", 0.2, "bezel-abs", region="front-bezel"), "z": 3.12, **rect(0.012, -0.225, 0.438, 0.075)},
        {**LID, "z": 3.15},
    ],
    "front": [
        {**LID, "z": 2.95},
        {**part("plinth", "case", 0.15, "rubber-foot", region="feet"), "z": 3, **rect(-0.09, 0.0, 0.18, 0.012)},
        {**part("bezel", "case", 0.2, "bezel-abs", regions=["front-bezel", "side-panel"]), "z": 3.1, **rect(-0.1, 0.012, 0.2, 0.438)},
    ],
    "plan": [
        {**LID, "z": 2.95},
        {**part("top", "case", 0.5, "chassis-steel", regions=SHELL), "z": 3.1, **rect(-0.225, -0.1, 0.375, 0.2)},
        {**part("bezel", "case", 0.2, "bezel-abs", region="front-bezel"), "z": 3.12, **rect(0.15, -0.1, 0.075, 0.2)},
    ],
}
pen.realistic(CAT, SLUG, K, {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, real, {
    "silhouette": both(
        "A block 0.9 mm wide and 0.9 mm high on paper: a case on a low plinth with a dark slab at its front. Front view: the dark bezel face, 0.4 mm wide, on the plinth. Top view: the case with the dark slab ahead.",
        "Ein Block von 0,9 mm Breite und 0,9 mm Höhe auf Papier: ein Gehäuse auf niedrigem Sockel mit einer dunklen Scheibe an der Front. Vorderansicht: die dunkle Blendenfläche, 0,4 mm breit, auf dem Sockel. Draufsicht: das Gehäuse mit der dunklen Scheibe vorn."),
    "retained": both(
        "Height 0.45 m, depth 0.45 m, width 0.2 m, the plinth of the feet at its true 12 mm and the front slab that tells front from rear. The side cover stays a part of its own on its hinge bone, so the service pose shows it tilted out on its bottom edge.",
        "Höhe 0,45 m, Tiefe 0,45 m, Breite 0,2 m, der Sockel der Füße in seinen wahren 12 mm und die Frontscheibe, die vorn von hinten unterscheidet. Der Seitendeckel bleibt ein eigenes Teil an seinem Scharnierknochen, sodass die Wartungspose ihn um die Unterkante nach außen gekippt zeigt."),
    "merged": both(
        "Case sheet, rear panel, power supply and processor grille are one case shape listing four regions; the four feet are one plinth 0.4 m long; the bezel is one slab 75 mm deep.",
        "Gehäuseblech, Rückwand, Netzteil und Prozessorgitter sind eine Gehäuseform mit vier Regionen; die vier Füße sind ein Sockel von 0,4 m Länge; die Blende ist eine Scheibe von 75 mm Tiefe."),
    "omitted": both(
        "Bezel step, intake mesh, grille fields, fans, latch and every opening.",
        "Blendenabsatz, Ansauggitter, Gitterfelder, Lüfter, Entriegelung und alle Öffnungen."),
    "thinElements": both(
        "The plinth is 12 mm high, 0.024 mm on paper, and is carried by the 0.18 mm body pen; the bezel is drawn 75 mm deep instead of 25 mm (0.15 mm) as in the body of this scale; the 0.8 mm side cover is drawn 30 mm thick (0.06 mm).",
        "Der Sockel ist 12 mm hoch, auf Papier 0,024 mm, und wird vom 0,18-mm-Körperstift getragen; die Blende ist wie im Körper dieses Maßstabs 75 mm statt 25 mm tief gezeichnet (0,15 mm); der 0,8 mm starke Seitendeckel ist 30 mm dick gezeichnet (0,06 mm)."),
    "hatching": both("None.", "Keine."),
    "styles": both("Case 0.5, bezel 0.2, plinth 0.15; one body pen of 0.18 mm.", "Gehäuse 0,5, Blende 0,2, Sockel 0,15; ein Körperstift von 0,18 mm."),
    "overlays": both(
        "The case lists side panel, rear panel, power-supply vent and processor grille; the slab carries the front bezel and the plinth the feet.",
        "Das Gehäuse listet Seitenwand, Rückwand, Netzteilöffnung und Prozessorgitter; die Scheibe trägt die Frontblende und der Sockel die Füße."),
})

# ───────────────────────── goofy ─────────────────────────
UPV = [-0.5, 0.5, 0.5, -0.5]
P = {"penMm": 0.04}


def paw(v, w):
    return sections([([0.0005, v, w], 0.0053, 0.0053), ([0.0036, v, w], 0.0136, 0.0136), ([0.009, v, w], 0.017, 0.017), ([0.0144, v, w], 0.0136, 0.0136), ([0.0175, v, w], 0.0053, 0.0053)], UPV)


g = {
    "frame": mark("frame", "case", "sky", 0.7, **P, **sections([([0.016, 0.006, 0.002], 0.2095, 0.0902, 7), ([0.0851, 0.006, 0.002], 0.216, 0.093, 7), ([0.3789, 0.006, 0.002], 0.216, 0.093, 7), ([0.448, 0.006, 0.002], 0.2095, 0.0902, 7)], UPV)),
    "front": mark("front", "case", "shade", 0.4, **P, **sections([([0.016, -0.216, 0.0], 0.0087, 0.0951, 7), ([0.0848, -0.216, 0.0], 0.009, 0.098, 7), ([0.3772, -0.216, 0.0], 0.009, 0.098, 7), ([0.446, -0.216, 0.0], 0.0087, 0.0951, 7)], UPV)),
    "cover": mark("cover", "cover", "cream", 0.95, **P, **sections([([0.206, 0.01, -0.001], 0.2047, 0.0039, 7), ([0.206, 0.0775, -0.001], 0.211, 0.004, 7), ([0.206, 0.3645, -0.001], 0.211, 0.004, 7), ([0.206, 0.432, -0.001], 0.2047, 0.0039, 7)], [-0.7071, 0.0, 0.0, -0.7071])),
    "foot-a": mark("foot-a", "case", "shade", 0.4, **P, **paw(0.169, -0.07)),
    "foot-b": mark("foot-b", "case", "shade", 0.4, **P, **paw(0.169, 0.07)),
    "foot-c": mark("foot-c", "case", "shade", 0.4, **P, **paw(-0.169, -0.07)),
    "foot-d": mark("foot-d", "case", "shade", 0.4, **P, **paw(-0.169, 0.07)),
}
pen.styled(CAT, SLUG, "goofy", K, {
    "elevation": order(g, [("foot-b", 1), ("foot-d", 2), ("frame", 3), ("front", 4), ("foot-a", 5), ("foot-c", 6), ("cover", 7)]),
    "front": order(g, [("foot-a", 1), ("foot-b", 2), ("cover", 3), ("frame", 4), ("foot-c", 5), ("foot-d", 6), ("front", 7)]),
    "plan": order(g, [("foot-a", 1), ("foot-b", 2), ("foot-c", 3), ("foot-d", 4), ("front", 5), ("frame", 6), ("cover", 7)]),
}, {
    "essence": both("Confetti of a server: a blue cushion on four dark paws with a dark face and a cream lid on its side.", "Konfetti eines Servers: ein blaues Kissen auf vier dunklen Pfoten mit dunklem Gesicht und cremefarbenem Deckel an der Seite."),
    "proportions": both("Cushion 0.43 m square and 0.19 m thick, paws 34 mm wide; every shape with the 0.04 mm pen of a small figure.", "Kissen 0,43 m im Quadrat und 0,19 m dick, Pfoten 34 mm breit; jede Form mit dem 0,04-mm-Stift der kleinen Figur."),
    "simplified": both("The face is one dark blob; each paw is five sections.", "Das Gesicht ist ein dunkler Klecks; jede Pfote hat fünf Schnitte."),
    "omitted": both("The three ink vents, the media bay and the red power button, all smaller than the 50 mm the small contour covers.", "Die drei Tuscheschlitze, der Laufwerksschacht und der rote Einschaltknopf, alle kleiner als die 50 mm, die die kleine Kontur deckt."),
})

# ───────────────────────── aquarell ─────────────────────────
BOX = [0.5, -0.5, 0.5, -0.5]


def stub(v, w):
    return sections([([0.0, v, w], 0.019, 0.016, 16), ([0.015, v, w], 0.019, 0.016, 16)], BOX)


def pool(d):
    return {**mark("ground-pool", "case", "shadow-blue", 0.8, role="ground"), "groundProjection": True, "kind": "path", "d": d}


a = {
    "footbr": mark("footbr", "case", "neutral-tint", 0.8, **stub(0.18, -0.073)),
    "footbl": mark("footbl", "case", "neutral-tint", 0.8, **stub(0.18, 0.073)),
    "footfr": mark("footfr", "case", "neutral-tint", 0.8, **stub(-0.18, -0.073)),
    "footfl": mark("footfl", "case", "neutral-tint", 0.8, **stub(-0.18, 0.073)),
    "chassis": mark("chassis", "case", "neutral-tint-pale", 0.8, **sections([([0.012, 0.0125, 0.0055], 0.2125, 0.0945, 16), ([0.45, 0.0125, 0.0055], 0.2125, 0.0945, 16)], BOX)),
    "side-cover": mark("side-cover", "cover", "neutral-tint-pale", 0.8, **sections([([0.2065, 0.0, 0.0005], 0.2055, 0.0055, 16), ([0.2065, 0.427, 0.0005], 0.2055, 0.0055, 16)], [-0.7071, 0.0, 0.0, 0.7071])),
    "bezel": mark("bezel", "case", "neutral-tint", 0.8, **sections([([0.012, -0.2115, 0.0], 0.0135, 0.1, 16), ([0.45, -0.2115, 0.0], 0.0135, 0.1, 16)], BOX)),
}
wash = [("footbr", 1), ("footbl", 1), ("footfr", 1), ("footfl", 1), ("chassis", 3), ("side-cover", 4), ("bezel", 5)]
pen.styled(CAT, SLUG, "aquarell", K, {
    "elevation": order(a, wash) + [pool("M0.0,-0.225C0.0045,-0.08 0.0036,0.09 0.0,0.225C-0.0055,0.1 -0.0062,-0.07 0.0,-0.225Z")],
    "front": order(a, wash) + [pool("M-0.1,0.0C-0.036,0.0045 0.04,0.0036 0.1,0.0C0.045,-0.0055 -0.03,-0.0062 -0.1,0.0Z")],
    "plan": order(a, wash) + [pool("M-0.225,-0.03C-0.19,-0.086 -0.06,-0.104 0.06,-0.098C0.17,-0.08 0.232,-0.04 0.225,0.014C0.2,0.076 0.08,0.103 -0.04,0.099C-0.15,0.086 -0.235,0.04 -0.225,-0.03Z")],
}, {
    "essence": both("A pale grey blot, upright, with a darker front edge on four dark stubs and a blue dash on the floor.", "Ein hellgrauer, aufrechter Fleck mit dunklerer Vorderkante auf vier dunklen Stummeln und ein blauer Strich auf dem Boden."),
    "proportions": both("Chassis wash 0.425 m deep and 0.438 m high; the bezel is the one darker touch, 27 mm deep over the full height.", "Gehäuselasur 0,425 m tief und 0,438 m hoch; die Blende ist der eine dunklere Tupfer, 27 mm tief über die ganze Höhe."),
    "simplified": both("One wash per mass; the side cover is a pale skin on its own hinge; the ground stroke is a dash of four placed points.", "Eine Lasur je Masse; der Seitendeckel ist eine helle Haut an seinem eigenen Scharnier; der Bodenstrich ist ein Strich aus vier gesetzten Punkten."),
    "omitted": both("Optical tray, the green indicator, both intake strips and every graphite stroke.", "Laufwerkslade, die grüne Anzeige, beide Ansaugstreifen und jeder Graphitstrich."),
})

# ───────────────────────── manga ─────────────────────────


def ink(ident, bone, swatch, tone, rows, rotation=UPV):
    return {"kind": "loft", "id": ident, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": tone, "swatch": swatch, "sections": sections(rows, rotation)["sections"]}


def stud(ident, v, w):
    return ink(ident, "case", "black", 0.04, [([0.0, v, w], 0.021, 0.013, 12.0), ([0.014, v, w], 0.021, 0.013, 12.0)])


m = {
    "chassis": ink("chassis", "case", "white", 1.0, [([0.012, 0.004, 0.0], 0.211, 0.097, 12.0), ([0.45, 0.004, 0.0], 0.211, 0.097, 12.0)]),
    "side": ink("side", "cover", "white", 1.0, [([0.208, 0.011, -0.003], 0.206, 0.002, 12.0), ([0.208, 0.426, -0.003], 0.206, 0.002, 12.0)], [0.70711, 0.0, 0.0, 0.70711]),
    "bezel": ink("bezel", "case", "black", 0.04, [([0.012, -0.2145, 0.0], 0.0105, 0.1, 6.0), ([0.446, -0.2145, 0.0], 0.0105, 0.1, 6.0)]),
    "rear": ink("rear", "case", "black", 0.04, [([0.014, 0.22, 0.0], 0.005, 0.096, 12.0), ([0.444, 0.22, 0.0], 0.005, 0.096, 12.0)]),
    "foot10-6": stud("foot10-6", 0.16, -0.074),
    "foot10-154": stud("foot10-154", 0.16, 0.074),
    "foot332-6": stud("foot332-6", -0.162, -0.074),
    "foot332-154": stud("foot332-154", -0.162, 0.074),
}
pen.styled(CAT, SLUG, "manga", K, {
    "elevation": order(m, [("foot10-154", -0.087), ("foot332-154", -0.087), ("rear", 0.096), ("chassis", 0.097), ("bezel", 0.1), ("foot10-6", 0.087), ("foot332-6", 0.087), ("side", 0.1)]),
    "front": order(m, [("rear", -0.215), ("foot10-6", -0.139), ("foot10-154", -0.139), ("side", 0.201), ("chassis", 0.207), ("foot332-6", 0.183), ("foot332-154", 0.183), ("bezel", 0.225)]),
    "plan": order(m, [("foot10-6", 0.014), ("foot10-154", 0.014), ("foot332-6", 0.014), ("foot332-154", 0.014), ("side", 0.438), ("rear", 0.444), ("bezel", 0.446), ("chassis", 0.45)]),
}, {
    "essence": both("A sign: a white upright block with a black front edge, a black rear line and black studs below.", "Ein Zeichen: ein weißer aufrechter Block mit schwarzer Vorderkante, schwarzer Rücklinie und schwarzen Knöpfen darunter."),
    "proportions": both("The white side is 0.84 mm square on paper; the bezel is a black band 21 mm deep (0.04 mm) that the contour thickens into the front edge.", "Die weiße Seite misst auf dem Papier 0,84 mm im Quadrat; die Blende ist ein schwarzes Band von 21 mm Tiefe (0,04 mm), das die Kontur zur Vorderkante verdickt."),
    "simplified": both("Bezel and rear panel are narrower than a screentone needs and turn spot black; the side cover stays a white skin on its hinge.", "Blende und Rückwand sind schmaler, als ein Rasterton braucht, und werden tiefschwarz; der Seitendeckel bleibt eine weiße Haut an seinem Scharnier."),
    "omitted": both("Intake bands, both bays, the button, screentone and every glint.", "Ansaugbänder, beide Schächte, der Knopf, Rasterton und jedes Glanzlicht."),
})

# ───────────────────────── futuristic ─────────────────────────
F = {"penMm": 0.07}
f_side = {
    "tower": mark("tower", "case", "hull", 0.26, **F, **poly([[0.048, 0.225], [0.009, 0.186], [0.009, -0.186], [0.048, -0.225], [0.411, -0.225], [0.45, -0.186], [0.45, 0.186], [0.411, 0.225]])),
    "foot": mark("foot", "case", "hull-deep", 0.14, **F, **poly([[0.007, 0.205], [0.0, 0.198], [0.0, -0.189], [0.007, -0.196], [0.012, -0.196], [0.019, -0.189], [0.019, 0.198], [0.012, 0.205]])),
    "bezel": mark("bezel", "case", "hull-deep", 0.14, **F, **poly([[0.044, -0.202], [0.035, -0.211], [0.035, -0.216], [0.044, -0.225], [0.418, -0.225], [0.427, -0.216], [0.427, -0.211], [0.418, -0.202]])),
    "status": mark("status", "case", "cyan", 0.86, **F, **poly([[0.284, -0.216], [0.281, -0.219], [0.281, -0.222], [0.284, -0.225], [0.369, -0.225], [0.372, -0.222], [0.372, -0.219], [0.369, -0.216]])),
    "bay": mark("bay", "case", "visor", 0.5, **F, **poly([[0.151, -0.211], [0.147, -0.215], [0.147, -0.221], [0.151, -0.225], [0.221, -0.225], [0.225, -0.221], [0.225, -0.215], [0.221, -0.211]])),
}
ACCESS = mark("access", "cover", "hull-lift", 0.42, **F, **poly([[0.003, 0.035], [0.038, 0.0], [0.378, 0.0], [0.413, 0.035], [0.413, 0.388], [0.378, 0.423], [0.038, 0.423], [0.003, 0.388]], kind="extruded", sweep="w", z0=-0.1, z1=-0.07))
f_side["access"] = ACCESS
f_front = {
    "tower": mark("tower", "case", "hull", 0.26, **F, **poly([[-0.0652, 0.009], [0.0662, 0.009], [0.0662, 0.0619], [0.1, 0.0619], [0.1, 0.3971], [0.0662, 0.3971], [0.0662, 0.45], [-0.0652, 0.45], [-0.0652, 0.3971], [-0.099, 0.3971], [-0.099, 0.0619], [-0.0652, 0.0619]])),
    "foot": mark("foot", "case", "hull-deep", 0.14, **F, **rect(-0.09, 0.0, 0.18, 0.019)),
    "bezel": mark("bezel", "case", "hull-deep", 0.14, **F, **poly([[-0.0554, 0.035], [0.0554, 0.035], [0.0554, 0.082], [0.084, 0.082], [0.084, 0.38], [0.0554, 0.38], [0.0554, 0.427], [-0.0554, 0.427], [-0.0554, 0.38], [-0.084, 0.38], [-0.084, 0.082], [-0.0554, 0.082]])),
    "status": mark("status", "case", "cyan", 0.86, **F, **rect(0.031, 0.281, 0.019, 0.091)),
    "bay": mark("bay", "case", "visor", 0.5, **F, **rect(-0.075, 0.147, 0.147, 0.078)),
    "access": ACCESS,
}
f_plan = {
    "tower": mark("tower", "case", "hull", 0.26, **F, **poly([[-0.225, -0.0652], [-0.2032, -0.0652], [-0.2032, -0.099], [0.2032, -0.099], [0.2032, -0.0652], [0.225, -0.0652], [0.225, 0.0662], [0.2032, 0.0662], [0.2032, 0.1], [-0.2032, 0.1], [-0.2032, 0.0662], [-0.225, 0.0662]])),
    "foot": mark("foot", "case", "hull-deep", 0.14, **F, **rect(-0.205, -0.09, 0.401, 0.18)),
    "bezel": mark("bezel", "case", "hull-deep", 0.14, **F, **rect(0.202, -0.084, 0.023, 0.168)),
    "status": mark("status", "case", "cyan", 0.86, **F, **rect(0.216, 0.031, 0.009, 0.019)),
    "bay": mark("bay", "case", "visor", 0.5, **F, **rect(0.211, -0.075, 0.014, 0.147)),
    "access": ACCESS,
}
pen.styled(CAT, SLUG, "futuristic", K, {
    "elevation": order(f_side, [("status", 29.66), ("bay", 30.49), ("bezel", 30.55), ("foot", 30.58), ("tower", 30.99), ("access", 31.0)]),
    "front": order(f_front, [("access", 31.84), ("foot", 31.96), ("tower", 32.2), ("bezel", 32.25), ("bay", 32.26), ("status", 32.27)]),
    "plan": order(f_plan, [("foot", 30.19), ("bay", 32.25), ("status", 33.72), ("bezel", 34.27), ("access", 34.35), ("tower", 34.5)]),
}, {
    "essence": both("A navy chamfered tower on a dark skid with a raised access plate and one cyan status light on its front.", "Ein marineblauer gefaster Turm auf dunkler Kufe mit erhabener Zugangsplatte und einem cyanfarbenen Statuslicht an der Front."),
    "proportions": both("Tower chamfers of 39 mm in the side view; front and top view show the stepped depth honestly, 0.131 m core and 0.199 m over the cheeks; the status light is 91 mm high; pens thinned to 0.07 mm.", "Turmfasen von 39 mm in der Seitenansicht; Vorder- und Draufsicht zeigen die gestufte Tiefe ehrlich, 0,131 m Kern und 0,199 m über die Wangen; das Statuslicht ist 91 mm hoch; Stifte auf 0,07 mm verdünnt."),
    "simplified": both("The three tiers of every part are one plate per view; every plate has the role body; the access plate is one slab 30 mm thick on its hinge.", "Die drei Stufen jedes Teils sind eine Platte je Ansicht; jede Platte hat die Rolle Körper; die Zugangsplatte ist eine 30 mm dicke Scheibe an ihrem Scharnier."),
    "omitted": both("Seams, tier edges and every construction line.", "Fugen, Stufenkanten und jede Konstruktionslinie."),
})

# ───────────────────────── retro ─────────────────────────
C = {"penMm": 0.0016}


def slab(ident, bone, swatch, tone, points, z0, z1):
    return mark(ident, bone, swatch, tone, **C, **poly(points, kind="extruded", sweep="w", z0=z0, z1=z1))


r = {
    "foot-front": slab("foot-front", "case", "brown-black", 0.1, [[0.0, -0.16], [0.0, -0.2], [0.014, -0.2], [0.014, -0.16]], -0.09, 0.09),
    "foot-rear": slab("foot-rear", "case", "brown-black", 0.1, [[0.0, 0.199], [0.0, 0.159], [0.014, 0.159], [0.014, 0.199]], -0.09, 0.09),
    "floor": slab("floor", "case", "brown-black", 0.1, [[0.012, 0.213], [0.012, -0.2], [0.02, -0.2], [0.02, 0.213]], -0.09, 0.1),
    "far-wall": slab("far-wall", "case", "teal-flat", 0.4, [[0.014, 0.213], [0.014, -0.2], [0.44, -0.2], [0.44, 0.213]], 0.092, 0.1),
    "back-panel": slab("back-panel", "case", "teal-flat", 0.4, [[0.012, 0.225], [0.012, 0.213], [0.45, 0.213], [0.45, 0.225]], -0.1, 0.1),
    "top": slab("top", "case", "teal-flat", 0.4, [[0.44, 0.213], [0.44, -0.2], [0.45, -0.2], [0.45, 0.213]], -0.1, 0.1),
    "lift-off-cover": slab("lift-off-cover", "cover", "mustard-flat", 0.68, [[0.0, 0.0], [0.413, 0.0], [0.413, 0.428], [0.0, 0.428]], -0.1, -0.09),
    "front-bezel": slab("front-bezel", "case", "burnt-orange-flat", 0.5, [[0.012, -0.2], [0.012, -0.225], [0.45, -0.225], [0.45, -0.2]], -0.1, 0.1),
}
cut = [("foot-front", 1.01), ("foot-rear", 1.01), ("floor", 1.04), ("far-wall", 1.08), ("back-panel", 1.13), ("top", 1.17), ("lift-off-cover", 1.19), ("front-bezel", 1.2)]
pen.styled(CAT, SLUG, "retro", K, {
    "elevation": order(r, cut), "front": order(r, cut),
    "plan": order(r, [("foot-front", 1.01), ("foot-rear", 1.01), ("floor", 1.04), ("far-wall", 1.08), ("back-panel", 1.13), ("lift-off-cover", 1.19), ("front-bezel", 1.2), ("top", 1.3)]),
}, {
    "essence": both("A cut-out: a teal box with a mustard side and an orange front on two dark feet.", "Ein Scherenschnitt: ein petrolfarbener Kasten mit senfgelber Seite und oranger Front auf zwei dunklen Füßen."),
    "proportions": both("Mustard lift-off cover 0.413 by 0.428 m, orange bezel 25 mm deep over the full height, feet 40 mm long and 14 mm high.", "Senfgelber Abnehmdeckel 0,413 mal 0,428 m, orange Blende 25 mm tief über die ganze Höhe, Füße 40 mm lang und 14 mm hoch."),
    "simplified": both("The shell alone: eight shapes, four inks; the open service pose shows the teal far wall and nothing inside.", "Nur die Hülle: acht Formen, vier Farben; die offene Wartungspose zeigt die petrolfarbene Rückwand und nichts im Inneren."),
    "omitted": both("Louvres, inlet with its slits, optical drive, tray, button, port, power supply, mainboard, disk bays and the fan.", "Lamellen, Einlass mit seinen Schlitzen, Laufwerk, Lade, Knopf, Buchse, Netzteil, Hauptplatine, Laufwerksschächte und der Lüfter."),
})
print("tower-server 1:500 written")
