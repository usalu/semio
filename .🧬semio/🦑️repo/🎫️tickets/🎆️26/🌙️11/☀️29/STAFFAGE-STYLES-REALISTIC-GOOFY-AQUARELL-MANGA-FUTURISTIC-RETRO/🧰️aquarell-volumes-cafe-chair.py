"""🪑 The aquarell café chair in 3D, modelled by hand: every steel tube one ultramarine brush stroke that swells and bows, the boards soft pale-sienna pillows with their second wash standing proud on the shadow side.

Usage: python3 🧰️aquarell-volumes-cafe-chair.py
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️aquarell-volumes-board.py"), encoding="utf-8").read())

STEEL, BEECH = "steel-tube", "beech-timber"
body = []
for side, s in (("l", 1), ("r", -1)):
    body += [
        soft(f"leg-rear-{side}", "leg-rear", STEEL, "ultramarine", [(0.002, 0, 0.2 * s, 0.012, 0.012), (0.15, 0.004, 0.196 * s, 0.014, 0.014), (0.33, -0.003, 0.189 * s, 0.013, 0.013), (0.449, 0, 0.185 * s, 0.013, 0.013)], tone=0.3),
        soft(f"leg-front-{side}", "leg-front", STEEL, "ultramarine", [(0.002, 0, 0.21 * s, 0.012, 0.012), (0.2, -0.004, 0.2 * s, 0.014, 0.014), (0.36, 0.002, 0.194 * s, 0.013, 0.013), (0.448, 0, 0.19 * s, 0.013, 0.013)], tone=0.3),
        soft(f"post-{side}", "back", STEEL, "ultramarine", [(-0.006, 0, 0.185 * s, 0.013, 0.013), (0.2, 0.004, 0.186 * s, 0.0135, 0.0135), (0.38, -0.002, 0.19 * s, 0.012, 0.012), (0.434, 0, 0.192 * s, 0.011, 0.011), (0.441, 0, 0.192 * s, 0.005, 0.005)], tone=0.3),
        stroke(f"stretcher-{side}", "stretcher", STEEL, "ultramarine", (0, 0, 0.195 * s), (0.428, 0, 0.203 * s), 0.009, 0.0085, tone=0.3),
        soft(f"apron-side-{side}", "seat", BEECH, "ultramarine", [(0.012, -0.037, 0.178 * s, 0.022, 0.008, 3), (0.2, -0.038, 0.18 * s, 0.026, 0.01, 3), (0.398, -0.036, 0.183 * s, 0.022, 0.008, 3)], tone=0.35),
    ]
body += [
    slab("apron-front", "seat", BEECH, "ultramarine", (0.02, 0.05, 0.37), (0.386, -0.037, 0), round=0.009, tone=0.35),
    slab("apron-back", "seat", BEECH, "ultramarine", (0.02, 0.05, 0.36), (0.024, -0.037, 0), round=0.009, tone=0.35),
    soft("seat", "seat", BEECH, "burnt-sienna-pale", [(0, -0.003, 0, 0.005, 0.17, 4), (0.012, -0.003, 0, 0.0095, 0.19, 4), (0.04, -0.0025, 0, 0.0105, 0.2, 5), (0.25, -0.002, 0, 0.0115, 0.209, 5), (0.4, -0.0025, 0, 0.0105, 0.214, 5), (0.424, -0.003, 0, 0.008, 0.205, 4), (0.43, -0.003, 0, 0.004, 0.19, 4)], tone=0.65),
    soft("seat-shade", "seat", BEECH, "burnt-sienna", [(0.11, -0.009, 0.03, 0.004, 0.12, 4), (0.16, -0.009, 0.026, 0.0085, 0.17, 5), (0.3, -0.0085, 0.026, 0.009, 0.186, 5), (0.405, -0.009, 0.026, 0.008, 0.19, 5), (0.432, -0.009, 0.026, 0.004, 0.17, 4)], role="texture", tone=0.45),
    soft("seat-glaze", "seat", BEECH, "burnt-sienna", [(0.17, 0.004, 0.15, 0.003, 0.04, 3), (0.24, 0.004, 0.13, 0.0075, 0.075, 4), (0.34, 0.0035, 0.09, 0.0075, 0.118, 4), (0.415, 0.003, 0.08, 0.0065, 0.128, 4), (0.431, 0.002, 0.08, 0.003, 0.11, 3)], role="texture", tone=0.45),
    blob("seat-cool", "seat", BEECH, "shadow-blue", (0.39, 0.004, 0.17), (0.035, 0.0085, 0.035), role="texture", tone=0.4),
    stroke("grain-seat-0", "seat", BEECH, "graphite", (0.1, 0.0085, -0.08), (0.36, 0.0085, -0.09), 0.003, 0.003, role="detail", tone=0.35, texture=True),
    stroke("grain-seat-1", "seat", BEECH, "graphite", (0.14, 0.0085, 0.05), (0.33, 0.0085, 0.06), 0.003, 0.003, role="detail", tone=0.35, texture=True),
    soft("backrest", "back", BEECH, "burnt-sienna-pale", [(0.343, -0.024, -0.206, 0.06, 0.004, 3), (0.343, -0.021, -0.19, 0.08, 0.008, 4), (0.345, -0.008, -0.1, 0.084, 0.009, 5), (0.346, -0.003, 0, 0.085, 0.0095, 5), (0.344, -0.008, 0.1, 0.084, 0.009, 5), (0.342, -0.021, 0.19, 0.08, 0.008, 4), (0.342, -0.024, 0.206, 0.06, 0.004, 3)], limb=False, tone=0.65),
    soft("backrest-shade", "back", BEECH, "burnt-sienna", [(0.325, -0.006, -0.03, 0.04, 0.004, 3), (0.322, -0.0075, 0, 0.06, 0.009, 4), (0.32, -0.012, 0.1, 0.066, 0.009, 5), (0.318, -0.025, 0.19, 0.064, 0.008, 4), (0.318, -0.028, 0.207, 0.045, 0.004, 3)], limb=False, role="texture", tone=0.45),
    blob("backrest-cool", "back", BEECH, "shadow-blue", (0.275, -0.024, 0.15), (0.022, 0.008, 0.05), role="texture", tone=0.4),
    stroke("grain-back-0", "back", BEECH, "graphite", (0.37, -0.021, -0.13), (0.372, -0.0135, -0.02), 0.003, 0.003, role="detail", tone=0.35, texture=True),
    stroke("grain-back-1", "back", BEECH, "graphite", (0.395, -0.0185, -0.1), (0.393, -0.014, 0.03), 0.003, 0.003, role="detail", tone=0.35, texture=True),
    soft("rail", "back", BEECH, "burnt-sienna-pale", [(0.167, -0.024, -0.203, 0.018, 0.004, 3), (0.167, -0.021, -0.19, 0.025, 0.007, 4), (0.168, -0.006, -0.06, 0.027, 0.008, 5), (0.167, -0.005, 0.06, 0.027, 0.008, 5), (0.166, -0.021, 0.19, 0.025, 0.007, 4), (0.166, -0.024, 0.203, 0.018, 0.004, 3)], limb=False, tone=0.65),
    soft("rail-shade", "back", BEECH, "burnt-sienna", [(0.158, -0.012, 0.02, 0.012, 0.004, 3), (0.156, -0.014, 0.08, 0.02, 0.0075, 4), (0.155, -0.025, 0.19, 0.02, 0.007, 4), (0.155, -0.028, 0.204, 0.013, 0.004, 3)], limb=False, role="texture", tone=0.45),
]
write("🛋️furniture/cafe-chair", body, {
    "essence": {"en": "The painted steel frame is a handful of single ultramarine brush strokes: each tube swells in the middle, bows by a few millimetres and ends in a round brush tip. Seat, backrest and rail are soft pale burnt-sienna pillows; their full sienna second wash and the cool blue touch in the corner are bodies of their own, a few millimetres proud on the shadow side.", "de": "Das lackierte Stahlgestell besteht aus wenigen einzelnen Ultramarin-Pinselstrichen: jedes Rohr schwillt in der Mitte an, biegt sich um wenige Millimeter und endet in einer runden Pinselspitze. Sitz, Lehne und Riegel sind weiche Kissen in heller gebrannter Siena; ihre volle Siena-Lavierung und der kühle blaue Tupfer in der Ecke sind eigene Körper, die auf der Schattenseite wenige Millimeter vorstehen."},
    "proportions": {"en": "Seat height 0.45 m, 0.88 m high, 0.49 m long and 0.45 m wide, rake of the back and splay of the legs as in the aquarell drawing; tubes 24 to 28 mm thick like its brush lines.", "de": "Sitzhöhe 0,45 m, 0,88 m hoch, 0,49 m lang und 0,45 m breit, Neigung der Lehne und Spreizung der Beine wie in der Aquarellzeichnung; Rohre 24 bis 28 mm dick wie deren Pinsellinien."},
    "simplified": {"en": "Each leg, post and stretcher is one stroke; the bent rear tube is a leg stroke and a post stroke that meet under the seat; the apron is four soft rails in the frame colour; the curved boards are lofted pillows with thin rounded ends; the grain is two graphite strokes on seat and backrest.", "de": "Jedes Bein, jeder Pfosten und jede Strebe ist ein Strich; das gebogene hintere Rohr ist ein Bein- und ein Pfostenstrich, die sich unter dem Sitz treffen; die Zarge sind vier weiche Leisten in der Gestellfarbe; die gebogenen Bretter sind Kissen mit dünnen runden Enden; die Maserung sind je zwei Graphitstriche auf Sitz und Lehne."},
    "omitted": {"en": "Glides, end caps, rivets and bolts; the ground puddle of the plan (paint on the paper).", "de": "Gleiter, Endkappen, Nieten und Schrauben; die Bodenpfütze des Grundrisses (Farbe auf dem Papier)."},
})
