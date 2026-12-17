"""used-dishwasher 1:500: the realistic drawing and the five styled drawings, every number authored here. Run: python3 <this> [--write]"""
import sys, importlib.util, os
spec = importlib.util.spec_from_file_location("lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b11_lib.py")); L = importlib.util.module_from_spec(spec); spec.loader.exec_module(L)
T = L.T2
SLUG = "used-dishwasher"; K = "500"; VALID = {"minDenominator": 350, "maxDenominator": 1000}
A = L.load_asset(SLUG)
W = {"kind": "extruded", "sweep": "w", "z0": -0.3, "z1": 0.3}

# ---- realistic: pallet slab, machine block with the door notch, door leaf with its control band ----
BLOCK = [[0, 0], [0.6, 0], [0.6, 0.125], [0.525, 0.125], [0.525, 0.775], [0.6, 0.775], [0.6, 0.85], [0, 0.85]]
REG = ["cabinet", "worktop", "plinth", "base", "hoses"]
def block(z, solid): return dict({"id": "machine-block", "bone": "body", "role": "body", "z": z, "filled": True, "tone": 0.88, "material": "painted-steel", "regions": REG, "kind": "poly", "points": BLOCK, "closed": True}, **({"solid": W} if solid else {}))
def leaf(z, solid): return dict({"id": "door-leaf", "bone": "door", "role": "body", "z": z, "filled": True, "tone": 0.92, "region": "door", "material": "door-composite", "kind": "rect", "x": 0, "y": -0.055, "w": 0.57, "h": 0.075}, **({"solid": W} if solid else {}))
def band(z, solid): return dict({"id": "control-band", "bone": "door", "role": "body", "z": z, "filled": True, "tone": 0.7, "region": "door", "material": "panel-abs", "kind": "rect", "x": 0.57, "y": -0.055, "w": 0.08, "h": 0.075}, **({"solid": W} if solid else {}))
def pallet(x, y, w, h): return {"id": "pallet-slab", "bone": "pallet", "role": "body", "z": 1, "filled": True, "tone": 0.55, "region": "pallet", "material": "pallet-spruce", "kind": "rect", "x": x, "y": y, "w": w, "h": h}
REAL = {
    "status": "authored", "denominator": 500, "validRange": VALID,
    "pens": {"body": 0.13, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.18}, "hatches": [],
    "geometry": {
        "elevation": [pallet(0, 0, 0.8, 0.144), block(2, False), leaf(3, False), band(3.1, False)],
        "front": [pallet(-0.3, 0, 0.6, 0.144), block(2, True), leaf(3, True), band(3.1, True)],
        "plan": [pallet(-0.1, -0.3, 0.8, 0.6), leaf(2, True), band(2.1, True), block(3, True)],
    },
    "decisions": {
        "silhouette": T("Dishwasher sign 1.6 x 2.0 mm: the pallet as one slab, the machine as one block with the plinth step and the worktop lip, the drop door in the notch between them with its control band on top.", "Geschirrspülerzeichen 1,6 x 2,0 mm: die Palette als eine Platte, die Maschine als ein Block mit Sockelstufe und Arbeitsplattenlippe, die Klapptür in der Nische dazwischen mit ihrem Blendenband oben."),
        "retained": T("Overall 0.80 x 0.60 x 0.994 m, the 60 x 60 cm machine on the 80 x 60 cm half pallet, the door on its hinge and the control band that tells the machine from a washer.", "Gesamtmaß 0,80 x 0,60 x 0,994 m, die 60 x 60 cm große Maschine auf der Halbpalette 80 x 60 cm, die Tür an ihrem Scharnier und das Blendenband, das die Maschine von einer Waschmaschine unterscheidet."),
        "merged": T("Base, plinth, side and back panels, tub, worktop and hoses into one block; the pallet boards and blocks into one 144 mm slab; door and inner door into one 75 mm leaf.", "Bodengruppe, Sockel, Seiten- und Rückwand, Bottich, Arbeitsplatte und Schläuche zu einem Block; Palettenbretter und -klötze zu einer 144-mm-Platte; Tür und Innentür zu einem 75-mm-Blatt."),
        "omitted": T("Baskets, spray arms, knob, grip recess, plug, hose coil and every sheet edge below 75 mm.", "Körbe, Sprüharme, Knebel, Griffmulde, Stecker, Schlauchring und jede Blechkante unter 75 mm."),
        "thinElements": T("The 75 mm door leaf (0.15 mm) is the thinnest filled part; with its 0.13 mm outline it prints at 0.28 mm.", "Das 75-mm-Türblatt (0,15 mm) ist das dünnste gefüllte Teil; mit seiner 0,13-mm-Kontur druckt es mit 0,28 mm."),
        "hatching": T("No hatches.", "Keine Schraffuren."),
        "styles": T("Body pen 0.13 mm, detail 0.1 mm.", "Körperstift 0,13 mm, Detail 0,1 mm."),
        "overlays": T("Overlays colour the machine block with the area-weighted value of its merged regions (labelled merged); door and pallet keep their own.", "Überlagerungen färben den Maschinenblock mit dem flächengewichteten Wert seiner verschmolzenen Regionen (als verschmolzen bezeichnet); Tür und Palette behalten ihren eigenen."),
    },
}

# ---- styles: (id, bone, swatch, X, Y, Z, opts) rest boxes in metres ----
Zc = (-0.3, 0.3)
PARTS = {
    "goofy": [
        ("runner-a", "pallet", "shade", (-0.1, 0.7), (0, 0.102), (-0.286, -0.174)),
        ("runner-b", "pallet", "shade", (-0.1, 0.7), (0, 0.102), (0.174, 0.286)),
        ("deck", "pallet", "sunflower", (-0.083, 0.683), (0.102, 0.14), (-0.299, 0.299)),
        ("base", "base", "shade", (0.004, 0.572), (0.141, 0.257), (-0.282, 0.282)),
        ("cabinet", "body", "cream", (0.001, 0.563), (0.205, 0.951), (-0.299, 0.299)),
        ("top", "worktop", "cream", (-0.013, 0.589), (0.952, 0.994), (-0.297, 0.297)),
        ("plinth", "plinth", "shade", (0.527, 0.565), (0.141, 0.263), (-0.282, 0.282)),
        ("door", "door", "cream", (0.537, 0.581), (0.268, 0.956), (-0.284, 0.284)),
        ("control", "door", "sunflower", (0.575, 0.589), (0.843, 0.947), (-0.283, 0.283), {"bias": 0.02}),
    ],
    "aquarell": [
        ("pallet", "pallet", "yellow-ochre-pale", (-0.1, 0.7), (0, 0.144), Zc),
        ("base-pan", "base", "neutral-tint", (0.004, 0.538), (0.144, 0.269), (-0.296, 0.296)),
        ("cabinet", "body", "paper", (0, 0.545), (0.164, 0.964), Zc),
        ("worktop", "worktop", "paper", (0, 0.6), (0.963, 0.994), Zc),
        ("door", "door", "neutral-tint-pale", (0.546, 0.6), (0.269, 0.878), (-0.299, 0.299)),
        ("fascia", "door", "paper", (0.547, 0.601), (0.878, 0.959), (-0.298, 0.298)),
    ],
    "manga": [
        ("skids", "pallet", "tone-light", (-0.1, 0.7), (0, 0.03), (-0.286, 0.286)),
        ("pallet", "pallet", "white", (-0.099, 0.7), (0.03, 0.144), (-0.298, 0.298)),
        ("base", "base", "black", (0, 0.579), (0.144, 0.26), (-0.286, 0.286)),
        ("cabinet", "body", "white", (0, 0.584), (0.163, 0.969), Zc),
        ("top", "worktop", "white", (0, 0.6), (0.964, 0.994), Zc),
        ("plinth", "plinth", "tone-dark", (0.526, 0.557), (0.157, 0.257), (-0.276, 0.276)),
        ("door", "door", "white", (0.545, 0.594), (0.268, 0.949), (-0.282, 0.282)),
        ("control", "door", "tone-light", (0.59, 0.6), (0.862, 0.947), (-0.283, 0.283), {"bias": 0.02}),
    ],
    "futuristic": [
        ("pallet", "pallet", "hull-deep", (-0.1, 0.7), (0, 0.144), Zc, {"chamfer": 0.04}),
        ("base", "base", "hull-deep", (0.001, 0.525), (0.144, 0.255), (-0.299, 0.299), {"chamfer": 0.02}),
        ("cabinet", "body", "hull", (0, 0.545), (0.164, 0.964), Zc, {"chamfer": 0.05}),
        ("worktop", "worktop", "hull-lift", (0, 0.6), (0.964, 0.994), Zc, {"chamfer": 0.008}),
        ("plinth", "plinth", "hull-deep", (0.525, 0.545), (0.154, 0.269), (-0.299, 0.299), {"chamfer": 0.005}),
        ("door", "door", "hull-lift", (0.545, 0.622), (0.269, 0.959), (-0.299, 0.299), {"chamfer": 0.02}),
        ("controls", "door", "holo", (0.612, 0.622), (0.862, 0.929), (-0.21, 0.213), {"chamfer": 0.003, "bias": 0.1}),
    ],
    "retro": [
        ("skids", "pallet", "burnt-orange-flat", (-0.1, 0.7), (0, 0.022), Zc),
        ("pallet", "pallet", "mustard-flat", (-0.1, 0.7), (0.022, 0.144), Zc),
        ("base-unit", "base", "teal-flat", (0.004, 0.532), (0.148, 0.269), (-0.293, 0.293)),
        ("cabinet", "body", "cream", (0, 0.545), (0.164, 0.964), Zc),
        ("laminate-worktop", "worktop", "mustard-flat", (0, 0.6), (0.964, 0.994), Zc),
        ("machine-plinth", "plinth", "brown-black", (0.525, 0.545), (0.154, 0.269), (-0.299, 0.299)),
        ("drop-door", "door", "cream", (0.545, 0.6), (0.269, 0.879), (-0.299, 0.299)),
        ("yellowed-fascia", "door", "mustard-flat", (0.548, 0.6), (0.879, 0.959), (-0.299, 0.299)),
    ],
}
DEC = {
    "goofy": (T("A fat cream dishwasher box with a yellow control band squats on a yellow pallet deck with two dark runners.", "Ein dicker heller Geschirrspülerkasten mit gelbem Blendenband hockt auf einem gelben Palettendeck mit zwei dunklen Kufen."), T("Box, door and deck keep their swollen 1:200 girth; the control band stays the one bright accent of the front.", "Kasten, Tür und Deck behalten ihren geschwollenen Umfang aus 1:200; das Blendenband bleibt der eine helle Akzent der Front."), T("Three planks as one deck; sides, back and tub as one cabinet.", "Drei Bretter als ein Deck; Seiten, Rückwand und Bottich als ein Korpus."), T("Baskets, spray arms, knob and hose.", "Körbe, Sprüharme, Knebel und Schlauch.")),
    "aquarell": (T("A pale paper-white dishwasher on an ochre pallet wash", "Ein blasser papierweißer Geschirrspüler auf einer ockerfarbenen Palettenlasur"), T("The grey door wash sits under the white fascia strip", "Die graue Türlasur sitzt unter dem weißen Blendenstreifen"), T("Pallet as one wash, panels as one cabinet wash", "Palette als eine Lasur, Bleche als eine Korpuslasur"), T("Racks, dial and spray arms sink into the paper", "Körbe, Wahlknopf und Sprüharme versinken im Papier")),
    "manga": (T("White drop-door box on a white pallet with toned skids.", "Weißer Klapptürkasten auf weißer Palette mit getönten Kufen."), T("The black base line and the toned control strip frame the white door.", "Die schwarze Bodenlinie und der getönte Bedienstreifen rahmen die weiße Tür."), T("Pallet blocks and boards as one white slab, panels as one cabinet.", "Palettenklötze und -bretter als eine weiße Platte, Bleche als ein Korpus."), T("Baskets, spray arms, pull and programme knob.", "Körbe, Sprüharme, Griff und Programmknopf.")),
    "futuristic": (T("Palletised dishwasher pod with tilting front", "Geschirrspüler-Kapsel auf Palette mit kippender Front"), T("Lifted front panel with one holo control strip", "Aufgehellte Frontplatte mit einem Holo-Bedienstreifen"), T("Chamfered hull blocks instead of panels", "Gefaste Rumpfblöcke statt Blechen"), T("Baskets and tray", "Körbe und Lade")),
    "retro": (T("Second-hand dishwasher on a half pallet.", "Gebrauchter Geschirrspüler auf Halbpalette."), T("Cream cabinet under a mustard worktop, the yellowed fascia over the drop door.", "Cremefarbener Korpus unter senffarbener Arbeitsplatte, die vergilbte Blende über der Klapptür."), T("1 deck slab on 1 skid band.", "1 Deckplatte auf 1 Kufenband."), T("Baskets, spray arms, selector and hose coils are omitted.", "Körbe, Sprüharme, Wahlschalter und Schlauchringe entfallen.")),
}
if __name__ == "__main__":
    styled = {s: L.styled_rep(A, SLUG, s, K, VALID, PARTS[s], dict(zip(("essence", "proportions", "simplified", "omitted"), DEC[s]))) for s in L.STYLES}
    real = None if "--styles-only" in sys.argv else REAL
    L.run(SLUG, K, real, styled, "--write" in sys.argv)
