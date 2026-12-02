"""🐈 Domestic cat in aquarell at 1:100 and 1:200, and as a 3D body alone at 1:500 (the realistic cat has no 1:500 drawing: too small to print): a ginger tabby of outline-free ochre bodies on the bones, far legs in warm sienna, a belly shade, saddle stripes, a paper bib and a few graphite strokes for the contour. Every section is placed by hand; the same sections are the 2D soft body and the 3D solid."""
from board import *

PATH = "🐕️animals/domestic-cat"
FUR, WARM, STRIPE, EYE = "yellow-ochre-pale", "burnt-sienna-pale", "burnt-sienna", "sepia"
COAT = "short-fur"
SIDES = (("f", WARM, 0.75, 1), ("n", FUR, 0.85, 6))


class Cat:
    """🧶 One cat at one scale: every soft body is a wash without a line on the sheet and, with the same sections, a solid of the body."""

    def __init__(self, scale):
        self.s, self.solids = Sheet(PATH, scale, lift=0.23511), []

    def part(self, id, bone, sections, swatch, tone, z, views=ALL, cap=None, shade=False, solid=True):
        self.s.loft(id, bone, sections, swatch, tone, z, views=views, line=False, cap=cap)
        if solid:
            self.solids.append(soft(id, bone, COAT, swatch, sections, role="texture" if shade else "body", tone=tone, flow=3, tips=True if cap is None else cap))


def cat_100():
    c = Cat(100)
    s = c.s
    leg = {
        "thigh": [(-0.01, -0.005, 0, 0.04, 0.022), (0.045, -0.008, 0, 0.038, 0.024), (0.1, 0, 0, 0.02, 0.017)],
        "shank": [(0.0, 0, 0, 0.02, 0.016), (0.104, 0, 0, 0.014, 0.014)],
        "metatarsus": [(0, 0, 0, 0.014, 0.014), (0.07, 0, 0, 0.013, 0.014)],
        "scapula": [(0.0, 0, 0, 0.026, 0.013), (0.066, 0, 0, 0.026, 0.015)],
        "humerus": [(0, 0, 0, 0.024, 0.015), (0.09, 0, 0, 0.017, 0.014)],
        "forearm": [(0, 0, 0, 0.017, 0.014), (0.084, 0, 0, 0.013, 0.013)],
        "metacarpus": [(0, 0, 0, 0.013, 0.013), (0.04, 0, 0, 0.013, 0.014)],
    }
    for side, swatch, tone, z in SIDES:
        for part in ("thigh", "shank", "metatarsus"):
            c.part(f"{part}-h{side}", f"{part}-h{side}", leg[part], swatch, tone, z)
        for part in ("scapula", "humerus", "forearm", "metacarpus"):
            c.part(f"{part}-f{side}", f"{part}-f{side}", leg[part], swatch, tone, z)
        c.part(f"paw-h{side}", f"paw-h{side}", [(0.0, 0.004, 0, 0.01, 0.014), (0.03, 0.001, 0, 0.009, 0.013)], swatch, tone, z + 0.1)
        c.part(f"paw-f{side}", f"paw-f{side}", [(0.0, 0.004, 0, 0.01, 0.014), (0.026, 0.001, 0, 0.009, 0.013)], swatch, tone, z + 0.1)
    for i, (bone, r0, r1, length) in enumerate((("tail-1", 0.019, 0.017, 0.064), ("tail-2", 0.017, 0.016, 0.064), ("tail-3", 0.016, 0.015, 0.063), ("tail-4", 0.015, 0.014, 0.059))):
        c.part(f"tail-{i}", bone, [(0, 0, 0, r0, r0), (length, 0, 0, r1, r1)], FUR, 0.85, 2)
    c.part("tail-tip", "tail-5", [(0, 0, 0, 0.014, 0.014), (0.046, 0, 0, 0.011, 0.011)], FUR, 0.85, 2)
    c.part("tail-ring", "tail-4", [(0.01, 0, 0, 0.017, 0.017), (0.035, 0, 0, 0.016, 0.016)], STRIPE, 0.5, 2.1, shade=True)
    c.part("rump", "pelvis", [(-0.02, -0.032, 0, 0.06, 0.046), (0.06, -0.045, 0, 0.064, 0.052)], FUR, 0.85, 3)
    c.part("loin", "lumbar", [(-0.03, -0.052, 0, 0.062, 0.052), (0.06, -0.059, 0, 0.07, 0.062), (0.15, -0.062, 0, 0.07, 0.06)], FUR, 0.85, 3)
    c.part("ribs", "thorax-a", [(-0.02, -0.056, 0, 0.07, 0.06), (0.08, -0.045, 0, 0.066, 0.056)], FUR, 0.85, 3)
    c.part("chest", "thorax-b", [(0.0, -0.045, 0, 0.066, 0.054), (0.062, -0.03, 0, 0.05, 0.044)], FUR, 0.85, 3)
    c.part("neck", "neck", [(-0.01, 0.0, 0, 0.05, 0.036), (0.075, 0.002, 0, 0.036, 0.032)], FUR, 0.85, 3.2)
    c.part("belly-shade", "lumbar", [(0.0, -0.105, 0, 0.032, 0.045), (0.14, -0.108, 0, 0.034, 0.048)], WARM, 0.75, 3.3, views=(E_, F_), shade=True)
    c.part("flank-shade", "lumbar", [(0.0, -0.05, -0.034, 0.05, 0.02), (0.14, -0.05, -0.036, 0.05, 0.02)], WARM, 0.75, 3.3, views=(P_,), solid=False)
    for i, u in enumerate((0.03, 0.1)):
        c.part(f"stripe-{i}", "lumbar", [(u, -0.02, 0, 0.04, 0.058), (u + 0.02, -0.02, 0, 0.04, 0.058)], STRIPE, 0.5, 3.4, views=(E_, P_), cap=(0.008, 0.008), shade=True)
    c.part("bib", "thorax-b", [(0.035, -0.066, 0, 0.026, 0.034), (0.074, -0.046, 0, 0.026, 0.03)], "paper", 0.95, 3.5, shade=True)
    c.part("head", "head", [(-0.008, 0.002, 0, 0.03, 0.03), (0.025, 0.004, 0, 0.041, 0.04), (0.06, -0.004, 0, 0.032, 0.034), (0.086, -0.012, 0, 0.014, 0.018)], FUR, 0.85, 4)
    c.part("muzzle", "head", [(0.064, -0.017, 0, 0.015, 0.02), (0.09, -0.016, 0, 0.011, 0.015)], "paper", 0.95, 4.1, shade=True)
    for side, z in (("f", 3.9), ("n", 4.2)):
        c.part(f"ear-{side}", f"ear-{side}", [(0.0, 0.0, 0, 0.014, 0.016), (0.052, 0.0, 0, 0.003, 0.004)], FUR, 0.85, z, cap=(0.004, 0))

    s.ground(E_, "ground-wash-hind", "paw-hn", [(-0.05, 0.005), (0.0, 0.009), (0.075, -0.003), (0.02, -0.012), (-0.04, -0.008)])
    s.ground(E_, "ground-wash-fore", "paw-fn", [(0.2, 0.005), (0.25, 0.009), (0.33, -0.003), (0.27, -0.012), (0.21, -0.008)])
    s.glaze(E_, "eye", "head", ring(0.392, 0.283, [0.009, 0.008, 0.009, 0.0085, 0.009, 0.0082]), EYE, 0.25, 6.9)
    s.pencil(E_, "back-line", "lumbar", [(-0.03, 0.252), (0.1, 0.268), (0.25, 0.256)], 7)
    s.pencil(E_, "belly-line", "lumbar", [(0.07, 0.135), (0.16, 0.121), (0.26, 0.124)], 7)
    s.pencil(E_, "brow-line", "head", [(0.365, 0.312), (0.418, 0.285), (0.43, 0.264), (0.395, 0.235)], 7)
    s.pencil(E_, "ear-line", "ear-n", [(0.338, 0.303), (0.36, 0.356), (0.366, 0.302)], 7, curve=False)

    s.ground(F_, "ground-wash-near", "paw-fn", [(-0.07, 0.005), (-0.03, 0.009), (0.0, 0.002), (-0.02, -0.012), (-0.06, -0.008)])
    s.ground(F_, "ground-wash-far", "paw-ff", [(0.01, 0.005), (0.04, 0.009), (0.08, 0.002), (0.06, -0.012), (0.02, -0.008)])
    s.glaze(F_, "eye-n", "head", ring(-0.017, 0.283, [0.009, 0.008, 0.009, 0.0085, 0.009, 0.0082]), EYE, 0.25, 6.9)
    s.glaze(F_, "eye-f", "head", ring(0.017, 0.283, [0.009, 0.0082, 0.009, 0.008, 0.009, 0.0085]), EYE, 0.25, 6.9)
    s.pencil(F_, "head-line", "head", [(-0.04, 0.27), (-0.03, 0.305), (0.0, 0.316), (0.03, 0.305), (0.04, 0.27), (0.0, 0.232)], 7, closed=True)
    s.pencil(F_, "whisker-n", "head", [(-0.02, 0.252), (-0.045, 0.25), (-0.062, 0.256)], 7)
    s.pencil(F_, "whisker-f", "head", [(0.02, 0.252), (0.045, 0.25), (0.062, 0.256)], 7)

    s.ground(P_, "ground-wash-hind", "paw-hn", [(-0.02, -0.05), (0.02, -0.066), (0.055, -0.05), (0.045, -0.032), (0.02, -0.046)])
    s.ground(P_, "ground-wash-fore", "paw-fn", [(0.233, -0.05), (0.273, -0.066), (0.308, -0.05), (0.298, -0.032), (0.273, -0.046)])
    s.pencil(P_, "flank-line-f", "lumbar", [(-0.02, 0.045), (0.15, 0.063), (0.3, 0.045)], 7)
    s.pencil(P_, "flank-line-n", "lumbar", [(-0.02, -0.045), (0.15, -0.063), (0.3, -0.045)], 7)
    s.pencil(P_, "head-line", "head", [(0.33, 0.0), (0.36, 0.04), (0.41, 0.025), (0.429, 0.0), (0.41, -0.025), (0.36, -0.04)], 7, closed=True)

    c.solids += [
        blob("eye-n", "head", "cornea", EYE, (0.053, 0.0165, -0.031), (0.008, 0.008, 0.006), role="detail", tone=0.25),
        blob("eye-f", "head", "cornea", EYE, (0.053, 0.0165, 0.031), (0.008, 0.008, 0.006), role="detail", tone=0.25),
    ]
    s.body(c.solids)
    s.decisions = {
        "essence": text("The cat at half the size, under 8 mm long: outline-free yellow-ochre bodies on the bones with two placed sections each, the far legs in warm sienna, one belly shade, two saddle stripes and a tail ring in burnt sienna, a paper bib and muzzle, one sepia eye dot. Four graphite strokes (back, belly, brow, ear) carry the contour. Two ultramarine puddles under the near paws.", "Die Katze in halber Größe, unter 8 mm lang: umrisslose Körper in gelbem Ocker auf den Knochen mit je zwei gesetzten Schnitten, die fernen Läufe in warmer Siena, ein Bauchschatten, zwei Sattelstreifen und ein Schwanzring in gebrannter Siena, Latz und Schnauze aus Papier, ein Sepia-Augenpunkt. Vier Graphitstriche (Rücken, Bauch, Stirn, Ohr) tragen den Umriss. Zwei Ultramarin-Pfützen unter den nahen Pfoten."),
        "proportions": text("0.76 m from nose to tail tip, 0.35 m to the ear tips, 0.125 m wide. The lower legs are painted 26 to 28 mm wide instead of 20 to 22 mm, the eye 17 mm.", "0,76 m von der Nase bis zur Schwanzspitze, 0,35 m bis zu den Ohrspitzen, 0,125 m breit. Die unteren Läufe sind 26 bis 28 mm breit gemalt statt 20 bis 22 mm, das Auge 17 mm."),
        "simplified": text("Socks are fur-coloured paws; two of five stripes and one of three tail rings are left, each wider; the ears have no pink; the contour is 4 strokes instead of 29.", "Die Socken sind fellfarbene Pfoten; zwei von fünf Streifen und einer von drei Schwanzringen bleiben, jeder breiter; die Ohren haben kein Rosa; der Umriss besteht aus 4 Strichen statt 29."),
        "omitted": text("Nose dot, inner ears, paper socks, jaw, haunch, hock and tail strokes, mouth.", "Nasenpunkt, Innenohren, Papiersocken, Kiefer-, Keulen-, Sprunggelenk- und Schwanzstriche, Maul."),
    }
    s.volume_decisions = {
        "essence": text("Thirty-nine soft bodies, the sections of the 1:100 drawing: one ochre body per bone, far legs in warm sienna, belly shade below the loin, two saddle stripes and a tail ring standing a few millimetres proud, paper bib and muzzle, two eye dots.", "Neununddreissig weiche Körper, die Schnitte der Zeichnung 1:100: ein Ockerkörper je Knochen, ferne Läufe in warmer Siena, Bauchschatten unter der Lende, zwei Sattelstreifen und ein Schwanzring, die wenige Millimeter vorstehen, Latz und Schnauze aus Papier, zwei Augenpunkte."),
        "proportions": text("As the 1:100 drawing; markings proud by 2 to 9 mm.", "Wie die Zeichnung 1:100; Zeichnungen stehen 2 bis 9 mm vor."),
        "simplified": text("Two placed sections per body; no solid spans a joint.", "Zwei gesetzte Schnitte je Körper; kein Körper überspannt ein Gelenk."),
        "omitted": text("Whiskers, nose, inner ears; the ground puddles (paint on the paper).", "Schnurrhaare, Nase, Innenohren; die Bodenpfützen (Farbe auf dem Papier)."),
    }
    s.write()


def cat_200():
    c = Cat(200)
    s = c.s
    for side, swatch, tone, z in SIDES:
        c.part(f"thigh-h{side}", f"thigh-h{side}", [(-0.01, -0.005, 0, 0.04, 0.024), (0.1, 0, 0, 0.022, 0.019)], swatch, tone, z)
        c.part(f"shank-h{side}", f"shank-h{side}", [(0.0, 0, 0, 0.021, 0.018), (0.104, 0, 0, 0.017, 0.017)], swatch, tone, z)
        c.part(f"metatarsus-h{side}", f"metatarsus-h{side}", [(0, 0, 0, 0.017, 0.017), (0.082, 0, 0, 0.016, 0.017)], swatch, tone, z, cap=(0.008, 0.005))
        c.part(f"upper-f{side}", f"humerus-f{side}", [(-0.03, 0.01, 0, 0.03, 0.018), (0.09, 0, 0, 0.019, 0.017)], swatch, tone, z)
        c.part(f"forearm-f{side}", f"forearm-f{side}", [(0, 0, 0, 0.019, 0.017), (0.128, 0.004, 0, 0.016, 0.017)], swatch, tone, z, cap=(0.008, 0.006))
    for i, (bone, r0, r1, length) in enumerate((("tail-1", 0.02, 0.019, 0.064), ("tail-2", 0.019, 0.018, 0.064), ("tail-3", 0.018, 0.018, 0.063), ("tail-4", 0.018, 0.017, 0.059))):
        c.part(f"tail-{i}", bone, [(0, 0, 0, r0, r0), (length, 0, 0, r1, r1)], FUR, 0.85, 2)
    c.part("tail-tip", "tail-5", [(0, 0, 0, 0.017, 0.017), (0.044, 0, 0, 0.014, 0.014)], FUR, 0.85, 2)
    c.part("rump", "pelvis", [(-0.02, -0.032, 0, 0.06, 0.046), (0.06, -0.045, 0, 0.064, 0.052)], FUR, 0.85, 3)
    c.part("loin", "lumbar", [(-0.03, -0.052, 0, 0.062, 0.052), (0.15, -0.062, 0, 0.07, 0.061)], FUR, 0.85, 3)
    c.part("chest", "thorax-a", [(-0.02, -0.056, 0, 0.07, 0.06), (0.08, -0.046, 0, 0.066, 0.056), (0.125, -0.07, 0, 0.05, 0.046)], FUR, 0.85, 3)
    c.part("neck", "neck", [(-0.01, 0.0, 0, 0.05, 0.036), (0.075, 0.002, 0, 0.036, 0.032)], FUR, 0.85, 3.2)
    c.part("belly-shade", "lumbar", [(0.0, -0.108, 0, 0.034, 0.046), (0.14, -0.112, 0, 0.036, 0.048)], WARM, 0.75, 3.3, views=(E_, F_), shade=True)
    c.part("stripe", "lumbar", [(0.05, -0.02, 0, 0.042, 0.058), (0.09, -0.02, 0, 0.042, 0.058)], STRIPE, 0.5, 3.4, views=(E_, P_), cap=(0.01, 0.01), shade=True)
    c.part("bib", "thorax-b", [(0.035, -0.066, 0, 0.028, 0.036), (0.074, -0.046, 0, 0.028, 0.032)], "paper", 0.95, 3.5, shade=True)
    c.part("head", "head", [(-0.008, 0.002, 0, 0.03, 0.03), (0.03, 0.004, 0, 0.041, 0.04), (0.086, -0.012, 0, 0.016, 0.02)], FUR, 0.85, 4)
    for side, z in (("f", 3.9), ("n", 4.2)):
        c.part(f"ear-{side}", f"ear-{side}", [(0.0, 0.0, 0, 0.015, 0.017), (0.052, 0.0, 0, 0.004, 0.005)], FUR, 0.85, z, cap=(0.004, 0))

    s.ground(E_, "ground-wash-hind", "paw-hn", [(-0.06, 0.008), (0.0, 0.014), (0.08, -0.004), (0.02, -0.02), (-0.05, -0.012)])
    s.ground(E_, "ground-wash-fore", "paw-fn", [(0.19, 0.008), (0.25, 0.014), (0.33, -0.004), (0.27, -0.02), (0.2, -0.012)])
    s.pencil(E_, "back-line", "lumbar", [(-0.03, 0.252), (0.1, 0.268), (0.25, 0.256)], 7)
    s.pencil(E_, "belly-line", "lumbar", [(0.07, 0.135), (0.16, 0.12), (0.26, 0.124)], 7)
    s.ground(F_, "ground-wash", "paw-fn", [(-0.07, 0.008), (0.0, 0.014), (0.09, 0.002), (0.04, -0.02), (-0.06, -0.012)])
    s.pencil(F_, "head-line", "head", [(-0.04, 0.27), (-0.03, 0.305), (0.0, 0.316), (0.03, 0.305), (0.04, 0.27), (0.0, 0.232)], 7, closed=True)
    s.ground(P_, "ground-wash", "paw-fn", [(0.0, -0.06), (0.15, -0.085), (0.31, -0.06), (0.3, -0.03), (0.15, -0.066)])
    s.pencil(P_, "flank-line-f", "lumbar", [(-0.02, 0.045), (0.15, 0.063), (0.3, 0.045)], 7)
    s.pencil(P_, "flank-line-n", "lumbar", [(-0.02, -0.045), (0.15, -0.063), (0.3, -0.045)], 7)
    s.body(c.solids)
    s.decisions = {
        "essence": text("A quarter of the size, under 4 mm long: an ochre trunk of three bodies, head, neck and two ear touches, a tail of five short strokes, four leg strokes with the far pair in warm sienna, one belly shade, one burnt-sienna saddle stripe and the paper bib as the only light. Two graphite strokes for back and belly. One ultramarine puddle under the paws.", "Ein Viertel der Größe, unter 4 mm lang: ein Ockerrumpf aus drei Körpern, Kopf, Hals und zwei Ohrtupfer, ein Schwanz aus fünf kurzen Strichen, vier Laufstriche mit dem fernen Paar in warmer Siena, ein Bauchschatten, ein Sattelstreifen in gebrannter Siena und der Papierlatz als einziges Licht. Zwei Graphitstriche für Rücken und Bauch. Eine Ultramarin-Pfütze unter den Pfoten."),
        "proportions": text("0.76 m long, 0.35 m high, 0.125 m wide; legs and tail are painted 34 to 40 mm wide (0.17 to 0.2 mm on paper) instead of 20 to 38 mm.", "0,76 m lang, 0,35 m hoch, 0,125 m breit; Läufe und Schwanz sind 34 bis 40 mm breit gemalt (0,17 bis 0,2 mm auf dem Papier) statt 20 bis 38 mm."),
        "simplified": text("Scapula and upper arm are one stroke, forearm and metacarpus one stroke down to the floor, the paws are the ends of the strokes; ribs and chest are one body; the muzzle merges into the head.", "Schulterblatt und Oberarm sind ein Strich, Unterarm und Mittelhand ein Strich bis zum Boden, die Pfoten sind die Strichenden; Rippen und Brust sind ein Körper; die Schnauze geht im Kopf auf."),
        "omitted": text("Eyes, muzzle light, paws, tail rings, four stripes, whiskers, brow and ear strokes.", "Augen, Schnauzenlicht, Pfoten, Schwanzringe, vier Streifen, Schnurrhaare, Stirn- und Ohrstriche."),
    }
    s.volume_decisions = {
        "essence": text("Twenty-five soft bodies, the sections of the 1:200 drawing: three trunk bodies, neck, head, two ears, five tail strokes, ten leg strokes (far ones in warm sienna), the belly shade, one saddle stripe proud on the back and the paper bib.", "Fünfundzwanzig weiche Körper, die Schnitte der Zeichnung 1:200: drei Rumpfkörper, Hals, Kopf, zwei Ohren, fünf Schwanzstriche, zehn Laufstriche (die fernen in warmer Siena), der Bauchschatten, ein Sattelstreifen, der am Rücken vorsteht, und der Papierlatz."),
        "proportions": text("As the 1:200 drawing; stripe and belly shade proud by 8 to 12 mm.", "Wie die Zeichnung 1:200; Streifen und Bauchschatten stehen 8 bis 12 mm vor."),
        "simplified": text("Two placed sections per body; the lower fore leg does not bend at the wrist.", "Zwei gesetzte Schnitte je Körper; der untere Vorderlauf beugt nicht im Handgelenk."),
        "omitted": text("Eyes, paws, muzzle; the ground puddle (paint on the paper).", "Augen, Pfoten, Schnauze; die Bodenpfütze (Farbe auf dem Papier)."),
    }
    s.write()


def cat_500():
    c = Cat(500)
    s = c.s

    def body(id, bone, sections, swatch, tone, cap=None, shade=False):
        c.solids.append(soft(id, bone, COAT, swatch, sections, role="texture" if shade else "body", tone=tone, flow=3, tips=True if cap is None else cap))

    for side, swatch, tone, z in SIDES:
        body(f"hind-{side}", f"thigh-h{side}", [(-0.01, -0.005, 0, 0.04, 0.024), (0.1, -0.055, 0, 0.024, 0.02), (0.198, -0.108, 0, 0.018, 0.018)], swatch, tone)
        body(f"fore-{side}", f"humerus-f{side}", [(-0.02, 0.0, 0, 0.03, 0.018), (0.07, 0.05, 0, 0.022, 0.018), (0.157, 0.11, 0, 0.018, 0.018)], swatch, tone)
    body("tail-root", "tail-1", [(0, 0, 0, 0.02, 0.02), (0.127, -0.01, 0, 0.018, 0.018)], FUR, 0.85)
    body("tail-end", "tail-3", [(0, 0, 0, 0.018, 0.018), (0.171, 0.005, 0, 0.014, 0.014)], FUR, 0.85)
    body("trunk", "lumbar", [(-0.075, -0.04, 0, 0.058, 0.046), (0.0, -0.054, 0, 0.064, 0.056), (0.15, -0.062, 0, 0.07, 0.061), (0.26, -0.07, 0, 0.058, 0.05)], FUR, 0.85)
    body("drop", "lumbar", [(0.0, -0.11, 0, 0.036, 0.046), (0.16, -0.114, 0, 0.038, 0.048)], WARM, 0.75, shade=True)
    body("neck", "neck", [(-0.01, 0.0, 0, 0.05, 0.036), (0.075, 0.002, 0, 0.036, 0.032)], FUR, 0.85)
    body("head", "head", [(-0.008, 0.002, 0, 0.03, 0.03), (0.03, 0.004, 0, 0.041, 0.04), (0.086, -0.012, 0, 0.016, 0.02)], FUR, 0.85)
    for side in ("f", "n"):
        body(f"ear-{side}", f"ear-{side}", [(0.0, 0.0, 0, 0.015, 0.017), (0.052, 0.0, 0, 0.004, 0.005)], FUR, 0.85, cap=(0.004, 0))
    s.body(c.solids)
    s.volume_decisions = {
        "essence": text("The cat as a blot in 3D only (the realistic cat has no 1:500 drawing: 1.5 mm on paper is too small to print, so there is no aquarell drawing either): one ochre trunk body with a warm sienna drop under the belly, neck, head with two ear touches, a tail of two strokes and one stroke per leg, the far pair in warm sienna.", "Die Katze als Fleck, nur in 3D (die realistische Katze hat keine Zeichnung 1:500: 1,5 mm auf dem Papier sind zu klein zum Drucken, also gibt es auch keine Aquarellzeichnung): ein Ockerrumpf mit einem warmen Siena-Tropfen unter dem Bauch, Hals, Kopf mit zwei Ohrtupfern, ein Schwanz aus zwei Strichen und ein Strich je Lauf, das ferne Paar in warmer Siena."),
        "proportions": text("0.76 m long, 0.35 m high, 0.125 m wide, as the realistic body of 1:500; legs and tail 36 to 40 mm thick.", "0,76 m lang, 0,35 m hoch, 0,125 m breit, wie der realistische Körper 1:500; Läufe und Schwanz 36 bis 40 mm dick."),
        "simplified": text("Each leg is one straight stroke from hip or shoulder to the floor on its upper bone (it swings, it does not fold); pelvis, loin and chest are one trunk on the lumbar bone; the tail is two strokes on its first and third bone.", "Jeder Lauf ist ein gerader Strich von Hüfte oder Schulter zum Boden an seinem oberen Knochen (er schwingt, er faltet nicht); Becken, Lende und Brust sind ein Rumpf am Lendenknochen; der Schwanz besteht aus zwei Strichen an seinem ersten und dritten Knochen."),
        "omitted": text("Stripes, bib, muzzle, eyes, paws, every joint below hip and shoulder.", "Streifen, Latz, Schnauze, Augen, Pfoten, jedes Gelenk unterhalb von Hüfte und Schulter."),
    }
    s.write()


cat_100()
cat_200()
cat_500()
