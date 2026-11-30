"""🧍 The aquarell standing adult in 3D, modelled by hand: the soft bodies of the drawing, one loaded brush stroke per limb segment in the pale first wash, each with its spindle of stronger pigment standing proud on the shadow side (the front, the light falls from behind the left shoulder).

Usage: python3 🧰️aquarell-volumes-standing-adult.py
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️aquarell-volumes-board.py"), encoding="utf-8").read())

SKIN, HAIR, FLEECE, DENIM, CANVAS = "skin", "hair", "fleece-sweatshirt", "denim", "canvas-sneaker"
body = [
    soft("seat", "pelvis", DENIM, "ultramarine-pale", brush([(-0.09, 0.01, 0, 0.095, 0.15), (0, 0.012, 0, 0.108, 0.168), (0.08, 0.012, 0, 0.1, 0.16)]), tone=0.6),
    soft("seat-shade", "pelvis", DENIM, "ultramarine", brush([(-0.09, -0.03, 0.05, 0.02, 0.04), (-0.02, -0.05, 0.055, 0.052, 0.09), (0.07, -0.04, 0.055, 0.03, 0.06)]), role="texture", tone=0.4),
    soft("hoodie", "torso", FLEECE, "yellow-ochre-pale", brush([(-0.2, 0, 0, 0.105, 0.16), (-0.1, -0.004, 0, 0.108, 0.158), (0, -0.004, 0, 0.112, 0.16), (0.1, 0, 0, 0.118, 0.172), (0.2, 0.004, 0, 0.118, 0.188), (0.26, 0.008, 0, 0.105, 0.185), (0.3, 0.012, 0, 0.078, 0.15)]), tone=0.7),
    soft("hoodie-shade", "torso", FLEECE, "yellow-ochre", brush([(-0.18, -0.04, 0.05, 0.03, 0.05), (-0.08, -0.058, 0.055, 0.06, 0.095), (0, -0.062, 0.055, 0.065, 0.1), (0.1, -0.056, 0.057, 0.06, 0.098), (0.2, -0.05, 0.06, 0.05, 0.09), (0.26, -0.03, 0.05, 0.025, 0.05)]), role="texture", tone=0.5),
    soft("hood", "torso", FLEECE, "yellow-ochre", brush([(0.25, 0.075, 0, 0.045, 0.11), (0.31, 0.065, 0, 0.04, 0.09)]), tone=0.5),
    stroke("drawstring-r", "torso", FLEECE, "graphite", (0.24, -0.1, -0.02), (0.135, -0.118, -0.027), 0.005, 0.005, role="detail", tone=0.3, texture=True),
    stroke("drawstring-l", "torso", FLEECE, "graphite", (0.24, -0.1, 0.02), (0.145, -0.118, 0.029), 0.005, 0.005, role="detail", tone=0.3, texture=True),
    stroke("pocket-r", "torso", FLEECE, "graphite", (-0.046, -0.083, -0.11), (-0.144, -0.1, -0.06), 0.005, 0.005, role="detail", tone=0.3, texture=True),
    stroke("pocket-l", "torso", FLEECE, "graphite", (-0.046, -0.083, 0.11), (-0.144, -0.1, 0.06), 0.005, 0.005, role="detail", tone=0.3, texture=True),
    soft("neck", "neck", SKIN, "burnt-sienna-pale", brush([(0, 0, 0, 0.05, 0.05), (0.065, 0, 0, 0.045, 0.045)]), tone=0.75),
    soft("head", "head", SKIN, "burnt-sienna-pale", brush([(-0.05, -0.012, 0, 0.052, 0.046), (-0.025, -0.008, 0, 0.078, 0.063), (0, -0.005, 0, 0.09, 0.071), (0.04, -0.002, 0, 0.097, 0.077), (0.08, 0.002, 0, 0.097, 0.078), (0.115, 0.005, 0, 0.088, 0.073), (0.14, 0.008, 0, 0.062, 0.054)]), tone=0.75),
    soft("hair", "head", HAIR, "sepia", brush([(0.02, 0.045, 0, 0.05, 0.074), (0.06, 0.04, 0, 0.066, 0.084), (0.1, 0.03, 0, 0.078, 0.086), (0.128, 0.016, 0, 0.08, 0.078), (0.143, 0.01, 0, 0.066, 0.062)]), tone=0.2),
    blob("fringe", "head", HAIR, "sepia", (0.112, -0.062, 0), (0.022, 0.03, 0.055), role="texture", tone=0.2),
    blob("nose", "head", SKIN, "burnt-sienna-pale", (0.035, -0.1, 0), (0.02, 0.02, 0.014), tone=0.75),
    blob("eye-r", "head", SKIN, "sepia", (0.061, -0.096, -0.03), (0.008, 0.008, 0.008), role="texture", tone=0.2),
    blob("eye-l", "head", SKIN, "sepia", (0.061, -0.096, 0.03), (0.008, 0.008, 0.008), role="texture", tone=0.2),
    stroke("mouth", "head", SKIN, "graphite", (-0.016, -0.087, -0.014), (-0.016, -0.087, 0.014), 0.004, 0.004, role="detail", tone=0.3, texture=True),
]
for side in ("l", "r"):
    body += [
        soft(f"sleeve-{side}", f"arm-{side}", FLEECE, "yellow-ochre-pale", brush([(0, 0, 0, 0.055, 0.055), (0.12, 0, 0, 0.052, 0.05), (0.3135, 0, 0, 0.045, 0.045)]), tone=0.7),
        soft(f"sleeve-shade-{side}", f"arm-{side}", FLEECE, "yellow-ochre", brush([(0.03, 0.02, 0.015, 0.014, 0.014), (0.12, 0.03, 0.016, 0.03, 0.028), (0.21, 0.026, 0.014, 0.024, 0.023), (0.3, 0.022, 0.012, 0.016, 0.016)]), role="texture", tone=0.5),
        soft(f"forearm-{side}", f"forearm-{side}", FLEECE, "yellow-ochre-pale", brush([(0, 0, 0, 0.046, 0.045), (0.12, 0.002, 0, 0.044, 0.042), (0.21, 0.003, 0, 0.04, 0.038)]), tone=0.7),
        soft(f"forearm-shade-{side}", f"forearm-{side}", FLEECE, "yellow-ochre", brush([(0.01, 0.018, 0.012, 0.012, 0.012), (0.09, 0.028, 0.012, 0.025, 0.023), (0.2, 0.016, 0.01, 0.012, 0.012)]), role="texture", tone=0.5),
        soft(f"hand-{side}", f"hand-{side}", SKIN, "burnt-sienna-pale", brush([(0, 0, 0, 0.03, 0.022), (0.05, 0.008, 0, 0.042, 0.02), (0.11, 0.012, 0, 0.035, 0.018), (0.15, 0.014, 0, 0.022, 0.014)]), tone=0.75),
        soft(f"thigh-{side}", f"thigh-{side}", DENIM, "ultramarine-pale", brush([(0, -0.005, 0, 0.088, 0.08), (0.15, 0, 0, 0.08, 0.072), (0.3, 0, 0, 0.064, 0.058), (0.413, -0.004, 0, 0.055, 0.05)]), tone=0.6),
        soft(f"thigh-shade-{side}", f"thigh-{side}", DENIM, "ultramarine", brush([(0.02, 0.03, 0.02, 0.02, 0.02), (0.1, 0.045, 0.02, 0.044, 0.04), (0.25, 0.036, 0.02, 0.038, 0.034), (0.4, 0.022, 0.015, 0.018, 0.016)]), role="texture", tone=0.4),
        soft(f"shank-{side}", f"shank-{side}", DENIM, "ultramarine-pale", brush([(0, -0.004, 0, 0.055, 0.05), (0.12, -0.012, 0, 0.058, 0.052), (0.3, -0.006, 0, 0.044, 0.04), (0.39, 0, 0, 0.04, 0.038)]), tone=0.6),
        soft(f"shank-shade-{side}", f"shank-{side}", DENIM, "ultramarine", brush([(0.03, 0.018, 0.014, 0.014, 0.013), (0.12, 0.022, 0.014, 0.032, 0.028), (0.26, 0.02, 0.012, 0.024, 0.022), (0.37, 0.012, 0.01, 0.012, 0.011)]), role="texture", tone=0.4),
        stroke(f"knee-fold-{side}", f"shank-{side}", DENIM, "graphite", (0.02, 0.047, -0.03), (0.02, 0.047, 0.03), 0.005, 0.005, role="detail", tone=0.3, texture=True),
        soft(f"sneaker-{side}", f"toe-{side}", CANVAS, "paper", brush([(-0.195, 0.036, 0, 0.03, 0.04), (-0.13, 0.046, 0, 0.044, 0.046), (-0.04, 0.04, 0, 0.038, 0.05), (0.02, 0.03, 0, 0.028, 0.05), (0.05, 0.024, 0, 0.022, 0.044)]), tone=0.9),
        soft(f"sole-{side}", f"toe-{side}", CANVAS, "neutral-tint-pale", brush([(-0.195, 0.016, 0, 0.014, 0.04), (-0.13, 0.016, 0, 0.016, 0.05), (-0.03, 0.015, 0, 0.015, 0.054), (0.045, 0.013, 0, 0.013, 0.047)]), role="texture", tone=0.7),
    ]
write("👤️humans/standing-adult", body, {
    "essence": {"en": "The figure is the soft bodies of the drawing: one loaded brush stroke per limb segment, round at both ends, in the pale first wash (ochre hoodie, ultramarine jeans, burnt-sienna skin, sepia hair, paper sneakers). The spindle of stronger pigment of each segment is a body of its own that swells out of the first wash on the shadow side, the front of the figure, because the light falls from the upper left of the side view.", "de": "Die Figur besteht aus den weichen Körpern der Zeichnung: ein Strich mit vollem Pinsel je Gliedsegment, an beiden Enden rund, in der hellen Erstlavierung (ockerfarbener Hoodie, Ultramarin-Jeans, Haut in gebrannter Siena, Sepia-Haar, papierweisse Sneaker). Die Spindel stärkeren Pigments jedes Segments ist ein eigener Körper, der auf der Schattenseite aus der Erstlavierung quillt, der Vorderseite der Figur, weil das Licht in der Seitenansicht von links oben fällt."},
    "proportions": {"en": "1.72 m tall, 0.49 m across the arms, 0.30 m deep; head 0.22 m, legs 0.90 m, as in the aquarell drawing.", "de": "1,72 m gross, 0,49 m über die Arme, 0,30 m tief; Kopf 0,22 m, Beine 0,90 m, wie in der Aquarellzeichnung."},
    "simplified": {"en": "Each limb segment is one body; the hand is a mitten on the hand bone, the sneaker one body on the toe bone with a grey sole; the hoodie hangs as one body from the chest over the waist, its hood a darker roll behind the neck; the face is two sepia dots, a nose and a graphite mouth; drawstrings, pocket edges and knee folds are graphite strokes.", "de": "Jedes Gliedsegment ist ein Körper; die Hand ist ein Fäustling am Handknochen, der Sneaker ein Körper am Zehenknochen mit grauer Sohle; der Hoodie hängt als ein Körper von der Brust über die Taille, seine Kapuze ein dunklerer Wulst hinter dem Nacken; das Gesicht besteht aus zwei Sepia-Punkten, einer Nase und einem Graphit-Mund; Kordeln, Taschenkanten und Kniefalten sind Graphitstriche."},
    "omitted": {"en": "Fingers, ears, skeleton, underwear and socks, seams; the ground strokes of the drawing (paint on the paper).", "de": "Finger, Ohren, Skelett, Unterwäsche und Socken, Nähte; die Bodenstriche der Zeichnung (Farbe auf dem Papier)."},
})
