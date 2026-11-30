"""🏮 The aquarell street lamp in 3D, modelled by hand: a soft tapering column with its second wash and pooled core standing proud on the shadow side, a pillow of a plinth, a pebble lantern with an ochre lens.

Usage: python3 🧰️aquarell-volumes-street-lamp.py
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️aquarell-volumes-board.py"), encoding="utf-8").read())

STEEL, CONCRETE, ALU, LENS = "galv-steel", "concrete", "aluminium-anodised", "polycarbonate"
body = [
    soft("plinth", "foundation", CONCRETE, "neutral-tint-pale", [(0, 0, 0, 0.243, 0.244, 5), (0.002, 0.03, 0, 0.25, 0.249, 5), (-0.002, 0.11, 0.002, 0.249, 0.248, 5), (0, 0.153, 0, 0.236, 0.238, 5)], rot=FLAT, tone=0.65),
    soft("plinth-shade", "foundation", CONCRETE, "neutral-tint", [(0.02, 0, -0.006, 0.236, 0.24, 5), (0.022, 0.05, -0.008, 0.238, 0.246, 5), (0.016, 0.1, -0.006, 0.222, 0.236, 4)], rot=FLAT, role="texture", tone=0.5),
    soft("plinth-cool", "foundation", CONCRETE, "shadow-blue", [(0.07, 0, -0.03, 0.19, 0.2, 4), (0.075, 0.03, -0.035, 0.19, 0.218, 4), (0.07, 0.055, -0.03, 0.17, 0.2, 3)], rot=FLAT, role="texture", tone=0.45),
    soft("column", "pole", STEEL, "ultramarine-pale", [(0, 0, 0, 0.125, 0.125), (0.05, 0, 0, 0.118, 0.118), (0.12, 0.002, 0, 0.096, 0.095), (0.25, 0.003, -0.002, 0.085, 0.085), (1.2, -0.006, 0.004, 0.078, 0.078), (2.6, 0.008, -0.005, 0.066, 0.067), (4.0, -0.005, 0.006, 0.056, 0.055), (5.2, 0.004, -0.003, 0.046, 0.046), (5.8, 0, 0, 0.042, 0.042), (5.86, 0, 0, 0.034, 0.034), (5.88, 0, 0, 0.012, 0.012)], tone=0.6),
    soft("column-shade", "pole", STEEL, "neutral-tint", [(0.22, -0.03, 0, 0.02, 0.02), (0.3, -0.03, 0, 0.062, 0.062), (1.2, -0.034, 0.004, 0.057, 0.057), (2.6, -0.015, -0.005, 0.048, 0.048), (4.0, -0.025, 0.006, 0.04, 0.04), (5.2, -0.012, -0.003, 0.033, 0.033), (5.6, -0.013, 0, 0.028, 0.028), (5.66, -0.012, 0, 0.01, 0.01)], role="texture", tone=0.45),
    soft("column-core", "pole", STEEL, "sepia", [(0.45, -0.055, 0, 0.008, 0.008), (0.6, -0.057, 0, 0.034, 0.034), (1.8, -0.05, 0.003, 0.031, 0.031), (3.0, -0.037, -0.004, 0.0265, 0.0265), (3.15, -0.036, -0.004, 0.008, 0.008)], role="texture", tone=0.25),
    blob("door", "pole", STEEL, "neutral-tint-pale", (1.13, 0.002, -0.068), (0.25, 0.04, 0.017), role="detail", tone=0.55),
    blob("band", "pole", STEEL, "graphite", (5.22, 0.004, -0.003), (0.035, 0.056, 0.056), role="detail", tone=0.35),
    stroke("strut", "arm", ALU, "ultramarine-pale", (0.035, -0.46, 0), (0.45, -0.03, 0), 0.017, 0.013, tone=0.55),
    soft("bracket", "arm", ALU, "ultramarine-pale", [(-0.01, 0.004, 0, 0.02, 0.026), (0.04, 0.006, 0, 0.036, 0.038), (0.3, 0.012, 0.003, 0.031, 0.033), (0.6, 0.006, -0.002, 0.03, 0.031), (0.78, 0.002, 0, 0.028, 0.03)], tone=0.6),
    soft("bracket-shade", "arm", ALU, "neutral-tint", [(0.07, -0.01, 0, 0.008, 0.008), (0.12, -0.01, 0, 0.022, 0.022), (0.4, -0.004, 0.003, 0.02, 0.021), (0.7, -0.01, -0.002, 0.018, 0.019), (0.74, -0.01, 0, 0.007, 0.007)], role="texture", tone=0.45),
    soft("luminaire", "head", ALU, "ultramarine-pale", [(-0.03, 0, 0, 0.03, 0.03), (0.02, 0.004, 0, 0.036, 0.07), (0.12, 0.008, 0, 0.046, 0.115), (0.28, 0.006, 0, 0.05, 0.135), (0.42, 0, 0, 0.04, 0.118), (0.49, -0.004, 0, 0.024, 0.07), (0.505, -0.006, 0, 0.008, 0.02)], tone=0.6),
    blob("luminaire-shade", "head", ALU, "neutral-tint", (0.27, -0.022, 0), (0.2, 0.036, 0.118), role="texture", tone=0.45),
    blob("glow-halo", "head", LENS, "yellow-ochre-pale", (0.29, -0.05, 0), (0.21, 0.012, 0.12), role="texture", tone=0.9),
    blob("lens-glow", "head", LENS, "yellow-ochre", (0.29, -0.045, 0), (0.14, 0.026, 0.08), role="glazing", tone=0.85),
    stroke("fin-0", "head", ALU, "graphite", (0.14, 0.05, -0.085), (0.14, 0.05, 0.085), 0.008, 0.008, role="detail", tone=0.35),
    stroke("fin-1", "head", ALU, "graphite", (0.2, 0.052, -0.095), (0.2, 0.052, 0.095), 0.008, 0.008, role="detail", tone=0.35),
    stroke("fin-2", "head", ALU, "graphite", (0.26, 0.052, -0.1), (0.26, 0.052, 0.1), 0.008, 0.008, role="detail", tone=0.35),
]
write("🪑️objects/street-lamp", body, {
    "essence": {"en": "The column is one long loaded brush stroke that thins towards the top and bows a little; its second wash of neutral tint and the pooled sepia core are bodies of their own that stand a few millimetres proud of it on the shadow side, so the two-tone wash of the drawing is there from every angle. The plinth is a pillow, the lantern a flat pebble with a warm ochre lens and a pale halo under it.", "de": "Der Mast ist ein einziger langer Strich mit vollem Pinsel, der nach oben dünner wird und sich leicht biegt; seine zweite Lavierung in Neutraltinte und der zusammengelaufene Sepia-Kern sind eigene Körper, die auf der Schattenseite wenige Millimeter vorstehen, sodass die zweitonige Lavierung der Zeichnung aus jedem Blickwinkel da ist. Der Sockel ist ein Kissen, die Leuchte ein flacher Kiesel mit warmer Ockerlinse und hellem Lichthof darunter."},
    "proportions": {"en": "Height 6.00 m, reach 1.225 m, plinth 0.50 m square and 0.15 m high, column tapering from 0.17 m to 0.085 m with a flared foot, as in the aquarell drawing; the axis of the column wanders by up to 8 mm.", "de": "Höhe 6,00 m, Ausladung 1,225 m, Sockel 0,50 m im Quadrat und 0,15 m hoch, Mast von 0,17 m auf 0,085 m verjüngt mit ausgestelltem Fuss, wie in der Aquarellzeichnung; die Mastachse wandert um bis zu 8 mm."},
    "simplified": {"en": "Base plate, cover and plinth are one pillow; clamp, socket and arm one bracket stroke; housing, tray and spigot one pebble; the collar a soft bead, the service door a low pad, the cooling fins three short strokes.", "de": "Fussplatte, Abdeckung und Sockel sind ein Kissen; Klemme, Muffe und Ausleger ein Auslegerstrich; Gehäuse, Wanne und Zapfen ein Kiesel; die Manschette eine weiche Wulst, die Gerätetür ein flaches Polster, die Kühlrippen drei kurze Striche."},
    "omitted": {"en": "Anchor nuts and bolts, clamp bolts and ears, latch, lock, joints; the ultramarine ground stroke of the drawing (paint on the paper, not part of the lamp).", "de": "Ankermuttern und Bolzen, Klemmschrauben und Laschen, Verschluss, Schloss, Fugen; der Ultramarin-Bodenstrich der Zeichnung (Farbe auf dem Papier, kein Teil der Leuchte)."},
})
