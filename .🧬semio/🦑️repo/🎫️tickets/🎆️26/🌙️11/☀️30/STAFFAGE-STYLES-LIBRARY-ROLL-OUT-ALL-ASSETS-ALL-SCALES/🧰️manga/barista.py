"""☕️ Manga barista at 1:50, 1:100, 1:200 and 1:500, drawn and modelled by hand: spot-black hair pulled into a spiky bun, large eyes, a black jersey with white rim lights, a white apron with a screentone shadow plane, screentone jeans, white sneakers, a white cup and a steel jug with black shadow planes."""
import os
import sys

exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())

SLUG = "barista"
SCALES = ["50", "100", "200", "500"]
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the barista: every vertex and every section typed in rest-pose metres or in the frame of its bone; nothing derived from the realistic shapes. Limbs, fingers, apron and vessels are lofts on their own bones, so the pour and every other pose and clip move the one figure in all three views.",
    "Von Hand für den Manga-Stil auf dem Rig der Barista gezeichnet und modelliert: jeder Punkt und jeder Schnitt in Metern der Ruhepose oder im System seines Knochens getippt; nichts aus den realistischen Formen abgeleitet. Gliedmaßen, Finger, Schürze und Gefäße sind Lofts auf eigenen Knochen, das Eingießen und jede andere Pose und jeder Clip bewegen die eine Figur in allen drei Ansichten.",
)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga barista: spot-black hair swept back into a spiky bun with a white zigzag highlight and a jagged fringe, large eyes under a heavy lash, a nose that is a point, a black jersey whose edges towards the upper-left light carry a white rim, a white apron with a 20 % screentone plane on the side away from the light, 50 % screentone jeans with a spot-black shadow plane, white sneakers on a black sole, a white cup and a steel jug each cut by one black shadow plane.",
            "Eine Manga-Barista: schwarzes, zu einem stacheligen Dutt zurückgenommenes Haar mit weißem Zickzack-Glanz und gezacktem Pony, große Augen unter schwerem Lid, eine Nase als Punkt, ein schwarzes Shirt, dessen dem Licht oben links zugewandte Kanten einen weißen Saum tragen, eine weiße Schürze mit 20-%-Rasterfläche auf der lichtabgewandten Seite, Jeans in 50-%-Rasterfolie mit schwarzer Schattenfläche, weiße Turnschuhe auf schwarzer Sohle, eine weiße Tasse und ein Stahlkännchen mit je einer schwarzen Schattenfläche.",
        ),
        "proportions": text(
            "Standing height, joints, limb lengths, apron length and the sizes of cup and jug are the measured ones; the head is drawn slightly larger with a pointed chin and eyes of about a fifth of the face height, the bun carries spikes of 2 cm.",
            "Standhöhe, Gelenke, Gliedmaßenlängen, Schürzenlänge und die Größen von Tasse und Kännchen sind die gemessenen; der Kopf ist etwas größer gezeichnet mit spitzem Kinn und Augen von etwa einem Fünftel der Gesichtshöhe, der Dutt trägt Stacheln von 2 cm.",
        ),
        "simplified": text(
            "Every limb segment is one boxy loft; each finger is two square lofts on its own bones so the hands close around the vessels; folds are single tapered strokes; the apron is a bib and two skirt halves that ride on the thighs.",
            "Jeder Gliedmaßenabschnitt ist ein kantiger Loft; jeder Finger besteht aus zwei quadratischen Lofts auf eigenen Knochen, sodass sich die Hände um die Gefäße schließen; Falten sind einzelne auslaufende Striche; die Schürze ist ein Latz und zwei Rockhälften, die auf den Oberschenkeln mitgehen.",
        ),
        "omitted": text("Finger nails and knuckles, laces and eyelets, seams, the apron stitching, the milk itself and the lower eyelid.", "Fingernägel und Knöchel, Schnürsenkel und Ösen, Nähte, die Steppung der Schürze, die Milch selbst und das Unterlid."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text(
            "The drawing as a body: a pointed face with inset black eyes, a spot-black hair cap with fringe and nape spikes and a bun of cones, a boxy black jersey with white rim bands on the corners towards the light, a white apron plate with a proud 20 % band, 50 % jeans with a black corner band down each leg, white sneakers on a black sole slab, fingers as square lofts that close around a white cup and a steel jug with black shadow planes.",
            "Die Zeichnung als Körper: spitzes Gesicht mit eingesetzten schwarzen Augen, schwarze Haarkappe mit Pony- und Nackenstacheln und einem Dutt aus Kegeln, kantiges schwarzes Shirt mit weißen Saumbändern an den lichtzugewandten Ecken, weiße Schürzenplatte mit vorstehendem 20-%-Band, Jeans in 50 % mit schwarzem Eckband an jedem Bein, weiße Turnschuhe auf schwarzer Sohlenplatte, Finger als quadratische Lofts, die sich um eine weiße Tasse und ein Stahlkännchen mit schwarzen Schattenflächen schließen.",
        ),
        "proportions": text("All measures as drawn; shadow and rim bands stand 2 to 6 mm proud of their limb.", "Alle Maße wie gezeichnet; Schatten- und Saumbänder stehen 2 bis 6 mm vor ihrem Glied."),
        "simplified": text("One loft per segment overlapping at the joints; the vessels are round lofts on five sections; hair spikes and folds are cones.", "Ein Loft je Segment, an den Gelenken überlappend; die Gefäße sind runde Lofts auf fünf Schnitten; Haarstacheln und Falten sind Kegel."),
        "omitted": text("Nails, laces, seams, the zigzag of the hair highlight (a ring instead) and the inside of the vessels.", "Nägel, Schnürsenkel, Nähte, das Zickzack des Haarglanzes (stattdessen ein Ring) und das Innere der Gefäße."),
    },
}

FINGERS = {"index": (0.037, 0.040), "middle": (0.040, 0.044), "ring": (0.038, 0.042), "little": (0.030, 0.035)}


def band(sections, a=0.6, k=0.38):
    return shade(sections, a, k)


def rim(sections):
    return shade(sections, -0.87, 0.11)


def vessels(k, zc, zj, shadows=True):
    k.mat("porcelain")
    k.limb("cup", "cup", "white", [(0, 0, 0, 0.024, 0.024), (0.006, 0, 0, 0.03, 0.03), (0.022, 0, 0, 0.039, 0.039), (0.045, 0, 0, 0.045, 0.045), (0.065, 0, 0, 0.0465, 0.0465)], e=2, z=zc, turn=False)
    k.limb("cup-handle", "cup", "white", [(0.018, 0.036, 0, 0.006, 0.006), (0.026, 0.056, 0, 0.006, 0.006), (0.04, 0.062, 0, 0.006, 0.006), (0.051, 0.05, 0, 0.006, 0.006), (0.05, 0.04, 0, 0.006, 0.006)], e=2, z=tuple(v - 0.05 for v in zc), turn=False, role="detail")
    k.mat("stainless-steel")
    k.limb("milk-jug", "milk-jug", "white", [(0, 0, 0, 0.041, 0.041), (0.01, 0, 0, 0.0445, 0.0445), (0.055, 0, 0, 0.042, 0.042), (0.09, 0, 0, 0.0365, 0.0365), (0.115, 0, 0, 0.037, 0.037)], e=2, z=zj, turn=False)
    k.limb("jug-spout", "milk-jug", "white", [(0.09, 0.03, 0, 0.012, 0.014), (0.108, 0.042, 0, 0.007, 0.009), (0.124, 0.052, 0, 0.003, 0.004)], e=2, z=tuple(v + 0.02 for v in zj), turn=False, role="detail")
    k.limb("jug-handle", "milk-jug", "black", [(0.026, -0.038, 0, 0.006, 0.006), (0.026, -0.064, 0, 0.006, 0.006), (0.036, -0.076, 0, 0.006, 0.006), (0.06, -0.079, 0, 0.006, 0.006), (0.084, -0.076, 0, 0.006, 0.006), (0.094, -0.064, 0, 0.006, 0.006), (0.094, -0.034, 0, 0.006, 0.006)], e=2, z=tuple(v - 0.05 for v in zj), turn=False, role="detail")
    if shadows:
        k.limb("cup-shade", "cup", "black", [(0.008, 0.019, 0.019, 0.01, 0.01), (0.045, 0.027, 0.027, 0.017, 0.017), (0.064, 0.028, 0.028, 0.018, 0.018)], e=8, z=(zc[0] + 0.03, zc[1] + 0.03, None), role="texture", material="porcelain")
        k.limb("jug-shade", "milk-jug", "black", [(0.004, 0, 0.028, 0.022, 0.015), (0.055, 0, 0.027, 0.021, 0.015), (0.112, 0, 0.023, 0.018, 0.014)], e=6, z=(zj[0] + 0.03, None, None), role="texture")
        k.limb("coffee", "cup", "tone-dark", [(0.058, 0, 0, 0.04, 0.04), (0.0655, 0, 0, 0.041, 0.041)], e=2, z=(None, None, zc[2] + 0.03), turn=False, role="texture", material="porcelain")
        k.cone("latte-art", "cup", "white", (0.066, -0.02, 0), (0.066, 0.024, 0), 0.012, 0.002, z=(None, None, zc[2] + 0.06), local=True, material="porcelain")


def fig50(k):
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.086 * s
        k.mat("denim")
        thigh = [(0, 0.93, z, 0.088, 0.078), (0.004, 0.72, z, 0.074, 0.068), (0.002, 0.49, z, 0.056, 0.054)]
        shank = [(0.002, 0.52, z, 0.056, 0.053), (-0.004, 0.33, z, 0.054, 0.049), (0, 0.085, z, 0.04, 0.038)]
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "tone-dark", "y", thigh, z=(ze if near else None, 1.0, 0.7), region="jeans")
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "tone-dark", "y", shank, z=(ze + 0.01 if near else None, 1.01, 0.69), region="jeans")
        if not near:
            k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "black", "y", thigh, z=(ze, None, None), region="jeans", d3=False)
            k.loft(f"shank-{sfx}", f"shank-{sfx}", "black", "y", shank, z=(ze + 0.01, None, None), region="jeans", d3=False)
        k.loft(f"thigh-shade-{sfx}", f"thigh-{sfx}", "black", "y", band(thigh), e=8, z=(ze + 0.1 if near else None, 1.1, None), role="texture")
        k.loft(f"shank-shade-{sfx}", f"shank-{sfx}", "black", "y", band(shank), e=8, z=(ze + 0.11 if near else None, 1.11, None), role="texture")
        k.cone(f"knee-fold-{sfx}", f"shank-{sfx}", "black", (-0.05, 0.512, z - 0.03 * s), (0.02, 0.488, z - 0.05 * s), 0.006, z=(ze + 0.15 if near else None, None, None), d3=False)
        k.cone(f"knee-fold-f-{sfx}", f"shank-{sfx}", "black", (0.056, 0.506, z - 0.048), (0.058, 0.486, z + 0.02), 0.006, z=(None, 1.15, None))
        k.cone(f"hem-fold-{sfx}", f"shank-{sfx}", "black", (-0.04, 0.14, z - 0.036 * s), (0.02, 0.118, z - 0.04 * s), 0.005, z=(ze + 0.15 if near else None, None, None), d3=False)
        k.mat("canvas-sneaker")
        k.loft(f"shoe-{sfx}", f"foot-{sfx}", "white", "x", [(-0.062, 0.048, z, 0.048, 0.034), (0.0, 0.056, z, 0.056, 0.043), (0.07, 0.044, z, 0.044, 0.046), (0.152, 0.03, z, 0.03, 0.046)], e=3, z=(ze + 0.2, 1.2, 0.5), region=f"sneaker-{sfx}")
        k.loft(f"toe-cap-{sfx}", f"toe-{sfx}", "white", "x", [(0.146, 0.03, z, 0.03, 0.046), (0.19, 0.026, z, 0.026, 0.042), (0.212, 0.018, z, 0.018, 0.028)], e=3, z=(ze + 0.21, 1.22, 0.51), region=f"sneaker-{sfx}")
        k.loft(f"sole-{sfx}", f"foot-{sfx}", "black", "x", [(-0.064, 0.009, z, 0.009, 0.036), (0.0, 0.009, z, 0.009, 0.045), (0.152, 0.009, z, 0.009, 0.048)], e=6, z=(ze + 0.25, 1.25, None), role="texture")
        k.loft(f"toe-sole-{sfx}", f"toe-{sfx}", "black", "x", [(0.146, 0.009, z, 0.009, 0.048), (0.214, 0.009, z, 0.009, 0.03)], e=6, z=(ze + 0.26, 1.26, None), role="texture")
        k.loft(f"shoe-shade-{sfx}", f"foot-{sfx}", "black", "x", [(-0.03, 0.07, z + 0.03, 0.03, 0.016), (0.07, 0.056, z + 0.032, 0.026, 0.016), (0.15, 0.04, z + 0.032, 0.016, 0.016)], e=8, z=(None, 1.23, None), role="texture")
        k.cone(f"shoe-stripe-{sfx}", f"foot-{sfx}", "black", (-0.02, 0.092, z - 0.044 * s), (0.06, 0.03, z - 0.047 * s), 0.007, 0.002, z=(ze + 0.3 if near else None, None, None), d3=False)
        k.cone(f"toe-line-{sfx}", f"toe-{sfx}", "black", (0.15, 0.056, z - 0.03 * s), (0.166, 0.022, z - 0.046 * s), 0.004, 0.002, z=(ze + 0.3 if near else None, None, None), d3=False)
        k.mat("waxed-canvas")
        skirt = [(0.094, 1.04, 0.075 * s, 0.016, 0.077), (0.092, 0.75, 0.077 * s, 0.016, 0.079), (0.086, 0.43, 0.08 * s, 0.016, 0.082)]
        k.loft(f"apron-skirt-{sfx}", f"thigh-{sfx}", "white", "y", skirt, e=8, z=(4.4, 4.4, 1.8), region="apron")
        z = 0.154 * s
        za = 6.0 if near else 0.5
        k.mat("cotton-jersey")
        upper = [(0, 1.446, z, 0.03, 0.028), (0, 1.41, z, 0.052, 0.05), (0, 1.3, z, 0.056, 0.056), (0, 1.075, z, 0.044, 0.044)]
        fore = [(0, 1.105, z, 0.045, 0.044), (0, 1.04, z, 0.047, 0.045), (0, 0.875, z, 0.035, 0.035)]
        k.loft(f"upper-arm-{sfx}", f"arm-{sfx}", "black", "y", upper, z=(za, 4.6, 1.4), region=f"sleeve-{sfx}")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", "black", "y", fore, z=(za + 0.01, 6.0, 1.2), region=f"sleeve-{sfx}")
        k.loft(f"upper-arm-rim-{sfx}", f"arm-{sfx}", "white", "y", rim(upper[1:]), e=8, z=(za + 0.1 if near else None, 4.7, None), role="texture")
        k.loft(f"forearm-rim-{sfx}", f"forearm-{sfx}", "white", "y", rim(fore), e=8, z=(za + 0.11 if near else None, 6.1, None), role="texture")
        k.loft(f"cuff-{sfx}", f"forearm-{sfx}", "white", "y", [(0, 0.89, z, 0.038, 0.038), (0, 0.852, z, 0.037, 0.037)], z=(za + 0.2, 6.15, 1.25))
        k.cone(f"elbow-fold-{sfx}", f"forearm-{sfx}", "white", (-0.03, 1.1, z - 0.046 * s), (0.036, 1.07, z - 0.047 * s), 0.006, z=(za + 0.15, None, None))
        k.cone(f"elbow-fold-f-{sfx}", f"forearm-{sfx}", "white", (0.046, 1.1, z - 0.04), (0.048, 1.07, z + 0.03), 0.006, z=(None, 6.12, None))
        k.mat("skin")
        zh = (za + 0.3, 6.2, 1.3)
        k.loft(f"palm-{sfx}", f"hand-{sfx}", "white", "y", [(0.002, 0.862, z - 0.004 * s, 0.03, 0.014), (0.005, 0.79, z - 0.004 * s, 0.041, 0.015), (0.004, 0.742, z - 0.004 * s, 0.037, 0.013)], e=4, z=zh, region=f"hand-{sfx}")
        for n, (name, (a, b)) in enumerate(FINGERS.items()):
            k.limb(f"{name}-a-{sfx}", f"{name}-proximal-{sfx}", "white", [(-0.006, 0, 0, 0.0088, 0.0088), (a, 0, 0, 0.0082, 0.0082)], e=4, z=tuple(v + 0.01 + n * 0.001 for v in zh), role="detail")
            k.limb(f"{name}-b-{sfx}", f"{name}-middle-{sfx}", "white", [(-0.003, 0, 0, 0.0082, 0.0082), (b * 0.6, 0, 0, 0.0076, 0.0076), (b, 0, 0, 0.005, 0.005)], e=4, z=tuple(v + 0.02 + n * 0.001 for v in zh), role="detail")
        k.limb(f"thumb-a-{sfx}", f"thumb-metacarpal-{sfx}", "white", [(-0.008, 0, 0, 0.012, 0.011), (0.036, 0, 0, 0.0105, 0.0095)], e=4, z=tuple(v + 0.03 for v in zh), role="detail")
        k.limb(f"thumb-b-{sfx}", f"thumb-proximal-{sfx}", "white", [(-0.003, 0, 0, 0.0105, 0.0095), (0.034, 0, 0, 0.009, 0.0085), (0.057, 0, 0, 0.005, 0.005)], e=4, z=tuple(v + 0.04 for v in zh), role="detail")

    k.mat("denim")
    k.loft("hips", "pelvis", "tone-dark", "y", [(-0.005, 0.87, 0, 0.098, 0.15), (-0.005, 0.985, 0, 0.1, 0.148)], e=4, z=(2.0, 0.9, None))
    k.mat("cotton-jersey")
    belly = [(-0.012, 0.955, 0, 0.106, 0.15), (-0.02, 1.19, 0, 0.1, 0.14)]
    chest = [(-0.02, 1.16, 0, 0.1, 0.14), (-0.02, 1.3, 0, 0.112, 0.152), (-0.022, 1.41, 0, 0.1, 0.15), (-0.018, 1.462, 0, 0.055, 0.075)]
    k.loft("belly", "lumbar", "black", "y", belly, e=4, z=(4.0, 4.0, 1.9), region="top")
    k.loft("chest", "torso", "black", "y", chest, e=4, z=(4.01, 4.01, 2.0), region="top")
    k.loft("belly-rim", "lumbar", "white", "y", rim(belly), e=8, z=(4.1, None, None), role="texture")
    k.loft("chest-rim", "torso", "white", "y", rim(chest[:3]), e=8, z=(4.11, None, None), role="texture")
    k.cone("waist-fold", "lumbar", "white", (-0.1, 1.15, -0.151), (-0.03, 1.09, -0.152), 0.006, z=(4.3, None, None))
    k.pl("shoulder-rim", "torso", K([(-0.1, 0.132), (-0.126, 0.07), (-0.13, -0.02)], 0.012, peak=0.4), "white", role="texture", z=2.1)
    k.mat("waxed-canvas")
    k.loft("apron-bib", "torso", "white", "y", [(0.094, 1.03, 0, 0.014, 0.128), (0.096, 1.2, 0, 0.014, 0.12), (0.098, 1.36, 0, 0.014, 0.095)], e=8, z=(4.5, 4.5, 1.85), region="apron")
    k.loft("apron-bib-shade", "torso", "tone-light", "y", [(0.1, 1.03, 0.09, 0.012, 0.038), (0.102, 1.2, 0.086, 0.012, 0.034), (0.104, 1.36, 0.068, 0.012, 0.027)], e=8, z=(None, 4.6, None), role="texture")
    k.loft("apron-skirt-shade", "thigh-l", "tone-light", "y", [(0.098, 1.04, 0.115, 0.014, 0.037), (0.096, 0.75, 0.118, 0.014, 0.038), (0.09, 0.43, 0.122, 0.014, 0.04)], e=8, z=(None, 4.45, None), role="texture")
    k.loft("apron-tie", "lumbar", "white", "y", [(-0.014, 1.036, 0, 0.111, 0.155), (-0.015, 1.06, 0, 0.11, 0.154)], e=4, z=(4.2, None, None))
    for sfx, s in (("l", 1), ("r", -1)):
        k.cone(f"apron-strap-{sfx}", "torso", "white", (0.1, 1.36, 0.08 * s), (-0.045, 1.472, 0.05 * s), 0.009, 0.007, z=(4.6 if s < 0 else None, 4.55, 2.2), role="detail")
        k.cone(f"apron-fold-{sfx}", f"thigh-{sfx}", "black", (0.11, 1.0, 0.1 * s), (0.106, 0.64, 0.088 * s), 0.006, z=(None, 4.7, None))
    k.cone("apron-fold-m", "thigh-r", "black", (0.104, 0.46, -0.02), (0.108, 0.72, -0.034), 0.005, z=(None, 4.7, None))
    k.fr("apron-pocket", "pelvis", P([(-0.062, 0.94), (-0.056, 0.83), (0.056, 0.83), (0.062, 0.94)], closed=False), "black", role="detail", z=4.8)
    k.fr("apron-mark", "torso", P([(0, 1.31), (0.014, 1.285), (0, 1.26), (-0.014, 1.285)]), "black", role="texture", z=4.8)
    k.ext("apron-pocket", "pelvis", "white", "front", [(0.83, -0.056), (0.83, 0.056), (0.94, 0.062), (0.94, -0.062)], 0.1, 0.114, role="detail")
    k.ext("apron-mark", "torso", "black", "front", [(1.26, 0), (1.285, 0.014), (1.31, 0), (1.285, -0.014)], 0.1, 0.1145, role="texture")
    k.el("apron-hem", "thigh-r", K([(0.068, 0.45), (0.09, 0.436), (0.106, 0.44)], 0.008, peak=0.5), "black", role="texture", z=4.8)

    k.mat("skin")
    k.loft("neck", "neck", "white", "y", [(-0.012, 1.44, 0, 0.042, 0.038), (0.012, 1.545, 0, 0.04, 0.036)], e=2.5, z=(3.8, 3.8, None), region="face-skin")
    k.el("chin-shadow", "neck", P([(-0.008, 1.512), (0.066, 1.49), (0.05, 1.466), (-0.002, 1.478)]), "black", role="texture", z=4.4)
    k.fr("chin-shadow", "neck", G([(-0.036, 1.512), (0, 1.487), (0.036, 1.512), (0.037, 1.47), (0, 1.458, "s"), (-0.024, 1.478)]), "black", role="texture", z=3.85)
    k.ball("chin-shadow", "neck", "black", (0.028, 1.494, 0), (0.034, 0.016, 0.035), role="texture")
    head(k)
    vessels(k, (0.9, 6.5, 1.5), (6.6, 6.5, 1.5))


def head(k):
    k.el("face", "head", G([(0.076, 1.489), (0.012, 1.512), (-0.012, 1.546), (-0.05, 1.6, "s"), (-0.045, 1.697, "s"), (0.02, 1.714, "s"), (0.088, 1.67, "s"), (0.102, 1.627), (0.105, 1.607), (0.123, 1.578), (0.106, 1.567), (0.109, 1.55), (0.101, 1.54), (0.105, 1.527), (0.098, 1.503, "s")]), "white", z=5, region="face-skin")
    k.el("mouth", "head", K([(0.082, 1.531), (0.094, 1.529), (0.103, 1.533)], 0.004, peak=0.7), "black", role="texture", z=5.2)
    k.el("lash", "head", K([(0.046, 1.612), (0.06, 1.606), (0.08, 1.617), (0.102, 1.603)], 0.012, peak=0.6), "black", role="texture", z=5.2)
    k.el("iris", "head", E(0.084, 1.588, 0.0125, 0.021), "black", role="texture", z=5.2)
    k.el("eye-glint", "head", E(0.081, 1.597, 0.005, 0.006), "white", role="texture", z=5.3)
    k.el("brow", "head", K([(0.058, 1.633), (0.082, 1.638), (0.102, 1.627)], 0.004, peak=0.4), "black", role="texture", z=5.2)
    k.el("hair", "head", P([(0.102, 1.65), (0.092, 1.626), (0.076, 1.656), (0.058, 1.622), (0.04, 1.65), (0.014, 1.562), (0.0, 1.612), (-0.02, 1.57), (-0.044, 1.552), (-0.05, 1.598), (-0.092, 1.572), (-0.084, 1.618), (-0.116, 1.622), (-0.094, 1.662), (-0.106, 1.702), (-0.07, 1.722), (-0.03, 1.736), (0.02, 1.73), (0.062, 1.718), (0.094, 1.694), (0.112, 1.676)]), "black", z=5.5, region="hair")
    k.el("hair-glint", "head", P([(-0.06, 1.69), (-0.034, 1.71), (-0.012, 1.694), (0.014, 1.714), (0.04, 1.698), (0.062, 1.706), (0.042, 1.686), (0.016, 1.7), (-0.012, 1.68), (-0.034, 1.696)]), "white", role="texture", z=5.6)
    k.el("ear", "head", G([(-0.014, 1.611), (0.002, 1.621, "s"), (0.011, 1.601, "s"), (0.001, 1.576), (-0.012, 1.585)]), "white", role="detail", z=5.7)
    k.el("bun", "hair-bun", P([(-0.062, 1.69), (-0.07, 1.724), (-0.088, 1.714), (-0.1, 1.742), (-0.112, 1.716), (-0.136, 1.722), (-0.126, 1.698), (-0.138, 1.68), (-0.124, 1.666), (-0.134, 1.642), (-0.11, 1.652), (-0.098, 1.636), (-0.082, 1.656)]), "black", z=5.45, region="hair")
    k.el("bun-glint", "hair-bun", K([(-0.118, 1.704), (-0.1, 1.714), (-0.082, 1.704)], 0.008, peak=0.5), "white", role="texture", z=5.6)

    k.fr("face", "head", G([(0, 1.487), (0.05, 1.517), (0.078, 1.574, "s"), (0.084, 1.639, "s"), (0.06, 1.699, "s"), (0, 1.714, "s"), (-0.06, 1.699, "s"), (-0.084, 1.639, "s"), (-0.078, 1.574, "s"), (-0.05, 1.517)]), "white", z=5, region="face-skin")
    k.fr("nose", "head", P([(0.0, 1.559), (0.008, 1.543), (-0.001, 1.546)]), "black", role="texture", z=5.2)
    k.fr("mouth", "head", K([(-0.016, 1.522), (0, 1.518), (0.016, 1.523)], 0.004, peak=0.5), "black", role="texture", z=5.2)
    for sfx, s in (("l", 1), ("r", -1)):
        k.fr(f"ear-{sfx}", "head", G([(s * 0.08, 1.609), (s * 0.096, 1.615, "s"), (s * 0.1, 1.589, "s"), (s * 0.084, 1.565)]), "white", role="detail", z=4.95)
        k.fr(f"lash-{sfx}", "head", K([(s * 0.074, 1.606), (s * 0.064, 1.598), (s * 0.04, 1.614), (s * 0.014, 1.597)], 0.012, peak=0.55), "black", role="texture", z=5.2)
        k.fr(f"iris-{sfx}", "head", E(s * 0.04, 1.585, 0.0155, 0.022), "black", role="texture", z=5.2)
        k.fr(f"eye-glint-{sfx}", "head", E(s * 0.04 - 0.005, 1.594, 0.006, 0.007), "white", role="texture", z=5.3)
        k.fr(f"brow-{sfx}", "head", K([(s * 0.07, 1.629), (s * 0.042, 1.637), (s * 0.016, 1.629)], 0.004, peak=0.5), "black", role="texture", z=5.2)
    k.fr("bun", "hair-bun", P([(0, 1.74), (0.016, 1.718), (0.04, 1.726), (0.036, 1.7), (0.054, 1.684), (0.036, 1.668), (0.04, 1.646), (0.016, 1.652), (0, 1.634), (-0.016, 1.652), (-0.04, 1.646), (-0.036, 1.668), (-0.054, 1.684), (-0.036, 1.7), (-0.04, 1.726), (-0.016, 1.718)]), "black", z=5.4, region="hair")
    k.fr("hair", "head", P([(-0.088, 1.562), (-0.08, 1.612), (-0.1, 1.642), (-0.09, 1.688), (-0.06, 1.722), (-0.02, 1.736), (0.02, 1.736), (0.06, 1.722), (0.09, 1.688), (0.1, 1.642), (0.08, 1.612), (0.088, 1.562), (0.07, 1.622), (0.058, 1.656), (0.044, 1.63), (0.03, 1.662), (0.012, 1.624), (-0.004, 1.664), (-0.026, 1.63), (-0.04, 1.662), (-0.06, 1.628), (-0.07, 1.654)]), "black", z=5.5, region="hair")
    k.fr("hair-glint", "head", P([(-0.07, 1.684), (-0.046, 1.702), (-0.02, 1.686), (0.005, 1.706), (0.03, 1.686), (0.054, 1.702), (0.07, 1.688), (0.054, 1.684), (0.03, 1.67), (0.005, 1.69), (-0.02, 1.67), (-0.046, 1.686)]), "white", role="texture", z=5.6)

    k.pl("face", "head", G([(0.04, -0.076), (0.094, -0.05, "s"), (0.106, -0.014), (0.123, 0), (0.106, 0.014), (0.094, 0.05, "s"), (0.04, 0.076)]), "white", z=3, region="face-skin")
    k.pl("hair", "head", P([(0.086, 0.0), (0.066, 0.022), (0.092, 0.044), (0.06, 0.054), (0.068, 0.084), (0.036, 0.078), (0.02, 0.096), (-0.02, 0.09), (-0.052, 0.072), (-0.074, 0.04), (-0.082, 0.0), (-0.074, -0.04), (-0.052, -0.072), (-0.02, -0.09), (0.02, -0.096), (0.036, -0.078), (0.068, -0.084), (0.06, -0.054), (0.092, -0.044), (0.066, -0.022)]), "black", z=3.5, region="hair")
    k.pl("hair-glint", "head", P([(-0.02, 0.06), (-0.006, 0.04), (-0.022, 0.02), (-0.006, 0.0), (-0.022, -0.02), (-0.006, -0.04), (-0.02, -0.06), (-0.03, -0.04), (-0.016, -0.02), (-0.032, 0.0), (-0.016, 0.02), (-0.03, 0.04)]), "white", role="texture", z=3.6)
    k.pl("hair-rim", "head", K([(0.03, 0.082), (-0.03, 0.076), (-0.068, 0.036), (-0.074, 0.0)], 0.007, peak=0.5), "white", role="texture", z=3.6)
    k.pl("bun", "hair-bun", P([(-0.058, 0.0), (-0.066, 0.02), (-0.064, 0.044), (-0.086, 0.034), (-0.1, 0.052), (-0.112, 0.032), (-0.134, 0.036), (-0.126, 0.014), (-0.138, 0.0), (-0.126, -0.014), (-0.134, -0.036), (-0.112, -0.032), (-0.1, -0.052), (-0.086, -0.034), (-0.064, -0.044), (-0.066, -0.02)]), "black", z=3.7, region="hair")

    k.mat("skin")
    k.loft("face", "head", "white", "y", [(0.07, 1.491, 0, 0.02, 0.015), (0.05, 1.517, 0, 0.05, 0.05), (0.012, 1.574, 0, 0.092, 0.078), (0.004, 1.639, 0, 0.09, 0.084), (-0.004, 1.699, 0, 0.06, 0.06), (-0.008, 1.714, 0, 0.02, 0.02)], e=2.3, z=None)
    k.cap("nose", "head", "white", (0.096, 1.582, 0), (0.123, 1.578, 0), 0.011, 0, role="detail")
    k.ball("mouth", "head", "black", (0.094, 1.522, 0), (0.007, 0.003, 0.016), role="texture")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"ear-{sfx}", "head", "white", (-0.002, 1.598, 0.086 * s), (0.014, 0.024, 0.01), role="detail")
        k.ball(f"iris-{sfx}", "head", "black", (0.091, 1.586, 0.04 * s), (0.008, 0.022, 0.0155), rot=[("y", -22 * s)], role="detail")
        k.ball(f"eye-glint-{sfx}", "head", "white", (0.0975, 1.595, 0.04 * s - 0.005), (0.004, 0.007, 0.006), role="texture")
        k.ball(f"lash-{sfx}", "head", "black", (0.091, 1.609, 0.042 * s), (0.011, 0.006, 0.03), rot=[("y", -22 * s)], role="texture")
        k.cap(f"brow-{sfx}", "head", "black", (0.098, 1.634, 0.016 * s), (0.084, 1.63, 0.07 * s), 0.003, 0.001, role="texture")
    k.mat("hair")
    k.ball("hair", "head", "black", (-0.008, 1.66, 0), (0.094, 0.072, 0.092))
    k.ball("hair-nape", "head", "black", (-0.04, 1.6, 0), (0.056, 0.05, 0.076))
    k.ball("hair-glint", "head", "white", (-0.012, 1.662, 0), (0.012, 0.0745, 0.082), role="texture")
    for i, (base, tip, r) in enumerate([
        ((0.066, 1.69, 0.05), (0.094, 1.626, 0.07), 0.024), ((0.074, 1.694, 0.012), (0.1, 1.652, 0.022), 0.024), ((0.074, 1.694, -0.02), (0.096, 1.628, -0.026), 0.024), ((0.066, 1.69, -0.056), (0.1, 1.652, -0.066), 0.022),
        ((0.02, 1.65, 0.082), (0.016, 1.562, 0.088), 0.02), ((0.02, 1.65, -0.082), (0.016, 1.562, -0.088), 0.02),
        ((-0.05, 1.63, 0.05), (-0.046, 1.552, 0.056), 0.024), ((-0.05, 1.63, -0.05), (-0.046, 1.552, -0.056), 0.024), ((-0.07, 1.63, 0.0), (-0.094, 1.572, 0.0), 0.026), ((-0.076, 1.652, 0.03), (-0.116, 1.622, 0.04), 0.022), ((-0.076, 1.652, -0.03), (-0.116, 1.622, -0.04), 0.022),
    ]):
        k.cap(f"hair-spike-{i + 1}", "head", "black", base, tip, r, 0)
    k.ball("bun", "hair-bun", "black", (-0.098, 1.684, 0), (0.034, 0.034, 0.036))
    for i, tip in enumerate([(-0.07, 1.724, 0), (-0.1, 1.742, 0.008), (-0.136, 1.722, -0.006), (-0.136, 1.68, 0.004), (-0.134, 1.642, 0), (-0.098, 1.636, -0.01), (-0.1, 1.69, 0.054), (-0.1, 1.69, -0.054), (-0.118, 1.712, 0.036), (-0.118, 1.66, -0.036)]):
        k.cap(f"bun-spike-{i + 1}", "hair-bun", "black", tuple(c + (t - c) * 0.35 for c, t in zip((-0.098, 1.684, 0), tip)), tip, 0.016, 0)


def fig100(k):
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.086 * s
        k.mat("denim")
        thigh = [(0, 0.93, z, 0.088, 0.078), (0.002, 0.49, z, 0.057, 0.055)]
        shank = [(0.002, 0.52, z, 0.057, 0.054), (0, 0.085, z, 0.042, 0.04)]
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "tone-dark" if near else "black", "y", thigh, z=(ze, None, None), region="jeans", d3=False)
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "tone-dark" if near else "black", "y", shank, z=(ze + 0.01, None, None), region="jeans", d3=False)
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "tone-dark", "y", thigh, z=(None, 1.0, 0.7), region="jeans")
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "tone-dark", "y", shank, z=(None, 1.01, 0.69), region="jeans")
        k.loft(f"thigh-shade-{sfx}", f"thigh-{sfx}", "black", "y", shade(thigh, 0.58, 0.4), e=8, z=(ze + 0.1 if near else None, 1.1, None), role="texture")
        k.loft(f"shank-shade-{sfx}", f"shank-{sfx}", "black", "y", shade(shank, 0.58, 0.4), e=8, z=(ze + 0.11 if near else None, 1.11, None), role="texture")
        k.mat("canvas-sneaker")
        k.loft(f"shoe-{sfx}", f"foot-{sfx}", "white", "x", [(-0.062, 0.05, z, 0.05, 0.036), (0.0, 0.056, z, 0.056, 0.044), (0.152, 0.03, z, 0.03, 0.046)], e=3, z=(ze + 0.2, 1.2, 0.5), region=f"sneaker-{sfx}")
        k.loft(f"toe-cap-{sfx}", f"toe-{sfx}", "white", "x", [(0.146, 0.03, z, 0.03, 0.046), (0.212, 0.02, z, 0.02, 0.03)], e=3, z=(ze + 0.21, 1.22, 0.51), region=f"sneaker-{sfx}")
        k.loft(f"sole-{sfx}", f"foot-{sfx}", "black", "x", [(-0.064, 0.011, z, 0.011, 0.038), (0.152, 0.011, z, 0.011, 0.048)], e=6, z=(ze + 0.25, 1.25, None), role="texture")
        k.mat("waxed-canvas")
        k.loft(f"apron-skirt-{sfx}", f"thigh-{sfx}", "white", "y", [(0.094, 1.04, 0.075 * s, 0.018, 0.077), (0.086, 0.43, 0.08 * s, 0.018, 0.082)], e=8, z=(4.4, 4.4, 1.8), region="apron")
        z = 0.154 * s
        za = 6.0 if near else 0.5
        k.mat("cotton-jersey")
        upper = [(0, 1.446, z, 0.03, 0.028), (0, 1.4, z, 0.054, 0.052), (0, 1.075, z, 0.045, 0.045)]
        fore = [(0, 1.105, z, 0.046, 0.045), (0, 0.875, z, 0.036, 0.036)]
        k.loft(f"upper-arm-{sfx}", f"arm-{sfx}", "black", "y", upper, z=(za, 4.6, 1.4), region=f"sleeve-{sfx}")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", "black", "y", fore, z=(za + 0.01, 6.0, 1.2), region=f"sleeve-{sfx}")
        k.loft(f"upper-arm-rim-{sfx}", f"arm-{sfx}", "white", "y", shade(upper[1:], -0.84, 0.14), e=8, z=(za + 0.1 if near else None, 4.7, None), role="texture")
        k.loft(f"cuff-{sfx}", f"forearm-{sfx}", "white", "y", [(0, 0.895, z, 0.04, 0.04), (0, 0.852, z, 0.038, 0.038)], z=(za + 0.2, 6.15, 1.25))
        k.mat("skin")
        zh = (za + 0.3, 6.2, 1.3)
        k.loft(f"palm-{sfx}", f"hand-{sfx}", "white", "y", [(0.002, 0.862, z - 0.004 * s, 0.03, 0.015), (0.005, 0.79, z - 0.004 * s, 0.042, 0.016), (0.002, 0.716, z - 0.004 * s, 0.04, 0.014)], e=4, z=zh, region=f"hand-{sfx}")
        for n, (name, (a, b)) in enumerate(FINGERS.items()):
            k.limb(f"{name}-{sfx}", f"{name}-middle-{sfx}", "white", [(-0.006, 0, 0, 0.0095, 0.0095), (b, 0, 0, 0.0075, 0.0075)], e=4, z=tuple(v + 0.02 + n * 0.001 for v in zh), role="detail")
        k.limb(f"thumb-{sfx}", f"thumb-proximal-{sfx}", "white", [(-0.03, 0, 0, 0.012, 0.011), (0.057, 0, 0, 0.0075, 0.0075)], e=4, z=tuple(v + 0.04 for v in zh), role="detail")
    k.cone("elbow-fold-r", "forearm-r", "white", (-0.03, 1.1, -0.2), (0.036, 1.068, -0.201), 0.01, z=(6.15, None, None))
    k.cone("knee-fold-r", "shank-r", "black", (-0.05, 0.514, -0.136), (0.02, 0.486, -0.137), 0.01, z=(3.15, None, None))
    k.mat("denim")
    k.loft("hips", "pelvis", "tone-dark", "y", [(-0.005, 0.87, 0, 0.098, 0.15), (-0.005, 0.985, 0, 0.1, 0.148)], e=4, z=(2.0, 0.9, None))
    k.mat("cotton-jersey")
    belly = [(-0.012, 0.955, 0, 0.106, 0.15), (-0.02, 1.19, 0, 0.1, 0.14)]
    chest = [(-0.02, 1.16, 0, 0.1, 0.14), (-0.02, 1.3, 0, 0.112, 0.152), (-0.022, 1.41, 0, 0.1, 0.15), (-0.018, 1.462, 0, 0.055, 0.075)]
    k.loft("belly", "lumbar", "black", "y", belly, e=4, z=(4.0, 4.0, 1.9), region="top")
    k.loft("chest", "torso", "black", "y", chest, e=4, z=(4.01, 4.01, 2.0), region="top")
    k.loft("chest-rim", "torso", "white", "y", shade(chest[:3], -0.84, 0.14), e=8, z=(4.11, None, None), role="texture")
    k.pl("shoulder-rim", "torso", K([(-0.1, 0.132), (-0.126, 0.07), (-0.13, -0.02)], 0.02, peak=0.4), "white", role="texture", z=2.1)
    k.mat("waxed-canvas")
    k.loft("apron-bib", "torso", "white", "y", [(0.094, 1.03, 0, 0.016, 0.128), (0.098, 1.36, 0, 0.016, 0.095)], e=8, z=(4.5, 4.5, 1.85), region="apron")
    k.loft("apron-bib-shade", "torso", "tone-light", "y", [(0.102, 1.03, 0.088, 0.014, 0.04), (0.106, 1.36, 0.066, 0.014, 0.029)], e=8, z=(None, 4.6, None), role="texture")
    k.loft("apron-skirt-shade", "thigh-l", "tone-light", "y", [(0.1, 1.04, 0.113, 0.016, 0.039), (0.092, 0.43, 0.12, 0.016, 0.042)], e=8, z=(None, 4.45, None), role="texture")
    for sfx, s in (("l", 1), ("r", -1)):
        k.cone(f"apron-strap-{sfx}", "torso", "white", (0.1, 1.36, 0.08 * s), (-0.045, 1.472, 0.05 * s), 0.011, 0.01, z=(4.6 if s < 0 else None, 4.55, 2.2), role="detail")
    k.cone("apron-fold", "thigh-r", "black", (0.112, 1.0, -0.1), (0.106, 0.6, -0.088), 0.01, z=(None, 4.7, None))
    k.mat("skin")
    k.loft("neck", "neck", "white", "y", [(-0.012, 1.44, 0, 0.042, 0.038), (0.012, 1.545, 0, 0.04, 0.036)], e=2.5, z=(3.8, 3.8, None), region="face-skin")

    k.el("face", "head", P([(0.076, 1.489), (0.012, 1.512), (-0.012, 1.546), (-0.05, 1.6), (-0.045, 1.7), (0.02, 1.714), (0.088, 1.67), (0.105, 1.607), (0.123, 1.578), (0.106, 1.566), (0.104, 1.526)]), "white", z=5, region="face-skin")
    k.el("eye", "head", P([(0.05, 1.612), (0.08, 1.62), (0.102, 1.604), (0.094, 1.57), (0.076, 1.572)]), "black", role="texture", z=5.2)
    k.el("eye-glint", "head", E(0.081, 1.598, 0.006, 0.007), "white", role="texture", z=5.3)
    k.el("hair", "head", P([(0.104, 1.648), (0.082, 1.624), (0.058, 1.654), (0.036, 1.62), (0.012, 1.56), (-0.012, 1.612), (-0.046, 1.55), (-0.062, 1.6), (-0.112, 1.612), (-0.094, 1.662), (-0.106, 1.702), (-0.05, 1.732), (0.02, 1.73), (0.08, 1.706), (0.112, 1.676)]), "black", z=5.5, region="hair")
    k.el("hair-glint", "head", P([(-0.05, 1.692), (-0.02, 1.714), (0.012, 1.694), (0.046, 1.712), (0.05, 1.694), (0.014, 1.68), (-0.02, 1.698)]), "white", role="texture", z=5.6)
    k.el("bun", "hair-bun", P([(-0.062, 1.69), (-0.074, 1.728), (-0.096, 1.712), (-0.132, 1.724), (-0.124, 1.694), (-0.138, 1.668), (-0.112, 1.656), (-0.098, 1.634), (-0.08, 1.656)]), "black", z=5.45, region="hair")
    k.fr("face", "head", P([(0, 1.487), (0.05, 1.517), (0.08, 1.574), (0.084, 1.64), (0.06, 1.7), (-0.06, 1.7), (-0.084, 1.64), (-0.08, 1.574), (-0.05, 1.517)]), "white", z=5, region="face-skin")
    k.fr("nose", "head", P([(0.0, 1.562), (0.01, 1.541), (-0.002, 1.545)]), "black", role="texture", z=5.2)
    for sfx, s in (("l", 1), ("r", -1)):
        k.fr(f"eye-{sfx}", "head", P([(s * 0.072, 1.604), (s * 0.04, 1.618), (s * 0.014, 1.6), (s * 0.026, 1.566), (s * 0.054, 1.566)]), "black", role="texture", z=5.2)
        k.fr(f"eye-glint-{sfx}", "head", E(s * 0.04 - 0.006, 1.596, 0.007, 0.008), "white", role="texture", z=5.3)
    k.fr("bun", "hair-bun", P([(0, 1.74), (0.02, 1.716), (0.044, 1.722), (0.04, 1.694), (0.054, 1.672), (0.03, 1.656), (0, 1.636), (-0.03, 1.656), (-0.054, 1.672), (-0.04, 1.694), (-0.044, 1.722), (-0.02, 1.716)]), "black", z=5.4, region="hair")
    k.fr("hair", "head", P([(-0.088, 1.562), (-0.08, 1.612), (-0.1, 1.642), (-0.09, 1.688), (-0.06, 1.722), (0, 1.737), (0.06, 1.722), (0.09, 1.688), (0.1, 1.642), (0.08, 1.612), (0.088, 1.562), (0.066, 1.63), (0.046, 1.664), (0.024, 1.628), (0, 1.668), (-0.024, 1.628), (-0.046, 1.664), (-0.066, 1.63)]), "black", z=5.5, region="hair")
    k.fr("hair-glint", "head", P([(-0.06, 1.69), (-0.03, 1.708), (0, 1.69), (0.03, 1.708), (0.06, 1.69), (0.03, 1.69), (0, 1.672), (-0.03, 1.69)]), "white", role="texture", z=5.6)
    k.pl("face", "head", P([(0.04, -0.076), (0.094, -0.05), (0.106, -0.014), (0.123, 0), (0.106, 0.014), (0.094, 0.05), (0.04, 0.076)]), "white", z=3, region="face-skin")
    k.pl("hair", "head", P([(0.086, 0.0), (0.06, 0.03), (0.09, 0.05), (0.052, 0.084), (0.0, 0.096), (-0.052, 0.072), (-0.082, 0.0), (-0.052, -0.072), (0.0, -0.096), (0.052, -0.084), (0.09, -0.05), (0.06, -0.03)]), "black", z=3.5, region="hair")
    k.pl("hair-rim", "head", K([(0.03, 0.08), (-0.03, 0.074), (-0.068, 0.036), (-0.074, 0.0)], 0.012, peak=0.5), "white", role="texture", z=3.6)
    k.pl("bun", "hair-bun", P([(-0.058, 0.0), (-0.064, 0.044), (-0.09, 0.034), (-0.112, 0.05), (-0.122, 0.02), (-0.138, 0.0), (-0.122, -0.02), (-0.112, -0.05), (-0.09, -0.034), (-0.064, -0.044)]), "black", z=3.7, region="hair")
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(0.07, 1.491, 0, 0.02, 0.015), (0.03, 1.545, 0, 0.076, 0.07), (0.004, 1.639, 0, 0.09, 0.084), (-0.006, 1.712, 0, 0.03, 0.03)], e=2.3, z=None)
    k.cap("nose", "head", "white", (0.094, 1.584, 0), (0.123, 1.578, 0), 0.015, 0, role="detail")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"eye-{sfx}", "head", "black", (0.09, 1.592, 0.042 * s), (0.009, 0.026, 0.029), rot=[("y", -22 * s)], role="detail")
        k.ball(f"eye-glint-{sfx}", "head", "white", (0.0975, 1.597, 0.04 * s - 0.006), (0.005, 0.008, 0.008), role="texture")
    k.mat("hair")
    k.ball("hair", "head", "black", (-0.008, 1.66, 0), (0.094, 0.072, 0.092))
    k.ball("hair-nape", "head", "black", (-0.04, 1.6, 0), (0.056, 0.05, 0.076))
    k.ball("hair-glint", "head", "white", (-0.012, 1.662, 0), (0.016, 0.0745, 0.082), role="texture")
    for i, (base, tip, r) in enumerate([((0.066, 1.69, 0.04), (0.092, 1.628, 0.056), 0.03), ((0.07, 1.692, -0.03), (0.096, 1.63, -0.04), 0.03), ((0.02, 1.65, 0.08), (0.014, 1.56, 0.088), 0.024), ((0.02, 1.65, -0.08), (0.014, 1.56, -0.088), 0.024), ((-0.06, 1.63, 0.03), (-0.05, 1.55, 0.04), 0.03), ((-0.06, 1.63, -0.03), (-0.05, 1.55, -0.04), 0.03), ((-0.074, 1.65, 0.0), (-0.114, 1.612, 0.0), 0.028)]):
        k.cap(f"hair-spike-{i + 1}", "head", "black", base, tip, r, 0)
    k.ball("bun", "hair-bun", "black", (-0.098, 1.684, 0), (0.034, 0.034, 0.036))
    for i, tip in enumerate([(-0.074, 1.728, 0), (-0.132, 1.724, 0), (-0.136, 1.668, 0), (-0.098, 1.634, 0), (-0.1, 1.69, 0.054), (-0.1, 1.69, -0.054)]):
        k.cap(f"bun-spike-{i + 1}", "hair-bun", "black", tuple(c + (t - c) * 0.3 for c, t in zip((-0.098, 1.684, 0), tip)), tip, 0.02, 0)

    zc, zj = (0.9, 6.5, 1.5), (6.6, 6.5, 1.5)
    k.mat("porcelain")
    k.limb("cup", "cup", "white", [(0, 0, 0, 0.026, 0.026), (0.022, 0, 0, 0.04, 0.04), (0.065, 0, 0, 0.0465, 0.0465)], e=2, z=zc, turn=False)
    k.limb("cup-shade", "cup", "black", [(0.006, 0.02, 0.02, 0.011, 0.011), (0.064, 0.028, 0.028, 0.018, 0.018)], e=8, z=(0.93, 6.53, None), role="texture")
    k.mat("stainless-steel")
    k.limb("milk-jug", "milk-jug", "white", [(0, 0, 0, 0.043, 0.043), (0.055, 0, 0, 0.042, 0.042), (0.09, 0, 0, 0.0365, 0.0365), (0.115, 0, 0, 0.037, 0.037)], e=2, z=zj, turn=False)
    k.limb("jug-spout", "milk-jug", "white", [(0.09, 0.03, 0, 0.013, 0.015), (0.124, 0.052, 0, 0.005, 0.006)], e=2, z=(6.62, 6.52, 1.52), turn=False, role="detail")
    k.limb("jug-handle", "milk-jug", "black", [(0.026, -0.036, 0, 0.008, 0.008), (0.03, -0.07, 0, 0.008, 0.008), (0.06, -0.08, 0, 0.008, 0.008), (0.09, -0.07, 0, 0.008, 0.008), (0.094, -0.034, 0, 0.008, 0.008)], e=2, z=(6.55, 6.45, 1.45), turn=False, role="detail")
    k.limb("jug-shade", "milk-jug", "black", [(0.004, 0, 0.027, 0.022, 0.017), (0.112, 0, 0.022, 0.018, 0.016)], e=6, z=(6.63, None, None), role="texture")


def fig200(k):
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.086 * s
        k.mat("denim")
        thigh = [(0, 0.95, z, 0.09, 0.08), (0.002, 0.49, z, 0.058, 0.056)]
        shank = [(0.002, 0.52, z, 0.058, 0.055), (0, 0.08, z, 0.044, 0.042)]
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "tone-dark" if near else "black", "y", thigh, z=(ze, None, None), region="jeans", d3=False)
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "tone-dark" if near else "black", "y", shank, z=(ze + 0.01, None, None), region="jeans", d3=False)
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "tone-dark", "y", thigh, z=(None, 1.0, 0.7), region="jeans")
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "tone-dark", "y", shank, z=(None, 1.01, 0.69), region="jeans")
        k.mat("canvas-sneaker")
        k.loft(f"shoe-{sfx}", f"foot-{sfx}", "white", "x", [(-0.064, 0.05, z, 0.05, 0.04), (0.02, 0.055, z, 0.055, 0.046), (0.214, 0.022, z, 0.022, 0.036)], e=3, z=(ze + 0.2, 1.2, 0.5), role="detail")
        k.mat("waxed-canvas")
        k.loft(f"apron-skirt-{sfx}", f"thigh-{sfx}", "white", "y", [(0.094, 1.04, 0.075 * s, 0.02, 0.077), (0.086, 0.43, 0.08 * s, 0.02, 0.082)], e=8, z=(4.4, 4.4, 1.8), region="apron")
        z = 0.154 * s
        za = 6.0 if near else 0.5
        k.mat("cotton-jersey")
        upper = [(0, 1.44, z, 0.036, 0.034), (0, 1.39, z, 0.056, 0.05), (0, 1.075, z, 0.046, 0.043)]
        k.loft(f"upper-arm-{sfx}", f"arm-{sfx}", "black", "y", upper, z=(za, 4.6, 1.4), region=f"sleeve-{sfx}")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", "black", "y", [(0, 1.105, z, 0.047, 0.043), (0, 0.88, z, 0.038, 0.038)], z=(za + 0.01, 6.0, 1.2), region=f"sleeve-{sfx}")
        k.mat("skin")
        k.loft(f"hand-{sfx}", f"hand-{sfx}", "white", "y", [(0.002, 0.9, z - 0.004 * s, 0.036, 0.03), (0.005, 0.79, z - 0.004 * s, 0.044, 0.022), (0.004, 0.68, z - 0.004 * s, 0.03, 0.016)], e=4, z=(za + 0.3, 6.2, 1.3), role="detail")
    k.mat("cotton-jersey")
    k.loft("upper-arm-rim-r", "arm-r", "white", "y", [(-0.045, 1.39, -0.188, 0.011, 0.012), (-0.036, 1.075, -0.182, 0.01, 0.012)], e=8, z=(6.1, 4.7, None), role="texture")
    k.mat("denim")
    k.loft("hips", "pelvis", "tone-dark", "y", [(-0.005, 0.87, 0, 0.098, 0.15), (-0.005, 0.985, 0, 0.1, 0.148)], e=4, z=(2.0, 0.9, None))
    k.mat("cotton-jersey")
    chest = [(-0.012, 0.955, 0, 0.106, 0.15), (-0.02, 1.3, 0, 0.112, 0.152), (-0.022, 1.41, 0, 0.1, 0.15), (-0.018, 1.462, 0, 0.055, 0.075)]
    k.loft("chest", "torso", "black", "y", chest, e=4, z=(4.01, 4.01, 2.0), region="top")
    k.loft("chest-rim", "torso", "white", "y", [(-0.106, 0.955, -0.13, 0.014, 0.022), (-0.12, 1.3, -0.132, 0.014, 0.022), (-0.11, 1.41, -0.13, 0.014, 0.022)], e=8, z=(4.11, None, None), role="texture")
    k.mat("waxed-canvas")
    k.loft("apron-bib", "torso", "white", "y", [(0.094, 1.03, 0, 0.02, 0.128), (0.098, 1.36, 0, 0.02, 0.095)], e=8, z=(4.5, 4.5, 1.85), region="apron")
    k.loft("apron-shade", "thigh-l", "tone-light", "y", [(0.106, 1.04, 0.098, 0.018, 0.058), (0.098, 0.43, 0.102, 0.018, 0.062)], e=8, z=(None, 4.45, None), role="texture")
    k.mat("skin")
    k.loft("neck", "neck", "white", "y", [(-0.012, 1.44, 0, 0.042, 0.038), (0.012, 1.545, 0, 0.04, 0.036)], e=2.5, z=(3.8, 3.8, None), region="face-skin")
    k.el("face", "head", P([(0.076, 1.489), (0.0, 1.52), (-0.05, 1.6), (-0.045, 1.7), (0.03, 1.714), (0.09, 1.67), (0.108, 1.6), (0.122, 1.578), (0.104, 1.53)]), "white", z=5, region="face-skin", role="detail")
    k.el("eye", "head", P([(0.05, 1.61), (0.108, 1.61), (0.11, 1.578), (0.06, 1.578)]), "black", role="texture", z=5.2)
    k.el("hair", "head", P([(0.106, 1.646), (0.07, 1.628), (0.034, 1.628), (0.01, 1.556), (-0.03, 1.61), (-0.064, 1.556), (-0.114, 1.61), (-0.1, 1.7), (-0.04, 1.734), (0.04, 1.728), (0.112, 1.68)]), "black", z=5.5, region="hair")
    k.el("bun", "hair-bun", P([(-0.062, 1.69), (-0.078, 1.732), (-0.1, 1.71), (-0.136, 1.716), (-0.126, 1.68), (-0.136, 1.652), (-0.1, 1.636), (-0.08, 1.656)]), "black", z=5.45, region="hair")
    k.fr("face", "head", P([(0, 1.487), (0.056, 1.52), (0.084, 1.6), (0.07, 1.7), (-0.07, 1.7), (-0.084, 1.6), (-0.056, 1.52)]), "white", z=5, region="face-skin", role="detail")
    k.fr("eye", "head", P([(-0.074, 1.612), (0.074, 1.612), (0.07, 1.576), (0.02, 1.576), (0, 1.592), (-0.02, 1.576), (-0.07, 1.576)]), "black", role="texture", z=5.2)
    k.fr("bun", "hair-bun", P([(0, 1.742), (0.026, 1.714), (0.052, 1.716), (0.046, 1.674), (0, 1.636), (-0.046, 1.674), (-0.052, 1.716), (-0.026, 1.714)]), "black", z=5.4, region="hair")
    k.fr("hair", "head", P([(-0.09, 1.56), (-0.082, 1.614), (-0.1, 1.644), (-0.086, 1.7), (0, 1.738), (0.086, 1.7), (0.1, 1.644), (0.082, 1.614), (0.09, 1.56), (0.062, 1.636), (0.03, 1.672), (0, 1.63), (-0.03, 1.672), (-0.062, 1.636)]), "black", z=5.5, region="hair")
    k.pl("face", "head", P([(0.04, -0.076), (0.1, -0.05), (0.123, 0), (0.1, 0.05), (0.04, 0.076)]), "white", z=3, region="face-skin", role="detail")
    k.pl("hair", "head", P([(0.088, 0.0), (0.06, 0.04), (0.06, 0.086), (0.0, 0.096), (-0.06, 0.07), (-0.082, 0.0), (-0.06, -0.07), (0.0, -0.096), (0.06, -0.086), (0.06, -0.04)]), "black", z=3.5, region="hair")
    k.pl("hair-rim", "head", K([(0.03, 0.078), (-0.04, 0.066), (-0.07, 0.0)], 0.02, peak=0.5), "white", role="texture", z=3.6)
    k.pl("bun", "hair-bun", P([(-0.058, 0.0), (-0.07, 0.046), (-0.112, 0.05), (-0.138, 0.0), (-0.112, -0.05), (-0.07, -0.046)]), "black", z=3.7, region="hair")
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(0.066, 1.493, 0, 0.024, 0.02), (0.012, 1.6, 0, 0.096, 0.084), (-0.006, 1.708, 0, 0.04, 0.04)], e=2.3, z=None)
    k.box("eye", "head", "black", (0.092, 1.594, 0), (0.03, 0.034, 0.148), role="texture")
    k.mat("hair")
    k.ball("hair", "head", "black", (-0.01, 1.656, 0), (0.096, 0.078, 0.094))
    for i, (base, tip, r) in enumerate([((0.06, 1.69, 0.0), (0.104, 1.632, 0.0), 0.05), ((0.02, 1.65, 0.07), (0.01, 1.556, 0.086), 0.034), ((0.02, 1.65, -0.07), (0.01, 1.556, -0.086), 0.034), ((-0.05, 1.64, 0.0), (-0.064, 1.556, 0.0), 0.06)]):
        k.cap(f"hair-spike-{i + 1}", "head", "black", base, tip, r, 0)
    k.ball("bun", "hair-bun", "black", (-0.098, 1.684, 0), (0.036, 0.036, 0.04))
    for i, tip in enumerate([(-0.078, 1.732, 0), (-0.136, 1.716, 0), (-0.136, 1.652, 0)]):
        k.cap(f"bun-spike-{i + 1}", "hair-bun", "black", (-0.098, 1.684, 0), tip, 0.03, 0)
    k.mat("porcelain")
    k.limb("cup", "cup", "white", [(0, 0, 0, 0.03, 0.03), (0.065, 0, 0, 0.0465, 0.0465)], e=2, z=(0.9, 6.5, 1.5), turn=False, role="detail")
    k.mat("stainless-steel")
    k.limb("milk-jug", "milk-jug", "white", [(0, 0, 0, 0.044, 0.044), (0.115, 0, 0, 0.038, 0.038)], e=2, z=(6.6, 6.5, 1.5), turn=False, role="detail")
    k.limb("jug-spout", "milk-jug", "black", [(0.086, 0.028, 0, 0.016, 0.018), (0.126, 0.054, 0, 0.008, 0.009)], e=2, z=(6.62, 6.52, 1.52), turn=False, role="detail")
    k.limb("jug-shade", "milk-jug", "black", [(0.004, 0, 0.026, 0.024, 0.02), (0.112, 0, 0.022, 0.02, 0.019)], e=6, z=(6.63, None, None), role="texture")


def fig500(k):
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.086 * s
        k.mat("denim")
        k.loft(f"thigh-{sfx}", f"thigh-{sfx}", "black", "y", [(0, 0.97, z, 0.095, 0.085), (0.002, 0.49, z, 0.062, 0.06)], z=(ze if near else None, None, 0.7))
        k.loft(f"shank-{sfx}", f"shank-{sfx}", "black", "y", [(0.002, 0.52, z, 0.062, 0.06), (0, 0.07, z, 0.05, 0.048)], z=(ze + 0.01 if near else None, 1.01, None))
        k.mat("canvas-sneaker")
        k.loft(f"shoe-{sfx}", f"foot-{sfx}", "white", "x", [(-0.07, 0.05, z, 0.05, 0.046), (0.214, 0.036, z, 0.036, 0.046)], e=3, z=(ze + 0.2 if near else None, 1.2, 0.5), role="detail")
        z = 0.154 * s
        za = 6.0 if near else 0.5
        k.mat("cotton-jersey")
        k.loft(f"upper-arm-{sfx}", f"arm-{sfx}", "black", "y", [(0, 1.44, z, 0.056, 0.05), (0, 1.075, z, 0.05, 0.044)], z=(za if near else None, 4.6, 1.4))
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", "black", "y", [(0, 1.105, z, 0.05, 0.044), (0, 0.86, z, 0.044, 0.042)], z=(za + 0.01, 6.0, 1.2))
    k.loft("chest", "torso", "black", "y", [(-0.012, 0.9, 0, 0.113, 0.152), (-0.024, 1.41, 0, 0.115, 0.152), (-0.02, 1.47, 0, 0.06, 0.08)], e=4, z=(4.01, 4.01, 2.0))
    k.mat("waxed-canvas")
    k.loft("apron", "lumbar", "white", "y", [(0.09, 0.43, 0, 0.034, 0.16), (0.094, 1.04, 0, 0.034, 0.15), (0.098, 1.36, 0, 0.034, 0.1)], e=8, z=(4.5, 4.5, 1.85))
    k.mat("porcelain")
    k.limb("cup", "cup", "white", [(-0.02, 0, 0.04, 0.05, 0.062), (0.07, 0, 0.04, 0.05, 0.062)], e=3, z=(0.9, 6.5, 1.5), role="detail")
    k.mat("stainless-steel")
    k.limb("milk-jug", "milk-jug", "white", [(-0.01, 0, 0.03, 0.05, 0.062), (0.12, 0, 0.03, 0.045, 0.058)], e=3, z=(6.6, 6.5, 1.5), role="detail")
    k.el("face", "head", P([(0.078, 1.49), (-0.03, 1.53), (-0.05, 1.66), (0.1, 1.66), (0.124, 1.58)]), "white", z=5, role="detail")
    k.el("hair", "head", P([(0.112, 1.648), (0.05, 1.628), (-0.01, 1.56), (-0.07, 1.6), (-0.136, 1.64), (-0.11, 1.69), (-0.126, 1.724), (-0.04, 1.73), (0.05, 1.73), (0.116, 1.69)]), "black", z=5.5)
    k.fr("face", "head", P([(0, 1.487), (0.07, 1.53), (0.086, 1.66), (-0.086, 1.66), (-0.07, 1.53)]), "white", z=5, role="detail")
    k.fr("hair", "head", P([(-0.1, 1.58), (-0.1, 1.7), (-0.04, 1.722), (0, 1.746), (0.04, 1.722), (0.1, 1.7), (0.1, 1.58), (0.05, 1.652), (0, 1.612), (-0.05, 1.652)]), "black", z=5.5)
    k.pl("face", "head", P([(0.04, -0.08), (0.124, 0), (0.04, 0.08)]), "white", z=3, role="detail")
    k.pl("hair", "head", P([(0.09, 0.0), (0.05, 0.1), (-0.07, 0.08), (-0.14, 0.0), (-0.07, -0.08), (0.05, -0.1)]), "black", z=3.5)
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(0.06, 1.493, 0, 0.03, 0.03), (0.016, 1.6, 0, 0.1, 0.086), (0.0, 1.69, 0, 0.06, 0.06)], e=2.5, z=None)
    k.mat("hair")
    k.ball("hair", "head", "black", (-0.012, 1.662, 0), (0.1, 0.082, 0.1))
    k.cap("hair-spike-1", "head", "black", (0.05, 1.68, 0), (0.112, 1.63, 0), 0.07, 0)
    k.cap("hair-spike-2", "head", "black", (-0.03, 1.65, 0), (-0.02, 1.556, 0), 0.08, 0)
    k.cap("hair-spike-3", "head", "black", (-0.07, 1.68, 0), (-0.128, 1.722, 0), 0.05, 0)


DECISIONS.update({
    "100": {
        "essence": text(
            "The manga barista at 17 mm on paper: black hair of seven big spikes with one white zigzag and a jagged bun, the eye a black wedge with one glint, a nose point, a black jersey with a white rim on the near arm and along the back, a white apron with a 20 % plane on its left half, 50 % jeans with a plain black shadow band, white sneakers on a black sole, cup and jug each white with one black shadow plane.",
            "Die Manga-Barista mit 17 mm auf dem Papier: schwarzes Haar aus sieben großen Stacheln mit einem weißen Zickzack und gezacktem Dutt, das Auge ein schwarzer Keil mit einem Glanzpunkt, eine Nasenspitze, schwarzes Shirt mit weißem Saum am nahen Arm und am Rücken, weiße Schürze mit 20-%-Fläche auf der linken Hälfte, Jeans in 50 % mit glattem schwarzem Schattenband, weiße Turnschuhe auf schwarzer Sohle, Tasse und Kännchen je weiß mit einer schwarzen Schattenfläche.",
        ),
        "proportions": text("Height, joints, apron and vessels as measured; head and eye band as at 1:50.", "Höhe, Gelenke, Schürze und Gefäße wie gemessen; Kopf und Augenband wie bei 1:50."),
        "simplified": text("Two sections per limb loft; the palm reaches to the knuckles and each finger is one square loft on its middle bone, so the hands still close around the vessels; one fold on the near sleeve, one at the near knee, one on the apron.", "Zwei Schnitte je Gliedmaßen-Loft; die Handfläche reicht bis zu den Knöcheln und jeder Finger ist ein quadratischer Loft auf seinem Mittelknochen, die Hände schließen sich weiter um die Gefäße; eine Falte am nahen Ärmel, eine am nahen Knie, eine auf der Schürze."),
        "omitted": text("Mouth, brows, ears, pocket and mark of the apron, waist tie, cup handle, coffee surface, shoe stripes and the rims of the far arm.", "Mund, Brauen, Ohren, Tasche und Zeichen der Schürze, Bindeband, Tassenhenkel, Kaffeespiegel, Schuhstreifen und die Säume des fernen Arms."),
    },
    "200": {
        "essence": text(
            "The barista at 9 mm: a black hair cap of four spikes with a three-point bun, the eyes one black dash across a thin-lined face, black jersey with one white rim on the near arm and one down the back, white apron with one 20 % plane, 50 % jeans without a stroke, white wedge shoes, white hands, a white cup and a white jug with a black shadow plane and a black spout.",
            "Die Barista mit 9 mm: schwarze Haarkappe aus vier Stacheln mit dreizackigem Dutt, die Augen ein schwarzer Balken quer über ein dünn umrissenes Gesicht, schwarzes Shirt mit einem weißen Saum am nahen Arm und einem am Rücken, weiße Schürze mit einer 20-%-Fläche, Jeans in 50 % ohne Strich, weiße Keilschuhe, weiße Hände, weiße Tasse und weißes Kännchen mit schwarzer Schattenfläche und schwarzem Ausguss.",
        ),
        "proportions": text("Height, joints, apron length and vessel sizes as measured; the small white parts (face, hands, shoes, vessels) take the thin detail pen so they stay open.", "Höhe, Gelenke, Schürzenlänge und Gefäßgrößen wie gemessen; die kleinen weißen Teile (Gesicht, Hände, Schuhe, Gefäße) erhalten die dünne Detailfeder, damit sie offen bleiben."),
        "simplified": text("Jersey from hem to collar is one loft; hand, cuff and fingers are one wedge on the hand bone; shoe and toe are one wedge; each vessel is a two-section loft.", "Das Shirt ist vom Saum bis zum Kragen ein Loft; Hand, Bündchen und Finger sind ein Keil auf dem Handknochen; Schuh und Zehe sind ein Keil; jedes Gefäß ist ein Loft aus zwei Schnitten."),
        "omitted": text("Nose, glints, hair highlight, fingers, cuffs, straps, folds, soles, the shadow bands of the legs and the jug handle.", "Nase, Glanzpunkte, Haarglanz, Finger, Bündchen, Träger, Falten, Sohlen, die Schattenbänder der Beine und der Kännchenhenkel."),
    },
    "500": {
        "essence": text(
            "The barista as a sign of 3.5 mm: a black spiky hair cap on a white face wedge, a black jersey and spot-black legs, the white apron as the one large light plane, white shoes, and the two vessels with the hands as two white blocks in front of the chest.",
            "Die Barista als Zeichen von 3,5 mm: schwarze stachelige Haarkappe auf weißem Gesichtskeil, schwarzes Shirt und flächenschwarze Beine, die weiße Schürze als die eine große Lichtfläche, weiße Schuhe und die beiden Gefäße mit den Händen als zwei weiße Blöcke vor der Brust.",
        ),
        "proportions": text("Height, shoulder width, reach of the hands and apron length as measured; the vessels are enlarged to the size of hand plus vessel.", "Höhe, Schulterbreite, Reichweite der Hände und Schürzenlänge wie gemessen; die Gefäße sind auf die Größe von Hand plus Gefäß vergrößert."),
        "simplified": text("One loft per limb segment, one for the jersey, one for the whole apron; the jeans turn spot black because the screentone would be three dots wide; the far limbs are left out of the side elevation where the near ones cover them.", "Ein Loft je Gliedmaßenabschnitt, einer für das Shirt, einer für die ganze Schürze; die Jeans werden flächenschwarz, weil die Rasterfolie nur drei Punkte breit wäre; die fernen Gliedmaßen entfallen in der Seitenansicht, wo die nahen sie verdecken."),
        "omitted": text("Every face detail, the bun as a separate mass, hands, neck, rims, shadow planes and soles.", "Jedes Gesichtsdetail, der Dutt als eigene Masse, Hände, Hals, Säume, Schattenflächen und Sohlen."),
    },
})
VOLUME_DECISIONS.update({
    "100": {
        "essence": text("The 1:100 drawing as a body: hair cap with seven cones and a bun of six, black wedge eyes with a glint, boxy black jersey with white rim bands, white apron plates with a proud 20 % band, 50 % jeans with black corner bands, white sneakers on black sole slabs, one square loft per finger, cup and jug with black shadow planes.", "Die Zeichnung 1:100 als Körper: Haarkappe mit sieben Kegeln und Dutt aus sechs, schwarze Keilaugen mit Glanzpunkt, kantiges schwarzes Shirt mit weißen Saumbändern, weiße Schürzenplatten mit vorstehendem 20-%-Band, Jeans in 50 % mit schwarzen Eckbändern, weiße Turnschuhe auf schwarzen Sohlenplatten, ein quadratischer Loft je Finger, Tasse und Kännchen mit schwarzen Schattenflächen."),
        "proportions": text("All measures as drawn; shadow and rim bands stand 3 to 8 mm proud.", "Alle Maße wie gezeichnet; Schatten- und Saumbänder stehen 3 bis 8 mm vor."),
        "simplified": text("Two sections per limb loft, four for the face, three for the cup.", "Zwei Schnitte je Gliedmaßen-Loft, vier für das Gesicht, drei für die Tasse."),
        "omitted": text("Mouth, brows, ears, pocket, mark, tie, cup handle and coffee.", "Mund, Brauen, Ohren, Tasche, Zeichen, Bindeband, Tassenhenkel und Kaffee."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: hair ball with four cones and a three-cone bun, one black band across the face for the eyes, one black jersey loft with a white rim band on the back corner and on the near arm, white apron plates with a proud 20 % band on the left skirt, 50 % jeans, white wedge shoes and hands, two white vessels, the jug with a black shadow plane and spout.", "Die Zeichnung 1:200 als Körper: Haarkugel mit vier Kegeln und Dutt aus drei Kegeln, ein schwarzes Band quer über das Gesicht für die Augen, ein schwarzer Shirt-Loft mit weißem Saumband an der hinteren Ecke und am nahen Arm, weiße Schürzenplatten mit vorstehendem 20-%-Band am linken Rock, Jeans in 50 %, weiße Keilschuhe und Hände, zwei weiße Gefäße, das Kännchen mit schwarzer Schattenfläche und Ausguss."),
        "proportions": text("All measures as drawn; bands stand 6 to 12 mm proud so they survive the ink hull.", "Alle Maße wie gezeichnet; Bänder stehen 6 bis 12 mm vor, damit sie die Tuschehülle überstehen."),
        "simplified": text("Two sections per loft, three for the face and the hands.", "Zwei Schnitte je Loft, drei für Gesicht und Hände."),
        "omitted": text("Nose, glints, fingers, cuffs, straps, folds, soles and the jug handle.", "Nase, Glanzpunkte, Finger, Bündchen, Träger, Falten, Sohlen und der Kännchenhenkel."),
    },
    "500": {
        "essence": text("The sign as a body of nineteen solids: black hair ball with three cones on a white face loft, black jersey, arms and legs, one white apron plate, white shoes and two white blocks for hands and vessels; the ink hull is the shadow.", "Das Zeichen als Körper aus neunzehn Körpern: schwarze Haarkugel mit drei Kegeln auf weißem Gesichts-Loft, Shirt, Arme und Beine schwarz, eine weiße Schürzenplatte, weiße Schuhe und zwei weiße Blöcke für Hände und Gefäße; die Tuschehülle ist der Schatten."),
        "proportions": text("All measures as drawn; the apron plate is 68 mm thick so it survives the hull.", "Alle Maße wie gezeichnet; die Schürzenplatte ist 68 mm dick, damit sie die Hülle übersteht."),
        "simplified": text("Two sections per loft, three for jersey, apron and face.", "Zwei Schnitte je Loft, drei für Shirt, Schürze und Gesicht."),
        "omitted": text("Eyes, neck, hands, bun mass, rims and every shadow plane.", "Augen, Hals, Hände, Duttmasse, Säume und jede Schattenfläche."),
    },
})


def figure(k, scale):
    {"50": fig50, "100": fig100, "200": fig200, "500": fig500}[scale](k)


draw = lambda a, scale: figure(Kit(SLUG, a, None), scale)
model = lambda m, scale: figure(Kit(SLUG, None, m), scale)
