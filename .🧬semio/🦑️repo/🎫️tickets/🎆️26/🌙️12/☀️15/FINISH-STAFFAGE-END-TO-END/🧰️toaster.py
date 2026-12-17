"""🍞️ toaster at 1:500: the realistic drawing and the five styled drawings, every number set by hand for this toaster.

Paper size: 0.54 mm long, 0.4 mm high. What reads: a block with round shoulders, the bread rising out of it and the lever lug on the narrow end.
Run: `python3 🧰️toaster.py`.
"""
import importlib.util
import os

_spec = importlib.util.spec_from_file_location("pen", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b10_pen.py"))
pen = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(pen)
both, mark, part, sections, poly, rect, order = pen.both, pen.mark, pen.part, pen.sections, pen.poly, pen.rect, pen.order
CAT, SLUG, K = "🔌️appliances", "toaster", 500

# ───────────────────────── realistic ─────────────────────────
BLOCK = ["casing", "top-plate", "feet"]
real = {
    "elevation": [
        {**part("slice", "slices", 0.78, "bread-crust", region="bread"), "z": 2.5, **poly([[0.053, 0.04], [0.057, 0.09], [0.047, 0.109], [0.0, 0.115], [-0.047, 0.109], [-0.057, 0.09], [-0.053, 0.04]])},
        {**part("casing", "base", 0.82, "chrome-steel", regions=BLOCK), "z": 3, **poly([[0.134, 0.0], [0.134, 0.15], [0.1277, 0.172], [0.1, 0.188], [-0.1, 0.188], [-0.1277, 0.172], [-0.134, 0.15], [-0.134, 0.0]])},
        {**part("lever", "lever", 0.2, "pp-black", region="control"), "z": 3.5, **rect(-0.02, -0.0375, 0.036, 0.075, 0.008)},
    ],
    "front": [
        {**part("slice", "slices", 0.78, "bread-crust", region="bread"), "z": 2.5, **rect(-0.045, 0.13, 0.09, 0.07, 0.01)},
        {**part("casing", "base", 0.82, "chrome-steel", regions=BLOCK), "z": 3, **poly([[0.085, 0.0], [0.085, 0.15], [0.0842, 0.172], [0.063, 0.188], [-0.063, 0.188], [-0.0842, 0.172], [-0.085, 0.15], [-0.085, 0.0]])},
        {**part("lever", "lever", 0.2, "pp-black", region="control"), "z": 3.5, **rect(-0.0375, 0.1025, 0.075, 0.075, 0.01)},
    ],
    "plan": [
        {**part("lever", "lever", 0.2, "pp-black", region="control"), "z": 2.7, **rect(0.11, -0.0375, 0.04, 0.075)},
        {**part("casing", "base", 0.82, "chrome-steel", regions=BLOCK), "z": 3, **poly([[0.134, 0.0], [0.131, 0.06], [0.118, 0.0765], [0.09, 0.0835], [0.0, 0.085], [-0.09, 0.0835], [-0.118, 0.0765], [-0.131, 0.06],
                                                                                     [-0.134, 0.0], [-0.131, -0.06], [-0.118, -0.0765], [-0.09, -0.0835], [0.0, -0.085], [0.09, -0.0835], [0.118, -0.0765], [0.131, -0.06]])},
        {**part("slice", "slices", 0.78, "bread-crust", region="bread"), "z": 3.4, **rect(-0.067, -0.045, 0.114, 0.09, 0.012)},
    ],
}
pen.realistic(CAT, SLUG, K, {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, real, {
    "silhouette": both(
        "A toaster 0.54 mm long and 0.4 mm high: one block with round shoulders standing on the worktop, the bread as one dome rising 0.02 mm out of its top and the lever as a dark lug on the narrow end. Front view: the 0.17 m deep block with the lug across its middle and the bread above it. Top view: the rounded outline with the bread on top and the lug in front of the narrow end.",
        "Ein Toaster, 0,54 mm lang und 0,4 mm hoch: ein Block mit runden Schultern auf der Arbeitsplatte, das Brot als eine Kuppe, die 0,02 mm aus seiner Oberseite ragt, und der Hebel als dunkle Nase an der schmalen Stirn. Vorderansicht: der 0,17 m tiefe Block mit der Nase quer über seiner Mitte und dem Brot darüber. Draufsicht: der gerundete Umriss mit dem Brot obenauf und der Nase vor der schmalen Stirn."),
    "retained": both(
        "Wrap length 0.268 m, height 0.188 m, depth 0.17 m, the shoulders of the cap, the bread above the top edge and the lever lug 16 mm proud of the narrow end.",
        "Mantellänge 0,268 m, Höhe 0,188 m, Tiefe 0,17 m, die Schultern der Haube, das Brot über der Oberkante und die Hebelnase 16 mm vor der schmalen Stirn."),
    "merged": both(
        "Wrap, plinth, cap and feet are one block (its shape lists the three regions); the two slices are one bread block 90 mm thick; lever, slot and dial are one lug 75 mm square.",
        "Mantel, Sockel, Haube und Füße sind ein Block (seine Form listet die drei Regionen); die zwei Scheiben sind ein Brotblock von 90 mm Dicke; Hebel, Schlitz und Drehknopf sind eine Nase von 75 mm im Quadrat."),
    "omitted": both(
        "Feet, plinth, dial, buttons, lever slot, bread slots, the gap between the slices, seam, cord and every line.",
        "Füße, Sockel, Drehknopf, Tasten, Hebelschlitz, Brotschlitze, der Spalt zwischen den Scheiben, Fuge, Kabel und jede Linie."),
    "thinElements": both(
        "The lever paddle of 17 mm is drawn as a lug 75 mm high and 16 mm proud (0.15 mm by 0.03 mm), the two 13 mm slices as one 90 mm block; the bread above the cap is 12 mm = 0.024 mm and is carried by the 0.18 mm body pen.",
        "Der 17 mm große Hebelgriff ist als Nase von 75 mm Höhe und 16 mm Vorstand gezeichnet (0,15 mm mal 0,03 mm), die zwei 13 mm dicken Scheiben als ein Block von 90 mm; das Brot über der Haube misst 12 mm = 0,024 mm und wird vom 0,18-mm-Körperstift getragen."),
    "hatching": both("None.", "Keine."),
    "styles": both("Block 0.82, bread 0.78 and lug 0.2; one body pen of 0.18 mm.", "Block 0,82, Brot 0,78 und Nase 0,2; ein Körperstift von 0,18 mm."),
    "overlays": both(
        "The block lists casing, top plate and feet, so the thermal overlay paints it with their area-weighted value; the bread block keeps the bread and the lug the controls.",
        "Der Block listet Gehäuse, Deckplatte und Füße, die Thermalansicht färbt ihn mit deren flächengewichtetem Wert; der Brotblock behält das Brot und die Nase die Bedienung."),
})

# ───────────────────────── goofy: the confetti ─────────────────────────
UP = [-0.7071, 0.0, 0.0, -0.7071]
P = {"penMm": 0.04}


def crumb(z):
    return sections([([-0.001, 0.032, z], 0.085, 0.011, 4), ([-0.001, 0.096, z], 0.088, 0.011, 4), ([0.0, 0.11, z], 0.082, 0.011, 4), ([-0.001, 0.114, z], 0.053, 0.01, 4)], UP)


g = {
    "plinth": mark("plinth", "base", "shade", 0.4, **P, **sections([([-0.007, 0.0, 0.0], 0.1212, 0.0727, 7), ([-0.007, 0.0042, 0.0], 0.125, 0.075, 7), ([-0.007, 0.0218, 0.0], 0.125, 0.075, 7), ([-0.007, 0.026, 0.0], 0.1212, 0.0727, 7)], UP)),
    "casing": mark("casing", "base", "sky", 0.7, **P, **sections([([-0.006, 0.025, 0.0], 0.129, 0.075, 5), ([-0.006, 0.051, 0.0], 0.134, 0.084, 5), ([-0.005, 0.134, 0.0], 0.132, 0.084, 5), ([-0.002, 0.171, 0.0], 0.117, 0.072, 5)], UP)),
    "slice-near": mark("slice-near", "slices", "sunflower", 0.85, **P, **crumb(-0.037)),
    "slice-far": mark("slice-far", "slices", "sunflower", 0.85, **P, **crumb(0.037)),
    "tab": mark("tab", "lever", "cherry", 0.45, **P, **sections([([0.01, -0.0125, 0.0], 0.0022, 0.0072), ([0.01, -0.0094, 0.0], 0.0056, 0.0184), ([0.01, -0.004, 0.0], 0.007, 0.023), ([0.01, 0.0014, 0.0], 0.0056, 0.0184), ([0.01, 0.0045, 0.0], 0.0022, 0.0072)], UP)),
    "dial": mark("dial", "dial", "sunflower", 0.85, **P, **sections([([-0.004, -0.0118, 0.0], 0.0047, 0.0072), ([-0.004, -0.0038, 0.0], 0.012, 0.0184), ([-0.004, 0.01, 0.0], 0.015, 0.023), ([-0.004, 0.0238, 0.0], 0.012, 0.0184), ([-0.004, 0.0318, 0.0], 0.0047, 0.0072)], UP)),
}
pen.styled(CAT, SLUG, "goofy", K, {
    "elevation": order(g, [("slice-far", 1), ("plinth", 2), ("casing", 3), ("tab", 4), ("dial", 5), ("slice-near", 6)]),
    "front": order(g, [("slice-near", 1), ("slice-far", 2), ("plinth", 3), ("casing", 4), ("dial", 5), ("tab", 6)]),
    "plan": order(g, [("plinth", 1), ("dial", 2), ("casing", 3), ("tab", 4), ("slice-near", 5), ("slice-far", 6)]),
}, {
    "essence": both("Confetti of a toaster: a blue cushion on a dark sole with two yellow slices, a red tab and a yellow knob.", "Konfetti eines Toasters: ein blaues Kissen auf dunkler Sohle mit zwei gelben Scheiben, rotem Griff und gelbem Knopf."),
    "proportions": both("Slices 22 mm thick, tab 46 mm and knob 46 mm wide as in the body; every shape with the 0.04 mm pen of a small figure.", "Scheiben 22 mm dick, Griff 46 mm und Knopf 46 mm breit wie im Körper; jede Form mit dem 0,04-mm-Stift der kleinen Figur."),
    "simplified": both("The lever stem merges into its red tab; tab and knob are five sections each.", "Der Hebelstiel geht in seinem roten Griff auf; Griff und Knopf haben je fünf Schnitte."),
    "omitted": both("Both ink slots, the browning marks and the lever stem.", "Beide Tuscheschlitze, die Bräunungsmarken und der Hebelstiel."),
})

# ───────────────────────── aquarell ─────────────────────────
W = [-0.7071, 0.0, 0.0, 0.7071]


def toast(z):
    return sections([([0.0, 0.002, z], 0.054, 0.007, 8), ([0.0, 0.095, z], 0.059, 0.007, 8), ([0.0, 0.112, z], 0.054, 0.007, 7), ([0.0, 0.115, z], 0.046, 0.006, 6)], W)


def pool(d):
    return {**mark("ground-pool", "base", "shadow-blue", 0.8, role="ground"), "groundProjection": True, "kind": "path", "d": d}


a = {
    "feetl": mark("feetl", "base", "neutral-tint", 0.8, **sections([([-0.1, 0.0, 0.0], 0.014, 0.069, 16), ([-0.1, 0.016, 0.0], 0.014, 0.069, 16)], W)),
    "feetr": mark("feetr", "base", "neutral-tint", 0.8, **sections([([0.1, 0.0, 0.0], 0.014, 0.069, 16), ([0.1, 0.016, 0.0], 0.014, 0.069, 16)], W)),
    "plinth": mark("plinth", "base", "neutral-tint", 0.8, **sections([([0.0, 0.011, 0.0], 0.127, 0.079, 16), ([0.0, 0.033, 0.0], 0.127, 0.079, 16)], W)),
    "bulged-casing": mark("bulged-casing", "base", "shadow-blue", 0.8, **sections([([0.0, 0.029, 0.0], 0.124, 0.078, 9), ([0.0, 0.087, 0.0], 0.134, 0.085, 12), ([-0.001, 0.162, 0.0], 0.13, 0.083, 10), ([0.0, 0.18, 0.0], 0.122, 0.079, 10)], W)),
    "slot-plate": mark("slot-plate", "base", "neutral-tint-pale", 0.8, **sections([([0.0, 0.177, 0.0], 0.115, 0.075, 16), ([0.0, 0.186, 0.0], 0.115, 0.075, 16)], W)),
    "toast-near": mark("toast-near", "slices", "yellow-ochre-pale", 0.8, **toast(-0.033)),
    "toast-far": mark("toast-far", "slices", "yellow-ochre-pale", 0.8, **toast(0.033)),
    "lever": mark("lever", "lever", "neutral-tint", 0.8, **sections([([0.0045, -0.008, 0.0], 0.0115, 0.02, 16), ([0.0045, 0.009, 0.0], 0.0115, 0.02, 16)], W)),
    "dial": mark("dial", "dial", "neutral-tint", 0.8, **sections([([0.006, -0.016, 0.0], 0.001, 0.001), ([0.006, -0.0105, 0.0], 0.0053, 0.012), ([0.006, 0.0, 0.0], 0.007, 0.016), ([0.006, 0.0105, 0.0], 0.0053, 0.012), ([0.006, 0.016, 0.0], 0.001, 0.001)], W)),
}
wash = [("feetl", 1), ("feetr", 1), ("plinth", 2), ("toast-near", 2.8), ("toast-far", 2.8), ("bulged-casing", 3), ("slot-plate", 4), ("lever", 7), ("dial", 7)]
pen.styled(CAT, SLUG, "aquarell", K, {
    "elevation": order(a, wash) + [pool("M-0.134,0.0C-0.05,0.0035 0.06,0.0028 0.134,0.0C0.07,-0.0048 -0.04,-0.0055 -0.134,0.0Z")],
    "front": order(a, wash) + [pool("M-0.082,0.0C-0.03,0.0033 0.036,0.0026 0.082,0.0C0.04,-0.0046 -0.026,-0.0052 -0.082,0.0Z")],
    "plan": order(a, wash) + [pool("M-0.134,-0.02C-0.118,-0.066 -0.04,-0.086 0.03,-0.08C0.1,-0.064 0.139,-0.03 0.134,0.012C0.118,0.062 0.05,0.085 -0.02,0.081C-0.09,0.068 -0.14,0.03 -0.134,-0.02Z")],
}, {
    "essence": both("A blue-grey blot on two dark feet with two ochre touches of toast on top and a short blue dash on the worktop.", "Ein blaugrauer Fleck auf zwei dunklen Füßen mit zwei Ockertupfern Toast obenauf und einem kurzen blauen Strich auf der Arbeitsplatte."),
    "proportions": both("The casing keeps its bulge of 0.268 m over the 0.254 m plinth; the toast shows 12 mm above the slot plate; lever and dial are two dark touches on the narrow end.", "Das Gehäuse behält seinen Bauch von 0,268 m über dem 0,254 m langen Sockel; der Toast zeigt sich 12 mm über der Schlitzplatte; Hebel und Knopf sind zwei dunkle Tupfer an der schmalen Stirn."),
    "simplified": both("One wash per part without a second wash; the dial is five sections instead of seven; the ground stroke is a dash of four placed points.", "Eine Lasur je Teil ohne zweite Lasur; der Knopf hat fünf statt sieben Schnitte; der Bodenstrich ist ein Strich aus vier gesetzten Punkten."),
    "omitted": both("Both slots, the crumb tray tab, the cable and every graphite stroke.", "Beide Schlitze, die Lasche der Krümelschublade, das Kabel und jeder Graphitstrich."),
})

# ───────────────────────── manga ─────────────────────────
Q = [0.7071, 0.0, 0.0, 0.7071]


def ink(ident, bone, swatch, tone, rows, rotation=Q):
    return {"kind": "loft", "id": ident, "bone": bone, "role": "body", "z": 0, "filled": True, "tone": tone, "swatch": swatch, "sections": sections(rows, rotation)["sections"]}


def bread(z):
    return [([0.003, 0.008, z], 0.096, 0.01, 4.0), ([0.003, 0.1, z], 0.096, 0.01, 4.0), ([0.003, 0.115, z], 0.085, 0.009, 4.0)]


m = {
    "foot": ink("foot", "base", "black", 0.04, [([0, 0, 0], 0.114, 0.065, 5.0), ([0, 0.013, 0], 0.129, 0.075, 5.0)]),
    "wall": ink("wall", "base", "white", 1.0, [([-0.003, 0.013, 0], 0.133, 0.078, 5.0), ([-0.003, 0.045, 0], 0.137, 0.085, 5.0), ([-0.004, 0.135, 0], 0.135, 0.082, 5.0), ([-0.007, 0.166, 0], 0.125, 0.069, 5.0)]),
    "bread5": ink("bread5", "slices", "black", 0.04, bread(-0.035)),
    "bread75": ink("bread75", "slices", "black", 0.04, bread(0.035)),
    "lever": ink("lever", "lever", "black", 0.04, [([0.004, -0.011, 0], 0.012, 0.027, 12.0), ([0.004, 0.003, 0], 0.012, 0.027, 12.0)]),
    "wheel": ink("wheel", "dial", "black", 0.04, [([-0.011, 0, 0], 0.021, 0.021, 2.0), ([0.007, 0, 0], 0.019, 0.019, 2.0)], [0.5, 0.5, 0.5, 0.5]),
}
pen.styled(CAT, SLUG, "manga", K, {
    "elevation": order(m, [("foot", 0.075), ("wall", 0.085), ("bread5", -0.025), ("bread75", 0.045), ("lever", 0.027), ("wheel", 0.021)]),
    "front": order(m, [("foot", 0.129), ("wall", 0.134), ("bread5", 0.089), ("bread75", 0.089), ("lever", 0.15), ("wheel", 0.141)]),
    "plan": order(m, [("foot", 0.013), ("wall", 0.166), ("bread5", 0.2), ("bread75", 0.2), ("lever", 0.143), ("wheel", 0.077)]),
}, {
    "essence": both("A sign: a white block on a black sole with two black crusts on top and two black studs on the narrow end.", "Ein Zeichen: ein weißer Block auf schwarzer Sohle mit zwei schwarzen Krusten obenauf und zwei schwarzen Knöpfen an der schmalen Stirn."),
    "proportions": both("The white wall is 0.54 mm long on paper and stays the only light plane; the crusts rise 34 mm above it.", "Die weiße Wand ist auf dem Papier 0,54 mm lang und bleibt die einzige Lichtfläche; die Krusten ragen 34 mm darüber."),
    "simplified": both("The bread is 0.38 mm wide, too narrow for a screentone, so both slices turn spot black; the slots merge into them.", "Das Brot ist 0,38 mm breit, zu schmal für einen Rasterton, daher werden beide Scheiben tiefschwarz; die Schlitze gehen in ihnen auf."),
    "omitted": both("Both slot plates, screentone, shadow plane, glint and every stroke.", "Beide Schlitzplatten, Rasterton, Schattenfläche, Glanzlicht und jeder Strich."),
})

# ───────────────────────── futuristic ─────────────────────────
F = {"penMm": 0.07}
CASE = [[-0.134, 0.035], [-0.099, 0.0], [0.099, 0.0], [0.134, 0.035], [0.134, 0.153], [0.099, 0.188], [-0.099, 0.188], [-0.134, 0.153]]
LEFT = [[-0.072, 0.002], [-0.055, -0.015], [0.071, -0.015], [0.088, 0.002], [0.088, 0.098], [0.071, 0.115], [-0.055, 0.115], [-0.072, 0.098]]
RIGHT = [[-0.069, -0.006], [-0.06, -0.015], [0.075, -0.015], [0.084, -0.006], [0.084, 0.104], [0.075, 0.113], [-0.06, 0.113], [-0.069, 0.104]]
LATCH = [[-0.004, -0.004], [0.0, -0.008], [0.012, -0.008], [0.016, -0.004], [0.016, 0.005], [0.012, 0.009], [0.0, 0.009], [-0.004, 0.005]]
KNOB = [[-0.003, -0.011], [0.002, -0.016], [0.007, -0.016], [0.012, -0.011], [0.012, 0.011], [0.007, 0.016], [0.002, 0.016], [-0.003, 0.011]]
f_side = {
    "case": mark("case", "base", "hull", 0.26, **F, **poly(CASE)),
    "bread-left": mark("bread-left", "slices", "hull-lift", 0.42, **F, **poly(LEFT)),
    "bread-right": mark("bread-right", "slices", "hull-lift", 0.42, **F, **poly(RIGHT)),
    "latch": mark("latch", "lever", "cyan", 0.86, **F, **poly(LATCH)),
    "browning": mark("browning", "dial", "hull-deep", 0.14, **F, **poly(KNOB)),
}
f_front = {
    "case": mark("case", "base", "hull", 0.26, **F, **poly([[-0.0561, 0.0], [0.0561, 0.0], [0.0561, 0.0226], [0.085, 0.0226], [0.085, 0.1654], [0.0561, 0.1654], [0.0561, 0.188], [-0.0561, 0.188], [-0.0561, 0.1654], [-0.085, 0.1654], [-0.085, 0.0226], [-0.0561, 0.0226]])),
    "bread-left": mark("bread-left", "slices", "hull-lift", 0.42, **F, **rect(-0.043, 0.07, 0.017, 0.13)),
    "bread-right": mark("bread-right", "slices", "hull-lift", 0.42, **F, **rect(0.026, 0.07, 0.017, 0.128)),
    "latch": mark("latch", "lever", "cyan", 0.86, **F, **poly([[-0.0124, 0.132], [0.0124, 0.132], [0.02, 0.134], [0.02, 0.147], [0.0124, 0.149], [-0.0124, 0.149], [-0.02, 0.147], [-0.02, 0.134]])),
    "browning": mark("browning", "dial", "hull-deep", 0.14, **F, **poly([[-0.0106, 0.04], [0.0106, 0.04], [0.016, 0.0438], [0.016, 0.0682], [0.0106, 0.072], [-0.0106, 0.072], [-0.016, 0.0682], [-0.016, 0.0438]])),
}
f_plan = {
    "case": mark("case", "base", "hull", 0.26, **F, **poly([[-0.134, -0.0561], [-0.1144, -0.0561], [-0.1144, -0.085], [0.1144, -0.085], [0.1144, -0.0561], [0.134, -0.0561], [0.134, 0.0561], [0.1144, 0.0561], [0.1144, 0.085], [-0.1144, 0.085], [-0.1144, 0.0561], [-0.134, 0.0561]])),
    "bread-left": mark("bread-left", "slices", "hull-lift", 0.42, **F, **rect(-0.082, -0.043, 0.16, 0.017)),
    "bread-right": mark("bread-right", "slices", "hull-lift", 0.42, **F, **rect(-0.079, 0.026, 0.153, 0.017)),
    "latch": mark("latch", "lever", "cyan", 0.86, **F, **rect(0.13, -0.02, 0.02, 0.04)),
    "browning": mark("browning", "dial", "hull-deep", 0.14, **F, **rect(0.131, -0.016, 0.015, 0.032)),
}
pen.styled(CAT, SLUG, "futuristic", K, {
    "elevation": order(f_side, [("bread-right", 29.71), ("browning", 30.16), ("latch", 30.2), ("bread-left", 30.43), ("case", 30.85)]),
    "front": order(f_front, [("bread-right", 30.74), ("bread-left", 30.78), ("case", 31.34), ("browning", 31.46), ("latch", 31.5)]),
    "plan": order(f_plan, [("browning", 30.72), ("latch", 31.49), ("case", 31.88), ("bread-right", 31.98), ("bread-left", 32.0)]),
}, {
    "essence": both("A navy chamfered case with two raised bread plates and one cyan latch light on the narrow end.", "Ein marineblaues gefastes Gehäuse mit zwei erhabenen Brotplatten und einem cyanfarbenen Riegellicht an der schmalen Stirn."),
    "proportions": both("Case chamfers of 35 mm in the side view; front and top view show the stepped depth of the case honestly, 0.112 m core and 0.17 m over the cheeks; pens thinned to 0.07 mm.", "Gehäusefasen von 35 mm in der Seitenansicht; Vorder- und Draufsicht zeigen die gestufte Tiefe des Gehäuses ehrlich, 0,112 m Kern und 0,17 m über die Wangen; Stifte auf 0,07 mm verdünnt."),
    "simplified": both("The three tiers of every part are one plate per view; every plate has the role body.", "Die drei Stufen jedes Teils sind eine Platte je Ansicht; jede Platte hat die Rolle Körper."),
    "omitted": both("Both slot plates, seams and every construction line.", "Beide Schlitzplatten, Fugen und jede Konstruktionslinie."),
})

# ───────────────────────── retro ─────────────────────────
C = {"penMm": 0.001}
ACROSS = [0.5, 0.5, 0.5, -0.5]
ALONG = [0.5, 0.5, 0.5, 0.5]
SLICE = [[-0.0585, 0.0], [0.0585, 0.0], [0.0585, 0.096], [0.035, 0.115], [0.0, 0.112], [-0.029, 0.115], [-0.0585, 0.095]]
r = {
    "foot-left": mark("foot-left", "base", "brown-black", 0.1, **C, **poly([[-0.106, -0.062], [-0.078, -0.062], [-0.078, 0.062], [-0.106, 0.062]], kind="extruded", sweep="v", z0=0.0, z1=0.015)),
    "foot-right": mark("foot-right", "base", "brown-black", 0.1, **C, **poly([[0.078, -0.062], [0.106, -0.062], [0.106, 0.062], [0.078, 0.062]], kind="extruded", sweep="v", z0=0.0, z1=0.015)),
    "base-pan": mark("base-pan", "base", "teal-flat", 0.4, **C, **sections([([0.0, 0.01, 0.0], 0.073, 0.122, 7), ([0.0, 0.016, 0.0], 0.079, 0.127, 7), ([0.0, 0.03, 0.0], 0.079, 0.127, 7)], ACROSS)),
    "chrome-body": mark("chrome-body", "base", "mustard-flat", 0.68, **C, **sections([([0.0, 0.028, 0.0], 0.077, 0.123, 5), ([0.0, 0.069, 0.0], 0.085, 0.134, 5), ([0.0, 0.148, 0.0], 0.083, 0.131, 5), ([0.0, 0.176, 0.0], 0.073, 0.121, 5)], ACROSS)),
    "crown": mark("crown", "base", "cream", 0.92, **C, **sections([([0.0, 0.175, 0.0], 0.074, 0.123, 6), ([0.0, 0.181, 0.0], 0.069, 0.117, 6), ([0.0, 0.188, 0.0], 0.063, 0.1, 6)], ACROSS)),
    "slice-near": mark("slice-near", "slices", "burnt-orange-flat", 0.5, **C, **poly(SLICE, kind="extruded", sweep="w", z0=-0.0395, z1=-0.0265)),
    "slice-far": mark("slice-far", "slices", "burnt-orange-flat", 0.5, **C, **poly(SLICE, kind="extruded", sweep="w", z0=0.0265, z1=0.0395)),
    "lever": mark("lever", "lever", "teal-flat", 0.4, **C, **sections([([-0.006, 0.0, 0.0], 0.006, 0.014, 5), ([0.014, 0.0, 0.0], 0.0085, 0.02, 5), ([0.016, 0.0, 0.0], 0.005, 0.017, 5)], ALONG)),
    "dial": mark("dial", "dial", "brown-black", 0.1, **C, **sections([([-0.002, 0.0, 0.0], 0.016, 0.016), ([0.012, 0.0, 0.0], 0.015, 0.015)], ALONG)),
}
cutout = [("foot-left", 1.01), ("foot-right", 1.01), ("base-pan", 1.05), ("chrome-body", 1.09), ("crown", 1.12), ("slice-near", 1.16), ("slice-far", 1.16), ("lever", 1.21), ("dial", 1.22)]
pen.styled(CAT, SLUG, "retro", K, {"elevation": order(r, cutout), "front": order(r, cutout), "plan": order(r, cutout)}, {
    "essence": both("A cut-out: a mustard loaf with a cream crown on a teal pan and two dark feet, two orange slices on top.", "Ein Scherenschnitt: ein senfgelber Laib mit cremefarbener Krone auf petrolfarbener Wanne und zwei dunklen Füßen, obenauf zwei orange Scheiben."),
    "proportions": both("Body 0.268 m long, slices 13 mm thick and 0.117 m long with their two-humped top cut; lever and dial as a teal and a dark stud.", "Körper 0,268 m lang, Scheiben 13 mm dick und 0,117 m lang mit ihrem zweihöckrigen Schnitt; Hebel und Knopf als petrolfarbener und dunkler Knopf."),
    "simplified": both("The mustard crumb face merges into the orange slice; nine shapes, four inks.", "Die senfgelbe Krumenfläche geht in der orangen Scheibe auf; neun Formen, vier Farben."),
    "omitted": both("Both slots, the crumb faces, the dial marker and the flex.", "Beide Schlitze, die Krumenflächen, der Zeiger des Knopfs und die Leitung."),
})
# ───────────────────────── volumes 1:500, where `volumes-feature` demands it ─────────────────────────
# With the drawing authored, no solid of 1:500 may be thinner than min(75 mm, the thinnest drawing of its bone): the carriage grows to the 70 mm of the drawn slice, spindle and mass marker to 75 mm.
pen.volume(CAT, SLUG, 500, "structure", "carriage", "size", [0.2, 0.02, 0.08], [0.2, 0.07, 0.08])
pen.volume(CAT, SLUG, 500, "structure", "carriage", "transform.translation", [0.028, -0.01, 0.0], [0.028, -0.035, 0.0])
pen.volume(CAT, SLUG, 500, "structure", "dial-spindle", "profile", [[-0.04, 0.0], [-0.04, 0.01], [0.0, 0.01], [0.0, 0.0]], [[-0.075, 0.0], [-0.075, 0.0375], [0.0, 0.0375], [0.0, 0.0]])
pen.volume(CAT, SLUG, 500, "structure", "mass-base", "size", [0.04, 0.04, 0.04], [0.075, 0.075, 0.075])
print("toaster 1:500 written")
