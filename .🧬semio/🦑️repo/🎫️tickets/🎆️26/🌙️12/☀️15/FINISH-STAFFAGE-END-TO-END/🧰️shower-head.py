"""🚿 shower-head at 1:500: the realistic drawing and the five styled drawings, every number set by hand for this shower set.

Paper size: 1.6 mm of rail, 0.4 mm of reach. What reads: a staple on the wall, the hand shower leaning off it with its disc, and the hose line with its loop below.
Frame of the bone `rail`: u up, v towards the wall (the tube stands at v = -0.06). Run: `python3 🧰️shower-head.py`.
"""
import importlib.util
import os

_spec = importlib.util.spec_from_file_location("pen", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b10_pen.py"))
pen = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(pen)
both, mark, part, sections, poly, rect, order = pen.both, pen.mark, pen.part, pen.sections, pen.poly, pen.rect, pen.order
CAT, SLUG, K = "🔌️appliances", "shower-head", 500

# ───────────────────────── realistic ─────────────────────────
SPIN = {"kind": "revolved", "axis": "u", "axisX": 0, "mirror": True}
GRIP = {**part("handle", "shower", 0.82, "abs-chrome", region="handle"), **poly([[-0.036, 0.013], [0.06, 0.015], [0.16, 0.011], [0.16, -0.011], [0.06, -0.015], [-0.036, -0.013]], axisBone="shower", **SPIN)}
DISC = {**part("head", "head", 0.9, "abs-chrome", region="head"), **poly([[-0.017, 0.055], [0.013, 0.055], [0.013, -0.055], [-0.017, -0.055]], axisBone="head", **SPIN)}


def line(d, leg="hose", bone="elbow"):
    return {**part(leg, bone, 0.55, "epdm-hose", region="hose"), "filled": False, "kind": "path", "d": d, "penMm": 0.12}


# The rising leg lies on its own bone `hose` (it swings with the hand shower), the falling leg with the loop on the elbow.
RISE = line("M 0 0 C 0.05 -0.011 0.11 -0.009 0.146 -0.006 C 0.25 -0.003 0.45 0 0.821 -0.002", "hose-rise", "hose")


real = {
    "elevation": [
        {**RISE, "z": 2.9},
        {**line("M 0.0835 -0.091 L 0.08 -0.24 C 0.076 -0.36 0.042 -0.36 0.04 -0.24 L 0.04 -0.04"), "z": 3},
        {**part("rail", "rail", 0.8, "chrome", region="rail"), "z": 3.1, **rect(0.081, -0.073, 0.73, 0.028)},
        {**part("elbow", "elbow", 0.7, "chrome", region="valve"), "z": 3.3, **poly([[0.0, 0.03], [0.02, 0.03], [0.06, 0.02], [0.06, -0.02], [0.02, -0.03], [0.0, -0.03]])},
        {**part("holder", "holder", 0.7, "chrome", region="rail"), "z": 3.35, **poly([[-0.017, -0.018], [0.06, -0.015], [0.06, 0.015], [-0.017, 0.018]])},
        {**GRIP, "z": 3.5},
        {**DISC, "z": 3.6},
    ],
    "front": [
        {**part("elbow", "elbow", 0.7, "chrome", region="valve"), "z": 3.1, "kind": "ellipse", "cx": -0.1, "cy": 0.04, "rx": 0.03, "ry": 0.03},
        {**part("rail", "rail", 0.8, "chrome", region="rail"), "z": 3.2, **rect(-0.014, 0.081, 0.028, 0.73)},
        {**part("holder", "holder", 0.7, "chrome", region="rail"), "z": 3.3, **rect(-0.02, 0.605, 0.04, 0.03)},
        {**line("M 0 0.586 C -0.002 0.5 -0.012 0.1 -0.02 -0.233", "hose-rise", "hose"), "z": 3.35},
        {**line("M -0.014 -0.051 L -0.018 -0.2 C -0.022 -0.32 -0.098 -0.32 -0.1 -0.2 L -0.1 0"), "z": 3.36},
        {**GRIP, "z": 3.5},
        {**DISC, "z": 3.6},
    ],
    "plan": [
        {**line("M 0.094 0 L 0.082 -0.022", "hose-rise", "hose"), "z": 2.9},
        {**line("M 0.0835 -0.014 L 0.08 -0.018 C 0.076 -0.022 0.042 -0.098 0.04 -0.1"), "z": 3},
        {**part("elbow", "elbow", 0.7, "chrome", region="valve"), "z": 3.1, **poly([[0.0, -0.07], [0.02, -0.07], [0.06, -0.08], [0.06, -0.12], [0.02, -0.13], [0.0, -0.13]])},
        {**part("holder", "holder", 0.7, "chrome", region="rail"), "z": 3.3, **poly([[0.043, -0.02], [0.12, -0.02], [0.12, 0.02], [0.043, 0.02]])},
        {**part("rail", "rail", 0.8, "chrome", region="rail"), "z": 3.36, **rect(0.0, -0.014, 0.075, 0.028)},
        {**GRIP, "z": 3.5},
        {**DISC, "z": 3.6},
    ],
}
pen.realistic(CAT, SLUG, K, {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, real, {
    "silhouette": both(
        "The 1:500 model, 1.6 mm high on paper: the rail as one bar, the wall elbow as a wedge, the holder, the hand shower as a tapered bar with a disc and the hose as two 0.12 mm lines, the rising leg and the falling leg with its loop. Front view: the rail as a bar, the elbow as a circle beside it and the head as a disc. Top view: rail, holder, handle and the head on edge.",
        "Das Modell 1:500, auf Papier 1,6 mm hoch: die Stange als ein Balken, der Wandbogen als Keil, der Halter, die Handbrause als verjüngter Stab mit Scheibe und der Schlauch als zwei 0,12-mm-Linien, der steigende Strang und der fallende Strang mit seiner Schlaufe. Vorderansicht: die Stange als Balken, der Bogen als Kreis daneben und der Kopf als Scheibe. Draufsicht: Stange, Halter, Griff und der Kopf hochkant."),
    "retained": both(
        "Rail of 0.73 m and its reach of 75 mm from the wall in the top view, the elbow 0.1 m beside the rail, the sliding holder, the handle on its tilting bone, the head of 110 mm and the hose loop that hangs 0.33 m below the elbow.",
        "Stange von 0,73 m und ihre Ausladung von 75 mm von der Wand in der Draufsicht, der Bogen 0,1 m neben der Stange, der Gleithalter, der Griff an seinem Kippknochen, der Kopf von 110 mm und die Schlauchschlaufe, die 0,33 m unter dem Bogen hängt."),
    "merged": both(
        "The tube with its two bends is one bar of 0.73 m; the elbow with its valve is one wedge; the holder is a four-point block; the rising hose is one line of two curves on its own bone, the falling hose with its loop one line of one curve between two straights.",
        "Das Rohr mit seinen zwei Bögen ist ein Balken von 0,73 m; der Bogen mit seinem Ventil ist ein Keil; der Halter ist ein Block aus vier Punkten; der steigende Schlauch ist eine Linie aus zwei Kurven an seinem eigenen Knochen, der fallende Schlauch mit seiner Schlaufe eine Linie aus einer Kurve zwischen zwei Geraden."),
    "omitted": both("The two wall brackets in the side view (0.09 mm on paper), valve lever, the step of the elbow, the neck of the head and the nozzles.", "Die zwei Wandhalter in der Seitenansicht (0,09 mm auf Papier), Ventilhebel, der Absatz des Bogens, der Hals des Kopfes und die Düsen."),
    "thinElements": both(
        "The 22 mm rail is drawn 28 mm thick (0.056 mm on paper) and carried by the 0.18 mm body pen to 0.24 mm; the 13 mm hose is drawn as lines of 0.12 mm instead of filled shapes; the head is 30 mm thick, 0.06 mm on paper, and reaches 0.24 mm with the pen.",
        "Die 22-mm-Stange ist 28 mm dick gezeichnet (0,056 mm auf Papier) und wird vom 0,18-mm-Körperstift auf 0,24 mm getragen; der 13-mm-Schlauch ist als Linien von 0,12 mm statt gefüllter Formen gezeichnet; der Kopf ist 30 mm dick, auf Papier 0,06 mm, und erreicht mit dem Stift 0,24 mm."),
    "hatching": both("None.", "Keine."),
    "styles": both("Rail 0.8, elbow and holder 0.7, handle 0.82, head 0.9, hose line 0.55; body pen 0.18 mm, hose 0.12 mm.", "Stange 0,8, Bogen und Halter 0,7, Griff 0,82, Kopf 0,9, Schlauchlinie 0,55; Körperstift 0,18 mm, Schlauch 0,12 mm."),
    "overlays": both("Rail and holder carry the rail region, the elbow the valve, and handle, head and hose their own regions.", "Stange und Halter tragen die Region der Stange, der Bogen das Ventil, und Griff, Kopf und Schlauch ihre eigenen Regionen."),
})

# ───────────────────────── goofy ─────────────────────────
P = {"penMm": 0.04}
TILT = [-0.677988, -0.200829, -0.200829, -0.677988]


def stud(u):
    return sections([([u, -0.0014, 0.0], 0.0061, 0.0061), ([u, -0.007, 0.0], 0.0121, 0.0121), ([u, -0.014, 0.0], 0.014, 0.014), ([u, -0.047, 0.0], 0.014, 0.014), ([u, -0.054, 0.0], 0.0121, 0.0121), ([u, -0.0596, 0.0], 0.0061, 0.0061)])


g = {
    "riser": mark("riser", "rail", "cream", 0.95, **P, **sections([([0.0752, -0.029, 0.0], 0.0052, 0.0052), ([0.08, -0.029, 0.0], 0.0104, 0.0104), ([0.086, -0.029, 0.0], 0.012, 0.012), ([0.748, -0.029, 0.0], 0.012, 0.012), ([0.754, -0.029, 0.0], 0.0104, 0.0104), ([0.7588, -0.029, 0.0], 0.0052, 0.0052)])),
    "wall-lower": mark("wall-lower", "rail", "shade", 0.4, **P, **stud(0.086)),
    "wall-upper": mark("wall-upper", "rail", "shade", 0.4, **P, **stud(0.748)),
    "elbow": mark("elbow", "elbow", "shade", 0.4, **P, **sections([([0.029, -0.0278, -0.002], 0.0078, 0.0084), ([0.029, -0.0203, -0.002], 0.02, 0.0214), ([0.029, -0.0102, -0.002], 0.0262, 0.0281), ([0.029, 0.0, -0.002], 0.028, 0.03), ([0.029, 0.0102, -0.002], 0.0262, 0.0281), ([0.029, 0.0203, -0.002], 0.02, 0.0214), ([0.029, 0.0278, -0.002], 0.0078, 0.0084)], [-0.707107, 0.0, 0.0, -0.707107])),
    "clamp": mark("clamp", "holder", "sky", 0.7, **P, **sections([([-0.0505, 0.0, 0.0], 0.0105, 0.0105), ([-0.0409, 0.0009, 0.0], 0.0208, 0.0208), ([-0.029, 0.002, 0.0], 0.024, 0.024), ([0.034, 0.008, 0.0], 0.024, 0.024), ([0.0459, 0.0091, 0.0], 0.0208, 0.0208), ([0.0555, 0.01, 0.0], 0.0105, 0.0105)])),
    "handle": mark("handle", "shower", "cherry", 0.45, **P, **sections([([-0.0573, 0.0045, 0.0], 0.0096, 0.0096), ([-0.0485, 0.0036, 0.0], 0.0191, 0.0191), ([-0.0376, 0.0025, 0.0], 0.022, 0.022), ([0.17, -0.0184, 0.0], 0.027, 0.027), ([0.1834, -0.0198, 0.0], 0.0234, 0.0234), ([0.1942, -0.0208, 0.0], 0.0118, 0.0118)])),
    "spray-head": mark("spray-head", "head", "cream", 0.95, **P, **sections([([0.0289, -0.0518, 0.0], 0.008, 0.0109), ([0.0237, -0.0438, 0.0], 0.024, 0.033), ([0.0136, -0.0283, 0.0], 0.0357, 0.0491), ([0.0006, -0.0083, 0.0], 0.04, 0.055), ([-0.0124, 0.0117, 0.0], 0.0357, 0.0491), ([-0.0225, 0.0272, 0.0], 0.024, 0.033), ([-0.0277, 0.0352, 0.0], 0.008, 0.0109)], TILT)),
    "spray-face": mark("spray-face", "head", "sky", 0.7, **P, **sections([([0.0436, -0.0233, 0.0], 0.0041, 0.0144), ([0.0358, -0.0112, 0.0], 0.0104, 0.0368), ([0.0224, 0.0094, 0.0], 0.013, 0.046), ([0.009, 0.03, 0.0], 0.0104, 0.0368), ([0.0012, 0.0421, 0.0], 0.0041, 0.0144)], TILT)),
    "hose": mark("hose", "hose", "ink", 0.1, **P, **sections([([-0.0062, 0.0, 0.0], 0.009, 0.009), ([0.2375, 0.0173, -0.012], 0.009, 0.009), ([0.5089, 0.0511, -0.049], 0.009, 0.009), ([0.7576, 0.0745, -0.07], 0.009, 0.009), ([0.8519, 0.0582, -0.094], 0.009, 0.009), ([0.8755, 0.0246, -0.111], 0.009, 0.009), ([0.846, -0.0079, -0.119], 0.009, 0.009), ([0.7166, -0.0412, -0.111], 0.009, 0.009), ([0.5478, -0.0522, -0.106], 0.009, 0.009)])),
}
pen.styled(CAT, SLUG, "goofy", K, {
    "elevation": order(g, [("riser", 1), ("wall-lower", 2), ("wall-upper", 3), ("clamp", 4), ("handle", 5), ("spray-head", 6), ("spray-face", 7), ("hose", 8), ("elbow", 9)]),
    "front": order(g, [("riser", 1), ("elbow", 2), ("wall-lower", 3), ("wall-upper", 4), ("clamp", 5), ("hose", 6), ("handle", 7), ("spray-head", 8), ("spray-face", 9)]),
    "plan": order(g, [("hose", 1), ("elbow", 2), ("wall-lower", 3), ("riser", 4), ("clamp", 5), ("handle", 6), ("wall-upper", 7), ("spray-face", 8), ("spray-head", 9)]),
}, {
    "essence": both("Confetti of a shower: a cream noodle on two dark studs, a cherry handle with a cream pebble for a head and one ink string.", "Konfetti einer Dusche: eine cremefarbene Nudel auf zwei dunklen Knöpfen, ein kirschroter Griff mit einem cremefarbenen Kiesel als Kopf und eine Tuscheschnur."),
    "proportions": both("Riser 24 mm fat and 0.68 m long, head 0.11 m, handle 54 mm fat; every shape with the 0.04 mm pen of a small figure.", "Stange 24 mm dick und 0,68 m lang, Kopf 0,11 m, Griff 54 mm dick; jede Form mit dem 0,04-mm-Stift der kleinen Figur."),
    "simplified": both("The eight hose sausages are one string through their nine knots; head and face are seven and five sections.", "Die acht Schlauchwürste sind eine Schnur durch ihre neun Knoten; Kopf und Gesicht haben sieben und fünf Schnitte."),
    "omitted": both("The cherry lever and the three jets, thinner than the 50 mm the small contour covers.", "Der kirschrote Hebel und die drei Düsen, dünner als die 50 mm, die die kleine Kontur deckt."),
})

# ───────────────────────── aquarell ─────────────────────────


def pool(d):
    return {**mark("ground-pool", "rail", "shadow-blue", 0.8, role="ground"), "groundProjection": True, "kind": "path", "d": d}


a = {
    "chrome-riser": mark("chrome-riser", "rail", "shadow-blue", 0.78, **sections([([0.012, -0.037, 0.0], 0.011, 0.011), ([0.712, -0.037, 0.0], 0.011, 0.011)], [0.5, -0.5, 0.5, -0.5])),
    "wall-bracket-low": mark("wall-bracket-low", "rail", "shadow-blue", 0.78, **sections([([0.029, 0.0, 0.0], 0.014, 0.014), ([0.029, -0.037, 0.0], 0.014, 0.014)])),
    "wall-bracket-high": mark("wall-bracket-high", "rail", "shadow-blue", 0.78, **sections([([0.687, 0.0, 0.0], 0.014, 0.014), ([0.687, -0.037, 0.0], 0.014, 0.014)])),
    "wall-elbow": mark("wall-elbow", "elbow", "shadow-blue", 0.78, **sections([([0.006, 0.002, 0.0], 0.022, 0.022), ([0.044, 0.002, 0.0], 0.021, 0.021), ([0.055, -0.021, 0.0], 0.014, 0.014)])),
    "hose-loop": mark("hose-loop", "hose", "neutral-tint", 0.8, **sections([([-0.0003, 0.0011, 0.0], 0.008, 0.008), ([0.3976, 0.0141, -0.01], 0.008, 0.008), ([0.7575, 0.0235, -0.028], 0.008, 0.008), ([0.8606, 0.0173, -0.059], 0.008, 0.008), ([0.8759, 0.0016, -0.075], 0.008, 0.008), ([0.8452, -0.0149, -0.088], 0.008, 0.008), ([0.7064, -0.0284, -0.101], 0.008, 0.008), ([0.5664, -0.0299, -0.1], 0.008, 0.008)])),
    "slide-clamp": mark("slide-clamp", "holder", "shadow-blue", 0.78, **sections([([-0.026, 0.0, 0.0], 0.022, 0.022), ([0.044, 0.0, 0.0], 0.022, 0.022)])),
    "hand-shower-stem": mark("hand-shower-stem", "shower", "ultramarine-pale", 0.77, **sections([([-0.0326, -0.0001, 0.0], 0.014, 0.014), ([0.097, -0.0042, 0.0], 0.017, 0.017), ([0.1861, -0.0194, 0.0], 0.02, 0.02)])),
    "shower-rose": mark("shower-rose", "head", "shadow-blue", 0.78, **sections([([0.0268, -0.0414, 0.0], 0.001, 0.0016), ([0.0223, -0.0345, 0.0], 0.0196, 0.0308), ([0.0137, -0.0213, 0.0], 0.0305, 0.0478), ([0.0007, -0.0011, 0.0], 0.035, 0.055), ([-0.0119, 0.0182, 0.0], 0.0308, 0.0484), ([-0.0208, 0.0319, 0.0], 0.0199, 0.0314), ([-0.0255, 0.0391, 0.0], 0.001, 0.0016)], [-0.677988, -0.200829, 0.200829, 0.677988])),
}
wash = [("chrome-riser", 3), ("wall-bracket-low", 3), ("wall-bracket-high", 3), ("wall-elbow", 4), ("hose-loop", 4), ("slide-clamp", 5), ("hand-shower-stem", 5), ("shower-rose", 6)]
pen.styled(CAT, SLUG, "aquarell", K, {
    "elevation": order(a, wash) + [pool("M0.0,0.014C0.003,-0.05 0.0025,-0.13 0.0,-0.188C-0.0045,-0.13 -0.005,-0.04 0.0,0.014Z")],
    "front": order(a, wash) + [pool("M-0.115,0.0C-0.06,0.003 0.0,0.0025 0.042,0.0C0.0,-0.0045 -0.07,-0.005 -0.115,0.0Z")],
    "plan": order(a, wash) + [pool("M-0.014,-0.055C0.0,-0.1 0.06,-0.12 0.11,-0.113C0.17,-0.09 0.193,-0.06 0.188,-0.027C0.17,0.02 0.12,0.045 0.07,0.04C0.02,0.02 -0.02,-0.02 -0.014,-0.055Z")],
}, {
    "essence": both("A blue line down the wall with a paler stem leaning off it, a blue touch for the rose and a grey thread looping below.", "Eine blaue Linie an der Wand mit einem helleren Stiel, der sich von ihr neigt, einem blauen Tupfer für die Brause und einem grauen Faden, der darunter eine Schlaufe zieht."),
    "proportions": both("Riser wash 22 mm wide and 0.7 m long, rose 0.11 m, the hose thread 16 mm through its eight points.", "Stangenlasur 22 mm breit und 0,7 m lang, Brause 0,11 m, der Schlauchfaden 16 mm durch seine acht Punkte."),
    "simplified": both("One wash per part, no second glaze; the ground stroke is a dash of three placed points, the pool below five.", "Eine Lasur je Teil, keine zweite Schicht; der Bodenstrich ist ein Strich aus drei gesetzten Punkten, die Lache darunter aus fünf."),
    "omitted": both("The lever, the five sepia nozzles and every graphite stroke.", "Der Hebel, die fünf Sepiadüsen und jeder Graphitstrich."),
})

# ───────────────────────── manga ─────────────────────────


def ink(ident, bone, swatch, tone, rows, rotation=None):
    return {"kind": "loft", "id": ident, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": tone, "swatch": swatch, "sections": sections(rows, rotation)["sections"]}


HALF = [0.5, 0.5, 0.5, 0.5]
m = {
    "rail": ink("rail", "rail", "black", 0.04, [([0.0, -0.03, 0.0], 0.011, 0.011, 2.0), ([0.7, -0.03, 0.0], 0.011, 0.011, 2.0)], [-0.5, 0.5, 0.5, -0.5]),
    "bracket26": ink("bracket26", "rail", "black", 0.04, [([0.026, 0.0, 0.0], 0.017, 0.017, 2.0), ([0.026, -0.03, 0.0], 0.014, 0.014, 2.0)], [0.70711, 0.0, 0.0, 0.70711]),
    "bracket674": ink("bracket674", "rail", "black", 0.04, [([0.674, 0.0, 0.0], 0.017, 0.017, 2.0), ([0.674, -0.03, 0.0], 0.014, 0.014, 2.0)], [0.70711, 0.0, 0.0, 0.70711]),
    "elbow": ink("elbow", "elbow", "black", 0.04, [([0.0, 0.0, -0.001], 0.031, 0.034, 2.0), ([0.049, 0.0, -0.001], 0.023, 0.026, 2.0)], HALF),
    "cradle": ink("cradle", "holder", "black", 0.04, [([-0.028, 0.0, 0.0], 0.017, 0.017, 2.0), ([0.044, 0.007, 0.0], 0.017, 0.017, 2.0)], HALF),
    "grip": ink("grip", "shower", "black", 0.04, [([-0.0357, 0.0, 0.0], 0.017, 0.017, 2.0), ([0.1517, -0.0138, 0.0], 0.017, 0.017, 2.0)], [0.57206, -0.41563, -0.41563, 0.57206]),
    "head": ink("head", "head", "white", 1.0, [([0.0076, -0.0503, 0.0], 0.021, 0.03, 2.0), ([0.0072, -0.0148, 0.0], 0.035, 0.051, 2.0), ([-0.0097, 0.0184, 0.0], 0.032, 0.055, 2.0), ([-0.0336, 0.0351, 0.0], 0.019, 0.037, 2.0)], [0.67799, 0.20083, 0.20083, 0.67799]),
    "hose": ink("hose", "hose", "black", 0.04, [([-0.0002, 0.0001, 0.0], 0.0055, 0.0055, 2.0), ([0.2555, 0.0166, -0.006], 0.0055, 0.0055, 2.0), ([0.5453, 0.0288, -0.019], 0.0055, 0.0055, 2.0), ([0.7905, 0.0211, -0.035], 0.0055, 0.0055, 2.0), ([0.8598, 0.0043, -0.053], 0.0055, 0.0055, 2.0), ([0.8772, -0.0154, -0.07], 0.0055, 0.0055, 2.0), ([0.8555, -0.0338, -0.085], 0.0055, 0.0055, 2.0), ([0.7516, -0.0426, -0.096], 0.0055, 0.0055, 2.0), ([0.5525, -0.0371, -0.101], 0.0055, 0.0055, 2.0)]),
}
pen.styled(CAT, SLUG, "manga", K, {
    "elevation": order(m, [("elbow", -0.067), ("hose", 0.0055), ("rail", 0.011), ("bracket26", 0.017), ("bracket674", 0.017), ("cradle", 0.017), ("grip", 0.017), ("head", 0.055)]),
    "front": order(m, [("bracket26", 0.03), ("bracket674", 0.03), ("rail", 0.041), ("elbow", 0.049), ("cradle", 0.104), ("hose", 0.1185), ("grip", 0.182), ("head", 0.217)]),
    "plan": order(m, [("bracket26", 0.043), ("elbow", 0.071), ("hose", 0.586), ("cradle", 0.644), ("bracket674", 0.691), ("rail", 0.7), ("grip", 0.76), ("head", 0.84)]),
}, {
    "essence": both("A sign: a black stroke on the wall, a black handle leaning off it with a white disc, and one hairline for the hose.", "Ein Zeichen: ein schwarzer Strich an der Wand, ein schwarzer Griff, der sich von ihm neigt, mit weißer Scheibe, und eine Haarlinie für den Schlauch."),
    "proportions": both("Rail 22 mm (0.044 mm on paper), head 0.11 m across, hose 11 mm; all members keep the sizes of the body.", "Stange 22 mm (0,044 mm auf Papier), Kopf 0,11 m breit, Schlauch 11 mm; alle Glieder behalten die Maße des Körpers."),
    "simplified": both("Rail, brackets, elbow, cradle and grip are narrower than two contours and turn spot black; only the head stays white; the eight hose pieces are one line through nine points.", "Stange, Halter, Bogen, Aufnahme und Griff sind schmaler als zwei Konturen und werden tiefschwarz; nur der Kopf bleibt weiß; die acht Schlauchstücke sind eine Linie durch neun Punkte."),
    "omitted": both("The lever, screentone on brackets and cradle, shadow and every glint.", "Der Hebel, Rasterton auf Haltern und Aufnahme, Schatten und jedes Glanzlicht."),
})

# ───────────────────────── futuristic ─────────────────────────
F = {"penMm": 0.07}


def plate(ident, bone, swatch, tone, points, z0, z1):
    return mark(ident, bone, swatch, tone, **F, **poly(points, kind="extruded", sweep="w", z0=z0, z1=z1))


f = {
    "rail": plate("rail", "rail", "hull", 0.26, [[0.096, -0.036], [0.08, -0.052], [0.08, -0.057], [0.096, -0.073], [0.794, -0.073], [0.81, -0.057], [0.81, -0.052], [0.794, -0.036]], -0.02, 0.02),
    "wall-shoe": plate("wall-shoe", "rail", "hull-deep", 0.14, [[0.1, 0.0], [0.09, -0.01], [0.09, -0.051], [0.1, -0.061], [0.132, -0.061], [0.142, -0.051], [0.142, -0.01], [0.132, 0.0]], -0.022, 0.022),
    "slider": plate("slider", "holder", "hull-lift", 0.42, [[-0.017, -0.017], [-0.009, -0.025], [0.049, -0.025], [0.057, -0.017], [0.057, 0.017], [0.049, 0.025], [-0.009, 0.025], [-0.017, 0.017]], -0.019, 0.034),
    "wand": plate("wand", "shower", "hull", 0.26, [[-0.0407, 0.0088], [-0.033, -0.0181], [0.1577, -0.0097], [0.1645, 0.0114]], -0.018, 0.019),
    "spray-face": plate("spray-face", "head", "holo", 0.6, [[-0.0161, -0.0359], [0.0251, -0.0425], [0.0283, 0.0335], [-0.0231, 0.0502], [-0.0304, 0.0192]], -0.055, 0.055),
    "feed": plate("feed", "elbow", "hull-deep", 0.14, [[0.0, -0.02], [0.009, -0.029], [0.055, -0.029], [0.064, -0.02], [0.064, 0.021], [0.055, 0.03], [0.009, 0.03], [0.0, 0.021]], -0.13, -0.077),
    "loop": plate("loop", "elbow", "hull-lift", 0.42, [[0.021, 0.002], [0.042, 0.001], [0.05, -0.265], [0.072, -0.315], [0.082, -0.263], [0.087, -0.242], [0.086, -0.306], [0.072, -0.335], [0.052, -0.32], [0.033, -0.272]], -0.107, -0.086),
    "hose": plate("hose", "hose", "hull-deep", 0.14, [[0.8209, -0.0024], [0.8148, 0.0055], [-0.0004, 0.0071], [0.0019, -0.0068]], -0.018, 0.001),
}
pen.styled(CAT, SLUG, "futuristic", K, {
    "elevation": order(f, [("slider", 30.09), ("rail", 30.12), ("wall-shoe", 30.13), ("wand", 30.18), ("hose", 30.19), ("spray-face", 30.55), ("loop", 31.07), ("feed", 31.22)]),
    "front": order(f, [("wall-shoe", 30.61), ("feed", 30.64), ("rail", 30.73), ("loop", 30.87), ("hose", 31.01), ("slider", 31.17), ("wand", 31.63), ("spray-face", 32.23)]),
    "plan": order(f, [("loop", 30.42), ("feed", 30.7), ("wall-shoe", 31.42), ("hose", 35.86), ("slider", 36.45), ("wand", 37.8), ("rail", 38.1), ("spray-face", 38.43)]),
}, {
    "essence": both("A navy chamfered rail on a dark shoe, a wand with one holographic spray plate and dark feed lines.", "Eine marineblaue gefaste Schiene auf dunklem Schuh, ein Stab mit einer holografischen Sprühplatte und dunkle Zuleitungen."),
    "proportions": both("Rail plate 37 mm deep and 0.73 m long with chamfers of 16 mm; spray plate 0.11 m wide; pens thinned to 0.07 mm.", "Schienenplatte 37 mm tief und 0,73 m lang mit Fasen von 16 mm; Sprühplatte 0,11 m breit; Stifte auf 0,07 mm verdünnt."),
    "simplified": both("Rail, shoe, slider and feed lose their rear and face tiers and are one plate each over the full width of the tiers; every plate has the role body.", "Schiene, Schuh, Schieber und Zulauf verlieren ihre hinteren und vorderen Stufen und sind je eine Platte über die volle Breite der Stufen; jede Platte hat die Rolle Körper."),
    "omitted": both("Tier edges, seams and every construction line.", "Stufenkanten, Fugen und jede Konstruktionslinie."),
})

# ───────────────────────── retro ─────────────────────────
C = {"penMm": 0.002}
UPW = [0.707107, 0.0, 0.707107, 0.0]


def post(u):
    return sections([([u, 0.0, 0.0], 0.022, 0.022), ([u, -0.01, 0.0], 0.022, 0.022), ([u, -0.016, 0.0], 0.009, 0.009), ([u, -0.06, 0.0], 0.009, 0.009)], [0.707107, 0.0, 0.0, 0.707107])


r = {
    "riser": mark("riser", "rail", "mustard-flat", 0.68, **C, **sections([([0.11, -0.06, 0.0], 0.011, 0.011), ([0.78, -0.06, 0.0], 0.011, 0.011)], UPW)),
    "rail-standoff-low": mark("rail-standoff-low", "rail", "mustard-flat", 0.68, **C, **post(0.102)),
    "rail-standoff-high": mark("rail-standoff-high", "rail", "mustard-flat", 0.68, **C, **post(0.788)),
    "wall-elbow": mark("wall-elbow", "elbow", "mustard-flat", 0.68, **C, **sections([([0.0, 0.0, 0.0], 0.026, 0.026), ([0.013, 0.0, 0.0], 0.024, 0.024), ([0.046, 0.0, 0.0], 0.016, 0.018)], HALF)),
    "feed-hose": mark("feed-hose", "elbow", "brown-black", 0.1, **C, **sections([([0.04, -0.019, 0.0], 0.0065, 0.0065), ([0.043, -0.209, 0.006], 0.0065, 0.0065), ([0.05, -0.289, 0.022], 0.0065, 0.0065), ([0.066, -0.33, 0.054], 0.0065, 0.0065), ([0.08, -0.257, 0.082], 0.0065, 0.0065)])),
    "rising-hose": mark("rising-hose", "hose", "brown-black", 0.1, **C, **sections([([0.8029, 0.0003, -0.018], 0.0065, 0.0065), ([0.6958, 0.0024, -0.01], 0.0065, 0.0065), ([0.5018, 0.003, -0.005], 0.0065, 0.0065), ([0.2468, 0.0015, -0.002], 0.0065, 0.0065), ([0.0008, 0.0001, 0.0], 0.0065, 0.0065)])),
    "cradle": mark("cradle", "holder", "burnt-orange-flat", 0.5, **C, **sections([([-0.004, 0.0, 0.0], 0.018, 0.018), ([0.021, 0.0, 0.0], 0.014, 0.014), ([0.049, 0.0, 0.0], 0.018, 0.018)], UPW)),
    "shower-grip": mark("shower-grip", "shower", "mustard-flat", 0.68, **C, **sections([([-0.0367, -0.0003, 0.0], 0.008, 0.008), ([-0.0114, -0.0006, 0.0], 0.012, 0.012), ([0.0319, -0.0043, 0.0], 0.0145, 0.0145), ([0.1167, -0.0031, 0.0], 0.014, 0.014), ([0.1495, -0.004, 0.0], 0.014, 0.014), ([0.1701, -0.0089, 0.0], 0.016, 0.016), ([0.187, -0.0223, 0.0], 0.019, 0.019)])),
    "spray-head": mark("spray-head", "head", "teal-flat", 0.4, **C, **sections([([-0.013, 0.0, 0.0], 0.018, 0.018), ([0.001, 0.0, 0.0], 0.055, 0.055), ([0.009, 0.0, 0.0], 0.049, 0.049)], HALF)),
    "spray-face": mark("spray-face", "head", "cream", 0.92, **C, **sections([([0.009, 0.0, 0.0], 0.045, 0.045), ([0.013, 0.0, 0.0], 0.044, 0.044)], HALF)),
}
cut = [("feed-hose", 1.05), ("rising-hose", 1.05), ("riser", 1.08), ("rail-standoff-low", 1.09), ("rail-standoff-high", 1.09), ("wall-elbow", 1.13), ("cradle", 1.17), ("shower-grip", 1.2), ("spray-head", 1.23), ("spray-face", 1.25)]
pen.styled(CAT, SLUG, "retro", K, {"elevation": order(r, cut), "front": order(r, cut), "plan": order(r, cut)}, {
    "essence": both("A cut-out: a mustard staple and handle, an orange cradle, a teal head with a cream face and two dark hose lines.", "Ein Scherenschnitt: eine senfgelbe Klammer mit Griff, eine orange Aufnahme, ein petrolfarbener Kopf mit cremefarbenem Gesicht und zwei dunkle Schlauchlinien."),
    "proportions": both("Riser 22 mm and 0.67 m, head 0.11 m, hoses 13 mm; each standoff carries its wall disc of 44 mm as a flared foot.", "Stange 22 mm und 0,67 m, Kopf 0,11 m, Schläuche 13 mm; jeder Abstandhalter trägt seine Wandscheibe von 44 mm als ausgestellten Fuß."),
    "simplified": both("Wall disc into standoff, crook into grip: ten shapes; the bent lofts stand square to their path without set section turns.", "Wandscheibe in den Abstandhalter, Krümmer in den Griff: zehn Formen; die gebogenen Körper stehen ohne gesetzte Schnittdrehungen rechtwinklig zu ihrem Pfad."),
    "omitted": both("Both rail caps, the mixer lever, the thumbwheel and the five jets.", "Beide Stangenkappen, der Mischhebel, das Rändelrad und die fünf Düsen."),
})
# ───────────────────────── volumes 1:500, where `volumes-feature` demands it ─────────────────────────
# With the drawing authored, no solid of 1:500 may be thinner than the thinnest drawing of its bone (rail 28 mm, elbow 60 mm, handle 30 mm, head 30 mm): the spray surfaces name their layers, supports, elbow member and the mass marker of the hand shower grow to the limit of their bone.
pen.volume(CAT, SLUG, 500, "thermal", "th-water-head", "layer", None, "drops")
pen.volume(CAT, SLUG, 500, "thermal", "th-spray-mist", "layer", None, "shell")
pen.volume(CAT, SLUG, 500, "thermal", "th-steam-plume", "layer", None, "drops")
pen.volume(CAT, SLUG, 500, "structure", "member-elbow", "profile", [[0, 0], [0, 0.012], [0.052, 0.012], [0.052, 0]], [[0, 0], [0, 0.03], [0.06, 0.03], [0.06, 0]])
pen.volume(CAT, SLUG, 500, "structure", "support-wall-elbow", "profile", [[0, 0], [0, 0.014], [0.024, 0.0056], [0.024, 0]], [[0, 0], [0, 0.03], [0.06, 0.03], [0.06, 0]])
pen.volume(CAT, SLUG, 500, "structure", "support-wall-low", "profile", [[0, 0], [0, 0.014], [0.024, 0.0056], [0.024, 0]], [[0, 0], [0, 0.0145], [0.029, 0.0145], [0.029, 0]])
pen.volume(CAT, SLUG, 500, "structure", "support-wall-top", "profile", [[-0.016, 0], [-0.016, 0.008], [0.016, 0.008], [0.016, 0]], [[-0.016, 0], [-0.016, 0.0145], [0.016, 0.0145], [0.016, 0]])
pen.volume(CAT, SLUG, 500, "structure", "mass-shower", "radii", [0.014, 0.012, 0.012], [0.0155, 0.0155, 0.0155])
print("shower-head 1:500 written")
