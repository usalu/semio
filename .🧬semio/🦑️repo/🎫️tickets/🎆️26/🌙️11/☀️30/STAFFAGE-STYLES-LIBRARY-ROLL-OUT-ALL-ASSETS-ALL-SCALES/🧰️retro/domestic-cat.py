"""🐈 Retro domestic cat at 1:100 and 1:200: every number set by hand per scale (rest-pose world metres with the pelvis at the origin: x ahead, y up, z left; turned limbs in the frame of their bone).

The asset draws no 1:500 (below the printable feature), so the rendition draws none either; its 1:500 is the 3D body alone.
Run: python3 domestic-cat.py [100 200 500]
"""
import sys

from board import Atelier, Bench

ASSET, FOLDER = "domestic-cat", "🐕️animals/domestic-cat"
E, F, P = "elevation", "front", "plan"
ALL = f"{E} {F} {P}"
FUR = "short-fur"


def spindle(length, r0, r1, nose=0.8):
    """🥕 A limb segment as a four-point lathe profile: a short nose over the joint, the taper, a short nose at the far end."""
    return [(-r0 * nose, 0), (0.0, r0), (length, r1), (length + r1 * nose, 0)]


def trunk(a, b, id, bone, sections, swatch, order):
    """🥖 One soft body of the trunk, the same sections in the drawing and in the round: (ahead, up), half depth, half width, squareness."""
    a.loft(ALL, id, bone, sections, swatch, order)
    b.soft(id, bone, [((x, y, 0), rx, ry, n) for (x, y), rx, ry, n in sections], swatch, FUR)


def poster():
    a = Atelier(ASSET, FOLDER, 100, pen=0.1)
    b = Bench(ASSET, FOLDER, 100)
    for side, s, d in (("f", 1, 0), ("n", -1, 3)):
        hind = lambda k: (k + d, 1 + k / 10, 1 + k / 10)
        fore = lambda k: (k + d, 3 + k / 10, 1 + k / 10)
        limbs = [
            (f"thigh-h{side}", f"thigh-h{side}", spindle(0.098, 0.04, 0.021), "mustard-flat", hind(1), "body"),
            (f"shank-h{side}", f"shank-h{side}", spindle(0.104, 0.021, 0.013), "mustard-flat", hind(0.9), "body"),
            (f"hock-h{side}", f"metatarsus-h{side}", spindle(0.07, 0.013, 0.011), "mustard-flat", hind(0.8), "body"),
            (f"paw-h{side}", f"paw-h{side}", [(-0.01, 0), (0.0, 0.014), (0.032, 0.014), (0.044, 0)], "cream", hind(0.85), "detail"),
            (f"shoulder-f{side}", f"scapula-f{side}", spindle(0.0665, 0.027, 0.022), "mustard-flat", fore(1), "body"),
            (f"upper-arm-f{side}", f"humerus-f{side}", spindle(0.09, 0.022, 0.016), "mustard-flat", fore(0.95), "body"),
            (f"forearm-f{side}", f"forearm-f{side}", spindle(0.0841, 0.016, 0.012), "mustard-flat", fore(0.9), "body"),
            (f"wrist-f{side}", f"metacarpus-f{side}", spindle(0.04, 0.012, 0.011), "mustard-flat", fore(0.8), "body"),
            (f"paw-f{side}", f"paw-f{side}", [(-0.01, 0), (0.0, 0.014), (0.03, 0.014), (0.042, 0)], "cream", fore(0.85), "detail"),
        ]
        for id, bone, profile, swatch, order, role in limbs:
            a.turned(ALL, id, bone, profile, swatch, order, role=role)
            b.turned(id, bone, profile, swatch, FUR, role=role)
        a.poly(F, f"eye-{side}", "head", [(s * 0.008, 0.046), (s * 0.021, 0.063), (s * 0.034, 0.058), (s * 0.021, 0.043)], "teal-flat", 5.2, role="detail")
        b.ball(f"eye-{side}", "head", (0.394, 0.052, s * 0.021), (0.014, 0.01, 0.01), "teal-flat", "cornea", role="detail")
        a.poly(F, f"ear-{side}", f"ear-{side}", [(s * 0.046, 0.058), (s * 0.038, 0.119), (s * 0.008, 0.074)], "mustard-flat", 4.8)
        a.poly(P, f"ear-{side}", f"ear-{side}", [(0.338, s * 0.046), (0.363, s * 0.03), (0.342, s * 0.008)], "mustard-flat", 5.4)
        b.plate_local(f"ear-{side}", f"ear-{side}", "yz", [(-0.016, s * 0.004), (0.012, s * -0.016), (0.008, s * 0.024)], -0.008, 0.049, "mustard-flat", FUR, taper=(1, 0))
    trunk(a, b, "rump", "pelvis", [((-0.04, -0.018), 0.022, 0.02, 2.4), ((-0.012, -0.03), 0.05, 0.042, 2.4), ((0.06, -0.035), 0.06, 0.05, 2.4)], "mustard-flat", (2, 1.5, 2))
    trunk(a, b, "loin", "lumbar", [((0.04, -0.034), 0.058, 0.05, 2.4), ((0.175, -0.046), 0.07, 0.06, 2.4)], "mustard-flat", (2.1, 2, 2.1))
    trunk(a, b, "ribs", "thorax-a", [((0.165, -0.046), 0.07, 0.06, 2.4), ((0.252, -0.05), 0.072, 0.059, 2.4), ((0.29, -0.046), 0.058, 0.05, 2.2), ((0.318, -0.042), 0.03, 0.028, 2.2)], "mustard-flat", (2.2, 2.2, 2.2))
    trunk(a, b, "neck", "neck", [((0.275, -0.045), 0.05, 0.04, 2.2), ((0.345, 0.03), 0.036, 0.032, 2.2), ((0.352, 0.04), 0.034, 0.03, 2.2)], "mustard-flat", (2.4, 3.6, 2.4))
    radii = [0.017, 0.0135, 0.012, 0.011, 0.0105, 0.01]
    lengths = [0.064, 0.064, 0.063, 0.059, 0.05]
    for i in range(5):
        swatch = "brown-black" if i == 4 else "mustard-flat"
        a.turned(ALL, f"tail-{i + 1}", f"tail-{i + 1}", spindle(lengths[i], radii[i], radii[i + 1]), swatch, (1.9 - i * 0.01, 0.5 - i * 0.01, 1.9 - i * 0.01))
        b.turned(f"tail-{i + 1}", f"tail-{i + 1}", spindle(lengths[i], radii[i], radii[i + 1]), swatch, FUR)
    for i, (bone, x, wide) in enumerate((("lumbar", 0.075, 0.0545), ("lumbar", 0.135, 0.059), ("thorax-a", 0.2, 0.062))):
        a.poly(E, f"stripe-{i + 1}", bone, [(x - 0.014, 0.026), (x + 0.014, 0.026), (x + 0.004, -0.03)], "brown-black", 2.6)
        a.poly(P, f"stripe-{i + 1}", bone, [(x - 0.014, -wide), (x + 0.014, -wide), (x + 0.014, wide), (x - 0.014, wide)], "brown-black", 2.6)
        b.along(f"stripe-{i + 1}", bone, [(x - 0.014, -0.004, 0.03, wide, 2.4), (x + 0.014, -0.004, 0.03, wide, 2.4)], "brown-black", FUR, role="texture")
    a.poly(E, "bib", "thorax-b", [(0.3, -0.02), (0.322, -0.06), (0.285, -0.108), (0.288, -0.06)], "cream", 2.5, role="texture")
    a.poly(F, "bib", "thorax-b", [(0.0, -0.012), (0.026, -0.055), (0.0, -0.108), (-0.026, -0.055)], "cream", 3.5, role="texture")
    b.ball("bib", "thorax-b", (0.302, -0.064, 0), (0.024, 0.044, 0.026), "cream", FUR, role="texture")
    a.poly(E, "head", "head", [(0.326, 0.03), (0.332, 0.062), (0.358, 0.082), (0.392, 0.074), (0.4295, 0.036), (0.424, 0.016), (0.398, 0.004), (0.35, -0.004)], "mustard-flat", 3)
    a.poly(F, "head", "head", [(-0.041, 0.058), (-0.03, 0.078), (0.0, 0.082), (0.03, 0.078), (0.041, 0.058), (0.03, 0.022), (0.0, -0.004), (-0.03, 0.022)], "mustard-flat", 5)
    a.poly(P, "head", "head", [(0.326, 0.0), (0.332, -0.032), (0.352, -0.041), (0.385, -0.034), (0.424, -0.012), (0.4295, 0.0), (0.424, 0.012), (0.385, 0.034), (0.352, 0.041), (0.332, 0.032)], "mustard-flat", 3)
    b.along("head", "head", [(0.326, 0.045, 0.014, 0.02, 2.2), (0.34, 0.042, 0.034, 0.036, 2.2), (0.358, 0.04, 0.042, 0.041, 2.2), (0.39, 0.036, 0.034, 0.031, 2.2), (0.4295, 0.029, 0.007, 0.006, 2)], "mustard-flat", FUR, fine=2)
    a.poly(E, "muzzle", "head", [(0.398, 0.045), (0.4295, 0.036), (0.424, 0.016), (0.398, 0.004), (0.385, 0.02)], "cream", 3.1, role="texture")
    a.poly(F, "muzzle", "head", [(-0.02, 0.03), (0.0, 0.04), (0.02, 0.03), (0.016, 0.008), (0.0, -0.002), (-0.016, 0.008)], "cream", 5.1, role="texture")
    a.poly(P, "muzzle", "head", [(0.398, -0.02), (0.424, -0.012), (0.4295, 0.0), (0.424, 0.012), (0.398, 0.02)], "cream", 3.1, role="texture")
    b.along("muzzle", "head", [(0.39, 0.022, 0.018, 0.019, 2.2), (0.412, 0.024, 0.019, 0.018, 2.2), (0.43, 0.027, 0.005, 0.005, 2)], "cream", FUR, role="texture")
    a.poly(E, "eye", "head", [(0.37, 0.05), (0.384, 0.062), (0.398, 0.052), (0.384, 0.042)], "teal-flat", 3.2, role="detail")
    a.poly(E, "ear-f", "ear-f", [(-0.008, -0.016), (0.049, 0.001), (-0.008, 0.01)], "mustard-flat", 2.8, world=False)
    a.poly(E, "ear-n", "ear-n", [(-0.008, -0.012), (0.049, 0.003), (-0.008, 0.014)], "mustard-flat", 3.4, world=False)
    a.write(
        {
            "essence": {"en": "Mid-century cat as a poster cut-out of 8 mm: a sleek mustard body on tapered legs, a wedge head with triangle ears and a teal almond eye, three dark saddle stripes and a dark tail tip, cream paws, bib and muzzle.", "de": "Katze der Jahrhundertmitte als Plakatschnitt von 8 mm: schlanker senfgelber Leib auf konischen Beinen, Keilkopf mit Dreiecksohren und petrolfarbenem Mandelauge, drei dunkle Sattelstreifen und dunkle Schwanzspitze, cremefarbene Pfoten, Latz und Schnauze."},
            "proportions": {"en": "Shoulder height, body length and width as measured; every joint of the rig stays where it is; the thinnest leg segment is 22 mm and the tail tip 20 mm so they print at 0.2 mm.", "de": "Schulterhöhe, Körperlänge und Breite wie gemessen; jedes Gelenk des Rigs bleibt an seinem Platz; das dünnste Beinsegment misst 22 mm und die Schwanzspitze 20 mm, damit sie mit 0,2 mm drucken."},
            "simplified": {"en": "Against 1:50: every limb segment is a four-point spindle, the head is a wedge of eight straight cuts, the eye a four-point almond, three stripes instead of four (plain bands in plan); everything is solid ink.", "de": "Gegenüber 1:50: jedes Gliedsegment ist eine Spindel aus vier Punkten, der Kopf ein Keil aus acht geraden Schnitten, das Auge eine Mandel aus vier Punkten, drei Streifen statt vier (im Grundriss einfache Bänder); alles ist Vollton."},
            "omitted": {"en": "Pupils, nose, chin, whiskers, inner ears, brow chevron; toes, claws, fur.", "de": "Pupillen, Nase, Kinn, Schnurrhaare, Ohrinneres, Stirnwinkel; Zehen, Krallen, Fell."},
        }
    )
    b.write(
        {
            "essence": {"en": "The poster cat in the round, like a glazed ceramic figure: a mustard body of four soft lofts, limbs and tail turned as spindles, a wedge head with pyramid ears and teal eye beads, three dark saddle hoops and a dark tail tip, cream paws, bib and muzzle.", "de": "Die Plakatkatze als Körper, wie eine glasierte Keramikfigur: senfgelber Leib aus vier weichen Lofts, Glieder und Schwanz als gedrechselte Spindeln, Keilkopf mit Pyramidenohren und petrolfarbenen Augenperlen, drei dunkle Sattelreifen und dunkle Schwanzspitze, cremefarbene Pfoten, Latz und Schnauze."},
            "proportions": {"en": "Exactly the soft bodies and turned spindles of the drawing of 1:100 on the joints of the rig.", "de": "Genau die weichen Körper und gedrechselten Spindeln der Zeichnung 1:100 an den Gelenken des Rigs."},
            "simplified": {"en": "Against 1:50: spindles without ball ends, head of five stations, three saddle hoops that surface from the back to the middle of the flank.", "de": "Gegenüber 1:50: Spindeln ohne Kugelenden, Kopf aus fünf Spanten, drei Sattelreifen, die vom Rücken bis zur Flankenmitte auftauchen."},
            "omitted": {"en": "Pupils, nose, chin, whiskers, inner ears; toes, claws, fur.", "de": "Pupillen, Nase, Kinn, Schnurrhaare, Ohrinneres; Zehen, Krallen, Fell."},
        }
    )


def stencil():
    a = Atelier(ASSET, FOLDER, 200, pen=0.07)
    b = Bench(ASSET, FOLDER, 200)
    for side, s, d in (("f", 1, 0), ("n", -1, 3)):
        hind = lambda k: (k + d, 1 + k / 10, 1 + k / 10)
        fore = lambda k: (k + d, 3 + k / 10, 1 + k / 10)
        limbs = [
            (f"thigh-h{side}", f"thigh-h{side}", spindle(0.098, 0.04, 0.024), hind(1)),
            (f"lower-h{side}", f"shank-h{side}", spindle(0.104, 0.024, 0.019), hind(0.9)),
            (f"foot-h{side}", f"metatarsus-h{side}", [(-0.015, 0), (0.0, 0.019), (0.086, 0.018), (0.086, 0)], hind(0.8)),
            (f"upper-f{side}", f"humerus-f{side}", [(-0.03, 0), (-0.005, 0.024), (0.09, 0.02), (0.105, 0)], fore(1)),
            (f"lower-f{side}", f"forearm-f{side}", spindle(0.0841, 0.02, 0.018), fore(0.9)),
            (f"foot-f{side}", f"metacarpus-f{side}", [(-0.012, 0), (0.0, 0.018), (0.054, 0.018), (0.054, 0)], fore(0.8)),
        ]
        for id, bone, profile, order in limbs:
            a.turned(ALL, id, bone, profile, "mustard-flat", order)
            b.turned(id, bone, profile, "mustard-flat", FUR)
        a.poly(F, f"ear-{side}", f"ear-{side}", [(s * 0.046, 0.058), (s * 0.038, 0.119), (s * 0.004, 0.07)], "mustard-flat", 4.8)
        a.poly(P, f"ear-{side}", f"ear-{side}", [(0.334, s * 0.046), (0.37, s * 0.028), (0.334, s * 0.008)], "mustard-flat", 5.4)
        b.plate_local(f"ear-{side}", f"ear-{side}", "yz", [(-0.018, s * 0.004), (0.016, s * -0.016), (0.01, s * 0.026)], -0.008, 0.049, "mustard-flat", FUR, taper=(1, 0))
    trunk(a, b, "hindbody", "lumbar", [((-0.04, -0.02), 0.024, 0.022, 2.4), ((0.0, -0.032), 0.054, 0.046, 2.4), ((0.175, -0.046), 0.07, 0.06, 2.4)], "mustard-flat", (2.1, 2, 2.1))
    trunk(a, b, "chest", "thorax-b", [((0.165, -0.046), 0.07, 0.06, 2.4), ((0.26, -0.05), 0.07, 0.058, 2.4), ((0.318, -0.042), 0.03, 0.028, 2.2)], "mustard-flat", (2.2, 2.2, 2.2))
    trunk(a, b, "neck", "neck", [((0.28, -0.04), 0.048, 0.04, 2.2), ((0.35, 0.035), 0.036, 0.032, 2.2)], "mustard-flat", (2.4, 3.6, 2.4))
    radii = [0.02, 0.019, 0.018, 0.018, 0.018, 0.018]
    lengths = [0.064, 0.064, 0.063, 0.059, 0.05]
    for i in range(5):
        swatch = "brown-black" if i == 4 else "mustard-flat"
        a.turned(ALL, f"tail-{i + 1}", f"tail-{i + 1}", spindle(lengths[i], radii[i], radii[i + 1], 0.5), swatch, (1.9 - i * 0.01, 0.5 - i * 0.01, 1.9 - i * 0.01))
        b.turned(f"tail-{i + 1}", f"tail-{i + 1}", spindle(lengths[i], radii[i], radii[i + 1], 0.5), swatch, FUR)
    for i, (x, wide) in enumerate(((0.085, 0.055), (0.15, 0.06))):
        a.poly(E, f"stripe-{i + 1}", "lumbar", [(x - 0.018, 0.026), (x + 0.018, 0.026), (x + 0.005, -0.03)], "brown-black", 2.6)
        a.poly(P, f"stripe-{i + 1}", "lumbar", [(x - 0.018, -wide), (x + 0.018, -wide), (x + 0.018, wide), (x - 0.018, wide)], "brown-black", 2.6)
        b.along(f"stripe-{i + 1}", "lumbar", [(x - 0.018, -0.004, 0.03, wide, 2.4), (x + 0.018, -0.004, 0.03, wide, 2.4)], "brown-black", FUR, role="texture")
    a.poly(E, "head", "head", [(0.326, 0.03), (0.34, 0.075), (0.385, 0.078), (0.4295, 0.034), (0.41, 0.005), (0.35, -0.004)], "mustard-flat", 3)
    a.poly(F, "head", "head", [(-0.041, 0.058), (-0.03, 0.08), (0.03, 0.08), (0.041, 0.058), (0.022, 0.0), (-0.022, 0.0)], "mustard-flat", 5)
    a.poly(P, "head", "head", [(0.326, 0.0), (0.335, -0.036), (0.37, -0.041), (0.4295, 0.0), (0.37, 0.041), (0.335, 0.036)], "mustard-flat", 3)
    b.along("head", "head", [(0.326, 0.045, 0.016, 0.022, 2.2), (0.352, 0.04, 0.041, 0.041, 2.2), (0.39, 0.036, 0.034, 0.03, 2.2), (0.4295, 0.03, 0.008, 0.007, 2)], "mustard-flat", FUR)
    a.poly(E, "ear-f", "ear-f", [(-0.008, -0.018), (0.049, 0.0), (-0.008, 0.018)], "mustard-flat", 2.8, world=False)
    a.poly(E, "ear-n", "ear-n", [(-0.008, -0.016), (0.049, 0.002), (-0.008, 0.02)], "mustard-flat", 3.4, world=False)
    a.write(
        {
            "essence": {"en": "Mid-century cat as a stencil of 4 mm: a mustard body on stout tapered legs, a wedge head with two triangle ears, two dark saddle stripes and a dark tail tip.", "de": "Katze der Jahrhundertmitte als Schablone von 4 mm: senfgelber Leib auf kräftigen konischen Beinen, Keilkopf mit zwei Dreiecksohren, zwei dunkle Sattelstreifen und dunkle Schwanzspitze."},
            "proportions": {"en": "Shoulder height, body length and width as measured; legs and tail are drawn 36 to 40 mm thick (0.18 to 0.2 mm on paper), the ears 36 mm at the base; the joints of the rig stay where they are.", "de": "Schulterhöhe, Körperlänge und Breite wie gemessen; Beine und Schwanz sind 36 bis 40 mm dick gezeichnet (0,18 bis 0,2 mm auf dem Papier), die Ohren am Ansatz 36 mm; die Gelenke des Rigs bleiben an ihrem Platz."},
            "simplified": {"en": "Against 1:100: the trunk is two bodies (hindbody on the loin, chest), each leg three segments that reach the ground without a paw of their own, the shoulder is the head of the upper arm, the head a wedge of six cuts; two inks, both solid.", "de": "Gegenüber 1:100: der Rumpf besteht aus zwei Körpern (Hinterleib an der Lende, Brust), jedes Bein aus drei Segmenten, die ohne eigene Pfote bis zum Boden reichen, die Schulter ist der Kopf des Oberarms, der Kopf ein Keil aus sechs Schnitten; zwei Farben, beide im Vollton."},
            "omitted": {"en": "Eyes, muzzle, bib, cream paws, the third stripe; everything finer.", "de": "Augen, Schnauze, Latz, cremefarbene Pfoten, der dritte Streifen; alles Feinere."},
        }
    )
    b.write(
        {
            "essence": {"en": "The stencil cat in the round: two soft trunk bodies and a neck, twelve stout spindles as legs, five as tail with a dark tip, a wedge head with pyramid ears, two saddle hoops.", "de": "Die Schablonenkatze als Körper: zwei weiche Rumpfkörper und ein Hals, zwölf kräftige Spindeln als Beine, fünf als Schwanz mit dunkler Spitze, Keilkopf mit Pyramidenohren, zwei Sattelreifen."},
            "proportions": {"en": "Exactly the soft bodies and spindles of the drawing of 1:200; nothing thinner than 36 mm.", "de": "Genau die weichen Körper und Spindeln der Zeichnung 1:200; nichts dünner als 36 mm."},
            "simplified": {"en": "Against 1:100: no paws, shoulders, rump or ribs of their own, head of four stations.", "de": "Gegenüber 1:100: keine eigenen Pfoten, Schultern, kein eigenes Hinterteil und keine eigenen Rippen, Kopf aus vier Spanten."},
            "omitted": {"en": "Eyes, muzzle, bib, cream paws; everything finer.", "de": "Augen, Schnauze, Latz, cremefarbene Pfoten; alles Feinere."},
        }
    )


def pictogram():
    b = Bench(ASSET, FOLDER, 500)
    for side in ("f", "n"):
        limbs = [
            (f"thigh-h{side}", f"thigh-h{side}", [(-0.03, 0), (0.0, 0.04), (0.098, 0.028), (0.115, 0)]),
            (f"lower-h{side}", f"shank-h{side}", [(-0.02, 0), (0.0, 0.028), (0.104, 0.025), (0.12, 0)]),
            (f"foot-h{side}", f"metatarsus-h{side}", [(-0.018, 0), (0.0, 0.025), (0.086, 0.025), (0.086, 0)]),
            (f"upper-f{side}", f"humerus-f{side}", [(-0.03, 0), (-0.005, 0.03), (0.09, 0.026), (0.108, 0)]),
            (f"lower-f{side}", f"forearm-f{side}", [(-0.018, 0), (0.0, 0.026), (0.0841, 0.025), (0.1, 0)]),
            (f"foot-f{side}", f"metacarpus-f{side}", [(-0.015, 0), (0.0, 0.025), (0.054, 0.025), (0.054, 0)]),
        ]
        for id, bone, profile in limbs:
            b.turned(id, bone, profile, "mustard-flat", FUR)
        s = 1 if side == "f" else -1
        b.plate_local(f"ear-{side}", f"ear-{side}", "yz", [(-0.02, s * 0.002), (0.02, s * -0.018), (0.012, s * 0.03)], -0.008, 0.049, "mustard-flat", FUR, taper=(1, 0))
    b.soft("hindbody", "lumbar", [((-0.04, -0.02, 0), 0.026, 0.024, 2.4), ((0.0, -0.032, 0), 0.054, 0.046, 2.4), ((0.175, -0.046, 0), 0.07, 0.06, 2.4)], "mustard-flat", FUR)
    b.soft("chest", "thorax-b", [((0.165, -0.046, 0), 0.07, 0.06, 2.4), ((0.27, -0.05, 0), 0.068, 0.056, 2.4), ((0.318, -0.042, 0), 0.03, 0.028, 2.2)], "mustard-flat", FUR)
    b.soft("neck", "neck", [((0.28, -0.04, 0), 0.05, 0.042, 2.2), ((0.35, 0.035, 0), 0.038, 0.034, 2.2)], "mustard-flat", FUR)
    b.along("head", "head", [(0.326, 0.045, 0.018, 0.024, 2.2), (0.355, 0.04, 0.041, 0.041, 2.2), (0.4295, 0.03, 0.012, 0.01, 2)], "mustard-flat", FUR)
    lengths = [0.064, 0.064, 0.063, 0.059, 0.05]
    for i in range(5):
        b.turned(f"tail-{i + 1}", f"tail-{i + 1}", [(-0.012, 0), (0.0, 0.024 if i == 0 else 0.022), (lengths[i], 0.022), (lengths[i] + 0.012, 0)], "brown-black" if i > 2 else "mustard-flat", FUR)
    b.write(
        {
            "essence": {"en": "The pictogram cat in the round (the drawing of 1:500 does not exist: 1.5 mm on paper): two soft trunk bodies and a neck, twelve stout spindles as legs, a three-station wedge head with pyramid ears, a tail of five spindles whose last two are dark.", "de": "Die Piktogrammkatze als Körper (die Zeichnung 1:500 gibt es nicht: 1,5 mm auf dem Papier): zwei weiche Rumpfkörper und ein Hals, zwölf kräftige Spindeln als Beine, ein Keilkopf aus drei Spanten mit Pyramidenohren, ein Schwanz aus fünf Spindeln, deren letzte zwei dunkel sind."},
            "proportions": {"en": "Shoulder height, body length and width of the realistic body of 1:500; legs 50 to 56 mm thick, tail 44 mm, ears 40 mm at the base; every joint of the rig stays where it is.", "de": "Schulterhöhe, Körperlänge und Breite des realistischen Körpers von 1:500; Beine 50 bis 56 mm dick, Schwanz 44 mm, Ohren am Ansatz 40 mm; jedes Gelenk des Rigs bleibt an seinem Platz."},
            "simplified": {"en": "Against 1:200: no stripes, the dark tail tip is two segments long (0.11 m) so it still reads, head of three stations, stouter spindles.", "de": "Gegenüber 1:200: keine Streifen, die dunkle Schwanzspitze ist zwei Segmente lang (0,11 m), damit sie noch lesbar ist, Kopf aus drei Spanten, kräftigere Spindeln."},
            "omitted": {"en": "Stripes, eyes, muzzle, bib, paws; everything finer.", "de": "Streifen, Augen, Schnauze, Latz, Pfoten; alles Feinere."},
        }
    )


if __name__ == "__main__":
    makers = {"100": poster, "200": stencil, "500": pictogram}
    for name in sys.argv[1:] or list(makers):
        makers[name]()
