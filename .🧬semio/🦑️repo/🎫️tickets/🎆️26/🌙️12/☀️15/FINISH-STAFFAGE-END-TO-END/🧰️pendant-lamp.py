"""💡️ pendant-lamp at 1:500: the realistic drawing and the five styled drawings, every number set by hand for this lamp.

Paper size: 1.6 mm tall, the shade 0.53 mm wide. What reads: a ceiling bar, a hair of cord and a bell. Run: `python3 🧰️pendant-lamp.py`.
"""
import importlib.util
import os

_spec = importlib.util.spec_from_file_location("pen", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b10_pen.py"))
pen = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(pen)
both = pen.both
CAT, SLUG, K = "🔌️appliances", "pendant-lamp", 500
ALONG = [0.5, 0.5, 0.5, 0.5]
TURN = {"kind": "revolved", "axis": "u", "axisX": 0, "mirror": True}


def turned(bone):
    return {**TURN, "axisBone": bone}


# ───────────────────────── realistic ─────────────────────────
ROSE = [[0, 0.05], [0.024, 0.05], [0.03, 0.044], [0.03, -0.044], [0.024, -0.05], [0, -0.05]]
BELL = [[-0.03, 0.0155], [0, 0.0155], [0.004, 0.043], [0.022, 0.076], [0.056, 0.103], [0.1, 0.122], [0.1385, 0.133],
        [0.1385, -0.133], [0.1, -0.122], [0.056, -0.103], [0.022, -0.076], [0.004, -0.043], [0, -0.0155], [-0.03, -0.0155]]
PEAR = [[0.028, 0.018], [0.058, 0.03], [0.086, 0.029], [0.101, 0.019], [0.108, 0.007], [0.108, -0.007], [0.101, -0.019], [0.086, -0.029], [0.058, -0.03], [0.028, -0.018]]


def real(view):
    rose = {"id": "rose", "bone": "rose", "role": "body", "z": 3, "filled": True, "tone": 0.7, "region": "rose", "material": "rose-polymer", "kind": "poly", "points": ROSE, "closed": True}
    cord = {"id": "cord", "bone": "cord", "role": "body", "z": 3, "filled": True, "tone": 0.15, "region": "cord", "material": "textile-cord", "kind": "rect", "x": 0, "y": -0.008, "w": 0.6, "h": 0.016}
    bulb = {"id": "bulb", "bone": "bulb", "role": "body", "z": 3.3, "filled": True, "tone": 0.85, "region": "bulb-glass", "material": "bulb-glass", "kind": "poly", "points": PEAR, "closed": True}
    shade = {"id": "shade", "bone": "shade", "role": "body", "z": 3.4, "filled": True, "tone": 0.4, "regions": ["shade", "lampholder"], "material": "enamel-white", "kind": "poly", "points": BELL, "closed": True}
    if view == "elevation":
        return [rose, cord, bulb, shade]
    if view == "front":
        return [{**rose, "solid": turned("rose")}, {**cord, "solid": turned("cord")}, {**bulb, "solid": turned("bulb")}, {**shade, "solid": turned("shade")}]
    return [{**shade, "id": "plan-shade", "solid": turned("shade")}, {**rose, "id": "plan-rose", "z": 3.6, "solid": turned("rose")}]


pen.realistic(CAT, SLUG, K, {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, {v: real(v) for v in ("elevation", "front", "plan")}, {
    "silhouette": both(
        "A hanging sign 1.6 mm by 0.53 mm on paper: a short bar under the ceiling, a hair of cord and a bell whose rim is the widest line of the figure. Front view: the same turned figure. Top view: the 0.266 m shade disc under the 0.1 m rose.",
        "Ein hängendes Zeichen von 1,6 mm mal 0,53 mm auf Papier: ein kurzer Balken unter der Decke, ein Haar von Kabel und eine Glocke, deren Rand die breiteste Linie der Figur ist. Vorderansicht: dieselbe gedrehte Figur. Draufsicht: die Schirmscheibe von 0,266 m unter der Rosette von 0,1 m."),
    "retained": both(
        "Height 0.8 m, shade width 0.266 m, the 0.6 m cord drop, the dome of the bell in five stations and the bulb crown below the rim.",
        "Höhe 0,8 m, Schirmbreite 0,266 m, die Abhängung von 0,6 m, die Kuppel der Glocke in fünf Stationen und die Lampenkuppe unter dem Rand."),
    "merged": both(
        "Collar, lampholder and shade are one bell with a 31 mm neck (the shape lists shade and lampholder as merged regions); cap and glass are one pear behind the bell; the chamfered rose is one bar.",
        "Hülse, Fassung und Schirm sind eine Glocke mit 31 mm Hals (die Form führt Schirm und Fassung als zusammengeführte Regionen); Sockel und Glas sind eine Birne hinter der Glocke; die gefaste Rosette ist ein Balken."),
    "omitted": both(
        "Rolled rim, cord grip, thread, filament, highlight, pull-switch and the wall thickness of the shade. The top view omits cord and bulb, which hang under the rose and inside the shade.",
        "Wulstrand, Zugentlastung, Gewinde, Wendel, Glanzlicht, Zugschalter und die Wandstärke des Schirms. Die Draufsicht lässt Kabel und Lampe weg, die unter der Rosette und im Schirm hängen."),
    "thinElements": both(
        "The cord is widened from 6.6 to 16 mm (0.03 mm on paper) so that fill and the 0.18 mm pen reach the 0.2 mm feature width; the bulb crown is drawn 10.5 mm instead of 7.5 mm below the rim (0.02 mm) for the same reason; the rose keeps its true 30 mm (0.06 mm).",
        "Das Kabel ist von 6,6 auf 16 mm verbreitert (0,03 mm auf Papier), damit Füllung und 0,18-mm-Stift die Merkmalsbreite von 0,2 mm erreichen; die Lampenkuppe ist aus demselben Grund 10,5 mm statt 7,5 mm unter dem Rand gezeichnet (0,02 mm); die Rosette behält ihre wahren 30 mm (0,06 mm)."),
    "hatching": both("None.", "Keine."),
    "styles": both("Rose 0.7, cord 0.15, shade 0.4, bulb 0.85; one body pen of 0.18 mm, no detail pen.", "Rosette 0,7, Kabel 0,15, Schirm 0,4, Lampe 0,85; ein Körperstift von 0,18 mm, kein Detailstift."),
    "overlays": both("The bell lists shade and lampholder as merged regions; rose, cord and bulb carry their own regions.", "Die Glocke führt Schirm und Fassung als zusammengeführte Regionen; Rosette, Kabel und Lampe tragen ihre eigenen Regionen."),
})


def loft(ident, bone, swatch, tone, stations, rotation=ALONG, **more):
    sections = [{"at": [u, 0.0, 0.0], "rx": r, "ry": r, **({"rotation": rotation} if rotation else {})} for u, r in stations]
    return {"id": ident, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": tone, "swatch": swatch, **more, "kind": "loft", "sections": sections}


def order(shapes, ranks):
    return [{**shapes[name], "z": z} for name, z in ranks]


# ───────────────────────── goofy: the confetti ─────────────────────────
g = {
    "rose": loft("rose", "rose", "cream", 0.95, [(0.029, 0.029), (0.017, 0.043), (0.0, 0.043)], penMm=0.04),
    "cord": loft("cord", "cord", "ink", 0.1, [(0.593, 0.008), (0.0, 0.008)], None, penMm=0.04),
    "socket": loft("socket", "holder", "sunflower", 0.85, [(0.071, 0.021), (0.031, 0.025), (0.0, 0.02), (-0.01, 0.013)], penMm=0.04),
    "enamel": loft("enamel", "shade", "sky", 0.7, [(0.117, 0.132), (0.103, 0.131), (0.07, 0.113), (0.028, 0.074), (0.0, 0.032)], penMm=0.04),
    "bulb": loft("bulb", "bulb", "sunflower", 0.85, [(0.103, 0.01), (0.092, 0.0236), (0.077, 0.0309), (0.062, 0.033), (0.047, 0.0309), (0.032, 0.0236), (0.021, 0.01)], penMm=0.04),
}
side = [("rose", 1), ("cord", 2), ("socket", 3), ("enamel", 4), ("bulb", 5)]
pen.styled(CAT, SLUG, "goofy", K, {"elevation": order(g, side), "front": order(g, side), "plan": order(g, [("bulb", 1), ("enamel", 2), ("socket", 3), ("cord", 4), ("rose", 5)])}, {
    "essence": both("Confetti of a lamp: a fat blue bell on a black hose with a yellow ball peeping out below.", "Konfetti einer Lampe: eine dicke blaue Glocke am schwarzen Schlauch, unten lugt eine gelbe Kugel hervor."),
    "proportions": both("The cord hose is 16 mm thick instead of 6.6 mm and the bulb a ball of 66 by 86 mm; every shape is drawn with the 0.04 mm pen of a small figure (0.1 mm contour).", "Der Kabelschlauch ist 16 mm dick statt 6,6 mm und die Lampe eine Kugel von 66 mal 86 mm; jede Form ist mit dem 0,04-mm-Stift der kleinen Figur gezeichnet (0,1 mm Kontur)."),
    "simplified": both("The cream lining of the rim merges into the blue bell; the bulb is one ball without its cap.", "Das cremefarbene Futter des Rands geht in der blauen Glocke auf; die Lampe ist eine Kugel ohne Sockel."),
    "omitted": both("Lining ring, cord grip, rim bead and every highlight.", "Futterring, Zugentlastung, Randwulst und jedes Glanzlicht."),
})

# ───────────────────────── aquarell: a pale blot on a hair ─────────────────────────
WET = [0.5, 0.5, -0.5, -0.5]
a = {
    "rose": loft("rose", "rose", "shadow-blue", 0.72, [(0.03, 0.023), (0.009, 0.045), (0.0, 0.046)], WET),
    "textile-drop": loft("textile-drop", "cord", "sepia", 0.79, [(0.0, 0.003), (0.6, 0.003)], None),
    "lamp-holder": loft("lamp-holder", "holder", "yellow-ochre", 0.82, [(0.073, 0.018), (0.015, 0.019), (-0.003, 0.011)], WET),
    "glowing-lamp": loft("glowing-lamp", "bulb", "yellow-ochre-pale", 0.77, [(0.105, 0.001), (0.094, 0.02), (0.066, 0.0308), (0.04, 0.0312), (0.012, 0.0195), (0.001, 0.001)], WET),
    "enamel-dome": loft("enamel-dome", "shade", "paper", 0.94, [(0.128, 0.132), (0.119, 0.133), (0.066, 0.098), (0.024, 0.061), (0.0, 0.023)], WET),
}
wash = [("rose", 2), ("textile-drop", 3), ("lamp-holder", 4), ("glowing-lamp", 4), ("enamel-dome", 5)]


def pool(d):
    return {"id": "ground-pool", "bone": "rose", "role": "ground", "groundProjection": True, "z": 0, "filled": True, "tone": 0.8, "swatch": "shadow-blue", "kind": "path", "d": d}


pen.styled(CAT, SLUG, "aquarell", K, {
    "elevation": order(a, wash) + [pool("M0.8,-0.112C0.7968,-0.041 0.7975,0.047 0.8,0.112C0.8046,0.052 0.8052,-0.038 0.8,-0.112Z")],
    "front": order(a, wash) + [pool("M-0.112,0.0C-0.041,0.0032 0.047,0.0025 0.112,0.0C0.052,-0.0046 -0.038,-0.0052 -0.112,0.0Z")],
    "plan": order(a, wash) + [pool("M-0.112,-0.021C-0.094,-0.088 -0.022,-0.117 0.041,-0.101C0.099,-0.072 0.121,-0.012 0.106,0.043C0.082,0.101 0.021,0.119 -0.043,0.104C-0.092,0.079 -0.121,0.031 -0.112,-0.021Z")],
}, {
    "essence": both("A pale bell blot on a hair of sepia, a blue touch at the ceiling and a short blue dash on the floor below.", "Ein heller Glockenfleck an einem Haar aus Sepia, ein blauer Tupfer an der Decke und ein kurzer blauer Strich auf dem Boden darunter."),
    "proportions": both("The cord keeps its true 6 mm, a wider stroke would outweigh the 0.53 mm bell; the ochre lamp shows 5 mm below the rim.", "Das Kabel behält seine wahren 6 mm, ein breiterer Strich würde die 0,53 mm breite Glocke erdrücken; die ockerfarbene Lampe zeigt sich 5 mm unter dem Rand."),
    "simplified": both("One first wash per part, the lamp in six stations instead of seven; the ground stroke is a dash of four placed points.", "Eine erste Lasur je Teil, die Lampe in sechs statt sieben Stationen; der Bodenstrich ist ein Strich aus vier gesetzten Punkten."),
    "omitted": both("Second washes, graphite strokes, the rim bead and the braid of the cord.", "Zweite Lasuren, Graphitstriche, der Randwulst und das Geflecht des Kabels."),
})

# ───────────────────────── manga: black thread, white bell ─────────────────────────


def ink(ident, bone, swatch, tone, stations):
    sections = [{"at": [u, 0.0, 0.0], "rx": r, "ry": r, "exponent": 2.0, "rotation": ALONG} for u, r in stations]
    return {"kind": "loft", "id": ident, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": tone, "swatch": swatch, "sections": sections}


m = {
    "rose": ink("rose", "rose", "black", 0.04, [(0.025, 0.036), (0.003, 0.046), (0.0, 0.047)]),
    "cord": ink("cord", "cord", "black", 0.04, [(0.601, 0.003), (-0.002, 0.003)]),
    "socket": ink("socket", "holder", "black", 0.04, [(0.082, 0.018), (0.003, 0.019), (-0.002, 0.012)]),
    "shade": ink("shade", "shade", "white", 1.0, [(0.116, 0.133), (0.1, 0.13), (0.065, 0.111), (0.025, 0.073), (-0.002, 0.024)]),
    "bulb": ink("bulb", "bulb", "white", 1.0, [(0.105, 0.007), (0.096, 0.022), (0.071, 0.031), (0.044, 0.026), (0.01, 0.013)]),
}
near = [("rose", 0.047), ("cord", 0.003), ("socket", 0.019), ("shade", 0.133), ("bulb", 0.031)]
pen.styled(CAT, SLUG, "manga", K, {"elevation": order(m, near), "front": order(m, near), "plan": order(m, [("rose", 0.8), ("cord", 0.778), ("socket", 0.178), ("shade", 0.148), ("bulb", 0.095)])}, {
    "essence": both("A sign: a black bar, a black thread and a white bell.", "Ein Zeichen: ein schwarzer Balken, ein schwarzer Faden und eine weiße Glocke."),
    "proportions": both("Cord at its true 6 mm as a solid black stroke; the bell is the only white, 0.53 mm wide on paper.", "Kabel in seinen wahren 6 mm als schwarzer Vollstrich; die Glocke ist das einzige Weiß, 0,53 mm breit auf dem Papier."),
    "simplified": both("Rose and lampholder are narrower than three body pens and turn spot black with the cord, so bar, thread and neck are one ink; the white bulb is a dot under the rim.", "Rosette und Fassung sind schmaler als drei Körperstifte und werden mit dem Kabel tiefschwarz, sodass Balken, Faden und Hals eine Tusche sind; die weiße Lampe ist ein Punkt unter dem Rand."),
    "omitted": both("Screentone, shadow plane, glint and every stroke inside the bell.", "Rasterton, Schattenfläche, Glanzlicht und jeder Strich in der Glocke."),
})

# ───────────────────────── futuristic: navy glyph with one light ─────────────────────────


def plate(ident, bone, swatch, tone, half):
    return {"id": ident, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": tone, "swatch": swatch, "penMm": 0.07, "kind": "poly", "points": half, "closed": True,
            "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}}


def octagon(ident, bone, swatch, tone, flat, corner):
    points = [[flat, -corner], [flat, corner], [corner, flat], [-corner, flat], [-flat, corner], [-flat, -corner], [-corner, -flat], [corner, -flat]]
    return {"id": ident, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": tone, "swatch": swatch, "penMm": 0.07, "kind": "poly", "points": points, "closed": True}


f = {
    "rose": plate("rose", "rose", "hull-deep", 0.14, [[0.0, 0.0], [0.0, 0.047], [0.016, 0.05], [0.024, 0.035], [0.024, 0.0]]),
    "flex": plate("flex", "cord", "hull", 0.26, [[-0.002, 0.0], [-0.002, 0.003], [0.602, 0.004], [0.602, 0.0]]),
    "socket": plate("socket", "holder", "hull-lift", 0.42, [[0.0, 0.0], [0.0, 0.014], [0.025, 0.02], [0.096, 0.016], [0.096, 0.0]]),
    "bell": plate("bell", "shade", "hull", 0.26, [[0.0, 0.0], [0.0, 0.022], [0.038, 0.047], [0.104, 0.12], [0.138, 0.133], [0.138, 0.0]]),
    "diffuser": plate("diffuser", "bulb", "holo", 0.6, [[0.0, 0.0], [0.0, 0.014], [0.051, 0.03], [0.091, 0.025], [0.105, 0.013], [0.105, 0.0]]),
    "bell-top": octagon("bell", "shade", "hull", 0.26, 0.133, 0.0551),
    "rose-top": octagon("rose", "rose", "hull-deep", 0.14, 0.05, 0.0207),
}
glyph = [("flex", 30.036), ("socket", 30.2), ("diffuser", 30.3), ("rose", 30.5), ("bell", 31.33)]
pen.styled(CAT, SLUG, "futuristic", K, {"elevation": order(f, glyph), "front": order(f, glyph), "plan": order(f, [("bell-top", 31.46), ("rose-top", 38.0)])}, {
    "essence": both("A navy chamfered bell on a hairline with one holo light below its rim.", "Eine marineblaue gefaste Glocke an einer Haarlinie mit einem Hololicht unter ihrem Rand."),
    "proportions": both("Bell in three 45-degree tiers to the true 0.266 m rim; the diffuser shows 8 mm of light below it; pens thinned to 0.07 mm for the 1.6 mm glyph.", "Glocke in drei 45-Grad-Stufen bis zum wahren Rand von 0,266 m; der Diffusor zeigt 8 mm Licht darunter; Stifte für das 1,6 mm große Zeichen auf 0,07 mm verdünnt."),
    "simplified": both("Every plate has the role body; the top view is the two octagons of bell and rose, the hidden line, socket and diffuser are not repeated there.", "Jede Platte hat die Rolle Körper; die Draufsicht besteht aus den zwei Achtecken von Glocke und Rosette, die verdeckte Leitung, Fassung und Diffusor werden dort nicht wiederholt."),
    "omitted": both("Seams, rim light, cable twist and every construction line.", "Fugen, Randlicht, Kabeldrall und jede Konstruktionslinie."),
})

# ───────────────────────── retro: cut-out bell ─────────────────────────


def cut(ident, bone, swatch, tone, half):
    return {"id": ident, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": tone, "swatch": swatch, "penMm": 0.002, "kind": "poly", "points": half, "closed": True,
            "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "mirror": True}}


r = {
    "ceiling-rose": cut("ceiling-rose", "rose", "cream", 0.92, [[0.0, 0.0], [0.0, 0.049], [0.004, 0.05], [0.014, 0.047], [0.024, 0.024], [0.03, 0.01], [0.03, 0.0]]),
    "textile-cord": cut("textile-cord", "cord", "brown-black", 0.1, [[0.004, 0.0], [0.004, 0.0033], [0.603, 0.0033], [0.603, 0.0]]),
    "socket": cut("socket", "holder", "mustard-flat", 0.68, [[0.0, 0.0], [0.0, 0.011], [0.005, 0.017], [0.044, 0.0212], [0.087, 0.0212], [0.096, 0.018], [0.096, 0.0]]),
    "clear-bulb": cut("clear-bulb", "bulb", "cream", 0.92, [[0.0245, 0.0], [0.0245, 0.012], [0.047, 0.018], [0.071, 0.03], [0.092, 0.021], [0.105, 0.0]]),
    "enamel-bell": cut("enamel-bell", "shade", "teal-flat", 0.4, [[0.0, 0.0], [0.0, 0.017], [0.028, 0.057], [0.073, 0.103], [0.135, 0.133], [0.139, 0.133], [0.139, 0.0]]),
}
pen.styled(CAT, SLUG, "retro", K, {
    "elevation": order(r, [("textile-cord", 1.07), ("socket", 1.09), ("clear-bulb", 1.1), ("enamel-bell", 1.12), ("ceiling-rose", 1.14)]),
    "front": order(r, [("textile-cord", 1.07), ("socket", 1.09), ("clear-bulb", 1.1), ("enamel-bell", 1.12), ("ceiling-rose", 1.14)]),
    "plan": order(r, [("textile-cord", 1.07), ("socket", 1.09), ("clear-bulb", 1.1), ("enamel-bell", 1.24), ("ceiling-rose", 1.26)]),
}, {
    "essence": both("A cut-out: a teal bell on a dark thread under a cream button.", "Ein Scherenschnitt: eine petrolfarbene Glocke an einem dunklen Faden unter einem cremefarbenen Knopf."),
    "proportions": both("The bell is cut solid to its axis in four straight cuts per side; the cream bulb tip shows below the rim.", "Die Glocke ist in vier geraden Schnitten je Seite massiv bis zur Achse geschnitten; die cremefarbene Lampenspitze ist unter dem Rand sichtbar."),
    "simplified": both("Cord grip into the rose, brass collar into the socket, rolled edge into the bell: five shapes, three inks besides cream.", "Zugentlastung in die Rosette, Messingkragen in die Fassung, Bördelrand in die Glocke: fünf Formen, drei Farben neben Creme."),
    "omitted": both("Collar grooves, the orange rolled edge and the wall thickness of the shade.", "Kragenrillen, der orange Bördelrand und die Wandstärke des Schirms."),
})
# ───────────────────────── volumes 1:500, where `volumes-feature` demands it ─────────────────────────
# With the drawing authored, no solid of 1:500 may be thinner than min(75 mm, the thinnest drawing of its bone). Thermal surfaces name their layer, as the shells of the finer scales do; structural solids grow to the limit of their bone.
pen.volume(CAT, SLUG, 500, "thermal", "th-lampholder", "layer", None, "brass-shell")
pen.volume(CAT, SLUG, 500, "thermal", "th-shade-plume", "layer", None, "shade-steel")
pen.volume(CAT, SLUG, 500, "structure", "support-ceiling-hook", "p0", [0.012, 0.0, -0.008], [0.015, 0.0, -0.005])
pen.volume(CAT, SLUG, 500, "structure", "support-ceiling-hook", "p1", [0.012, 0.0, 0.008], [0.015, 0.0, 0.005])
pen.volume(CAT, SLUG, 500, "structure", "support-ceiling-hook", "r0", 0.012, 0.015)
pen.volume(CAT, SLUG, 500, "structure", "support-ceiling-hook", "r1", 0.012, 0.015)
pen.volume(CAT, SLUG, 500, "structure", "member-holder", "profile", [[0.0, 0.0], [0.0, 0.02], [0.0956, 0.02], [0.0956, 0.0]], [[0.0, 0.0], [0.0, 0.0375], [0.0956, 0.0375], [0.0956, 0.0]])
pen.volume(CAT, SLUG, 500, "structure", "member-bulb", "profile", [[0.0, 0.0], [0.0, 0.0145], [0.027, 0.0145], [0.027, 0.0]], [[0.0, 0.0], [0.0, 0.03], [0.06, 0.03], [0.06, 0.0]])
pen.volume(CAT, SLUG, 500, "structure", "mass-shade", "radii", [0.02, 0.02, 0.02], [0.0375, 0.0375, 0.0375])
print("pendant-lamp 1:500 written")
