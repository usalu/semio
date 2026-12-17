"""used-oil-filled-radiator 1:500: the realistic drawing and the five styled drawings, every number authored here. Run: python3 <this> [--write]"""
import sys, importlib.util, os
spec = importlib.util.spec_from_file_location("lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b11_lib.py")); L = importlib.util.module_from_spec(spec); spec.loader.exec_module(L)
T = L.T2
SLUG = "used-oil-filled-radiator"; K = "500"; VALID = {"minDenominator": 350, "maxDenominator": 1000}

# ---- realistic: pad strip, the fin pack as one rounded block, the control housing at its end, the two foot rails with the castors in them ----
def S(sweep, z0, z1): return {"kind": "extruded", "sweep": sweep, "z0": z0, "z1": z1}
def sh(i, bone, z, tone, mat, reg, geo, solid=None):
    o = {"id": i, "bone": bone, "role": "body", "z": z, "filled": True, "tone": tone, "material": mat}
    o.update({"regions": reg} if isinstance(reg, list) else {"region": reg}); o.update(geo)
    if solid: o["solid"] = solid
    return o
def R(x, y, w, h): return {"kind": "rect", "x": x, "y": y, "w": w, "h": h}
def P(pts): return {"kind": "poly", "points": pts, "closed": True}
FIN = P([[0, -0.055], [0.02, -0.075], [0.548, -0.075], [0.568, -0.055], [0.568, 0.055], [0.548, 0.075], [0.02, 0.075], [0, 0.055]])
HOUSE = P([[0, -0.06], [0.525, -0.06], [0.525, 0.06], [0, 0.06]]); HR = ["housing", "knob", "cord"]
RAIL = P([[0, -0.062], [0.25, -0.062], [0.25, 0.013], [0, 0.013]]); FR = ["feet", "castors"]
REAL = {
    "status": "authored", "denominator": 500, "validRange": VALID,
    "pens": {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, "hatches": [],
    "geometry": {
        "elevation": [
            sh("pad", "blanket", 1, 0.3, "felt-pad", "pad", R(0, -0.006, 0.45, 0.012)),
            sh("rails", "feet", 1.5, 0.45, "painted-steel", FR, R(0, -0.062, 0.25, 0.075)),
            sh("fins", "fins", 2, 0.82, "enamelled-steel", "fins", FIN),
            sh("housing", "housing", 3, 0.88, "housing-plastic", HR, R(0, -0.06, 0.525, 0.12)),
        ],
        "front": [
            sh("pad", "blanket", 1, 0.3, "felt-pad", "pad", R(-0.3, 0, 0.6, 0.012)),
            sh("rail-near", "feet", 2, 0.45, "painted-steel", FR, RAIL, solid=S("w", -0.12, -0.045)),
            sh("rail-far", "feet", 2.1, 0.45, "painted-steel", FR, RAIL, solid=S("w", 0.132, 0.207)),
            sh("fins", "fins", 3, 0.82, "enamelled-steel", "fins", FIN, solid=S("w", -0.1355, 0.2225)),
            sh("housing", "housing", 4, 0.88, "housing-plastic", HR, HOUSE, solid=S("w", -0.2105, -0.1355)),
        ],
        "plan": [
            sh("pad", "blanket", 1, 0.3, "felt-pad", "pad", R(-0.225, -0.3, 0.45, 0.6)),
            sh("rail-near", "feet", 2, 0.45, "painted-steel", FR, RAIL, solid=S("w", -0.12, -0.045)),
            sh("rail-far", "feet", 2.1, 0.45, "painted-steel", FR, RAIL, solid=S("w", 0.132, 0.207)),
            sh("fins", "fins", 3, 0.82, "enamelled-steel", "fins", FIN, solid=S("w", -0.1355, 0.2225)),
            sh("housing", "housing", 4, 0.88, "housing-plastic", HR, HOUSE, solid=S("w", -0.2105, -0.1355)),
        ],
    },
    "decisions": {
        "silhouette": T("Radiator sign 0.9 x 1.3 mm: the fin pack as one block with its rounded end fin, the control housing as a slab at one end, two foot rails under it and the pad as a strip.", "Radiatorzeichen 0,9 x 1,3 mm: das Rippenpaket als ein Block mit seiner gerundeten Endrippe, das Bediengehäuse als Scheibe an einem Ende, zwei Fußschienen darunter und die Unterlage als Streifen."),
        "retained": T("Overall 0.45 x 0.60 x 0.652 m, the fin pack 0.15 x 0.36 m and 0.57 m high, the housing at the near end, the 0.25 m foot rails across.", "Gesamtmaß 0,45 x 0,60 x 0,652 m, das Rippenpaket 0,15 x 0,36 m und 0,57 m hoch, das Gehäuse am vorderen Ende, die 0,25 m langen Fußschienen quer dazu."),
        "merged": T("Seven fins and their hubs into one pack; housing, knob and cord plate into one slab; each foot with its two castors into one 75 mm rail.", "Sieben Rippen und ihre Naben zu einem Paket; Gehäuse, Knopf und Kabelplatte zu einer Scheibe; jeder Fuß mit seinen zwei Rollen zu einer 75-mm-Schiene."),
        "omitted": T("Fin gaps, knob, cord, castor wheels and every edge below 75 mm.", "Rippenzwischenräume, Knopf, Kabel, Rollenräder und jede Kante unter 75 mm."),
        "thinElements": T("The 12 mm pad (0.02 mm) prints by its 0.18 mm outline at 0.20 mm; the 75 mm rails and housing print at 0.33 mm.", "Die 12-mm-Unterlage (0,02 mm) druckt durch ihre 0,18-mm-Kontur mit 0,20 mm; die 75-mm-Schienen und das Gehäuse drucken mit 0,33 mm."),
        "hatching": T("No hatches.", "Keine Schraffuren."),
        "styles": T("Body pen 0.18 mm.", "Körperstift 0,18 mm."),
        "overlays": T("Overlays colour the housing slab and the rails with the area-weighted value of their merged regions (labelled merged); fins and pad keep their own.", "Überlagerungen färben die Gehäusescheibe und die Schienen mit dem flächengewichteten Wert ihrer verschmolzenen Regionen (als verschmolzen bezeichnet); Rippen und Unterlage behalten ihren eigenen."),
    },
}

Xp = (-0.225, 0.225); Yp = (0, 0.012); Zp = (-0.3, 0.3); RZ = {"axis": "z", "exponent": 2}
PARTS = {
    "goofy": [
        ("pad", "blanket", "shade", Xp, Yp, Zp),
        ("caster-n0", "castors", "shade", (-0.134, -0.074), (0.01, 0.07), (-0.142, -0.1), RZ),
        ("caster-n1", "castors", "ink", (0.074, 0.134), (0.01, 0.07), (-0.142, -0.1), RZ),
        ("caster-f0", "castors", "ink", (-0.134, -0.074), (0.01, 0.07), (0.137, 0.179), RZ),
        ("caster-f1", "castors", "ink", (0.074, 0.134), (0.01, 0.07), (0.137, 0.179), RZ),
        ("foot-0", "feet", "shade", (-0.128, 0.128), (0.064, 0.094), (-0.136, -0.106)),
        ("foot-1", "feet", "shade", (-0.128, 0.128), (0.064, 0.094), (0.143, 0.173)),
        ("manifold-low", "fins", "shade", (-0.029, 0.029), (0.132, 0.19), (-0.161, 0.241), RZ),
        ("manifold-high", "fins", "shade", (-0.029, 0.029), (0.557, 0.615), (-0.161, 0.241), RZ),
        ("fins", "fins", "cream", (-0.108, 0.108), (0.102, 0.648), (-0.136, 0.216)),
        ("controls", "housing", "sky", (-0.096, 0.096), (0.112, 0.61), (-0.213, -0.127)),
        ("dial", "knob", "cherry", (-0.031, 0.031), (0.519, 0.577), (-0.225, -0.207), RZ),
    ],
    "aquarell": [
        ("blanket", "blanket", "ultramarine-pale", Xp, Yp, Zp),
        ("castors-front", "castors", "sepia", (-0.12, 0.12), (0.012, 0.066), (-0.096, -0.064)),
        ("castors-back", "castors", "sepia", (-0.12, 0.12), (0.012, 0.066), (0.15, 0.182)),
        ("footfront", "feet", "neutral-tint-pale", (-0.124, 0.124), (0.064, 0.084), (-0.098, -0.062)),
        ("footback", "feet", "neutral-tint-pale", (-0.124, 0.124), (0.064, 0.084), (0.148, 0.184)),
        ("fins", "fins", "paper", (-0.075, 0.075), (0.084, 0.652), (-0.135, 0.221)),
        ("switch-case", "housing", "yellow-ochre-pale", (-0.06, 0.06), (0.108, 0.631), (-0.221, -0.132)),
        ("thermostat", "knob", "neutral-tint", (-0.022, 0.022), (0.529, 0.573), (-0.222, -0.204), RZ),
    ],
    "manga": [
        ("blanket", "blanket", "tone-light", Xp, Yp, Zp),
        ("wheels-near", "castors", "black", (-0.123, 0.123), (0.012, 0.066), (-0.159, -0.127)),
        ("wheels-far", "castors", "black", (-0.123, 0.123), (0.012, 0.066), (0.152, 0.184)),
        ("outrigger-near", "feet", "tone-light", (-0.124, 0.124), (0.066, 0.085), (-0.161, -0.125)),
        ("outrigger-far", "feet", "tone-light", (-0.124, 0.124), (0.066, 0.085), (0.15, 0.186)),
        ("collector", "fins", "tone-light", (-0.041, 0.041), (0.101, 0.177), (-0.132, 0.22)),
        ("fins", "fins", "white", (-0.091, 0.091), (0.101, 0.652), (-0.129, 0.213)),
        ("tower", "housing", "white", (-0.071, 0.071), (0.107, 0.631), (-0.214, -0.128)),
        ("winder", "housing", "tone-dark", (-0.045, 0.045), (0.177, 0.258), (-0.223, -0.204)),
        ("knob", "knob", "black", (-0.026, 0.026), (0.526, 0.578), (-0.221, -0.206), RZ),
    ],
    "futuristic": [
        ("felt", "blanket", "hull-deep", Xp, Yp, Zp, {"chamfer": 0.003}),
        ("rollers-near", "castors", "hull-deep", (-0.12, 0.12), (0.012, 0.064), (-0.096, -0.066), {"chamfer": 0.012}),
        ("rollers-far", "castors", "hull-deep", (-0.12, 0.12), (0.012, 0.064), (0.153, 0.183), {"chamfer": 0.012}),
        ("feet-near", "feet", "hull-lift", (-0.125, 0.125), (0.064, 0.084), (-0.098, -0.068), {"chamfer": 0.005}),
        ("feet-far", "feet", "hull-lift", (-0.125, 0.125), (0.064, 0.084), (0.155, 0.185), {"chamfer": 0.005}),
        ("manifold", "fins", "hull-deep", (-0.043, 0.043), (0.093, 0.594), (-0.135, 0.222), {"chamfer": 0.012}),
        ("first-fin", "fins", "hull", (-0.075, 0.075), (0.084, 0.652), (-0.135, 0.04), {"chamfer": 0.02}),
        ("second-fin", "fins", "hull-lift", (-0.075, 0.075), (0.084, 0.652), (0.04, 0.222), {"chamfer": 0.02}),
        ("control", "housing", "hull", (-0.06, 0.06), (0.107, 0.632), (-0.216, -0.135), {"chamfer": 0.015}),
        ("knob", "knob", "cyan", (-0.022, 0.022), (0.53, 0.574), (-0.22, -0.2), RZ),
    ],
    "retro": [
        ("moving-pad", "blanket", "burnt-orange-flat", Xp, Yp, Zp),
        ("wheels-near", "castors", "brown-black", (-0.12, 0.12), (0.012, 0.064), (-0.091, -0.061)),
        ("wheels-far", "castors", "brown-black", (-0.12, 0.12), (0.012, 0.064), (0.148, 0.178)),
        ("cross-foot-0", "feet", "teal-flat", (-0.125, 0.125), (0.064, 0.084), (-0.098, -0.068)),
        ("cross-foot-1", "feet", "teal-flat", (-0.125, 0.125), (0.064, 0.084), (0.154, 0.184)),
        ("pressed-fins", "fins", "cream", (-0.074, 0.074), (0.084, 0.652), (-0.135, 0.222)),
        ("end-housing", "housing", "teal-flat", (-0.06, 0.06), (0.107, 0.632), (-0.201, -0.136)),
        ("dial", "knob", "mustard-flat", (-0.022, 0.022), (0.53, 0.574), (-0.221, -0.201), RZ),
    ],
}
DEC = {
    "goofy": (T("A fat cream fin pack with a blue control slab and a cherry dial rolls on four castor balls over a dark pad.", "Ein dickes helles Rippenpaket mit blauer Bedienscheibe und kirschrotem Knopf rollt auf vier Rollenkugeln über einer dunklen Unterlage."), T("Castors, feet and the two manifold hoses keep their swollen 1:200 girth.", "Rollen, Füße und die zwei Sammelrohre behalten ihren geschwollenen Umfang aus 1:200."), T("Four fins as one pack.", "Vier Rippen als ein Paket."), T("Cord and fin gaps.", "Kabel und Rippenzwischenräume.")),
    "aquarell": (T("A paper-white radiator with an ochre switch case on a pale ultramarine blanket", "Ein papierweißer Radiator mit ockerfarbenem Schaltergehäuse auf einer blass ultramarinblauen Decke"), T("The grey thermostat dot sits high on the case", "Der graue Thermostatpunkt sitzt hoch am Gehäuse"), T("Fins as one wash, castors as two sepia strokes", "Rippen als eine Lasur, Rollen als zwei Sepiastriche"), T("Oil headers and fin gaps sink into the paper", "Ölsammler und Rippenzwischenräume versinken im Papier")),
    "manga": (T("White fin pack with a white control tower and a black knob on a toned blanket.", "Weißes Rippenpaket mit weißem Bedienturm und schwarzem Knopf auf getönter Decke."), T("Black wheel bars under toned outriggers carry the pack.", "Schwarze Radbalken unter getönten Auslegern tragen das Paket."), T("Nine fins as one pack, four wheels as two bars.", "Neun Rippen als ein Paket, vier Räder als zwei Balken."), T("Fin gaps and cord turns.", "Rippenzwischenräume und Kabelwindungen.")),
    "futuristic": (T("Radiator pod of two fin hulls on roller blocks", "Radiator-Kapsel aus zwei Rippenrümpfen auf Rollenblöcken"), T("Control hull with one cyan knob at the near end", "Bedienrumpf mit einem cyanfarbenen Knopf am vorderen Ende"), T("Chamfered fin blocks around a dark manifold", "Gefaste Rippenblöcke um einen dunklen Sammler"), T("Fin gaps", "Rippenzwischenräume")),
    "retro": (T("Second-hand oil-filled radiator on a moving pad.", "Gebrauchter Ölradiator auf Umzugsunterlage."), T("Cream pressed fins with a teal end housing and a mustard dial.", "Cremefarbene Pressrippen mit petrolfarbenem Endgehäuse und senffarbenem Knopf."), T("5 fins as 1 pack, 4 wheels as 2 bars.", "5 Rippen als 1 Paket, 4 Räder als 2 Balken."), T("Headers, forks, rocker panel and flex are omitted.", "Sammler, Gabeln, Wippschalter und Kabel entfallen.")),
}
if __name__ == "__main__":
    L.main(SLUG, K, VALID, REAL, PARTS, DEC, sys.argv)
