"""🪑️ Manga café chair in 3D, modelled by hand: square white members with a spot-black corner band on the shadow edge, black apron and stretchers, faceted screentone seat and slats."""

DECISIONS = {
    "essence": text(
        "The bistro chair of the manga drawing as a body: square-cut white legs and posts, each with one spot-black band on its shadow edge, a black apron and black stretchers, the seat and the two slats as flat 20 % screentone boards with pen-stroke grain.",
        "Der Bistrostuhl der Manga-Zeichnung als Körper: kantig geschnittene weiße Beine und Pfosten mit je einem schwarzen Band an der Schattenkante, schwarze Zarge und schwarze Stege, Sitz und beide Lehnenbretter als flache 20-%-Rasterbretter mit Federstrich-Maserung.",
    ),
    "proportions": text(
        "Seat height, depth, width and total height are the measured ones; legs and posts are prisms of the drawn side outline, the front legs lean in by 1.6 degrees as the front view draws them.",
        "Sitzhöhe, Tiefe, Breite und Gesamthöhe sind die gemessenen; Beine und Pfosten sind Prismen des gezeichneten Seitenumrisses, die Vorderbeine neigen sich wie in der Vorderansicht um 1,6 Grad nach innen.",
    ),
    "simplified": text(
        "Tubes became square members, the bowed slats three flat facets, the seat one bevelled board; shadow planes are thin black plates and bands on the faces turned away from the light, grain is a few tapered plates.",
        "Rohre wurden zu Kanthölzern, die gewölbten Bretter zu drei ebenen Facetten, der Sitz zu einem gefasten Brett; Schattenflächen sind dünne schwarze Platten und Bänder auf den lichtabgewandten Flächen, die Maserung wenige spitz zulaufende Plättchen.",
    ),
    "omitted": text("Screws, rivets, glides, end caps and the hollow of the apron frame.", "Schrauben, Nieten, Gleiter, Endkappen und der Hohlraum des Zargenrahmens."),
}

REAR = [(-0.013, 0), (0.013, 0), (0.079, 0.447), (0.043, 0.447)]
REAR_BAND = [(0.004, 0), (0.0142, 0), (0.0802, 0.447), (0.066, 0.447)]
POST = [(0.043, 0.44), (0.079, 0.44), (0.014, 0.882), (-0.013, 0.878)]
POST_BAND = [(0.066, 0.44), (0.0802, 0.44), (0.0152, 0.882), (0.005, 0.8805)]
FRONT = [(0.444, 0), (0.468, 0), (0.455, 0.45), (0.419, 0.45)]
FRONT_BAND = [(0.459, 0), (0.4692, 0), (0.4562, 0.45), (0.442, 0.45)]
SLAT = [(-0.223, 0), (-0.09, -0.02), (0.09, -0.02), (0.223, 0), (0.223, 0.024), (0.09, 0.004), (-0.09, 0.004), (-0.223, 0.024)]
SLAT_SKIN = [(-0.223, 0.024), (-0.09, 0.004), (0.09, 0.004), (0.223, 0.024), (0.223, 0.0258), (0.09, 0.0058), (-0.09, 0.0058), (-0.223, 0.0258)]
STROKE = [(0, -1), (0.0035, -0.2), (0, 1), (-0.0035, 0.1)]


def model(m):
    m.material = "steel-tube"
    for side, s in (("l", 1), ("r", -1)):
        a, b = (0.186, 0.214) if s > 0 else (-0.214, -0.186)
        m.ext(f"rear-leg-{side}", "leg-rear", "white", "side", REAR, a, b)
        m.ext(f"rear-leg-band-{side}", "leg-rear", "black", "side", REAR_BAND, b - 0.009, b + 0.0012, role="texture", flags=["texture"])
        m.ext(f"back-post-{side}", "back", "white", "side", POST, a, b)
        m.ext(f"back-post-band-{side}", "back", "black", "side", POST_BAND, b - 0.009, b + 0.0012, role="texture", flags=["texture"])
        a, b = (0.195, 0.223) if s > 0 else (-0.223, -0.195)
        m.ext(f"front-leg-{side}", "leg-front", "white", "side", FRONT, a, b, rot=[("x", -1.6 * s)])
        m.ext(f"front-leg-band-{side}", "leg-front", "black", "side", FRONT_BAND, b - 0.009, b + 0.0012, rot=[("x", -1.6 * s)], role="texture", flags=["texture"])
        m.box(f"stretcher-{side}", "stretcher", "black", (0.24, 0.151, s * 0.2), (0.43, 0.018, 0.014))
    m.material = "beech-timber"
    m.ext("apron", "seat", "black", "side", [(0.062, 0.412), (0.446, 0.424), (0.446, 0.456), (0.062, 0.446)], -0.188, 0.188)
    m.ext("seat", "seat", "tone-light", "side", [(0.034, 0.447), (0.468, 0.461), (0.475, 0.468), (0.468, 0.481), (0.034, 0.468)], -0.223, 0.223)
    m.ext("seat-shade", "seat", "tone-dark", "top", [(-0.223, 0.2), (-0.223, 0.468), (0.04, 0.468), (-0.12, 0.43)], 0.4664, 0.4682, rot=[("z", 1.72)], role="texture", flags=["texture"])
    for name, x, z, half in (("a", 0.25, 0.126, 0.15), ("b", 0.26, -0.014, 0.105), ("c", 0.2, -0.128, 0.105)):
        m.ext(f"seat-grain-{name}", "seat", "black", "top", [(z + 0.004 * u, x + half * v) for u, v in ((0, -1), (1, -0.2), (0, 1), (-1, 0.1))], 0.4664, 0.4682, rot=[("z", 1.72)], role="texture", flags=["texture"])
    m.ext("slat-top", "back", "tone-light", "top", SLAT, -0.085, 0.085, centre=(0.027, 0.786, 0), rot=[("z", 9)])
    m.ext("slat-top-shade", "back", "black", "top", SLAT_SKIN, -0.085, -0.062, centre=(0.027, 0.786, 0), rot=[("z", 9)], role="texture", flags=["texture"])
    m.ext("slat-low", "back", "tone-light", "top", SLAT, -0.033, 0.033, centre=(0.053, 0.594, 0), rot=[("z", 7)])
    m.ext("slat-low-shade", "back", "black", "top", SLAT_SKIN, -0.033, -0.02, centre=(0.053, 0.594, 0), rot=[("z", 7)], role="texture", flags=["texture"])
    for name, y, z, half in (("a", 0.832, -0.03, 0.085), ("b", 0.784, 0.02, 0.07)):
        m.ext(f"slat-top-grain-{name}", "back", "black", "front", [(0.0035 * u, half * v) for u, v in ((0, -1), (1, -0.2), (0, 1), (-1, 0.1))], 0.0035, 0.0062, centre=(0.027 - (y - 0.786) * 0.158, y, z), rot=[("z", 9)], role="texture", flags=["texture"])
