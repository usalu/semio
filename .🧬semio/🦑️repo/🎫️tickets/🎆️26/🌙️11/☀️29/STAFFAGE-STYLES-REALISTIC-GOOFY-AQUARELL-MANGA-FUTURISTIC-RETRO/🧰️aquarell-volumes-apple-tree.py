"""🌳 The aquarell apple tree in 3D, modelled by hand: seven wash clouds (one per foliage bone), each a cluster of soft pale sap-green lumps, with the deeper second wash and the cool glaze as lumps of their own low on the shadow side, ochre sun marks up on the light side, alizarin apples and a burnt-sienna trunk.

Usage: bun 🧰️aquarell-frames.ts 🗑️generated/aq-frames.json && python3 🧰️aquarell-volumes-apple-tree.py
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️aquarell-volumes-board.py"), encoding="utf-8").read())

F = frames_of("apple-tree")
BARK, YOUNG, SUN, SHADE, FRUIT = "apple-bark", "apple-bark-young", "apple-leaf-sun", "apple-leaf-shade", "apple-fruit"
LUMPS = {
    "fol-w1": [((-2.0, 3.3, -0.3), (1.42, 1.0, 1.5)), ((-1.9, 3.4, -1.75), (1.1, 0.85, 1.3)), ((-1.8, 3.35, 1.3), (1.15, 0.9, 1.15)), ((-2.6, 3.75, 0.4), (0.75, 0.62, 0.9)), ((-1.2, 3.0, -0.9), (0.75, 0.7, 0.9))],
    "fol-e1": [((2.0, 3.3, 0.3), (1.4, 1.0, 1.5)), ((1.9, 3.35, 1.85), (1.1, 0.85, 1.22)), ((1.8, 3.4, -1.35), (1.1, 0.9, 1.15)), ((2.65, 3.7, -0.3), (0.74, 0.65, 0.9)), ((1.25, 3.0, 0.9), (0.75, 0.7, 0.85))],
    "fol-core-low": [((0.0, 3.45, 0.0), (1.6, 0.78, 1.5)), ((-0.3, 3.3, -1.5), (1.1, 0.62, 0.78)), ((0.4, 3.4, 1.1), (1.0, 0.66, 0.7))],
    "fol-core-up": [((0.0, 4.55, 0.1), (1.4, 0.74, 1.5)), ((0.2, 4.7, 1.4), (0.9, 0.55, 0.66))],
    "fol-w2": [((-1.5, 4.8, 1.1), (1.2, 1.0, 1.4)), ((-1.3, 4.9, 2.2), (0.9, 0.75, 0.75)), ((-1.9, 5.25, 0.5), (0.8, 0.62, 0.9)), ((-1.0, 4.4, 0.0), (0.75, 0.6, 0.85))],
    "fol-e2": [((1.45, 5.0, -1.1), (1.25, 1.1, 1.4)), ((1.3, 4.9, -2.2), (0.9, 0.8, 0.78)), ((1.9, 5.5, -0.5), (0.8, 0.64, 0.9)), ((0.9, 4.5, 0.1), (0.72, 0.6, 0.8))],
    "fol-top": [((0.05, 5.65, -0.1), (1.55, 0.72, 1.6)), ((-0.5, 5.95, 0.5), (0.9, 0.43, 1.0)), ((0.8, 5.75, -0.9), (0.9, 0.5, 0.9))],
}
TILTS = {"fol-w1": [8, -5, 12, 20, 0], "fol-e1": [-8, 6, -10, -18, 0], "fol-core-low": [3, -4, 5], "fol-core-up": [-3, 6], "fol-w2": [10, -6, 15, 0], "fol-e2": [-10, 5, -14, 0], "fol-top": [2, 10, -8]}
DEEP = [("fol-w1", (-1.55, 2.95, -0.2), (1.05, 0.62, 1.35)), ("fol-w1", (-1.5, 3.05, -1.9), (0.8, 0.55, 1.0)), ("fol-e1", (2.5, 2.95, 0.4), (0.9, 0.62, 1.3)), ("fol-e1", (2.3, 3.0, 1.9), (0.75, 0.55, 1.0)), ("fol-e1", (2.2, 3.05, -1.4), (0.75, 0.55, 0.95)), ("fol-core-low", (0.5, 3.05, 0.1), (1.1, 0.42, 1.3)), ("fol-core-up", (0.75, 4.25, 0.4), (0.7, 0.4, 1.1)), ("fol-w2", (-1.1, 4.3, 1.3), (0.8, 0.5, 1.1)), ("fol-e2", (1.95, 4.5, -1.2), (0.75, 0.55, 1.15)), ("fol-top", (0.9, 5.35, -0.2), (0.85, 0.36, 1.25))]
COOL = [("fol-w1", (-1.3, 2.75, -0.4), (0.6, 0.36, 0.8)), ("fol-e1", (2.6, 2.75, 0.5), (0.55, 0.36, 0.8)), ("fol-core-low", (0.8, 2.9, 0.2), (0.6, 0.28, 0.8)), ("fol-e2", (2.15, 4.3, -1.3), (0.45, 0.33, 0.7))]
LIGHT = [("fol-top", (-0.85, 6.0, 0.5), (0.62, 0.34, 0.75)), ("fol-w2", (-2.0, 5.45, 0.8), (0.6, 0.42, 0.75)), ("fol-w1", (-2.75, 3.85, 0.3), (0.6, 0.5, 0.8)), ("fol-e2", (1.2, 5.75, -1.3), (0.6, 0.4, 0.7)), ("fol-e1", (1.5, 3.95, 0.6), (0.6, 0.4, 0.9))]
APPLES = [("fol-w1", 0, (-0.5, -0.3, -0.8)), ("fol-w1", 2, (-0.2, -0.4, 0.9)), ("fol-w1", 1, (0.3, -0.2, -0.9)), ("fol-e1", 0, (0.6, -0.5, -0.6)), ("fol-e1", 1, (0.2, -0.3, 0.9)), ("fol-e1", 2, (0.3, 0.2, -0.9)), ("fol-w2", 0, (-0.6, 0.1, 0.8)), ("fol-w2", 1, (0.3, -0.4, 0.85)), ("fol-e2", 0, (0.7, 0.2, -0.7)), ("fol-e2", 1, (-0.3, -0.3, -0.9)), ("fol-top", 0, (0.4, 0.5, 0.75)), ("fol-top", 2, (0.2, 0.3, -0.9)), ("fol-core-up", 0, (-0.3, -0.2, -0.93)), ("fol-core-low", 2, (-0.2, -0.5, 0.85))]

body = [
    soft("root-flare", "root-plate", BARK, "burnt-sienna-pale", [(0, 0, 0, 0.63, 0.57), (0.06, 0, 0, 0.55, 0.5), (0.18, 0.01, 0, 0.36, 0.34), (0.32, 0, 0, 0.27, 0.26), (0.45, 0, 0, 0.24, 0.23)], tone=0.55),
    blob("root-shade", "root-plate", BARK, "burnt-sienna", (0.13, -0.16, 0), (0.12, 0.33, 0.34), role="texture", tone=0.4),
    blob("root-cool", "root-plate", BARK, "shadow-blue", (0.07, -0.3, 0.05), (0.06, 0.27, 0.3), role="texture", tone=0.4),
    soft("trunk", "trunk", BARK, "burnt-sienna-pale", [(-0.05, 0, 0, 0.26, 0.25), (0.3, 0.015, -0.01, 0.235, 0.225), (0.7, -0.01, 0.01, 0.225, 0.22), (1.1, 0.01, 0, 0.235, 0.23), (1.3, 0, 0, 0.25, 0.24), (1.43, 0, 0, 0.2, 0.2)], tone=0.55),
    soft("trunk-shade", "trunk", BARK, "burnt-sienna", [(0, -0.09, 0, 0.02, 0.02), (0.1, -0.085, 0, 0.19, 0.185), (0.7, -0.085, 0.01, 0.16, 0.16), (1.2, -0.08, 0, 0.175, 0.17), (1.38, -0.07, 0, 0.05, 0.05)], role="texture", tone=0.4),
    stroke("bark-0", "trunk", BARK, "graphite", (0.3, 0.05, -0.226), (0.9, 0.03, -0.22), 0.012, 0.012, role="detail", tone=0.3, texture=True),
    stroke("bark-1", "trunk", BARK, "graphite", (0.5, -0.05, 0.222), (1.1, 0, 0.228), 0.012, 0.012, role="detail", tone=0.3, texture=True),
    soft("leader", "ld", BARK, "burnt-sienna-pale", [(-0.1, 0, 0, 0.2, 0.2), (0.4, 0.01, 0, 0.17, 0.165), (1.0, -0.01, 0.01, 0.14, 0.135), (1.71, 0, 0, 0.09, 0.09)], tone=0.55),
    soft("limb-w1", "sc-w1a", YOUNG, "burnt-sienna-pale", [(-0.05, 0, 0, 0.17, 0.17), (0.5, 0.02, -0.06, 0.14, 0.135), (1.2, -0.01, -0.15, 0.115, 0.11), (1.9, 0, -0.22, 0.07, 0.07)], tone=0.55),
    stroke("limb-w1-shade", "sc-w1a", YOUNG, "burnt-sienna", (0.15, 0.07, -0.02), (1.5, 0.045, -0.18), 0.125, 0.075, role="texture", tone=0.4),
    soft("limb-e1", "sc-e1a", YOUNG, "burnt-sienna-pale", [(-0.05, 0, 0, 0.17, 0.17), (0.5, -0.02, 0.06, 0.14, 0.135), (1.25, 0.01, 0.16, 0.115, 0.11), (2.0, 0, 0.24, 0.07, 0.07)], tone=0.55),
    stroke("limb-e1-shade", "sc-e1a", YOUNG, "burnt-sienna", (0.15, -0.07, 0.02), (1.55, -0.045, 0.19), 0.125, 0.075, role="texture", tone=0.4),
    soft("limb-w2", "sc-w2a", YOUNG, "burnt-sienna-pale", [(-0.1, 0, 0, 0.15, 0.15), (0.6, 0.015, 0.2, 0.125, 0.12), (1.4, -0.01, 0.5, 0.1, 0.1), (2.3, 0, 0.8, 0.06, 0.06)], tone=0.55),
    soft("limb-e2", "sc-e2a", YOUNG, "burnt-sienna-pale", [(-0.1, 0, 0, 0.15, 0.15), (0.6, -0.015, -0.2, 0.125, 0.12), (1.5, 0.01, -0.5, 0.1, 0.1), (2.4, 0, -0.8, 0.06, 0.06)], tone=0.55),
]
for bone, lumps in LUMPS.items():
    for k, (centre, radii) in enumerate(lumps):
        body.append(cloud(f"cloud-{bone[4:]}-{k}", F, bone, SUN, "sap-green-pale", centre, radii, tone=0.7, tilt=TILTS[bone][k]))
for k, (bone, centre, radii) in enumerate(DEEP):
    body.append(cloud(f"wash-{bone[4:]}-{k}", F, bone, SHADE, "sap-green", centre, radii, role="texture", tone=0.45))
for k, (bone, centre, radii) in enumerate(COOL):
    body.append(cloud(f"glaze-{bone[4:]}-{k}", F, bone, SHADE, "shadow-blue", centre, radii, role="texture", tone=0.4))
for k, (bone, centre, radii) in enumerate(LIGHT):
    body.append(cloud(f"sun-{bone[4:]}-{k}", F, bone, SUN, "yellow-ochre-pale", centre, radii, role="texture", tone=0.9))
for k, (bone, lump, direction) in enumerate(APPLES):
    centre, radii = LUMPS[bone][lump]
    body.append(cloud(f"apple-{k}", F, bone, FRUIT, "alizarin", rim(centre, radii, direction, 0.02), (0.065, 0.065, 0.065), role="detail", tone=0.4))
write("🌳️vegetation/apple-tree", body, {
    "essence": {"en": "The crown is seven wash clouds, one per foliage bone, each a cluster of soft pale sap-green lumps that scallop the outline from every side. The deeper sap-green second wash and the cool blue glaze are lumps of their own low on the shadow side (lower right), pale ochre sun marks sit high on the light side, alizarin apples dot the surface. Trunk, leader and four limbs are tapering burnt-sienna brush strokes with a darker wash down the shadow side.", "de": "Die Krone besteht aus sieben Lavierungswolken, eine je Laubknochen, jede ein Büschel weicher heller Saftgrün-Ballen, die den Umriss von allen Seiten buchten. Die tiefere zweite Saftgrün-Lavierung und die kühle blaue Lasur sind eigene Ballen unten auf der Schattenseite (rechts unten), helle Ocker-Sonnenflecken sitzen oben auf der Lichtseite, Alizarin-Äpfel sprenkeln die Oberfläche. Stamm, Leittrieb und vier Äste sind sich verjüngende Pinselstriche in gebrannter Siena mit dunklerer Lavierung auf der Schattenseite."},
    "proportions": {"en": "6.4 m high, crown 6.8 m by 6.2 m from 2.3 m up, trunk 0.48 m thick with a root flare of 1.25 m, as in the aquarell drawing.", "de": "6,4 m hoch, Krone 6,8 m mal 6,2 m ab 2,3 m Höhe, Stamm 0,48 m dick mit 1,25 m Wurzelanlauf, wie in der Aquarellzeichnung."},
    "simplified": {"en": "Leaves, twigs and spurs are 26 lumps in seven clouds; the brush marks of the drawing are 19 larger lumps in three steps; the scaffold is the leader and the four first limbs, the second-order limbs disappear in the clouds; a dozen apples stand for the crop.", "de": "Blätter, Zweige und Fruchtspiesse sind 26 Ballen in sieben Wolken; die Pinselflecken der Zeichnung sind 19 grössere Ballen in drei Stufen; das Gerüst sind der Leittrieb und die vier ersten Äste, die Äste zweiter Ordnung verschwinden in den Wolken; ein Dutzend Äpfel steht für den Behang."},
    "omitted": {"en": "Single leaves, twigs, spurs, second-order limbs, bark relief; the ground stroke of the drawing (paint on the paper).", "de": "Einzelne Blätter, Zweige, Fruchtspiesse, Äste zweiter Ordnung, Borkenrelief; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."},
})
