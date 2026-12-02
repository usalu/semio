"""🏮 Street lamp in aquarell at 1:100, 1:200 and 1:500: the ultramarine column stroke with its neutral-tint shade, the granulating plinth and the ochre glow, painted with an ever bigger brush. Every number is placed by hand."""
from board import *

PATH = "🪑️objects/street-lamp"
ST, CO, AL, PC = "galv-steel", "concrete", "aluminium-anodised", "polycarbonate"


def lamp_100():
    s = Sheet(PATH, 100)
    s.ground(E_, "ground-wash", "foundation", [(-0.4, 0.008), (0.3, 0.02), (1.3, 0.0), (1.45, -0.03), (0.5, -0.05), (-0.36, -0.03)])
    s.wash(E_, "plinth", "foundation", [(-0.25, 0.0), (0.25, 0.0), (0.247, 0.08), (0.25, 0.15), (0.0, 0.154), (-0.25, 0.147)], "neutral-tint-pale", 0.8, 0.5, curve=False, hatch="granulation")
    s.glaze(E_, "plinth-shade", "foundation", [(0.02, 0.014), (0.236, 0.012, K), (0.238, 0.136), (0.1, 0.14), (0.04, 0.08)], "neutral-tint", 0.7, 0.55)
    s.wash(E_, "column", "pole", [(-0.115, 0.15, K), (-0.09, 0.42), (-0.08, 1.9), (-0.066, 3.9), (-0.05, 5.6), (-0.03, 5.98), (0.025, 5.995), (0.05, 5.6), (0.064, 3.8), (0.082, 1.8), (0.092, 0.42), (0.118, 0.15, K)], "ultramarine-pale", 0.95, 1)
    s.glaze(E_, "column-shade", "pole", [(0.0, 0.2), (0.1, 0.17), (0.08, 0.5), (0.07, 1.9), (0.054, 3.9), (0.04, 5.6), (0.016, 5.93), (-0.01, 5.5), (-0.014, 3.6), (0.0, 1.7)], "neutral-tint", 0.7, 1.05)
    s.glaze(E_, "column-core", "pole", [(0.05, 0.3), (0.082, 0.4), (0.066, 1.9), (0.05, 3.8), (0.036, 5.0), (0.022, 3.9), (0.036, 1.8)], "sepia", 0.5, 1.06)
    s.pencil(E_, "door", "pole", [(-0.036, 1.02), (-0.032, 1.5), (0.04, 1.505)], 1.1, curve=False)
    s.wash(E_, "strut", "arm", [(0.04, 5.37), (0.075, 5.335), (0.47, 5.765), (0.43, 5.785)], "ultramarine-pale", 0.75, 1.5, curve=False)
    s.wash(E_, "bracket", "arm", [(0.03, 5.842), (0.4, 5.846), (0.76, 5.834), (0.765, 5.77), (0.4, 5.776), (0.03, 5.766)], "ultramarine-pale", 0.95, 2, curve=False)
    s.glaze(E_, "glow-halo", "head", [(0.8, 5.752), (0.98, 5.76), (1.16, 5.754), (1.1, 5.69), (0.98, 5.662), (0.86, 5.695)], "yellow-ochre-pale", 0.88, 2.9)
    s.wash(E_, "luminaire", "head", [(0.69, 5.8), (0.76, 5.852), (0.95, 5.864), (1.15, 5.848), (1.225, 5.8), (1.17, 5.76), (0.95, 5.746), (0.74, 5.756)], "ultramarine-pale", 0.8, 3)
    s.glaze(E_, "luminaire-shade", "head", [(0.84, 5.802), (1.05, 5.812), (1.2, 5.798), (1.16, 5.766), (0.95, 5.754), (0.76, 5.77)], "neutral-tint", 0.5, 3.05)
    s.glaze(E_, "lens-glow", "head", [(0.84, 5.772), (1.0, 5.78), (1.14, 5.773), (1.08, 5.756), (0.9, 5.754)], "yellow-ochre", 0.7, 3.1)

    s.ground(F_, "ground-wash", "foundation", [(-0.36, 0.008), (0.1, 0.018), (0.44, 0.0), (0.4, -0.036), (0.0, -0.046), (-0.33, -0.028)])
    s.wash(F_, "plinth", "foundation", [(-0.25, 0.0), (0.25, 0.0), (0.248, 0.07), (0.25, 0.148), (-0.02, 0.153), (-0.25, 0.149)], "neutral-tint-pale", 0.8, 0.5, curve=False, hatch="granulation")
    s.glaze(F_, "plinth-shade", "foundation", [(0.03, 0.012), (0.237, 0.012, K), (0.236, 0.136), (0.11, 0.14), (0.05, 0.075)], "neutral-tint", 0.7, 0.55)
    s.wash(F_, "column", "pole", [(-0.118, 0.15, K), (-0.09, 0.44), (-0.082, 2.0), (-0.064, 4.0), (-0.05, 5.6), (-0.028, 5.985), (0.022, 5.998), (0.048, 5.6), (0.066, 3.7), (0.08, 1.7), (0.09, 0.42), (0.116, 0.15, K)], "ultramarine-pale", 0.95, 1)
    s.glaze(F_, "column-shade", "pole", [(0.0, 0.2), (0.098, 0.17), (0.08, 0.5), (0.068, 1.8), (0.056, 3.7), (0.04, 5.3), (0.02, 5.5), (-0.012, 5.2), (-0.016, 3.5), (0.002, 1.6)], "neutral-tint", 0.7, 1.05)
    s.glaze(F_, "column-core", "pole", [(0.05, 0.3), (0.08, 0.4), (0.064, 1.8), (0.05, 3.7), (0.034, 4.9), (0.024, 3.8), (0.036, 1.7)], "sepia", 0.5, 1.06)
    s.wash(F_, "bracket", "arm", [(-0.04, 5.845), (0.04, 5.842), (0.036, 5.6), (0.02, 5.35), (-0.02, 5.352), (-0.036, 5.6)], "ultramarine-pale", 0.9, 2)
    s.glaze(F_, "glow-halo", "head", [(-0.1, 5.752), (0.0, 5.758), (0.105, 5.752), (0.07, 5.69), (0.0, 5.664), (-0.065, 5.692)], "yellow-ochre-pale", 0.88, 2.9)
    s.wash(F_, "luminaire", "head", [(-0.125, 5.8), (-0.08, 5.85), (0.0, 5.864), (0.085, 5.85), (0.125, 5.8), (0.08, 5.757), (0.0, 5.746), (-0.085, 5.757)], "ultramarine-pale", 0.8, 3)
    s.glaze(F_, "luminaire-shade", "head", [(0.0, 5.8), (0.09, 5.81), (0.118, 5.795), (0.075, 5.762), (0.0, 5.752), (-0.06, 5.765)], "neutral-tint", 0.5, 3.05)
    s.glaze(F_, "lens-glow", "head", [(-0.07, 5.772), (0.0, 5.779), (0.075, 5.772), (0.04, 5.756), (-0.04, 5.756)], "yellow-ochre", 0.7, 3.1)

    s.ground(P_, "ground-wash", "foundation", [(-0.2, -0.262), (0.2, -0.255), (0.262, -0.2), (0.27, 0.2), (0.33, 0.1), (0.34, -0.28), (0.1, -0.35), (-0.18, -0.31)])
    s.ground(P_, "ground-wash-head", "head", [(0.8, -0.13), (1.1, -0.125), (1.24, -0.04), (1.3, 0.02), (1.33, -0.1), (1.2, -0.2), (0.9, -0.19)], z=0.1)
    s.wash(P_, "plinth", "foundation", [(-0.25, -0.25), (0.0, -0.252), (0.25, -0.248), (0.248, 0.25), (0.0, 0.248), (-0.252, 0.247)], "neutral-tint-pale", 0.8, 0.5, curve=False, hatch="granulation")
    s.glaze(P_, "plinth-shade", "foundation", [(-0.2, -0.236), (0.236, -0.237, K), (0.238, 0.2), (0.17, 0.18), (0.16, -0.15), (-0.19, -0.17)], "neutral-tint", 0.7, 0.55)
    s.wash(P_, "column", "pole", ring(0.0, 0.0, [0.118, 0.122, 0.117, 0.12, 0.123, 0.118, 0.12, 0.116]), "ultramarine-pale", 0.95, 1, holes=(ring(-0.012, 0.012, [0.04, 0.043, 0.038, 0.042, 0.04, 0.044]),))
    s.glaze(P_, "column-shade", "pole", [(-0.01, -0.106), (0.07, -0.08), (0.106, -0.01), (0.062, -0.03), (0.02, -0.064)], "neutral-tint", 0.7, 1.05)
    s.wash(P_, "bracket", "arm", [(0.03, 0.036), (0.4, 0.038), (0.76, 0.034), (0.762, -0.034), (0.4, -0.032), (0.03, -0.036)], "ultramarine-pale", 0.95, 2, curve=False)
    s.wash(P_, "luminaire", "head", [(0.69, 0.0), (0.74, 0.085), (0.9, 0.12), (1.1, 0.112), (1.2, 0.07), (1.225, 0.0), (1.19, -0.075), (1.08, -0.115), (0.9, -0.12), (0.74, -0.09)], "ultramarine-pale", 0.8, 3)
    s.glaze(P_, "luminaire-shade", "head", [(0.85, -0.02), (1.05, -0.01), (1.2, 0.0), (1.19, -0.07), (1.08, -0.105), (0.9, -0.108), (0.78, -0.07)], "neutral-tint", 0.5, 3.05)
    s.pencil(P_, "fin", "head", [(0.95, 0.025), (0.954, 0.06), (0.95, 0.095)], 3.1)

    s.body([
        soft("plinth", "foundation", CO, "neutral-tint-pale", [(0, 0, 0, 0.245, 0.245, 5), (0.002, 0.08, 0, 0.25, 0.25, 5), (0, 0.15, 0.002, 0.246, 0.247, 5)], rot=FLAT, tone=0.65),
        soft("plinth-shade", "foundation", CO, "neutral-tint", [(0.02, 0.0, -0.008, 0.238, 0.244, 5), (0.022, 0.075, -0.01, 0.24, 0.246, 5), (0.016, 0.14, -0.008, 0.222, 0.24, 5)], rot=FLAT, role="texture"),
        soft("column", "pole", ST, "ultramarine-pale", [(0.03, 0, 0, 0.118, 0.118), (0.3, 0.002, 0, 0.09, 0.09), (1.8, 0.004, -0.003, 0.081, 0.081), (3.8, -0.002, 0.003, 0.066, 0.066), (5.5, 0.002, 0, 0.05, 0.05), (5.86, 0, 0, 0.044, 0.044)], tips=(0, 0.022), tone=0.6),
        soft("column-shade", "pole", ST, "neutral-tint", [(0.2, -0.034, -0.006, 0.02, 0.02), (0.4, -0.04, -0.006, 0.06, 0.06), (1.9, -0.036, -0.008, 0.056, 0.056), (3.9, -0.03, -0.004, 0.046, 0.046), (5.5, -0.024, -0.004, 0.034, 0.034), (5.8, -0.014, 0, 0.012, 0.012)], role="texture", tone=0.45),
        soft("column-core", "pole", ST, "sepia", [(0.5, -0.07, -0.008, 0.008, 0.008), (0.7, -0.074, -0.008, 0.034, 0.034), (1.9, -0.068, -0.008, 0.031, 0.031), (3.8, -0.054, -0.004, 0.025, 0.025), (5.0, -0.042, -0.004, 0.008, 0.008)], role="texture", tone=0.25),
        stroke("strut", "arm", AL, "ultramarine-pale", (0.04, -0.45, 0), (0.45, -0.03, 0), 0.018, 0.015, tone=0.55),
        stroke("bracket", "arm", AL, "ultramarine-pale", (0.0, 0.005, 0), (0.74, 0.004, 0), 0.037, 0.033, tone=0.6),
        soft("luminaire", "head", AL, "ultramarine-pale", [(-0.02, 0.0, 0, 0.03, 0.04), (0.08, 0.006, 0, 0.045, 0.1), (0.26, 0.008, 0, 0.056, 0.124), (0.42, 0.004, 0, 0.045, 0.105), (0.495, 0, 0, 0.02, 0.05)], tips=True, tone=0.6),
        blob("luminaire-shade", "head", AL, "neutral-tint", (0.27, -0.022, -0.01), (0.2, 0.036, 0.116), role="texture", tone=0.45),
        blob("glow-halo", "head", PC, "yellow-ochre-pale", (0.29, -0.052, 0), (0.2, 0.012, 0.115), role="texture", tone=0.9),
        blob("lens-glow", "head", PC, "yellow-ochre", (0.29, -0.046, 0), (0.14, 0.024, 0.08), role="glazing", tone=0.85),
    ])
    s.decisions = {
        "essence": text("The lamp at half the size: one pale ultramarine brush stroke for the column with a neutral-tint second wash and a single pooled sepia core down the shadow side, a granulating plinth with one shade, bracket and strut as two strokes, and the ochre lens with its pale halo under a pebble of a lantern. The ultramarine stroke on the ground stays.", "Die Leuchte in halber Größe: ein heller Ultramarin-Pinselstrich für den Mast mit einer zweiten Lavierung in Neutraltinte und einem einzigen zusammengelaufenen Sepia-Kern auf der Schattenseite, ein granulierender Sockel mit einem Schatten, Ausleger und Strebe als zwei Striche und die Ockerlinse mit ihrem hellen Lichthof unter einem Kiesel von Laterne. Der Ultramarin-Strich am Boden bleibt."),
        "proportions": text("Height 6.00 m, reach 1.225 m, plinth 0.50 m square; the column tapers from 0.23 m at the flared foot over 0.17 m to 0.08 m. Contours carry 6 to 12 placed points instead of 10 to 18, so the sway is broader.", "Höhe 6,00 m, Ausladung 1,225 m, Sockel 0,50 m im Quadrat; der Mast verjüngt sich von 0,23 m am ausgestellten Fuss über 0,17 m auf 0,08 m. Die Umrisse tragen 6 bis 12 gesetzte Punkte statt 10 bis 18, das Schwanken wird breiter."),
        "simplified": text("The cool glaze of the plinth and the shade of the bracket are gone: one second wash per major form, one third step (the sepia core) for the whole lamp. The service door is a single bent pencil stroke, the three cooling fins one stroke in plan.", "Die kühle Lasur des Sockels und der Schatten des Auslegers entfallen: eine zweite Lavierung je Hauptform, eine dritte Stufe (der Sepia-Kern) für die ganze Leuchte. Die Gerätetür ist ein einziger geknickter Bleistiftstrich, die drei Kühlrippen ein Strich im Grundriss."),
        "omitted": text("Collar band, base plate, clamp, spigot, two of three fins, anchor bolts, latch and joints.", "Manschettenband, Fussplatte, Klemme, Zapfen, zwei von drei Rippen, Ankerbolzen, Verschluss und Fugen."),
    }
    s.volume_decisions = {
        "essence": text("Eleven soft bodies: the column is one loaded brush stroke that thins upward, its neutral-tint shade and the sepia core stand about a centimetre proud on the shadow side; pillow plinth with one shade, bracket and strut as two strokes, a pebble lantern with shade, ochre lens and pale halo disc.", "Elf weiche Körper: der Mast ist ein Strich mit vollem Pinsel, der nach oben dünner wird, sein Schatten in Neutraltinte und der Sepia-Kern stehen auf der Schattenseite etwa einen Zentimeter vor; Kissensockel mit einem Schatten, Ausleger und Strebe als zwei Striche, eine Kiesel-Laterne mit Schatten, Ockerlinse und heller Lichthofscheibe."),
        "proportions": text("As the 1:100 drawing: 6.00 m high, reach 1.225 m, plinth 0.50 m square and 0.15 m high, column 0.236 m at the foot to 0.088 m at the top; second washes proud by 8 to 12 mm.", "Wie die Zeichnung 1:100: 6,00 m hoch, Ausladung 1,225 m, Sockel 0,50 m im Quadrat und 0,15 m hoch, Mast 0,236 m am Fuss bis 0,088 m am Kopf; zweite Lavierungen stehen 8 bis 12 mm vor."),
        "simplified": text("Bracket and strut are plain capsules, the lantern one loft; the plinth has a single shade body, the bracket none.", "Ausleger und Strebe sind schlichte Kapseln, die Laterne ein Loft; der Sockel hat einen einzigen Schattenkörper, der Ausleger keinen."),
        "omitted": text("Door pad, collar bead, fins, cool glaze of the plinth, bolts; the ground stroke (paint on the paper).", "Türpolster, Manschettenwulst, Rippen, kühle Lasur des Sockels, Bolzen; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


def lamp_200():
    s = Sheet(PATH, 200)
    s.ground(E_, "ground-wash", "foundation", [(-0.42, 0.01), (0.4, 0.024), (1.4, 0.0), (1.5, -0.04), (0.5, -0.07), (-0.38, -0.04)])
    s.wash(E_, "plinth", "foundation", [(-0.25, 0.0), (0.25, 0.002), (0.246, 0.152), (-0.252, 0.146)], "neutral-tint-pale", 0.8, 0.5, curve=False)
    s.wash(E_, "column", "pole", [(-0.11, 0.15, K), (-0.082, 1.2), (-0.062, 4.2), (-0.045, 5.9), (0.02, 5.995), (0.052, 5.5), (0.075, 2.6), (0.112, 0.15, K)], "ultramarine-pale", 0.95, 1)
    s.glaze(E_, "column-shade", "pole", [(0.03, 0.03), (0.2, 0.02, K), (0.21, 0.13), (0.1, 0.2, K), (0.072, 2.6), (0.044, 5.4), (0.02, 5.8), (0.012, 4.4), (0.022, 1.8)], "neutral-tint", 0.7, 1.05)
    s.pencil(E_, "strut", "arm", [(0.055, 5.35), (0.26, 5.57), (0.45, 5.77)], 1.5)
    s.wash(E_, "bracket", "arm", [(0.03, 5.84), (0.4, 5.845), (0.76, 5.835), (0.762, 5.77), (0.03, 5.765)], "ultramarine-pale", 0.95, 2, curve=False)
    s.wash(E_, "luminaire", "head", [(0.69, 5.8), (0.82, 5.86), (1.1, 5.855), (1.225, 5.8), (1.1, 5.75), (0.8, 5.748)], "ultramarine-pale", 0.8, 3)
    s.glaze(E_, "lens-glow", "head", [(0.8, 5.768), (1.0, 5.776), (1.17, 5.765), (1.08, 5.705), (0.9, 5.7)], "yellow-ochre", 0.7, 3.1)

    s.ground(F_, "ground-wash", "foundation", [(-0.38, 0.01), (0.1, 0.022), (0.46, 0.0), (0.4, -0.05), (0.0, -0.064), (-0.34, -0.036)])
    s.wash(F_, "plinth", "foundation", [(-0.25, 0.002), (0.25, 0.0), (0.25, 0.148), (-0.248, 0.152)], "neutral-tint-pale", 0.8, 0.5, curve=False)
    s.wash(F_, "column", "pole", [(-0.112, 0.15, K), (-0.08, 1.3), (-0.06, 4.3), (-0.044, 5.9), (0.018, 5.998), (0.05, 5.5), (0.074, 2.5), (0.11, 0.15, K)], "ultramarine-pale", 0.95, 1)
    s.glaze(F_, "column-shade", "pole", [(0.04, 0.03), (0.2, 0.022, K), (0.208, 0.13), (0.098, 0.2, K), (0.07, 2.5), (0.044, 5.2), (0.02, 5.6), (0.01, 4.2), (0.024, 1.7)], "neutral-tint", 0.7, 1.05)
    s.wash(F_, "luminaire", "head", ring(0.0, 5.804, [0.125, 0.09, 0.062, 0.092, 0.125, 0.088, 0.056, 0.09], turn=0), "ultramarine-pale", 0.8, 3)
    s.glaze(F_, "lens-glow", "head", [(-0.085, 5.768), (0.0, 5.776), (0.09, 5.768), (0.05, 5.708), (-0.045, 5.706)], "yellow-ochre", 0.7, 3.1)

    s.ground(P_, "ground-wash", "foundation", [(-0.2, -0.27), (0.27, -0.2), (0.3, 0.16), (0.37, -0.1), (0.3, -0.36), (-0.1, -0.37)])
    s.ground(P_, "ground-wash-head", "head", [(0.8, -0.14), (1.2, -0.1), (1.32, 0.0), (1.34, -0.14), (1.1, -0.23)], z=0.1)
    s.wash(P_, "plinth", "foundation", [(-0.25, -0.25), (0.25, -0.248), (0.248, 0.25), (-0.252, 0.247)], "neutral-tint-pale", 0.8, 0.5, curve=False)
    s.glaze(P_, "plinth-shade", "foundation", [(-0.19, -0.23), (0.23, -0.232, K), (0.232, 0.18), (0.15, 0.15), (0.13, -0.13), (-0.17, -0.15)], "neutral-tint", 0.7, 0.55)
    s.wash(P_, "column", "pole", ring(0.0, 0.0, [0.112, 0.116, 0.11, 0.114, 0.116, 0.11]), "ultramarine-pale", 0.95, 1)
    s.wash(P_, "bracket", "arm", [(0.03, 0.036), (0.76, 0.034), (0.762, -0.034), (0.03, -0.036)], "ultramarine-pale", 0.95, 2, curve=False)
    s.wash(P_, "luminaire", "head", [(0.69, 0.0), (0.8, 0.105), (1.08, 0.118), (1.225, 0.0), (1.1, -0.115), (0.8, -0.11)], "ultramarine-pale", 0.8, 3)

    s.body([
        soft("plinth", "foundation", CO, "neutral-tint-pale", [(0, 0, 0, 0.246, 0.246, 5), (0, 0.15, 0, 0.25, 0.25, 5)], rot=FLAT, tone=0.65),
        soft("column", "pole", ST, "ultramarine-pale", [(0.03, 0, 0, 0.112, 0.112), (1.1, 0.003, 0, 0.082, 0.082), (4.1, -0.003, 0.002, 0.062, 0.062), (5.855, 0, 0, 0.046, 0.046)], tips=(0, 0.024), flow=2, tone=0.6),
        soft("column-shade", "pole", ST, "neutral-tint", [(0.15, -0.05, -0.008, 0.03, 0.03), (0.5, -0.05, -0.008, 0.062, 0.062), (2.5, -0.04, -0.008, 0.052, 0.052), (5.3, -0.026, -0.004, 0.034, 0.034), (5.75, -0.014, 0, 0.012, 0.012)], role="texture", tone=0.45),
        stroke("strut", "arm", AL, "graphite", (0.055, -0.45, 0), (0.45, -0.03, 0), 0.015, 0.015, role="detail", tone=0.35),
        stroke("bracket", "arm", AL, "ultramarine-pale", (0.0, 0.003, 0), (0.74, 0.003, 0), 0.037, 0.034, tone=0.6),
        blob("luminaire", "head", AL, "ultramarine-pale", (0.2375, 0.004, 0), (0.2675, 0.056, 0.122), tone=0.6),
        blob("lens-glow", "head", PC, "yellow-ochre", (0.27, -0.05, 0), (0.17, 0.045, 0.085), role="glazing", tone=0.85),
    ])
    s.decisions = {
        "essence": text("A quarter of the size, a bigger brush: the column is one pale ultramarine stroke with a single loose neutral-tint touch that runs from the plinth up its shadow side, the bracket one stroke, the strut a pencil line, the lantern a pebble with one warm ochre touch hanging under it. The ground stroke stays.", "Ein Viertel der Größe, ein größerer Pinsel: der Mast ist ein heller Ultramarinstrich mit einem einzigen lockeren Tupfer Neutraltinte, der vom Sockel die Schattenseite hinaufläuft, der Ausleger ein Strich, die Strebe eine Bleistiftlinie, die Laterne ein Kiesel, unter dem ein warmer Ockertupfer hängt. Der Bodenstrich bleibt."),
        "proportions": text("Height 6.00 m, reach 1.225 m, plinth 0.50 m square; column 0.22 m at the foot to 0.07 m at the top; contours of 4 to 9 placed points.", "Höhe 6,00 m, Ausladung 1,225 m, Sockel 0,50 m im Quadrat; Mast 0,22 m am Fuss bis 0,07 m am Kopf; Umrisse aus 4 bis 9 gesetzten Punkten."),
        "simplified": text("One second wash for the whole lamp (it crosses from the plinth onto the column); lens and halo are one ochre touch; bracket end and lantern are one ring in the front view; the plinth is a plain wash without granulation.", "Eine zweite Lavierung für die ganze Leuchte (sie läuft vom Sockel auf den Mast); Linse und Lichthof sind ein Ockertupfer; Auslegerende und Laterne sind in der Vorderansicht ein Ring; der Sockel ist eine schlichte Lavierung ohne Granulation."),
        "omitted": text("Sepia core, service door, collar, fins, shades of lantern and plinth in the elevations, every joint.", "Sepia-Kern, Gerätetür, Manschette, Rippen, Schatten von Laterne und Sockel in den Ansichten, jede Fuge."),
    }
    s.volume_decisions = {
        "essence": text("Seven soft bodies: pillow plinth, the column stroke with one neutral-tint body proud on its shadow side, bracket stroke, a thin graphite strut, a pebble lantern and the ochre touch under it.", "Sieben weiche Körper: Kissensockel, der Maststrich mit einem Körper in Neutraltinte, der auf der Schattenseite vorsteht, Auslegerstrich, eine dünne Graphitstrebe, eine Kiesel-Laterne und der Ockertupfer darunter."),
        "proportions": text("As the 1:200 drawing; the shade stands 15 to 20 mm proud of the column.", "Wie die Zeichnung 1:200; der Schatten steht 15 bis 20 mm vor dem Mast."),
        "simplified": text("The lantern is one ellipsoid, lens and halo one ellipsoid; the column has four placed sections.", "Die Laterne ist ein Ellipsoid, Linse und Lichthof ein Ellipsoid; der Mast hat vier gesetzte Schnitte."),
        "omitted": text("Shade of the plinth, sepia core, door, collar, fins; the ground stroke (paint on the paper).", "Sockelschatten, Sepia-Kern, Tür, Manschette, Rippen; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


def lamp_500():
    s = Sheet(PATH, 500)
    s.ground(E_, "ground-wash", "foundation", [(-0.4, 0.01), (0.6, 0.025), (1.5, -0.01), (0.6, -0.06), (-0.35, -0.04)])
    s.wash(E_, "plinth", "foundation", [(-0.25, 0.0), (0.25, 0.0), (0.245, 0.15), (-0.25, 0.15)], "neutral-tint-pale", 0.8, 0.5, curve=False)
    s.wash(E_, "column", "pole", [(-0.085, 0.15, K), (-0.07, 3.0), (-0.06, 5.9), (0.02, 5.99), (0.07, 3.2), (0.09, 0.15, K)], "ultramarine-pale", 0.95, 1)
    s.glaze(E_, "drop", "pole", [(0.0, 0.02), (0.22, 0.02, K), (0.23, 0.14), (0.09, 0.2, K), (0.07, 1.6), (0.03, 2.0), (0.0, 1.0)], "neutral-tint", 0.7, 1.05)
    s.wash(E_, "arm", "arm", [(0.0, 5.86), (0.75, 5.855), (0.75, 5.745), (0.0, 5.74)], "ultramarine-pale", 0.95, 2, curve=False)
    s.wash(E_, "head", "head", [(0.68, 5.8), (0.85, 5.875), (1.15, 5.87), (1.225, 5.8), (1.1, 5.73), (0.8, 5.725)], "ultramarine-pale", 0.8, 3)
    s.glaze(E_, "lens-dot", "head", [(0.84, 5.75), (1.0, 5.76), (1.14, 5.75), (1.0, 5.66)], "yellow-ochre", 0.7, 3.1)

    s.ground(F_, "ground-wash", "foundation", [(-0.38, 0.01), (0.1, 0.03), (0.46, -0.02), (0.1, -0.09), (-0.33, -0.05)])
    s.wash(F_, "plinth", "foundation", [(-0.25, 0.0), (0.25, 0.0), (0.25, 0.15), (-0.246, 0.15)], "neutral-tint-pale", 0.8, 0.5, curve=False)
    s.wash(F_, "column", "pole", [(-0.088, 0.15, K), (-0.072, 3.1), (-0.058, 5.9), (0.018, 5.99), (0.068, 3.0), (0.086, 0.15, K)], "ultramarine-pale", 0.95, 1)
    s.glaze(F_, "drop", "pole", [(0.0, 0.02), (0.22, 0.02, K), (0.228, 0.14), (0.088, 0.2, K), (0.068, 1.5), (0.03, 1.9), (0.0, 1.0)], "neutral-tint", 0.7, 1.05)
    s.wash(F_, "head", "head", ring(0.0, 5.8, [0.125, 0.095, 0.075, 0.095, 0.125, 0.092, 0.075, 0.092]), "ultramarine-pale", 0.8, 3)
    s.glaze(F_, "lens-dot", "head", [(-0.075, 5.75), (0.0, 5.76), (0.08, 5.75), (0.0, 5.66)], "yellow-ochre", 0.7, 3.1)

    s.ground(P_, "ground-wash", "foundation", [(-0.15, -0.28), (0.28, -0.2), (0.34, 0.1), (0.42, -0.2), (0.2, -0.42)])
    s.wash(P_, "plinth", "foundation", [(-0.25, -0.25), (0.25, -0.25), (0.25, 0.248), (-0.25, 0.25)], "neutral-tint-pale", 0.8, 0.5, curve=False)
    s.glaze(P_, "drop", "foundation", [(-0.1, -0.22), (0.22, -0.225, K), (0.225, 0.1), (0.12, 0.02), (0.06, -0.1)], "neutral-tint", 0.7, 0.55)
    s.wash(P_, "column", "pole", ring(0.0, 0.0, [0.09, 0.094, 0.088, 0.092, 0.09, 0.086]), "ultramarine-pale", 0.95, 1)
    s.wash(P_, "arm", "arm", [(0.0, 0.06), (0.75, 0.058), (0.75, -0.058), (0.0, -0.06)], "ultramarine-pale", 0.95, 2, curve=False)
    s.wash(P_, "head", "head", [(0.68, 0.0), (0.82, 0.115), (1.1, 0.12), (1.225, 0.0), (1.1, -0.12), (0.82, -0.112)], "ultramarine-pale", 0.8, 3)

    s.body([
        slab("plinth", "foundation", CO, "neutral-tint-pale", (0.5, 0.15, 0.5), (0, 0.075, 0), round=0.03, tone=0.65),
        stroke("column", "pole", ST, "ultramarine-pale", (0.06, 0, 0), (5.81, 0, 0), 0.088, 0.066, tone=0.6),
        blob("drop", "pole", ST, "neutral-tint", (0.9, -0.05, -0.012), (0.85, 0.07, 0.066), role="texture", tone=0.45),
        stroke("arm", "arm", AL, "ultramarine-pale", (0.0, 0, 0), (0.74, 0, 0), 0.058, 0.056, tone=0.6),
        blob("head", "head", AL, "ultramarine-pale", (0.2325, 0.0, 0), (0.2725, 0.075, 0.122), tone=0.6),
        blob("lens-dot", "head", PC, "yellow-ochre", (0.27, -0.07, 0), (0.14, 0.04, 0.075), role="glazing", tone=0.85),
    ])
    s.decisions = {
        "essence": text("The lamp as a sign, 12 mm tall on the paper: one ultramarine brush line on a grey dab of plinth, an arm stroke with a pebble at its end, a single ochre dot for the light and one neutral-tint drop pooled at the foot. The ultramarine dash on the ground stays.", "Die Leuchte als Zeichen, 12 mm hoch auf dem Papier: eine Ultramarin-Pinsellinie auf einem grauen Sockeltupfer, ein Armstrich mit einem Kiesel am Ende, ein einziger Ockerpunkt für das Licht und ein Tropfen Neutraltinte, der am Fuss zusammenläuft. Der Ultramarin-Strich am Boden bleibt."),
        "proportions": text("Height 6.00 m, reach 1.225 m, plinth 0.50 m square. Column, arm and lantern are painted at the width of the smallest wash (column 0.17 to 0.08 m, arm 0.12 m, lantern 0.15 m thick), a little heavier than true, inside the 8 % envelope.", "Höhe 6,00 m, Ausladung 1,225 m, Sockel 0,50 m im Quadrat. Mast, Arm und Laterne sind in der Breite der kleinsten Lavierung gemalt (Mast 0,17 bis 0,08 m, Arm 0,12 m, Laterne 0,15 m dick), etwas kräftiger als wahr, innerhalb der 8-%-Hülle."),
        "simplified": text("Bracket and strut are one arm stroke; every second wash is one drop at the foot; lens and halo are one dot; contours of 4 to 8 placed points.", "Ausleger und Strebe sind ein Armstrich; alle zweiten Lavierungen sind ein Tropfen am Fuss; Linse und Lichthof sind ein Punkt; Umrisse aus 4 bis 8 gesetzten Punkten."),
        "omitted": text("Strut, door, collar, fins, flared foot, sepia core, graphite detail and granulation.", "Strebe, Tür, Manschette, Rippen, ausgestellter Fuss, Sepia-Kern, Graphitdetail und Granulation."),
    }
    s.volume_decisions = {
        "essence": text("Six bodies: a soft plinth block, the column as one capsule stroke, the drop of neutral tint proud at its foot, the arm stroke, the lantern pebble and the ochre dot.", "Sechs Körper: ein weicher Sockelblock, der Mast als ein Kapselstrich, der Tropfen Neutraltinte, der am Fuss vorsteht, der Armstrich, der Laternenkiesel und der Ockerpunkt."),
        "proportions": text("As the 1:500 drawing; the drop stands 30 mm proud of the column.", "Wie die Zeichnung 1:500; der Tropfen steht 30 mm vor dem Mast."),
        "simplified": text("Every member is one capsule or ellipsoid; the column has no wandering axis.", "Jedes Bauteil ist eine Kapsel oder ein Ellipsoid; der Mast hat keine wandernde Achse."),
        "omitted": text("Strut, shades of plinth and lantern, halo; the ground dash (paint on the paper).", "Strebe, Schatten von Sockel und Laterne, Lichthof; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


lamp_100()
lamp_200()
lamp_500()
