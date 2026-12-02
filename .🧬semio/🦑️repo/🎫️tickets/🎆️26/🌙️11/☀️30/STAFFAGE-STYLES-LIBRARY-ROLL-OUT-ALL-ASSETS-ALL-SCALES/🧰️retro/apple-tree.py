"""🍎 Retro apple tree at 1:100, 1:200 and 1:500: every number set by hand per scale (rest-pose world metres: x ahead, y up, z left).

Run: python3 apple-tree.py [100 200 500]
"""
import math
import sys

from board import Atelier, Bench, arc, bez, facing

ASSET, FOLDER = "apple-tree", "🌳️vegetation/apple-tree"
E, F, P = "elevation", "front", "plan"
EF = f"{E} {F}"


def skin(crowns, bone, x, y, side):
    """🍏 The hand-set point (x, y) of the side view pushed sideways onto the skin of its crown ball; warns when it is buried in a neighbour."""
    (cx, cy, cz), (rx, ry, rz) = crowns[bone][:2]
    p = (x, y, round(cz + side * rz * math.sqrt(max(0.0, 1 - ((x - cx) / rx) ** 2 - ((y - cy) / ry) ** 2)), 3))
    for other, ((ox, oy, oz), (sx, sy, sz), *_) in crowns.items():
        if other != bone and ((p[0] - ox) / sx) ** 2 + ((p[1] - oy) / sy) ** 2 + ((p[2] - oz) / sz) ** 2 < 0.92:
            print(f"  {bone} point {p} is buried in {other}")
    return p


def crown_discs(a, crowns, n):
    for bone, ((cx, cy, cz), (rx, ry, rz), swatch, z, hatch) in crowns.items():
        name = bone.replace("fol-", "crown-") if bone.startswith("fol-") else f"crown-{z:g}".replace(".", "-")
        a.poly(E, name, bone if bone.startswith("fol-") else "ld", arc(cx, cy, rx, ry, n=n), swatch, z, hatch=hatch)
        a.poly(F, name, bone if bone.startswith("fol-") else "ld", arc(cz, cy, rz, ry, n=n), swatch, z, hatch=hatch)
        a.poly(P, name, bone if bone.startswith("fol-") else "ld", arc(cx, cz, rx, rz, n=n), swatch, 1 + cy, hatch=hatch)


def bar(p0, p1, r0, r1):
    """🥢 A straight taper between two hand-set points of a view."""
    k = math.hypot(p1[0] - p0[0], p1[1] - p0[1])
    nx, ny = -(p1[1] - p0[1]) / k, (p1[0] - p0[0]) / k
    return [(p0[0] + nx * r0, p0[1] + ny * r0), (p1[0] + nx * r1, p1[1] + ny * r1), (p1[0] - nx * r1, p1[1] - ny * r1), (p0[0] - nx * r0, p0[1] - ny * r0)]


def almond(cx, cy, half, wide, rot, n):
    c, s = math.cos(math.radians(rot)), math.sin(math.radians(rot))
    leaf = bez((-half, 0), (-half * 0.4, wide), (half * 0.4, wide), (half, 0), n) + bez((half, 0), (half * 0.4, -wide), (-half * 0.4, -wide), (-half, 0), n)
    return [(cx + x * c - y * s, cy + x * s + y * c) for x, y in leaf]


def poster():
    crowns = {
        "fol-core-low": ((0.0, 3.42, 0.0), (2.3, 0.95, 3.08), "teal", 1.0, "shade"),
        "fol-w1": ((-1.9, 3.35, -0.35), (1.53, 1.1, 2.35), "teal", 2.0, None),
        "fol-e1": ((1.86, 3.38, 0.35), (1.53, 1.1, 2.35), "mustard", 2.1, None),
        "fol-core-up": ((0.0, 4.45, 0.0), (1.6, 0.9, 2.0), "teal", 3.0, "shade"),
        "fol-w2": ((-1.25, 4.8, 0.9), (1.45, 1.12, 1.95), "mustard", 4.0, None),
        "fol-e2": ((1.2, 4.95, -0.9), (1.45, 1.15, 1.95), "teal", 4.1, None),
        "fol-top": ((0.0, 5.58, 0.0), (1.5, 0.815, 1.8), "teal", 5.0, None),
    }
    a = Atelier(ASSET, FOLDER, 100)
    crown_discs(a, crowns, 24)
    a.poly(EF, "root-flare", "root-plate", [(-0.6, 0), (0.6, 0)] + bez((0.6, 0), (0.32, 0.05), (0.23, 0.2), (0.21, 0.41), 4, last=True) + bez((-0.21, 0.41), (-0.23, 0.2), (-0.32, 0.05), (-0.6, 0), 4), "brown-black", 6)
    a.poly(EF, "trunk", "trunk", [(-0.21, 0.33), (0.21, 0.33), (0.15, 1.8), (-0.15, 1.8)], "brown-black", 6.1)
    a.poly(EF, "leader", "ld", [(-0.15, 1.56), (0.15, 1.56), (0.05, 3.86), (-0.09, 3.86)], "brown-black", 6.2)
    a.poly(EF, "leader-tip", "ld-b", [(-0.09, 3.76), (0.05, 3.76), (-0.03, 5.3), (-0.06, 5.3)], "brown-black", 6.3)
    limbs = [
        ("limb-w1a", "sc-w1a", 1.8, 0.1, 0.055, (0.0, 1.55, 0.0), (-1.379, 2.707, -0.218)),
        ("limb-w1b", "sc-w1b", 1.6, 0.055, 0.016, (-1.379, 2.707, -0.218), (-2.944, 3.04, -0.218)),
        ("limb-e1a", "sc-e1a", 1.9, 0.1, 0.055, (0.0, 1.6, 0.0), (1.497, 2.77, 0.237)),
        ("limb-e1b", "sc-e1b", 1.6, 0.055, 0.016, (1.497, 2.77, 0.237), (3.062, 3.103, 0.237)),
        ("limb-w2a", "sc-w2a", 2.2, 0.085, 0.05, (-0.004, 2.1, 0.0), (-1.037, 4.042, 0.778)),
        ("limb-w2b", "sc-w2b", 1.5, 0.05, 0.016, (-1.037, 4.042, 0.778), (-2.098, 5.103, 0.778)),
        ("limb-e2a", "sc-e2a", 2.3, 0.085, 0.05, (-0.006, 2.3, 0.0), (1.002, 4.367, -0.76)),
        ("limb-e2b", "sc-e2b", 1.5, 0.05, 0.016, (1.002, 4.367, -0.76), (2.006, 5.482, -0.76)),
    ]
    for id, bone, length, r0, r1, p0, p1 in limbs:
        a.poly(E, id, bone, [(0, -r0), (length, -r1), (length, r1), (0, r0)], "brown-black", 6.4, world=False)
        a.poly(F, id, bone, bar((p0[2], p0[1]), (p1[2], p1[1]), r0, r1), "brown-black", 6.4)
        a.poly(P, id, bone, bar((p0[0], p0[2]), (p1[0], p1[2]), r0, r1), "brown-black", 8)
    a.poly(P, "trunk", "root-plate", arc(0, 0, 0.21, 0.21, n=12), "brown-black", 8.2)
    apples = [skin(crowns, *spot) for spot in (("fol-w1", -2.7, 3.0, -1), ("fol-w1", -1.75, 3.9, 1), ("fol-e1", 2.65, 3.1, 1), ("fol-e1", 1.6, 2.7, -1), ("fol-w2", -1.85, 4.6, 1), ("fol-e2", 1.75, 4.65, -1), ("fol-top", 0.55, 5.75, 1), ("fol-core-low", -0.5, 2.95, -1))]
    homes = ["fol-w1", "fol-w1", "fol-e1", "fol-e1", "fol-w2", "fol-e2", "fol-top", "fol-core-low"]
    for i, (bone, (x, y, z)) in enumerate(zip(homes, apples)):
        a.poly(E, f"apple-{i + 1}", bone, arc(x, y, 0.13, 0.13, n=10), "burnt-orange-flat", 7)
        a.poly(F, f"apple-{i + 1}", bone, arc(z, y, 0.13, 0.13, n=10), "burnt-orange-flat", 7)
        a.poly(P, f"apple-{i + 1}", bone, arc(x, z, 0.13, 0.13, n=10), "burnt-orange-flat", 9)
    leaves = [("fol-w1", skin(crowns, "fol-w1", -2.5, 3.55, 1), 25, (1, 0.45, 0)), ("fol-e2", skin(crowns, "fol-e2", 2.0, 5.6, -1), -40, (1, -0.8, 0)), ("fol-top", skin(crowns, "fol-top", 0.45, 6.2, 1), 0, (1, 0, 0.3))]
    for i, (bone, (x, y, z), rot, hint) in enumerate(leaves):
        a.poly(E, f"leaf-{i + 1}", bone, almond(x, y, 0.3, 0.15, rot, 4), "cream", 7.1, role="detail", pen=0.1)
        a.poly(F, f"leaf-{i + 1}", bone, almond(z, y, 0.3, 0.15, -rot, 4), "cream", 7.1, role="detail", pen=0.1)
        a.poly(P, f"leaf-{i + 1}", bone, almond(x, z, 0.3, 0.15, rot * 2, 4), "cream", 9.1, role="detail", pen=0.1)
    a.write(
        {
            "essence": {"en": "Lollipop apple tree as a poster cut-out: seven overlapping ovals in teal and mustard, the branch skeleton printed over them, eight apples as burnt-orange dots.", "de": "Lolli-Apfelbaum als Plakatschnitt: sieben überlappende Ovale in Petrol und Senfgelb, das Astgerüst darübergedruckt, acht Äpfel als gebranntorange Punkte."},
            "proportions": {"en": "Height 6.4 m and crown spread 6.8 by 6.2 m as measured; each oval is one ball on its own foliage bone, the same centre and radii in all three views.", "de": "Höhe 6,4 m und Kronenausdehnung 6,8 auf 6,2 m wie gemessen; jedes Oval ist eine Kugel an ihrem eigenen Laubknochen, mit demselben Mittelpunkt und denselben Radien in allen drei Ansichten."},
            "simplified": {"en": "Against 1:50: eight larger apples (0.26 m) instead of sixteen, three larger leaves instead of seven, limb tips at least 32 mm, ovals with 24 corners; apples are solid ink.", "de": "Gegenüber 1:50: acht grössere Äpfel (0,26 m) statt sechzehn, drei grössere Blätter statt sieben, Astspitzen mindestens 32 mm, Ovale mit 24 Ecken; die Äpfel sind Vollton."},
            "omitted": {"en": "The four spurs, the two hidden plan limbs, twigs, bark and fruit stalks.", "de": "Die vier Fruchtspiesse, die beiden verdeckten Grundrissäste, Zweige, Rinde und Fruchtstiele."},
        }
    )
    b = Bench(ASSET, FOLDER, 100)
    for bone, (centre, radii, swatch, _, _) in crowns.items():
        b.ball(bone.replace("fol-", "crown-"), bone, centre, radii, swatch, "apple-leaf-shade" if "core" in bone else "apple-leaf-sun")
    b.turned("root-flare", "root-plate", [(0, 0), (0, 0.6), (0.04, 0.4), (0.13, 0.27), (0.41, 0.21), (0.41, 0)], "brown-black", "apple-bark")
    b.turned("trunk", "trunk", [(-0.02, 0), (-0.02, 0.21), (1.45, 0.15), (1.45, 0)], "brown-black", "apple-bark")
    b.rod("leader", "ld", (0.0, 1.56, 0), (-0.02, 3.86, 0), 0.15, 0.07, "brown-black", "apple-bark")
    b.rod("leader-tip", "ld-b", (-0.02, 3.76, 0), (-0.045, 5.3, 0), 0.07, 0.016, "brown-black", "apple-bark-young")
    for id, bone, _, r0, r1, p0, p1 in limbs:
        b.rod(id, bone, p0, p1, r0, r1, "brown-black", "apple-bark-young")
    for i, (bone, p) in enumerate(zip(homes, apples)):
        b.ball(f"apple-{i + 1}", bone, p, (0.13, 0.13, 0.13), "burnt-orange-flat", "apple-fruit")
    for i, (bone, p, _, hint) in enumerate(leaves):
        c, r = crowns[bone][:2]
        b.plate(f"leaf-{i + 1}", bone, "xy", almond(0, 0, 0.3, 0.15, 0, 4), -0.02, 0.04, "cream", "apple-leaf-sun", role="detail", rotation=facing([(p[k] - c[k]) / r[k] ** 2 for k in range(3)], hint), at=p)
    b.write(
        {
            "essence": {"en": "The poster tree in the round: seven flat-coloured balls on a brown-black skeleton of tapered limbs, eight apple beads and three cream almond leaves on the skin of the balls.", "de": "Der Plakatbaum als Körper: sieben Kugeln in Flächenfarbe auf einem braunschwarzen Gerüst konischer Äste, acht Apfelperlen und drei cremefarbene Mandelblätter auf der Haut der Kugeln."},
            "proportions": {"en": "Height 6.4 m, spread 6.8 by 6.2 m; every ball has the centre and radii of its oval in the drawing of 1:100.", "de": "Höhe 6,4 m, Ausdehnung 6,8 auf 6,2 m; jede Kugel hat Mittelpunkt und Radien ihres Ovals in der Zeichnung 1:100."},
            "simplified": {"en": "Against 1:50: half the apples and fewer leaves, both larger; no spurs and no plan limbs; the flare is turned from six stations.", "de": "Gegenüber 1:50: halb so viele Äpfel und weniger Blätter, beide grösser; keine Fruchtspiesse und keine Grundrissäste; der Stammfuss ist aus sechs Stützpunkten gedrechselt."},
            "omitted": {"en": "Spurs, twigs, bark, fruit stalks and the halftone cores (a print effect).", "de": "Fruchtspiesse, Zweige, Rinde, Fruchtstiele und die gerasterten Kerne (ein Druckeffekt)."},
        }
    )


def stencil():
    crowns = {
        "fol-w1": ((-1.75, 3.4, -0.37), (1.68, 1.1, 2.7), "teal", 2.0, None),
        "fol-e1": ((1.72, 3.42, 0.37), (1.67, 1.1, 2.7), "mustard", 2.1, None),
        "fol-w2": ((-1.2, 4.75, 0.9), (1.5, 1.15, 2.0), "mustard", 4.0, None),
        "fol-e2": ((1.15, 4.9, -0.9), (1.5, 1.2, 2.0), "teal", 4.1, None),
        "fol-top": ((0.0, 5.55, 0.0), (1.55, 0.85, 1.85), "teal", 5.0, None),
    }
    a = Atelier(ASSET, FOLDER, 200)
    crown_discs(a, crowns, 16)
    a.poly(EF, "trunk", "trunk", [(-0.55, 0), (0.55, 0), (0.24, 0.3), (0.16, 1.8), (-0.16, 1.8), (-0.24, 0.3)], "brown-black", 6.1)
    a.poly(EF, "leader", "ld", [(-0.16, 1.56), (0.16, 1.56), (0.03, 4.2), (-0.07, 4.2)], "brown-black", 6.2)
    limbs = [
        ("limb-w1a", "sc-w1a", 1.8, 0.1, 0.05, (0.0, 1.55, 0.0), (-1.379, 2.707, -0.218)),
        ("limb-e1a", "sc-e1a", 1.9, 0.1, 0.05, (0.0, 1.6, 0.0), (1.497, 2.77, 0.237)),
        ("limb-w2a", "sc-w2a", 2.2, 0.085, 0.04, (-0.004, 2.1, 0.0), (-1.037, 4.042, 0.778)),
        ("limb-e2a", "sc-e2a", 2.3, 0.085, 0.04, (-0.006, 2.3, 0.0), (1.002, 4.367, -0.76)),
    ]
    for id, bone, length, r0, r1, p0, p1 in limbs:
        a.poly(E, id, bone, [(0, -r0), (length, -r1), (length, r1), (0, r0)], "brown-black", 6.4, world=False)
        a.poly(F, id, bone, bar((p0[2], p0[1]), (p1[2], p1[1]), r0, r1), "brown-black", 6.4)
        a.poly(P, id, bone, bar((p0[0], p0[2]), (p1[0], p1[2]), r0, r1), "brown-black", 8)
    a.poly(P, "trunk", "trunk", arc(0, 0, 0.24, 0.24, n=8), "brown-black", 8.2)
    homes = ["fol-w1", "fol-e1", "fol-w2", "fol-e2", "fol-top"]
    apples = [skin(crowns, *spot) for spot in (("fol-w1", -2.55, 3.1, -1), ("fol-e1", 2.45, 3.15, 1), ("fol-w2", -1.75, 5.15, 1), ("fol-e2", 1.75, 5.3, -1), ("fol-top", 0.35, 5.85, 1))]
    for i, (bone, (x, y, z)) in enumerate(zip(homes, apples)):
        a.poly(E, f"apple-{i + 1}", bone, arc(x, y, 0.16, 0.16, n=8), "burnt-orange-flat", 7)
        a.poly(F, f"apple-{i + 1}", bone, arc(z, y, 0.16, 0.16, n=8), "burnt-orange-flat", 7)
        a.poly(P, f"apple-{i + 1}", bone, arc(x, z, 0.16, 0.16, n=8), "burnt-orange-flat", 9)
    a.write(
        {
            "essence": {"en": "Lollipop apple tree as a stencil of 32 mm: five ovals in teal and mustard on a dark trunk with four limbs, five apples as dots.", "de": "Lolli-Apfelbaum als Schablone von 32 mm: fünf Ovale in Petrol und Senfgelb auf dunklem Stamm mit vier Ästen, fünf Äpfel als Punkte."},
            "proportions": {"en": "Height 6.4 m and crown spread 6.8 by 6.2 m as measured; the two low ovals have grown to 3.4 by 5.4 m in plan so the outline of the crown holds without the cores; apples 0.32 m (1.6 mm).", "de": "Höhe 6,4 m und Kronenausdehnung 6,8 auf 6,2 m wie gemessen; die beiden unteren Ovale sind im Grundriss auf 3,4 auf 5,4 m gewachsen, damit der Kronenumriss ohne die Kerne hält; Äpfel 0,32 m (1,6 mm)."},
            "simplified": {"en": "Against 1:100: the two shaded cores are gone into their neighbours, root flare and trunk are one taper, the leader runs to the top oval as one stroke, only the four main limbs remain, ovals with 16 corners.", "de": "Gegenüber 1:100: die beiden gerasterten Kerne sind in ihren Nachbarn aufgegangen, Stammfuss und Stamm sind ein Kegel, die Stammverlängerung läuft als ein Strich bis zum Gipfeloval, nur die vier Hauptäste bleiben, Ovale mit 16 Ecken."},
            "omitted": {"en": "Leaves, outer limb halves, the `shade` hatch, twigs and bark.", "de": "Blätter, äussere Asthälften, die Schraffur `shade`, Zweige und Rinde."},
        }
    )
    b = Bench(ASSET, FOLDER, 200)
    for bone, (centre, radii, swatch, _, _) in crowns.items():
        b.ball(bone.replace("fol-", "crown-"), bone, centre, radii, swatch, "apple-leaf-sun")
    b.lathe("trunk", "trunk", (0, 0, 0), (0, 1.8, 0), [(0, 0), (0, 0.55), (0.3, 0.24), (1.8, 0.16), (1.8, 0)], "brown-black", "apple-bark")
    b.rod("leader", "ld", (0.0, 1.56, 0), (-0.02, 4.2, 0), 0.16, 0.05, "brown-black", "apple-bark")
    for id, bone, _, r0, r1, p0, p1 in limbs:
        b.rod(id, bone, p0, p1, r0, r1, "brown-black", "apple-bark-young")
    for i, (bone, p) in enumerate(zip(homes, apples)):
        b.ball(f"apple-{i + 1}", bone, p, (0.16, 0.16, 0.16), "burnt-orange-flat", "apple-fruit")
    b.write(
        {
            "essence": {"en": "The stencil tree in the round: five balls on a turned trunk with a leader and four tapered limbs, five apple beads.", "de": "Der Schablonenbaum als Körper: fünf Kugeln auf gedrechseltem Stamm mit Stammverlängerung und vier konischen Ästen, fünf Apfelperlen."},
            "proportions": {"en": "Height 6.4 m, spread 6.8 by 6.2 m; the balls have the centres and radii of the ovals of 1:200.", "de": "Höhe 6,4 m, Ausdehnung 6,8 auf 6,2 m; die Kugeln haben Mittelpunkte und Radien der Ovale von 1:200."},
            "simplified": {"en": "Against 1:100: five balls instead of seven, trunk and flare turned as one body, four limbs, no leaves.", "de": "Gegenüber 1:100: fünf Kugeln statt sieben, Stamm und Stammfuss als ein Körper gedrechselt, vier Äste, keine Blätter."},
            "omitted": {"en": "Leaves, outer limbs, twigs and bark.", "de": "Blätter, äussere Äste, Zweige und Rinde."},
        }
    )


def pictogram():
    crowns = {
        "low": ((-0.02, 3.4, 0.0), (3.39, 1.2, 3.07), "teal", 1.0, None),
        "shoulder": ((-0.25, 4.7, 0.2), (2.45, 1.1, 2.3), "mustard", 2.0, None),
        "top": ((0.2, 5.55, -0.1), (1.6, 0.8, 1.6), "teal", 3.0, None),
    }
    a = Atelier(ASSET, FOLDER, 500)
    for name, ((cx, cy, cz), (rx, ry, rz), swatch, z, _) in crowns.items():
        a.poly(E, f"crown-{name}", "ld", arc(cx, cy, rx, ry, n=18), swatch, z)
        a.poly(F, f"crown-{name}", "ld", arc(cz, cy, rz, ry, n=18), swatch, z)
        a.poly(P, f"crown-{name}", "ld", arc(cx, cz, rx, rz, n=18), swatch, z)
    a.poly(EF, "trunk", "trunk", [(-0.5, 0), (0.5, 0), (0.22, 0.4), (0.14, 2.6), (-0.14, 2.6), (-0.22, 0.4)], "brown-black", 0.5)
    a.poly(P, "trunk", "trunk", arc(0, 0, 0.5, 0.5, n=8), "brown-black", 0.5)
    a.write(
        {
            "essence": {"en": "Lollipop apple tree as a pictogram of 13 mm: three stacked ovals, teal, mustard, teal, on a dark tapered trunk.", "de": "Lolli-Apfelbaum als Piktogramm von 13 mm: drei gestapelte Ovale, Petrol, Senfgelb, Petrol, auf einem dunklen konischen Stamm."},
            "proportions": {"en": "Height 6.35 m and crown spread 6.8 by 6.15 m as measured at 1:500; the trunk is drawn 1 m wide at the flare and 0.28 m under the crown.", "de": "Höhe 6,35 m und Kronenausdehnung 6,8 auf 6,15 m wie bei 1:500 gemessen; der Stamm ist am Fuss 1 m und unter der Krone 0,28 m breit gezeichnet."},
            "simplified": {"en": "Against 1:200: five ovals became three tiers (low, shoulder, top) riding together on the leader bone, trunk and flare are one taper; the ovals keep their halftone because each is more than 6 mm wide.", "de": "Gegenüber 1:200: aus fünf Ovalen wurden drei Etagen (unten, Schulter, Gipfel), die gemeinsam am Knochen der Stammverlängerung sitzen, Stamm und Stammfuss sind ein Kegel; die Ovale behalten ihren Raster, weil jedes mehr als 6 mm breit ist."},
            "omitted": {"en": "Limbs, apples, leaves.", "de": "Äste, Äpfel, Blätter."},
        }
    )
    b = Bench(ASSET, FOLDER, 500)
    for name, (centre, radii, swatch, _, _) in crowns.items():
        b.ball(f"crown-{name}", "ld", centre, radii, swatch, "apple-leaf-sun")
    b.lathe("trunk", "trunk", (0, 0, 0), (0, 2.6, 0), [(0, 0), (0, 0.5), (0.4, 0.22), (2.6, 0.14), (2.6, 0)], "brown-black", "apple-bark")
    b.write(
        {
            "essence": {"en": "The pictogram tree in the round: three stacked balls on a turned trunk; four solids.", "de": "Der Piktogrammbaum als Körper: drei gestapelte Kugeln auf gedrechseltem Stamm; vier Körper."},
            "proportions": {"en": "Height 6.35 m, spread 6.8 by 6.15 m; the balls have the centres and radii of the ovals of 1:500.", "de": "Höhe 6,35 m, Ausdehnung 6,8 auf 6,15 m; die Kugeln haben Mittelpunkte und Radien der Ovale von 1:500."},
            "simplified": {"en": "Against 1:200: three balls on the leader bone, one trunk body.", "de": "Gegenüber 1:200: drei Kugeln am Knochen der Stammverlängerung, ein Stammkörper."},
            "omitted": {"en": "Limbs, apples, leaves.", "de": "Äste, Äpfel, Blätter."},
        }
    )


if __name__ == "__main__":
    makers = {"100": poster, "200": stencil, "500": pictogram}
    for name in sys.argv[1:] or list(makers):
        makers[name]()
