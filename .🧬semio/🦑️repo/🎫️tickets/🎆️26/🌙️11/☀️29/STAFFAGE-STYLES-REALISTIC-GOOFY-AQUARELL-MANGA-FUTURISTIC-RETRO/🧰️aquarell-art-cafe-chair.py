"""🪑 Café chair in aquarell: burnt-sienna boards with a full sienna second wash and a cool glaze in the corner, the painted steel tubes as single ultramarine brush lines."""
s = Sheet("🛋️furniture/cafe-chair")
E_, F_, P_ = "elevation", "front", "plan"
TUBE, WOOD, DEEP, COOL = "ultramarine", "burnt-sienna-pale", "burnt-sienna", "shadow-blue"

# side elevation (ahead, up)
s.wash(E_, "stretcher", "stretcher", [(0.028, 0.143), (0.24, 0.14), (0.447, 0.143), (0.446, 0.158), (0.24, 0.155), (0.03, 0.159)], TUBE, 0.5, 1, curve=False)
s.wash(E_, "leg-rear", "leg-rear", [(-0.013, 0.0), (0.012, 0.0), (0.046, 0.23), (0.073, 0.445), (0.047, 0.447), (0.019, 0.23)], TUBE, 0.5, 2, curve=False)
s.wash(E_, "leg-front", "leg-front", [(0.443, 0.0), (0.468, 0.0), (0.459, 0.22), (0.448, 0.448), (0.424, 0.447), (0.435, 0.22)], TUBE, 0.5, 2, curve=False)
s.wash(E_, "post", "back", [(0.047, 0.445), (0.073, 0.445), (0.046, 0.66), (0.014, 0.874), (0.0, 0.882), (-0.013, 0.873), (0.019, 0.66)], TUBE, 0.5, 2.5, curve=False)
s.wash(E_, "apron", "seat", [(0.062, 0.39), (0.25, 0.397), (0.438, 0.403), (0.44, 0.452), (0.25, 0.447), (0.06, 0.442)], TUBE, 0.5, 3, curve=False)
s.wash(E_, "seat", "seat", [(0.045, 0.444), (0.26, 0.448), (0.474, 0.455), (0.475, 0.467), (0.26, 0.463), (0.046, 0.459)], WOOD, 0.85, 3.5, curve=False)
s.glaze(E_, "seat-shade", "seat", [(0.16, 0.449), (0.3, 0.451), (0.468, 0.457), (0.47, 0.463), (0.3, 0.458)], DEEP, 0.65, 3.55, curve=False)
s.wash(E_, "rail", "back", [(0.05, 0.585), (0.066, 0.587), (0.059, 0.64), (0.043, 0.638)], WOOD, 0.85, 3.6, curve=False)
s.wash(E_, "backrest", "back", [(0.038, 0.705), (0.056, 0.708), (0.045, 0.79), (0.033, 0.87), (0.015, 0.868), (0.027, 0.788)], WOOD, 0.85, 3.6, curve=False)
s.glaze(E_, "backrest-shade", "back", [(0.047, 0.712), (0.052, 0.713), (0.041, 0.79), (0.03, 0.862), (0.025, 0.861), (0.036, 0.789)], DEEP, 0.65, 3.65, curve=False)

# front elevation (left, up)
s.wash(F_, "leg-rear-r", "leg-rear", [(-0.212, 0.0), (-0.188, 0.0), (-0.184, 0.22), (-0.18, 0.445), (-0.205, 0.446), (-0.208, 0.22)], TUBE, 0.5, 1, curve=False)
s.wash(F_, "leg-rear-l", "leg-rear", [(0.188, 0.0), (0.212, 0.0), (0.209, 0.23), (0.205, 0.445), (0.181, 0.446), (0.185, 0.23)], TUBE, 0.5, 1, curve=False)
s.wash(F_, "post-r", "back", [(-0.205, 0.445), (-0.18, 0.445), (-0.181, 0.66), (-0.18, 0.874), (-0.192, 0.882), (-0.205, 0.874), (-0.204, 0.66)], TUBE, 0.5, 1.5, curve=False)
s.wash(F_, "post-l", "back", [(0.18, 0.445), (0.205, 0.445), (0.204, 0.65), (0.205, 0.873), (0.193, 0.882), (0.181, 0.874), (0.18, 0.65)], TUBE, 0.5, 1.5, curve=False)
s.wash(F_, "rail", "back", [(-0.202, 0.587), (0.0, 0.583), (0.201, 0.588), (0.2, 0.638), (0.0, 0.641), (-0.203, 0.636)], WOOD, 0.85, 2, curve=False)
s.glaze(F_, "rail-shade", "back", [(0.03, 0.592), (0.193, 0.594), (0.192, 0.632), (0.1, 0.634), (0.02, 0.628), (0.05, 0.61)], DEEP, 0.65, 2.05)
s.wash(F_, "backrest", "back", [(-0.205, 0.705), (0.0, 0.7), (0.205, 0.706), (0.204, 0.79), (0.205, 0.87), (0.0, 0.876), (-0.205, 0.869), (-0.204, 0.79)], WOOD, 0.85, 2, curve=False)
s.glaze(F_, "backrest-shade", "back", [(0.02, 0.712), (0.1, 0.716), (0.196, 0.714), (0.197, 0.79), (0.196, 0.862), (0.1, 0.866), (0.03, 0.858), (-0.01, 0.82), (0.04, 0.785), (0.0, 0.75)], DEEP, 0.65, 2.05)
s.glaze(F_, "backrest-cool", "back", [(0.06, 0.714), (0.194, 0.716), (0.195, 0.75), (0.14, 0.758), (0.08, 0.745)], COOL, 0.75, 2.06)
s.pencil(F_, "grain-0", "back", [(-0.15, 0.815), (-0.05, 0.822), (0.04, 0.814), (0.13, 0.82)], 2.1)
s.pencil(F_, "grain-1", "back", [(-0.11, 0.768), (0.0, 0.774), (0.1, 0.766)], 2.1)
s.wash(F_, "apron", "seat", [(-0.2, 0.39), (0.0, 0.387), (0.2, 0.391), (0.201, 0.448), (-0.2, 0.447)], TUBE, 0.5, 3, curve=False)
s.wash(F_, "seat", "seat", [(-0.215, 0.447), (0.0, 0.444), (0.215, 0.448), (0.212, 0.467), (0.0, 0.469), (-0.213, 0.466)], WOOD, 0.85, 3.5, curve=False)
s.glaze(F_, "seat-shade", "seat", [(-0.06, 0.45), (0.207, 0.453), (0.205, 0.462), (0.05, 0.459)], DEEP, 0.65, 3.55, curve=False)
s.wash(F_, "leg-front-r", "leg-front", [(-0.223, 0.0), (-0.198, 0.0), (-0.194, 0.22), (-0.19, 0.447), (-0.214, 0.448), (-0.218, 0.22)], TUBE, 0.5, 4, curve=False)
s.wash(F_, "leg-front-l", "leg-front", [(0.198, 0.0), (0.223, 0.0), (0.219, 0.23), (0.214, 0.447), (0.19, 0.448), (0.195, 0.23)], TUBE, 0.5, 4, curve=False)

# plan (ahead, left)
s.ground(P_, "ground-wash", "ground", [(0.02, -0.26), (0.3, -0.31), (0.56, -0.27), (0.6, 0.0), (0.56, 0.17), (0.49, 0.0), (0.46, -0.2), (0.2, -0.235)])
s.wash(P_, "leg-front-r", "leg-front", [(0.426, -0.223), (0.466, -0.222), (0.467, -0.196), (0.425, -0.197)], TUBE, 0.5, 1, curve=False)
s.wash(P_, "leg-front-l", "leg-front", [(0.425, 0.197), (0.467, 0.196), (0.466, 0.223), (0.426, 0.222)], TUBE, 0.5, 1, curve=False)
s.wash(P_, "seat", "seat", [(0.047, -0.19), (0.2, -0.2), (0.4, -0.211), (0.455, -0.212), (0.474, -0.19), (0.475, 0.0), (0.474, 0.19), (0.455, 0.213), (0.4, 0.212), (0.2, 0.202), (0.046, 0.191), (0.044, 0.0)], WOOD, 0.85, 3.5, curve=False)
s.glaze(P_, "seat-shade", "seat", [(0.2, -0.19), (0.4, -0.2), (0.452, -0.2), (0.465, -0.18), (0.466, 0.0), (0.464, 0.17), (0.44, 0.19), (0.4, 0.1), (0.42, 0.0), (0.36, -0.05), (0.3, -0.12), (0.18, -0.14)], DEEP, 0.65, 3.55)
s.glaze(P_, "seat-cool", "seat", [(0.33, -0.192), (0.45, -0.194), (0.461, -0.17), (0.462, -0.02), (0.44, -0.06), (0.42, -0.14), (0.36, -0.16)], COOL, 0.75, 3.56)
s.pencil(P_, "grain-0", "seat", [(0.2, 0.12), (0.29, 0.128), (0.37, 0.118), (0.43, 0.124)], 3.6)
s.pencil(P_, "grain-1", "seat", [(0.16, -0.02), (0.26, -0.012), (0.34, -0.022), (0.44, -0.015)], 3.6)
s.wash(P_, "rail", "back", [(0.044, -0.2), (0.036, 0.0), (0.043, 0.2), (0.062, 0.199), (0.055, 0.0), (0.063, -0.199)], WOOD, 0.85, 3.6, curve=False)
s.wash(P_, "backrest", "back", [(-0.004, -0.205), (-0.013, -0.1), (-0.013, 0.1), (-0.003, 0.205), (0.03, 0.204), (0.022, 0.1), (0.021, -0.1), (0.031, -0.204)], WOOD, 0.85, 3.7, curve=False)
s.glaze(P_, "backrest-shade", "back", [(0.004, -0.196), (-0.003, -0.1), (-0.003, 0.02), (0.012, 0.02), (0.012, -0.1), (0.021, -0.195)], DEEP, 0.65, 3.75, curve=False)
s.wash(P_, "post-r", "back", [(-0.011, -0.205), (0.012, -0.206), (0.013, -0.181), (-0.01, -0.18)], TUBE, 0.5, 3.8, curve=False)
s.wash(P_, "post-l", "back", [(-0.01, 0.18), (0.013, 0.181), (0.012, 0.206), (-0.011, 0.205)], TUBE, 0.5, 3.8, curve=False)

s.notes = text(
    "Drawn by hand for the aquarell style on the rig of the café chair; the realistic drawing was only read for the seat height, the rake of the back and the leg positions.",
    "Von Hand für den Aquarell-Stil auf dem Rig des Caféstuhls gezeichnet; die realistische Zeichnung wurde nur für Sitzhöhe, Lehnenneigung und Beinpositionen gelesen.",
)
s.decisions = {
    "essence": text(
        "Two pale burnt-sienna boards and a seat catch the light; a full burnt-sienna second wash and a touch of ultramarine sit on their shadow side. The painted steel frame is a handful of single ultramarine brush lines, the ground an ultramarine puddle in plan (none in the elevations: the whole chair tips about its feet and would tip a stroke with it).",
        "Zwei Bretter in heller gebrannter Siena und der Sitz fangen das Licht; eine volle Siena-Lavierung und ein Hauch Ultramarin liegen auf ihrer Schattenseite. Das lackierte Stahlgestell besteht aus wenigen einzelnen Ultramarin-Pinselstrichen, der Boden aus einer Ultramarin-Pfütze im Grundriss (keine in den Ansichten: der ganze Stuhl kippt um seine Füsse und würde einen Strich mitkippen).",
    ),
    "proportions": text(
        "Seat height 0.45 m, overall 0.88 m high, 0.49 m long and 0.45 m wide, the rake of the back and the splay of the front legs are kept; tubes are drawn slightly bowed, about 5 mm off the straight line.",
        "Sitzhöhe 0,45 m, Gesamthöhe 0,88 m, Länge 0,49 m und Breite 0,45 m, die Lehnenneigung und die Spreizung der Vorderbeine bleiben; die Rohre sind leicht gebogen gezeichnet, etwa 5 mm neben der Geraden.",
    ),
    "simplified": text(
        "Each tube is one brush line without a second wash (0.5 mm on paper); the rear leg and the back post are two strokes meeting at the seat; seat board and apron are two shapes; the wood grain is two graphite strokes.",
        "Jedes Rohr ist ein Pinselstrich ohne zweite Lavierung (0,5 mm auf dem Papier); Hinterbein und Lehnenpfosten sind zwei Striche, die sich am Sitz treffen; Sitzbrett und Zarge sind zwei Formen; die Holzmaserung besteht aus zwei Graphitstrichen.",
    ),
    "omitted": text(
        "Glides, post caps, the notches of the seat round the posts, the side stretchers in front and plan (hidden by legs and seat), screws.",
        "Gleiter, Pfostenkappen, die Ausklinkungen des Sitzes um die Pfosten, die seitlichen Stege in Vorderansicht und Grundriss (von Beinen und Sitz verdeckt), Schrauben.",
    ),
}
s.write()
