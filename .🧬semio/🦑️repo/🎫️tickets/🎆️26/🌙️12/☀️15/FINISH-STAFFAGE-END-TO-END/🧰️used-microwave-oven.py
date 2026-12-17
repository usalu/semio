"""used-microwave-oven 1:200 and 1:500: the realistic drawings and the five styled drawings of each scale, every number authored here. Run: python3 <this> [--write]"""
import sys, importlib.util, os
spec = importlib.util.spec_from_file_location("lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b11_lib.py")); L = importlib.util.module_from_spec(spec); spec.loader.exec_module(L)
T = L.T2
SLUG = "used-microwave-oven"
V200 = {"minDenominator": 150, "maxDenominator": 350}; V500 = {"minDenominator": 350, "maxDenominator": 1000}

def S(z0, z1): return {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}
def sh(i, bone, z, tone, mat, reg, geo, solid=None, role="body", pen=None):
    o = {"id": i, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "material": mat}
    o.update({"regions": reg} if isinstance(reg, list) else {"region": reg}); o.update(geo)
    if solid: o["solid"] = solid
    if pen: o["penMm"] = pen
    return o
def R(x, y, w, h): return {"kind": "rect", "x": x, "y": y, "w": w, "h": h}
def P(pts): return {"kind": "poly", "points": pts, "closed": True}

# ---- realistic 1:200 (2.4 x 1.3 mm): shell with the cavity behind the door, door frame with its window, glass, fascia and the two knobs; the oven's front faces the side elevation ----
FRAME = {"kind": "path", "d": "M 0 0 L 0 -0.3185 L 0.245 -0.3185 L 0.245 0 Z M 0.0465 -0.045 L 0.0465 -0.265 L 0.1985 -0.265 L 0.1985 -0.045 Z"}
SHELL = P([[0, 0], [0.44, 0], [0.44, 0.258], [0, 0.258]]); FASCIA = P([[0, -0.06], [0.247, -0.06], [0.247, 0.06], [0, 0.06]])
def knobs(zp, zt):
    return [sh("knob-power", "knob-power", zp, 0.12, "abs-black", "panel", P(L.disc(0, 0, 0.016, 8)), S(-0.185, -0.17), role="detail"),
            sh("knob-timer", "knob-timer", zt, 0.85, "abs-aged", "panel", P(L.disc(0, 0, 0.019, 8)), S(-0.187, -0.17), role="detail")]
def front200(zs):
    return [sh("shell", "housing", zs[0], 0.86, "painted-steel", "casing", SHELL, S(-0.135, 0.165)),
            sh("glass", "door", zs[1], 0.3, "door-glass", "window", R(0.0465, -0.265, 0.152, 0.22), S(-0.16, -0.156), role="glazing"),
            sh("door-frame", "door", zs[2], 0.92, "abs-aged", "door", FRAME, S(-0.17, -0.135)),
            sh("fascia", "panel", zs[3], 0.9, "abs-aged", "panel", FASCIA, S(-0.17, -0.135))] + knobs(zs[4], zs[5])
REAL200 = {
    "status": "authored", "denominator": 200, "validRange": V200,
    "pens": {"body": 0.18, "detail": 0.13, "texture": None, "glazing": 0.13, "ground": 0.25}, "hatches": [],
    "geometry": {
        "elevation": [
            sh("pad", "pad", 1, 0.62, "corrugated-board", "pad", R(0, 0, 0.48, 0.008)),
            sh("shell", "housing", 2, 0.86, "painted-steel", "casing", R(0, 0, 0.44, 0.258), S(-0.135, 0.165)),
            sh("cavity-opening", "housing", 2.5, 0.72, "cavity-paint", ["cavity", "turntable"], R(0.006, 0.024, 0.323, 0.22)),
            sh("glass", "door", 3, 0.3, "door-glass", "window", R(0.0465, -0.265, 0.152, 0.22), S(-0.16, -0.156), role="glazing"),
            sh("door-frame", "door", 4, 0.92, "abs-aged", "door", FRAME, S(-0.17, -0.135)),
            sh("fascia", "panel", 3.5, 0.9, "abs-aged", "panel", R(0, -0.06, 0.247, 0.12), S(-0.17, -0.135)),
        ] + knobs(5, 5.1),
        "front": [sh("pad", "pad", 1, 0.62, "corrugated-board", "pad", R(-0.19, 0, 0.395, 0.008))] + front200([2, 3, 4, 5, 4.5, 4.6]),
        "plan": [sh("pad", "pad", 1, 0.62, "corrugated-board", "pad", R(-0.02, -0.19, 0.48, 0.395))] + front200([5, 2, 3, 4, 2.5, 2.6]),
    },
    "decisions": {
        "silhouette": T("Microwave sign 2.4 x 1.3 mm seen on its front: the shell, the door frame around its window, the fascia with two knob dots and the pad as a strip under it.", "Mikrowellenzeichen 2,4 x 1,3 mm von vorn gesehen: die Schale, der Türrahmen um sein Fenster, die Blende mit zwei Knopfpunkten und die Unterlage als Streifen darunter."),
        "retained": T("Overall 0.48 x 0.395 x 0.266 m, the door of 0.32 m with the window of 0.22 x 0.15 m, the fascia of 0.12 m and both knobs; the door stays on its hinge.", "Gesamtmaß 0,48 x 0,395 x 0,266 m, die Tür von 0,32 m mit dem Fenster von 0,22 x 0,15 m, die Blende von 0,12 m und beide Knöpfe; die Tür bleibt an ihrem Scharnier."),
        "merged": T("Base, sides, top, back and feet into one shell; cavity and turntable into the opening behind the door; the knobs as octagons.", "Boden, Seiten, Deckel, Rückwand und Füße zu einer Schale; Garraum und Drehteller zur Öffnung hinter der Tür; die Knöpfe als Achtecke."),
        "omitted": T("Plug, cord, button, hinge pins, vents and the turntable itself.", "Stecker, Kabel, Taste, Scharnierzapfen, Lüftungsschlitze und der Drehteller selbst."),
        "thinElements": T("The 8 mm pad (0.04 mm) prints by its 0.18 mm outline at 0.22 mm; the 35 mm door and fascia edges (0.18 mm) print at 0.36 mm; the 17 mm of a knob before the fascia (0.09 mm) at 0.22 mm.", "Die 8-mm-Unterlage (0,04 mm) druckt durch ihre 0,18-mm-Kontur mit 0,22 mm; die 35-mm-Kanten von Tür und Blende (0,18 mm) mit 0,36 mm; die 17 mm eines Knopfes vor der Blende (0,09 mm) mit 0,22 mm."),
        "hatching": T("No hatches.", "Keine Schraffuren."),
        "styles": T("Body pen 0.18 mm, detail and glazing 0.13 mm.", "Körperstift 0,18 mm, Detail und Verglasung 0,13 mm."),
        "overlays": T("Overlays colour the cavity opening with the area-weighted value of cavity and turntable (labelled merged); every other part keeps its own region.", "Überlagerungen färben die Garraumöffnung mit dem flächengewichteten Wert von Garraum und Drehteller (als verschmolzen bezeichnet); jedes andere Teil behält seine Region."),
    },
}

# ---- realistic 1:500 (1.0 x 0.5 mm): one block, the door leaf with the window as one dark field, the fascia; the pad as a 0.2 mm line ----
BLOCK = P([[0, 0], [0.44, 0], [0.44, 0.258], [0, 0.258]]); BR = ["casing", "cavity", "turntable"]
def parts500(zs, flat):
    g = (lambda r, p: r) if flat else (lambda r, p: p)
    return [sh("block", "housing", zs[0], 0.86, "painted-steel", BR, g(R(0, 0, 0.44, 0.258), BLOCK), S(-0.095, 0.165)),
            sh("window", "door", zs[1], 0.3, "door-glass", "window", R(0.0465, -0.265, 0.152, 0.22), S(-0.1675, -0.1025)),
            sh("door-leaf", "door", zs[2], 0.92, "abs-aged", "door", R(0, -0.3185, 0.245, 0.3185), S(-0.17, -0.095)),
            sh("fascia", "panel", zs[3], 0.9, "abs-aged", "panel", g(R(0, -0.06, 0.247, 0.12), FASCIA), S(-0.17, -0.095))]
REAL500 = {
    "status": "authored", "denominator": 500, "validRange": V500,
    "pens": {"body": 0.13, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.18}, "hatches": [],
    "geometry": {
        "elevation": [sh("pad", "pad", 1, 0.62, "corrugated-board", "pad", R(0, 0, 0.48, 0.008), pen=0.2)] + parts500([2, 4, 3, 3.5], True),
        "front": [sh("pad", "pad", 1, 0.62, "corrugated-board", "pad", R(-0.19, 0, 0.395, 0.008), pen=0.2)] + parts500([2, 3, 4, 5], False),
        "plan": [sh("pad", "pad", 1, 0.62, "corrugated-board", "pad", R(-0.02, -0.19, 0.48, 0.395), pen=0.2)] + parts500([5, 2, 3, 4], False),
    },
    "decisions": {
        "silhouette": T("Microwave sign 1.0 x 0.5 mm seen on its front: one block, the door leaf with the window as one dark field and the fascia beside it, the pad as a line under it.", "Mikrowellenzeichen 1,0 x 0,5 mm von vorn gesehen: ein Block, das Türblatt mit dem Fenster als einem dunklen Feld und die Blende daneben, die Unterlage als Linie darunter."),
        "retained": T("Overall 0.48 x 0.395 x 0.266 m, the window of 0.22 x 0.15 m (0.44 x 0.30 mm) that tells the oven from a box, the door on its hinge, the fascia.", "Gesamtmaß 0,48 x 0,395 x 0,266 m, das Fenster von 0,22 x 0,15 m (0,44 x 0,30 mm), das das Gerät von einer Kiste unterscheidet, die Tür an ihrem Scharnier, die Blende."),
        "merged": T("Feet, shell, back, cavity and turntable into one block; door frame and inner door into one 75 mm leaf; the glass into a block set in it.", "Füße, Schale, Rückwand, Garraum und Drehteller zu einem Block; Türrahmen und Innentür zu einem 75-mm-Blatt; das Glas zu einem darin sitzenden Block."),
        "omitted": T("Knobs, plug, cord, button, vents and every edge below 75 mm.", "Knöpfe, Stecker, Kabel, Taste, Lüftungsschlitze und jede Kante unter 75 mm."),
        "thinElements": T("The 8 mm pad (0.016 mm) is drawn with its own 0.2 mm pen and prints as a 0.2 mm line; the 75 mm door and fascia edges (0.15 mm) print at 0.28 mm.", "Die 8-mm-Unterlage (0,016 mm) wird mit eigenem 0,2-mm-Stift gezeichnet und druckt als 0,2-mm-Linie; die 75-mm-Kanten von Tür und Blende (0,15 mm) drucken mit 0,28 mm."),
        "hatching": T("No hatches.", "Keine Schraffuren."),
        "styles": T("Body pen 0.13 mm, the pad 0.2 mm.", "Körperstift 0,13 mm, die Unterlage 0,2 mm."),
        "overlays": T("Overlays colour the block with the area-weighted value of its merged regions (labelled merged); door, window, fascia and pad keep their own.", "Überlagerungen färben den Block mit dem flächengewichteten Wert seiner verschmolzenen Regionen (als verschmolzen bezeichnet); Tür, Fenster, Blende und Unterlage behalten ihren eigenen."),
    },
}

Xp = (-0.02, 0.46); Yp = (0, 0.008); Zp = (-0.19, 0.205); RZ = {"axis": "z", "exponent": 2}
P200 = {
    "goofy": [
        ("pad", "pad", "shade", Xp, Yp, (-0.19, 0.19)),
        ("bottom", "base", "shade", (0.005, 0.433), (0.01, 0.036), (-0.163, 0.181)),
        ("body", "housing", "cream", (0, 0.439), (0.022, 0.266), (-0.165, 0.183)),
        ("door", "door", "shade", (0.004, 0.322), (0.041, 0.247), (-0.166, -0.142)),
        ("window", "door", "sky", (0.037, 0.289), (0.076, 0.224), (-0.17, -0.164)),
        ("panel", "panel", "cream", (0.328, 0.43), (0.037, 0.253), (-0.166, -0.135)),
        ("dial-power", "knob-power", "ink", (0.356, 0.404), (0.177, 0.225), (-0.186, -0.158), RZ),
        ("dial-timer", "knob-timer", "sunflower", (0.356, 0.404), (0.103, 0.151), (-0.186, -0.158), RZ),
        ("cord", "cord", "ink", (0.104, 0.264), (0.007, 0.023), (0.175, 0.205), {"axis": "x", "exponent": 2}),
    ],
    "aquarell": [
        ("card", "pad", "yellow-ochre-pale", Xp, Yp, Zp),
        ("feet", "housing", "neutral-tint", (0.019, 0.423), (0.008, 0.019), (-0.115, 0.144)),
        ("case", "housing", "paper", (0, 0.44), (0.018, 0.266), (-0.135, 0.165)),
        ("door-frame", "door", "yellow-ochre-pale", (0, 0.319), (0.019, 0.265), (-0.168, -0.132)),
        ("screen", "door", "shadow-blue", (0.027, 0.29), (0.052, 0.232), (-0.171, -0.168)),
        ("fascia", "panel", "yellow-ochre-pale", (0.32, 0.44), (0.019, 0.266), (-0.171, -0.135)),
        ("knob-power", "knob-power", "neutral-tint", (0.364, 0.396), (0.187, 0.219), (-0.187, -0.167), RZ),
        ("knob-timer", "knob-timer", "neutral-tint", (0.361, 0.399), (0.109, 0.147), (-0.187, -0.167), RZ),
    ],
    "manga": [
        ("carton", "pad", "tone-light", Xp, Yp, Zp),
        ("floor", "base", "tone-dark", (0, 0.44), (0.013, 0.035), (-0.146, 0.18)),
        ("case", "housing", "white", (0, 0.44), (0.019, 0.266), (-0.152, 0.179)),
        ("fascia", "panel", "white", (0.328, 0.439), (0.02, 0.251), (-0.165, -0.139)),
        ("leaf", "door", "white", (0, 0.326), (0.023, 0.25), (-0.166, -0.138)),
        ("window", "door", "tone-dark", (0.024, 0.301), (0.059, 0.222), (-0.168, -0.163)),
        ("release", "panel", "tone-light", (0.349, 0.414), (0.047, 0.075), (-0.173, -0.161)),
        ("knob-power", "knob-power", "black", (0.358, 0.404), (0.18, 0.226), (-0.174, -0.162), RZ),
        ("knob-timer", "knob-timer", "white", (0.358, 0.404), (0.105, 0.151), (-0.174, -0.162), RZ),
    ],
    "futuristic": [
        ("pad", "pad", "hull-deep", Xp, Yp, Zp, {"chamfer": 0.002}),
        ("casing", "housing", "hull", (0, 0.44), (0.008, 0.266), (-0.135, 0.165), {"chamfer": 0.02}),
        ("door", "door", "hull-deep", (0, 0.319), (0.019, 0.265), (-0.17, -0.135), {"chamfer": 0.012}),
        ("glazing", "door", "visor", (0.027, 0.287), (0.053, 0.229), (-0.171, -0.158), {"chamfer": 0.01}),
        ("fascia", "panel", "hull-lift", (0.32, 0.44), (0.019, 0.266), (-0.17, -0.135), {"chamfer": 0.01}),
        ("power", "knob-power", "cyan", (0.364, 0.396), (0.187, 0.219), (-0.185, -0.17), RZ),
        ("timer", "knob-timer", "hull-deep", (0.361, 0.399), (0.109, 0.147), (-0.187, -0.17), RZ),
    ],
    "retro": [
        ("cardboard-pad", "pad", "mustard-flat", Xp, Yp, Zp),
        ("feet", "base", "brown-black", (0.022, 0.417), (0.008, 0.022), (-0.122, 0.151)),
        ("case", "housing", "cream", (0, 0.44), (0.019, 0.266), (-0.135, 0.165)),
        ("door-frame", "door", "teal-flat", (0, 0.319), (0.019, 0.265), (-0.17, -0.135)),
        ("viewing-window", "door", "brown-black", (0.045, 0.265), (0.066, 0.218), (-0.171, -0.169)),
        ("control-strip", "panel", "mustard-flat", (0.32, 0.44), (0.019, 0.266), (-0.17, -0.135)),
        ("door-release", "panel", "burnt-orange-flat", (0.35, 0.41), (0.048, 0.07), (-0.178, -0.17)),
        ("dial-power", "knob-power", "cream", (0.364, 0.396), (0.187, 0.219), (-0.187, -0.169), RZ),
        ("dial-timer", "knob-timer", "cream", (0.361, 0.399), (0.109, 0.147), (-0.187, -0.169), RZ),
    ],
}
P500 = {
    "goofy": [
        ("pad", "pad", "shade", Xp, Yp, (-0.19, 0.19)),
        ("body", "housing", "cream", (0, 0.439), (0.01, 0.266), (-0.165, 0.183)),
        ("door", "door", "shade", (0.004, 0.322), (0.041, 0.247), (-0.166, -0.142)),
        ("window", "door", "sky", (0.037, 0.289), (0.076, 0.224), (-0.17, -0.164)),
        ("dial-power", "knob-power", "ink", (0.356, 0.404), (0.177, 0.225), (-0.186, -0.158), RZ),
        ("dial-timer", "knob-timer", "sunflower", (0.356, 0.404), (0.103, 0.151), (-0.186, -0.158), RZ),
        ("cord", "cord", "ink", (0.104, 0.264), (0.007, 0.023), (0.175, 0.205), {"axis": "x", "exponent": 2}),
    ],
    "aquarell": [
        ("card", "pad", "yellow-ochre-pale", Xp, Yp, Zp),
        ("case", "housing", "paper", (0, 0.44), (0.008, 0.266), (-0.135, 0.165)),
        ("door-frame", "door", "yellow-ochre-pale", (0, 0.319), (0.019, 0.265), (-0.168, -0.132)),
        ("screen", "door", "shadow-blue", (0.027, 0.29), (0.052, 0.232), (-0.171, -0.168)),
        ("fascia", "panel", "yellow-ochre-pale", (0.32, 0.44), (0.019, 0.266), (-0.171, -0.135)),
        ("knobs", "panel", "neutral-tint", (0.361, 0.399), (0.109, 0.219), (-0.187, -0.167), {"axis": "z", "exponent": 3}),
    ],
    "manga": [
        ("carton", "pad", "tone-light", Xp, Yp, Zp),
        ("case", "housing", "white", (0, 0.44), (0.013, 0.266), (-0.152, 0.179)),
        ("fascia", "panel", "white", (0.328, 0.439), (0.02, 0.251), (-0.165, -0.139)),
        ("leaf", "door", "white", (0, 0.326), (0.023, 0.25), (-0.166, -0.138)),
        ("window", "door", "tone-dark", (0.024, 0.301), (0.059, 0.222), (-0.168, -0.163)),
        ("knob-power", "knob-power", "black", (0.358, 0.404), (0.18, 0.226), (-0.174, -0.162), RZ),
    ],
    "futuristic": [
        ("pad", "pad", "hull-deep", Xp, Yp, Zp, {"chamfer": 0.002}),
        ("casing", "housing", "hull", (0, 0.44), (0.008, 0.266), (-0.135, 0.165), {"chamfer": 0.03}),
        ("door", "door", "hull-deep", (0, 0.319), (0.019, 0.265), (-0.17, -0.135), {"chamfer": 0.02}),
        ("glazing", "door", "visor", (0.027, 0.287), (0.053, 0.229), (-0.171, -0.158), {"chamfer": 0.015}),
        ("fascia", "panel", "hull-lift", (0.32, 0.44), (0.019, 0.266), (-0.17, -0.135), {"chamfer": 0.015}),
        ("power", "knob-power", "cyan", (0.364, 0.396), (0.187, 0.219), (-0.185, -0.17), RZ),
    ],
    "retro": [
        ("cardboard-pad", "pad", "mustard-flat", Xp, Yp, Zp),
        ("case", "housing", "cream", (0, 0.44), (0.008, 0.266), (-0.135, 0.165)),
        ("door-frame", "door", "teal-flat", (0, 0.319), (0.019, 0.265), (-0.17, -0.135)),
        ("viewing-window", "door", "brown-black", (0.045, 0.265), (0.066, 0.218), (-0.171, -0.169)),
        ("control-strip", "panel", "mustard-flat", (0.32, 0.44), (0.019, 0.266), (-0.17, -0.135)),
        ("dials", "panel", "cream", (0.361, 0.399), (0.109, 0.219), (-0.187, -0.169), {"axis": "z", "exponent": 3}),
    ],
}
def dec(k):
    few = k == "500"
    return {
        "goofy": (T("A cream microwave box with a dark door and a blue window sits on a dark card pad.", "Ein heller Mikrowellenkasten mit dunkler Tür und blauem Fenster sitzt auf einer dunklen Pappunterlage."), T("The black and the yellow dial stay two fat dots beside the door.", "Der schwarze und der gelbe Knopf bleiben zwei dicke Punkte neben der Tür."), T("Sides, top and back as one body.", "Seiten, Deckel und Rückwand als ein Körper.") if not few else T("Sides, top, bottom and panel as one body.", "Seiten, Deckel, Boden und Blende als ein Körper."), T("Turntable and vents.", "Drehteller und Lüftungsschlitze.") if not few else T("Turntable, vents and the bottom band.", "Drehteller, Lüftungsschlitze und das Bodenband.")),
        "aquarell": (T("A paper-white microwave with an ochre front on a card wash", "Eine papierweiße Mikrowelle mit ockerfarbener Front auf einer Pappenlasur"), T("The blue screen fills the door beside the narrow fascia", "Der blaue Schirm füllt die Tür neben der schmalen Blende"), T("Panels as one case wash", "Bleche als eine Gehäuselasur") if not few else T("Panels and feet as one case wash, two knobs as one stroke", "Bleche und Füße als eine Gehäuselasur, zwei Knöpfe als ein Strich"), T("Turntable, release and leads sink into the paper", "Drehteller, Türöffner und Kabel versinken im Papier")),
        "manga": (T("White microwave with a dark window on a toned carton.", "Weiße Mikrowelle mit dunklem Fenster auf getöntem Karton."), T("A black power knob over a white timer knob on the fascia.", "Ein schwarzer Leistungsknopf über einem weißen Zeitknopf auf der Blende.") if not few else T("One black knob marks the fascia.", "Ein schwarzer Knopf kennzeichnet die Blende."), T("Sides, roof and back as one case.", "Seiten, Dach und Rückwand als ein Gehäuse."), T("Turntable and cord bundle.", "Drehteller und Kabelbündel.") if not few else T("Turntable, floor line, release, timer knob and cord bundle.", "Drehteller, Bodenlinie, Türöffner, Zeitknopf und Kabelbündel.")),
        "futuristic": (T("Microwave pod with a visor door", "Mikrowellen-Kapsel mit Visiertür"), T("Lifted fascia with a cyan power knob", "Aufgehellte Blende mit cyanfarbenem Leistungsknopf"), T("Chamfered casing block", "Gefaster Gehäuseblock"), T("Dish", "Teller") if not few else T("Dish and timer knob", "Teller und Zeitknopf")),
        "retro": (T("Second-hand microwave oven on a cardboard pad.", "Gebrauchte Mikrowelle auf Pappunterlage."), T("Teal door frame with a dark viewing window beside a mustard control strip.", "Petrolfarbener Türrahmen mit dunklem Sichtfenster neben einem senffarbenen Bedienstreifen."), T("1 cream case from 4 panels.", "1 cremefarbenes Gehäuse aus 4 Blechen.") if not few else T("1 cream case, 2 dials as 1 bar.", "1 cremefarbenes Gehäuse, 2 Knöpfe als 1 Balken."), T("Carousel, vents, cord and plug are omitted.", "Drehteller, Lüftungsschlitze, Kabel und Stecker entfallen.")),
    }
if __name__ == "__main__":
    ks = [a.split("=")[1] for a in sys.argv if a.startswith("--scale=")] or ["200", "500"]
    if "200" in ks: L.main(SLUG, "200", V200, REAL200, P200, dec("200"), sys.argv)
    if "500" in ks: L.main(SLUG, "500", V500, REAL500, P500, dec("500"), sys.argv)
