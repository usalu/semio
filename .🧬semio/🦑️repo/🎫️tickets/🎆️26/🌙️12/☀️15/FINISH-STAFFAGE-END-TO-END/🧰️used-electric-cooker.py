"""used-electric-cooker 1:500: the realistic drawing and the five styled drawings, every number authored here. Run: python3 <this> [--write]"""
import sys, importlib.util, os
spec = importlib.util.spec_from_file_location("lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b11_lib.py")); L = importlib.util.module_from_spec(spec); spec.loader.exec_module(L)
T = L.T2
SLUG = "used-electric-cooker"; K = "500"; VALID = {"minDenominator": 350, "maxDenominator": 1000}

# ---- realistic: pallet slab, cooker block, the four plates as a dark band (side, front) and four discs (plan), the drop door with window and handle bar ----
def S(sweep, z0, z1): return {"kind": "extruded", "sweep": sweep, "z0": z0, "z1": z1}
def sh(i, bone, z, tone, mat, reg, geo, role="body", solid=None):
    o = {"id": i, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "material": mat}
    o.update({"regions": reg} if isinstance(reg, list) else {"region": reg}); o.update(geo)
    if solid: o["solid"] = solid
    return o
def R(x, y, w, h): return {"kind": "rect", "x": x, "y": y, "w": w, "h": h}
def P(pts): return {"kind": "poly", "points": pts, "closed": True}
BLOCK = P([[0, 0], [0.57, 0], [0.57, 0.85], [0, 0.85]]); CAS = ["casing", "hob-top", "fascia", "drawer"]
BAND = P([[0.0605, 0.782], [0.5095, 0.782], [0.5095, 0.857], [0.0605, 0.857]])
DOORF = P([[0, -0.247], [0, 0.247], [0.52, 0.247], [0.52, -0.247]]); WIN = P([[0.16, -0.16], [0.16, 0.16], [0.4, 0.16], [0.4, -0.16]]); BAR = P([[0.44, -0.2], [0.44, 0.2], [0.5, 0.2], [0.5, -0.2]])
DR = ["oven-door", "door-window"]
REAL = {
    "status": "authored", "denominator": 500, "validRange": VALID,
    "pens": {"body": 0.15, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.18}, "hatches": [],
    "geometry": {
        "elevation": [
            sh("pallet-slab", "pallet", 1, 0.55, "spruce-pallet", "pallet", R(0, 0, 0.6, 0.144)),
            sh("cooker-block", "carcass", 2, 0.88, "enamel-white-aged", CAS, R(0, 0, 0.57, 0.85)),
            sh("hotplates", "carcass", 2.5, 0.12, "cast-iron-aged", "hotplates", R(0.0605, 0.782, 0.449, 0.075)),
            sh("door-leaf", "door", 3, 0.9, "enamel-white-aged", DR, R(0, 0, 0.52, 0.075)),
            sh("handle", "door", 3.2, 0.6, "chrome-steel", "oven-door", R(0.44, -0.04, 0.06, 0.04)),
        ],
        "front": [
            sh("pallet-slab", "pallet", 1, 0.55, "spruce-pallet", "pallet", R(-0.4, 0, 0.8, 0.144)),
            sh("cooker-block", "carcass", 2, 0.88, "enamel-white-aged", CAS, BLOCK, solid=S("w", -0.25, 0.25)),
            sh("hotplates", "carcass", 2.2, 0.12, "cast-iron-aged", "hotplates", BAND, solid=S("w", -0.2195, 0.2195)),
            sh("door-leaf", "door", 3, 0.9, "enamel-white-aged", "oven-door", DOORF, solid=S("v", 0, 0.075)),
            sh("window", "door", 3.1, 0.25, "door-glass", "door-window", WIN, role="glazing", solid=S("v", 0.01, 0.075)),
            sh("handle", "door", 3.2, 0.6, "chrome-steel", "oven-door", BAR, solid=S("v", -0.04, 0)),
        ],
        "plan": [
            sh("pallet-slab", "pallet", 1, 0.55, "spruce-pallet", "pallet", R(-0.02, -0.4, 0.6, 0.8)),
            sh("door-leaf", "door", 2, 0.9, "enamel-white-aged", DR, DOORF, solid=S("v", 0, 0.075)),
            sh("handle", "door", 2.1, 0.6, "chrome-steel", "oven-door", BAR, solid=S("v", -0.04, 0)),
            sh("cooker-block", "carcass", 3, 0.88, "enamel-white-aged", CAS, BLOCK, solid=S("w", -0.25, 0.25)),
            sh("plate-fl", "carcass", 4, 0.12, "cast-iron-aged", "hotplates", P(L.disc(0.41, 0.12, 0.0995))),
            sh("plate-fr", "carcass", 4, 0.12, "cast-iron-aged", "hotplates", P(L.disc(0.41, -0.12, 0.0815))),
            sh("plate-rl", "carcass", 4, 0.12, "cast-iron-aged", "hotplates", P(L.disc(0.16, 0.12, 0.0815))),
            sh("plate-rr", "carcass", 4, 0.12, "cast-iron-aged", "hotplates", P(L.disc(0.16, -0.12, 0.0995))),
        ],
    },
    "decisions": {
        "silhouette": T("Cooker sign 1.3 x 2.0 mm: the pallet as one slab, the cooker as one block with the dark plate band on top, the drop door with its handle bar in front; in plan the four plates as discs on the hob.", "Herdzeichen 1,3 x 2,0 mm: die Palette als eine Platte, der Herd als ein Block mit dem dunklen Plattenband oben, die Klapptür mit ihrer Griffstange davor; im Grundriss die vier Platten als Scheiben auf dem Kochfeld."),
        "retained": T("Overall 0.67 x 0.80 x 1.00 m, the 57 x 50 cm cooker on the 60 x 80 cm pallet, the four hotplates, the oven door on its hinge with the window in the front view and the handle that sets the depth.", "Gesamtmaß 0,67 x 0,80 x 1,00 m, der 57 x 50 cm große Herd auf der Palette 60 x 80 cm, die vier Kochplatten, die Backofentür an ihrem Scharnier mit dem Fenster in der Vorderansicht und der Griff, der die Tiefe bestimmt."),
        "merged": T("Casing, hob top, fascia and drawer into one block; the four plates into one 75 mm band in the elevations; the pallet into one 144 mm slab; door frame and glass into one 75 mm leaf.", "Gehäuse, Kochfeld, Blende und Schublade zu einem Block; die vier Platten in den Ansichten zu einem 75-mm-Band; die Palette zu einer 144-mm-Platte; Türrahmen und Glas zu einem 75-mm-Blatt."),
        "omitted": T("Knobs, drawer joint, baking tray, feet, cable and every edge below 75 mm.", "Knebel, Schubladenfuge, Backblech, Füße, Kabel und jede Kante unter 75 mm."),
        "thinElements": T("The 40 mm handle bar (0.08 mm) and the 75 mm door leaf (0.15 mm) are the thinnest filled parts; with the 0.15 mm outline they print at 0.23 mm and more.", "Die 40-mm-Griffstange (0,08 mm) und das 75-mm-Türblatt (0,15 mm) sind die dünnsten gefüllten Teile; mit der 0,15-mm-Kontur drucken sie mit 0,23 mm und mehr."),
        "hatching": T("No hatches.", "Keine Schraffuren."),
        "styles": T("Body pen 0.15 mm, glazing and detail 0.1 mm.", "Körperstift 0,15 mm, Verglasung und Detail 0,1 mm."),
        "overlays": T("Overlays colour the cooker block with the area-weighted value of its merged regions (labelled merged); plates, door and pallet keep their own.", "Überlagerungen färben den Herdblock mit dem flächengewichteten Wert seiner verschmolzenen Regionen (als verschmolzen bezeichnet); Platten, Tür und Palette behalten ihren eigenen."),
    },
}

Zp = (-0.4, 0.4); Zc = (-0.25, 0.25)
PARTS = {
    "goofy": [
        ("runner-l", "pallet", "shade", (-0.019, 0.589), (0, 0.102), (-0.336, -0.224)),
        ("runner-r", "pallet", "shade", (-0.019, 0.589), (0, 0.102), (0.224, 0.336)),
        ("deck", "pallet-deck", "sunflower", (-0.02, 0.588), (0.102, 0.14), (-0.382, 0.382)),
        ("carcass", "carcass", "cream", (-0.003, 0.6), (0.145, 0.99), Zc),
        ("hob", "carcass", "ink", (0.064, 0.54), (0.98, 1.0), (-0.217, 0.217)),
        ("dials", "carcass", "sunflower", (0.593, 0.629), (0.899, 0.941), (-0.204, 0.204)),
        ("oven-door", "door", "cream", (0.565, 0.613), (0.348, 0.882), (-0.247, 0.247)),
        ("glass", "door", "sky", (0.609, 0.621), (0.447, 0.793), (-0.178, 0.178)),
        ("pull", "door", "shade", (0.616, 0.646), (0.816, 0.846), (-0.212, 0.212), {"axis": "z", "exponent": 2}),
    ],
    "aquarell": [
        ("pallet", "pallet", "yellow-ochre-pale", (-0.02, 0.58), (0, 0.144), Zp),
        ("carcass", "carcass", "paper", (-0.014, 0.58), (0.145, 0.99), Zc),
        ("hob", "carcass", "neutral-tint", (0.073, 0.497), (0.989, 1.001), (-0.207, 0.207)),
        ("door", "door", "paper", (0.56, 0.597), (0.339, 0.859), (-0.247, 0.247)),
        ("oven-window", "door", "shadow-blue", (0.597, 0.6), (0.492, 0.746), (-0.165, 0.165)),
        ("oven-grip", "door", "neutral-tint-pale", (0.601, 0.644), (0.812, 0.837), (-0.2, 0.2)),
    ],
    "manga": [
        ("skids", "pallet", "tone-light", (-0.02, 0.594), (0, 0.028), (-0.396, 0.396)),
        ("pallet", "pallet", "white", (-0.023, 0.6), (0.028, 0.144), Zp),
        ("base", "carcass", "black", (0, 0.59), (0.144, 0.195), (-0.248, 0.248)),
        ("carcass", "carcass", "white", (-0.003, 0.6), (0.192, 0.989), Zc),
        ("hob", "carcass", "black", (0.064, 0.524), (0.989, 1.001), (-0.209, 0.209)),
        ("frame", "door", "white", (0.581, 0.6), (0.339, 0.847), (-0.242, 0.242), {"bias": 0.004}),
        ("glass", "door", "tone-dark", (0.596, 0.602), (0.411, 0.771), (-0.201, 0.201), {"bias": 0.06}),
        ("pull", "door", "black", (0.599, 0.61), (0.796, 0.818), (-0.183, 0.183), {"bias": 0.08}),
    ],
    "futuristic": [
        ("pallet", "pallet", "hull-deep", (-0.02, 0.58), (0, 0.124), Zp, {"chamfer": 0.03}),
        ("deck", "pallet-deck", "hull-lift", (-0.02, 0.58), (0.122, 0.144), Zp, {"chamfer": 0.006}),
        ("cabinet", "carcass", "hull", (-0.02, 0.591), (0.144, 1.001), Zc, {"chamfer": 0.05}),
        ("hotplate", "carcass", "hull-deep", (0.069, 0.31), (0.982, 1.001), (-0.19, 0.023), {"chamfer": 0.004, "bias": 0.3}),
        ("back-ring", "carcass", "hull-lift", (0.345, 0.525), (0.983, 1.001), (0.028, 0.199), {"chamfer": 0.004, "bias": 0.6}),
        ("oven-door", "door", "hull-deep", (0.56, 0.6), (0.339, 0.859), (-0.247, 0.247), {"chamfer": 0.012}),
        ("window", "door", "visor", (0.596, 0.606), (0.416, 0.746), (-0.188, 0.188), {"chamfer": 0.002, "bias": 0.08}),
        ("grip", "door", "cyan", (0.596, 0.606), (0.782, 0.822), (-0.171, 0.171), {"chamfer": 0.002, "bias": 0.08}),
    ],
    "retro": [
        ("runners", "pallet", "burnt-orange-flat", (-0.02, 0.58), (0, 0.022), Zp),
        ("pallet", "pallet", "mustard-flat", (-0.02, 0.58), (0.022, 0.144), Zp),
        ("enamel-carcass", "carcass", "cream", (0, 0.595), (0.159, 1.001), Zc),
        ("iron-plates", "carcass", "brown-black", (0.067, 0.503), (1.001, 1.01), (-0.213, 0.213)),
        ("control-fascia", "carcass", "mustard-flat", (0.575, 0.597), (0.869, 0.993), (-0.249, 0.249)),
        ("hinged-frame", "door", "cream", (0.561, 0.599), (0.339, 0.859), (-0.247, 0.247)),
        ("glazing-seal", "door", "brown-black", (0.599, 0.601), (0.4, 0.769), (-0.209, 0.209), {"bias": 0.05}),
        ("smoked-pane", "door", "teal-flat", (0.601, 0.603), (0.417, 0.752), (-0.193, 0.193), {"bias": 0.07}),
    ],
}
DEC = {
    "goofy": (T("A cream cooker with a black hob and a row of yellow dials stands on a yellow pallet deck.", "Ein heller Herd mit schwarzem Kochfeld und einer Reihe gelber Knebel steht auf einem gelben Palettendeck."), T("The blue oven glass and the fat pull bar keep their 1:200 size on the swollen door.", "Das blaue Backofenglas und die dicke Griffstange behalten ihre Größe aus 1:200 auf der geschwollenen Tür."), T("Four plates as one hob, five dials as one strip, three planks as one deck.", "Vier Platten als ein Kochfeld, fünf Knebel als ein Streifen, drei Bretter als ein Deck."), T("Drawer joint, baking tray and plate rings.", "Schubladenfuge, Backblech und Plattenringe.")),
    "aquarell": (T("A paper-white cooker with a grey hob wash on an ochre pallet", "Ein papierweißer Herd mit grauer Kochfeldlasur auf einer ockerfarbenen Palette"), T("The blue oven window sits low under the pale grip", "Das blaue Backofenfenster sitzt tief unter dem blassen Griff"), T("Four rings as one hob wash, pallet as one wash", "Vier Ringe als eine Kochfeldlasur, Palette als eine Lasur"), T("Knobs, drawer and tray sink into the paper", "Knebel, Schublade und Blech versinken im Papier")),
    "manga": (T("White cooker block with a black hob line on a white pallet.", "Weißer Herdblock mit schwarzer Kochfeldlinie auf weißer Palette."), T("The dark oven glass and the black pull mark the front.", "Das dunkle Backofenglas und der schwarze Griff kennzeichnen die Front."), T("Four plates as one black hob, the pallet as one slab on toned skids.", "Vier Platten als ein schwarzes Kochfeld, die Palette als eine Platte auf getönten Kufen."), T("Knobs, drawer joint, oven floor and tray.", "Knebel, Schubladenfuge, Ofenboden und Blech.")),
    "futuristic": (T("Cooker pod on a pallet with two hob fields", "Herd-Kapsel auf Palette mit zwei Kochfeldern"), T("Dark oven door with a visor window and a cyan grip", "Dunkle Backofentür mit Visierfenster und cyanfarbenem Griff"), T("Chamfered hull blocks", "Gefaste Rumpfblöcke"), T("Drawer and tray", "Schublade und Blech")),
    "retro": (T("Second-hand electric cooker on a pallet.", "Gebrauchter Elektroherd auf Palette."), T("Cream enamel carcass with a mustard fascia and a smoked oven pane.", "Cremefarbener Emailkorpus mit senffarbener Blende und getönter Backofenscheibe."), T("4 plates as 1 hob slab.", "4 Platten als 1 Kochfeldplatte."), T("Selectors, drawer pull and rear flex are omitted.", "Wahlschalter, Schubladengriff und Anschlusskabel entfallen.")),
}
if __name__ == "__main__":
    L.main(SLUG, K, VALID, REAL, PARTS, DEC, sys.argv)
