"""❄️ split-ac-indoor-unit at 1:500: the realistic drawing and the five styled drawings, every number set by hand for this unit.

Paper size: 0.42 mm deep, 0.58 mm high, 1.7 mm long. What reads: the D of the casing in the side view with the flap under its belly, a long bar from the front.
Frame of the bone `unit`: u away from the wall, v up, w along the unit. Run: `python3 🧰️split-ac-indoor-unit.py`.
"""
import importlib.util
import os

_spec = importlib.util.spec_from_file_location("pen", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b10_pen.py"))
pen = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(pen)
both, mark, part, sections, poly, rect, order = pen.both, pen.mark, pen.part, pen.sections, pen.poly, pen.rect, pen.order
CAT, SLUG, K = "🔌️appliances", "split-ac-indoor-unit", 500

# ───────────────────────── realistic ─────────────────────────
D = [[0.0, 0.0], [0.095, 0.0], [0.11, 0.001], [0.136, 0.017], [0.16, 0.031], [0.179, 0.0505], [0.199, 0.066], [0.207, 0.09], [0.21, 0.115], [0.21, 0.255], [0.2053, 0.2725], [0.1925, 0.2853], [0.175, 0.29], [0.0, 0.29]]
BLADE = [[-0.004, -0.004], [0.008, -0.0112], [0.0797, -0.0112], [0.0797, 0.0038], [-0.004, 0.0038]]
real = {
    "elevation": [
        {**part("casing", "unit", 0.88, "abs-white", regions=["casing", "intake-grille"]), "z": 1, **poly(D)},
        {**part("vane", "vane", 0.6, "abs-grey", region="discharge-vane"), "z": 2, **poly(BLADE)},
    ],
    "front": [
        {**part("casing", "unit", 0.88, "abs-white", region="casing"), "z": 1, **rect(-0.425, 0.0, 0.85, 0.29)},
        {**part("discharge-vane", "vane", 0.6, "abs-grey", region="discharge-vane"), "z": 2, **poly(BLADE, kind="extruded", sweep="w", z0=-0.392, z1=0.392)},
    ],
    "plan": [
        {**part("plan-casing", "unit", 0.88, "abs-white", region="casing"), "z": 1, **rect(0.0, -0.425, 0.21, 0.85)},
        {**part("plan-grille", "unit", 0.3, "abs-grey", region="intake-grille"), "z": 2, **rect(0.03, -0.395, 0.105, 0.79)},
    ],
}
pen.realistic(CAT, SLUG, K, {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, real, {
    "silhouette": both(
        "The 1:500 model, 0.42 mm by 0.58 mm from the side and 1.7 mm long: the casing D with the flap as a grey sliver under its belly in the side elevation, a plain bar with the flap band along its lower edge in front and the outline with the dark grille field in plan.",
        "Das Modell 1:500, von der Seite 0,42 mm mal 0,58 mm und 1,7 mm lang: das Gehäuse-D mit der Klappe als grauem Span unter dem Bauch in der Seitenansicht, ein schlichter Balken mit dem Klappenband an der Unterkante in der Vorderansicht und die Kontur mit dem dunklen Gitterfeld in der Draufsicht."),
    "retained": both("Casing with flat back and top, the 115 mm lower radius in five steps, the flap on its hinge and the grille field on top.", "Gehäuse mit flacher Rück- und Oberseite, der untere Radius von 115 mm in fünf Schritten, die Klappe an ihrem Gelenk und das Gitterfeld obenauf."),
    "merged": both("Panel, rims, side covers and the seat of the flap merge into the casing outline; the grille bars are one field.", "Blende, Ränder, Seitendeckel und der Sitz der Klappe gehen in der Gehäusekontur auf; die Gitterstäbe sind ein Feld."),
    "omitted": both("Panel line, display, rims and louvres; the top view omits the flap under the casing.", "Blendenlinie, Anzeige, Ränder und Lamellen; die Draufsicht lässt die Klappe unter dem Gehäuse weg."),
    "thinElements": both("The 8 to 5 mm flap is drawn as the 15 mm slab its curved body fills (0.03 mm on paper), so that fill and the 0.18 mm pen reach the 0.2 mm feature width.", "Die 8 bis 5 mm dicke Klappe ist als die 15-mm-Scheibe gezeichnet, die ihr gekrümmter Körper füllt (0,03 mm auf Papier), damit Füllung und 0,18-mm-Stift die Merkmalsbreite von 0,2 mm erreichen."),
    "hatching": both("None.", "Keine."),
    "styles": both("Casing 0.88, flap 0.6, grille 0.3; outline 0.18 mm.", "Gehäuse 0,88, Klappe 0,6, Gitter 0,3; Kontur 0,18 mm."),
    "overlays": both("Casing, grille and flap carry their regions.", "Gehäuse, Gitter und Klappe tragen ihre Regionen."),
})

# ───────────────────────── goofy ─────────────────────────
UP = [-0.7071, 0.0, 0.0, -0.7071]
P = {"penMm": 0.04}
g = {
    "shell": mark("shell", "unit", "cream", 0.95, **P, **sections([([0.089, 0.008, 0.0], 0.079, 0.394, 7), ([0.1, 0.027, 0.0], 0.097, 0.416, 7), ([0.105, 0.108, 0.0], 0.104, 0.424, 7), ([0.101, 0.238, 0.0], 0.098, 0.424, 7), ([0.092, 0.282, 0.0], 0.084, 0.411, 7), ([0.084, 0.29, 0.0], 0.077, 0.39, 7)], UP)),
    "slot": mark("slot", "unit", "shade", 0.4, **P, **sections([([0.166, 0.013, 0.0], 0.0291, 0.3744, 7), ([0.166, 0.0204, 0.0], 0.03, 0.386, 7), ([0.166, 0.0516, 0.0], 0.03, 0.386, 7), ([0.166, 0.059, 0.0], 0.0291, 0.3744, 7)], UP)),
    "flap": mark("flap", "vane", "sky", 0.7, **P, **sections([([0.031, -0.0208, 0.0], 0.04, 0.366, 6), ([0.0391, -0.0151, 0.0], 0.047, 0.383, 6), ([0.0496, -0.0074, 0.0], 0.039, 0.377, 6)], [-0.6814, 0.189, 0.189, -0.6814])),
}
pen.styled(CAT, SLUG, "goofy", K, {
    "elevation": order(g, [("shell", 1), ("slot", 2), ("flap", 3)]),
    "front": order(g, [("shell", 1), ("flap", 2), ("slot", 3)]),
    "plan": order(g, [("flap", 1), ("slot", 2), ("shell", 3)]),
}, {
    "essence": both("Confetti of an air conditioner: a long cream sausage with a dark mouth and a blue tongue.", "Konfetti eines Klimageräts: eine lange cremefarbene Wurst mit dunklem Maul und blauer Zunge."),
    "proportions": both("Shell 0.85 m long and 0.21 m fat, mouth 60 mm and tongue 94 mm deep as in the body; every shape with the 0.04 mm pen of a small figure.", "Schale 0,85 m lang und 0,21 m dick, Maul 60 mm und Zunge 94 mm tief wie im Körper; jede Form mit dem 0,04-mm-Stift der kleinen Figur."),
    "simplified": both("The wall plate merges into the back of the shell.", "Die Wandplatte geht im Rücken der Schale auf."),
    "omitted": both("Wall plate, the three intake pads and the blue readout, each thinner than the 50 mm the small contour covers.", "Wandplatte, die drei Ansaugpolster und die blaue Anzeige, jedes dünner als die 50 mm, die die kleine Kontur deckt."),
})

# ───────────────────────── aquarell ─────────────────────────
W = [-0.7071, 0.0, 0.0, 0.7071]


def pool(d):
    return {**mark("ground-pool", "unit", "shadow-blue", 0.8, role="ground"), "groundProjection": True, "kind": "path", "d": d}


a = {
    "indoor-enclosure": mark("indoor-enclosure", "unit", "paper", 0.92, **sections([([0.086, 0.004, 0.0], 0.084, 0.398, 11), ([0.099, 0.028, 0.0], 0.098, 0.417, 12), ([0.107, 0.171, 0.0], 0.103, 0.425, 12), ([0.103, 0.252, 0.0], 0.103, 0.422, 12), ([0.093, 0.29, 0.0], 0.091, 0.403, 10)], W)),
    "intake": mark("intake", "unit", "shadow-blue", 0.77, **sections([([0.1065, 0.285, 0.0], 0.0465, 0.365, 16), ([0.1065, 0.289, 0.0], 0.0465, 0.365, 16)], W)),
    "rotating-vane": mark("rotating-vane", "vane", "shadow-blue", 0.77, **sections([([0.0256, -0.0221, 0.0], 0.035, 0.387, 13), ([0.0461, -0.017, 0.0], 0.039, 0.391, 13), ([0.0724, -0.0083, 0.0], 0.021, 0.387, 13)], [-0.6814, 0.189, -0.189, 0.6814])),
}
wash = [("indoor-enclosure", 4), ("intake", 5), ("rotating-vane", 6)]
pen.styled(CAT, SLUG, "aquarell", K, {
    "elevation": order(a, wash) + [pool("M0.008,0.0C0.07,0.0035 0.14,0.0028 0.202,0.0C0.15,-0.0048 0.07,-0.0055 0.008,0.0Z")],
    "front": order(a, wash) + [pool("M-0.4,0.0C-0.15,0.0036 0.16,0.0028 0.4,0.0C0.17,-0.0048 -0.12,-0.0055 -0.4,0.0Z")],
    "plan": order(a, wash) + [pool("M0.008,-0.09C0.012,-0.26 0.03,-0.39 0.072,-0.4C0.15,-0.33 0.2,-0.1 0.202,0.05C0.2,0.24 0.18,0.39 0.134,0.4C0.05,0.33 0.004,0.1 0.008,-0.09Z")],
}, {
    "essence": both("A long white bar left as bare paper in its pencil line, with one blue touch along the top and one under the belly.", "Ein langer weißer Balken, als blankes Papier in seiner Bleistiftlinie belassen, mit einem blauen Tupfer entlang der Oberseite und einem unter dem Bauch."),
    "proportions": both("The enclosure keeps its five sections with the bulge at 0.17 m; the vane is a blue stroke 78 mm deep and 0.78 m long.", "Das Gehäuse behält seine fünf Schnitte mit dem Bauch bei 0,17 m; die Klappe ist ein blauer Strich von 78 mm Tiefe und 0,78 m Länge."),
    "simplified": both("The intake is one blue wash without its ribs; the ground stroke is a dash of three placed points.", "Der Ansaug ist eine blaue Lasur ohne seine Rippen; der Bodenstrich ist ein Strich aus drei gesetzten Punkten."),
    "omitted": both("The four intake ribs, the status window and every graphite stroke.", "Die vier Ansaugrippen, das Statusfenster und jeder Graphitstrich."),
})

# ───────────────────────── manga ─────────────────────────
Q = [0.7071, 0.0, 0.0, 0.7071]


def ink(ident, bone, swatch, tone, rows, rotation=Q):
    return {"kind": "loft", "id": ident, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": tone, "swatch": swatch, "sections": sections(rows, rotation)["sections"]}


m = {
    "mount": ink("mount", "unit", "black", 0.04, [([0.009, 0.023, 0], 0.009, 0.382, 12.0), ([0.009, 0.267, 0], 0.009, 0.382, 12.0)]),
    "case": ink("case", "unit", "white", 1.0, [([0.084, 0.0, 0], 0.069, 0.393, 8.0), ([0.103, 0.038, 0], 0.098, 0.419, 8.0), ([0.11, 0.167, 0], 0.101, 0.425, 8.0), ([0.103, 0.252, 0], 0.097, 0.42, 8.0), ([0.091, 0.29, 0], 0.081, 0.397, 8.0)]),
    "outlet": ink("outlet", "unit", "black", 0.04, [([0.164, 0.017, 0], 0.033, 0.368, 12.0), ([0.164, 0.042, 0], 0.033, 0.368, 12.0)]),
    "flap": ink("flap", "vane", "black", 0.04, [([-0.0038, 0.0048, 0.0], 0.005, 0.367, 8.0), ([0.035, -0.0161, 0.0], 0.005, 0.375, 8.0), ([0.0883, -0.0225, 0.0], 0.005, 0.368, 8.0)], [0.61543, 0.3482, 0.3482, 0.61543]),
}
pen.styled(CAT, SLUG, "manga", K, {
    "elevation": order(m, [("mount", 0.382), ("case", 0.425), ("outlet", 0.368), ("flap", 0.375)]),
    "front": order(m, [("mount", 0.018), ("case", 0.211), ("outlet", 0.197), ("flap", 0.202)]),
    "plan": order(m, [("flap", 0.037), ("outlet", 0.042), ("mount", 0.267), ("case", 0.29)]),
}, {
    "essence": both("A sign: a long white bar with a black mouth under its belly and a black line where it meets the wall.", "Ein Zeichen: ein langer weißer Balken mit schwarzem Maul unter dem Bauch und einer schwarzen Linie an der Wand."),
    "proportions": both("The white case is 1.7 mm long on paper; the outlet is a black band 66 mm deep; the flap is a black stroke at its true 10 mm.", "Das weiße Gehäuse ist auf dem Papier 1,7 mm lang; der Auslass ist ein schwarzes Band von 66 mm Tiefe; die Klappe ist ein schwarzer Strich in ihren wahren 10 mm."),
    "simplified": both("The mounting plate is 18 mm deep, too narrow for a screentone, and turns spot black; the 10 mm flap would close up as a white sliver and is a solid black stroke.", "Die Montageplatte ist 18 mm tief, zu schmal für einen Rasterton, und wird tiefschwarz; die 10 mm dicke Klappe liefe als weißer Span zu und ist ein schwarzer Vollstrich."),
    "omitted": both("The status mark, screentone, shadow plane and every glint.", "Die Statusmarke, Rasterton, Schattenfläche und jedes Glanzlicht."),
})

# ───────────────────────── futuristic ─────────────────────────
F = {"penMm": 0.07}


def bar(z0, z1):
    return {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}


f = {
    "wall-hull": mark("wall-hull", "unit", "hull", 0.26, **F, **poly([[0.0, 0.016], [0.036, 0.0], [0.151, 0.0], [0.208, 0.067], [0.211, 0.219], [0.174, 0.29], [0.012, 0.29], [0.0, 0.261]], **bar(-0.425, 0.425))),
    "cover": mark("cover", "unit", "hull-lift", 0.42, **F, **poly([[0.175, 0.084], [0.205, 0.099], [0.208, 0.212], [0.178, 0.276], [0.159, 0.273]], **bar(-0.404, 0.404))),
    "guide": mark("guide", "vane", "hull-deep", 0.14, **F, **poly([[-0.005, 0.0009], [0.0065, -0.0072], [0.0751, -0.0076], [0.076, 0.0036]], **bar(-0.392, 0.392))),
    "tell-tale": mark("tell-tale", "unit", "cyan", 0.86, **F, **poly([[0.2, 0.16], [0.208, 0.16], [0.21, 0.235], [0.202, 0.235]], **bar(0.2, 0.35))),
}
pen.styled(CAT, SLUG, "futuristic", K, {
    "elevation": order(f, [("tell-tale", 27.63), ("guide", 33.92), ("cover", 34.04), ("wall-hull", 34.25)]),
    "front": order(f, [("guide", 31.83), ("cover", 32.08), ("wall-hull", 32.09), ("tell-tale", 32.1)]),
    "plan": order(f, [("guide", 30.48), ("tell-tale", 31.98), ("cover", 32.76), ("wall-hull", 32.9)]),
}, {
    "essence": both("A navy faceted wall hull with a raised cover plate, a dark guide blade under its chin and one cyan tell-tale on its face.", "Ein marineblauer facettierter Wandrumpf mit erhabener Deckplatte, einem dunklen Leitblatt unter dem Kinn und einem cyanfarbenen Kontrolllicht auf der Front."),
    "proportions": both("Hull in eight facets over the full 0.85 m; the tell-tale is widened from 11 by 62 mm to 75 by 150 mm, the smallest light that prints at 1:500; pens thinned to 0.07 mm.", "Rumpf in acht Facetten über die vollen 0,85 m; das Kontrolllicht ist von 11 mal 62 mm auf 75 mal 150 mm verbreitert, das kleinste Licht, das bei 1:500 druckt; Stifte auf 0,07 mm verdünnt."),
    "simplified": both("Every plate has the role body; the display register merges into the cover plate.", "Jede Platte hat die Rolle Körper; das Anzeigeregister geht in der Deckplatte auf."),
    "omitted": both("The visor register, seams and every construction line.", "Das Visierregister, Fugen und jede Konstruktionslinie."),
})

# ───────────────────────── retro ─────────────────────────
C = {"penMm": 0.002}
END = [[0.004, 0.02], [0.055, 0.007], [0.154, 0.046], [0.203, 0.111], [0.205, 0.218], [0.181, 0.267], [0.132, 0.285], [0.008, 0.279]]
r = {
    "wrap": mark("wrap", "unit", "cream", 0.92, **C, **poly([[0.0, 0.014], [0.065, 0.0], [0.136, 0.032], [0.194, 0.093], [0.21, 0.171], [0.2, 0.246], [0.137, 0.29], [0.0, 0.28]], **bar(-0.395, 0.395))),
    "end-left": mark("end-left", "unit", "mustard-flat", 0.68, **C, **poly(END, **bar(-0.425, -0.395))),
    "end-right": mark("end-right", "unit", "mustard-flat", 0.68, **C, **poly(END, **bar(0.395, 0.425))),
    "outlet": mark("outlet", "unit", "brown-black", 0.1, **C, **poly([[0.1, 0.019], [0.116, 0.018], [0.174, 0.06], [0.163, 0.066]], **bar(-0.375, 0.375))),
    "discharge-flap": mark("discharge-flap", "vane", "burnt-orange-flat", 0.5, **C, **poly([[-0.0057, -0.0013], [0.0052, -0.0055], [0.0477, -0.0086], [0.0799, -0.0035], [0.0732, 0.0029], [0.0324, 0.0029]], **bar(-0.392, 0.392))),
}
cut = [("wrap", 1.1), ("end-left", 1.13), ("end-right", 1.13), ("outlet", 1.16), ("discharge-flap", 1.22)]
pen.styled(CAT, SLUG, "retro", K, {"elevation": order(r, cut), "front": order(r, cut), "plan": order(r, cut)}, {
    "essence": both("A cut-out: a cream bar between two mustard ends with a dark mouth and an orange flap under its belly.", "Ein Scherenschnitt: ein cremefarbener Balken zwischen zwei senfgelben Enden mit dunklem Maul und oranger Klappe unter dem Bauch."),
    "proportions": both("Wrap cut in eight straight cuts, ends 30 mm thick, flap 86 mm deep and 8 mm thick at its true size.", "Mantel in acht geraden Schnitten, Enden 30 mm dick, Klappe 86 mm tief und 8 mm dick in wahrer Größe."),
    "simplified": both("Fascia into the wrap: five shapes, three inks besides cream.", "Blende in den Mantel: fünf Formen, drei Farben neben Creme."),
    "omitted": both("Intake mat with its strips and ribs, the guide fins and the teal temperature display.", "Ansaugmatte mit ihren Streifen und Rippen, die Leitfinnen und die petrolfarbene Temperaturanzeige."),
})
# ───────────────────────── volumes 1:500, where `volumes-feature` demands it ─────────────────────────
# With the drawing authored, no solid of 1:500 may be thinner than 75 mm on the bone `unit`: the jet surface names the layer of its casing region, back plate, side frames and mass marker grow to 75 mm.
pen.volume(CAT, SLUG, 500, "thermal", "th-cold-jet", "layer", None, "shell")
pen.volume(CAT, SLUG, 500, "structure", "member-back", "size", [0.02, 0.28, 0.78], [0.075, 0.28, 0.78])
pen.volume(CAT, SLUG, 500, "structure", "member-back", "transform.translation", [0.01, 0.144, 0.0], [0.0375, 0.144, 0.0])
pen.volume(CAT, SLUG, 500, "structure", "member-side-frame", "from", 0.37, 0.325)
pen.volume(CAT, SLUG, 500, "structure", "member-side-frame", "repeat.translation", [0, 0, -0.77], [0, 0, -0.725])
pen.volume(CAT, SLUG, 500, "structure", "mass-unit", "radii", [0.02, 0.02, 0.02], [0.0375, 0.0375, 0.0375])
print("split-ac-indoor-unit 1:500 written")
