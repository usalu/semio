"""⚡️ Electricity meter at 1:500, realistic: the light case with its dark window over the terminal cover, 0.26 mm by 0.4 mm. Every number typed by hand for this asset."""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
b = import_module("🧰️b09_edit")

ABS = {"bone": "body", "role": "body", "filled": True, "material": "abs-plastic"}
geometry = {
    # the bone stands upright: x of a side-elevation shape runs up the meter, y across its face
    "elevation": [
        {"id": "casing", **ABS, "z": 3, "tone": 0.88, "region": "casing", "kind": "rect", "x": 0.012, "y": -0.066, "w": 0.14, "h": 0.132},
        {"id": "terminals", **ABS, "z": 3.1, "tone": 0.55, "region": "casing", "kind": "rect", "x": -0.048, "y": -0.066, "w": 0.06, "h": 0.132},
        {"id": "window", "bone": "body", "role": "body", "filled": True, "material": "polycarbonate", "z": 3.2, "tone": 0.25, "regions": ["window", "plate", "disc"], "kind": "rect", "x": 0.036, "y": -0.044, "w": 0.092, "h": 0.088},
    ],
    "front": [
        {"id": "casing", **ABS, "z": 3, "tone": 0.88, "regions": ["casing", "window", "plate", "disc"], "kind": "rect", "x": -0.059, "y": -0.046, "w": 0.092, "h": 0.14},
        # the 26 mm wall plate behind cover and terminal block, over the full height
        {"id": "wall-plate", **ABS, "z": 3.1, "tone": 0.7, "region": "casing", "penMm": 0.2, "kind": "rect", "x": 0.033, "y": -0.102, "w": 0.026, "h": 0.196},
        {"id": "terminals", **ABS, "z": 3.2, "tone": 0.55, "region": "casing", "kind": "rect", "x": -0.012, "y": -0.106, "w": 0.045, "h": 0.06},
    ],
    "plan": [
        {"id": "casing", **ABS, "z": 3, "tone": 0.88, "regions": ["casing", "window", "plate", "disc"], "kind": "rect", "x": -0.066, "y": -0.059, "w": 0.132, "h": 0.092},
        {"id": "wall-plate", **ABS, "z": 3.1, "tone": 0.7, "region": "casing", "penMm": 0.2, "kind": "rect", "x": -0.066, "y": 0.033, "w": 0.132, "h": 0.026},
    ],
}
texts = b.decisions(
    silhouette=("Face-on a block 0.26 mm wide and 0.4 mm tall of three tones: the light case, its dark window and the grey terminal cover below. Front: the case with the wall plate running down behind the terminal cover. Plan: one block of 0.26 mm by 0.24 mm.", "Von vorn ein Block von 0,26 mm Breite und 0,4 mm Höhe in drei Tönen: das helle Gehäuse, sein dunkles Fenster und darunter der graue Klemmendeckel. Vorderansicht: das Gehäuse mit der Wandplatte, die hinter dem Klemmendeckel nach unten läuft. Draufsicht: ein Block von 0,26 mm mal 0,24 mm."),
    retained=("The outline of 0.132 m by 0.2 m by 0.118 m, the window of 92 mm by 88 mm and the 60 mm terminal cover.", "Der Umriss von 0,132 m mal 0,2 m mal 0,118 m, das Fenster von 92 mm mal 88 mm und der 60 mm hohe Klemmendeckel."),
    merged=("Window rim, name plate and rotor disc are one dark window; cover and works are one case block in front and plan.", "Fensterrand, Leistungsschild und Läuferscheibe sind ein dunkles Fenster; Haube und Werk sind in Vorderansicht und Draufsicht ein Gehäuseblock."),
    omitted=("Register rollers, rotor disc edge, seals, screws and the lettering.", "Zählwerksrollen, Kante der Läuferscheibe, Plomben, Schrauben und die Beschriftung."),
    thinElements=("The wall plate is 26 mm deep (0.05 mm) and drawn as its own strip behind the case, carried by a 0.2 mm line; the terminal cover is 45 mm deep (0.09 mm) in the front view.", "Die Wandplatte ist 26 mm tief (0,05 mm) und als eigener Streifen hinter dem Gehäuse gezeichnet, getragen von einer 0,2-mm-Linie; der Klemmendeckel ist in der Vorderansicht 45 mm tief (0,09 mm)."),
    hatching=("None.", "Keine."),
    styles=("Body pen 0.13 mm, the wall plate 0.2 mm; case light, wall plate a tone darker, window dark, terminal cover mid grey.", "Körperstift 0,13 mm, Wandplatte 0,2 mm; Gehäuse hell, Wandplatte einen Ton dunkler, Fenster dunkel, Klemmendeckel mittelgrau."),
    overlays=("The window carries window, plate and disc (labelled merged); in front and plan the case carries all four regions.", "Das Fenster trägt Fenster, Schild und Scheibe (als zusammengefasst gekennzeichnet); in Vorderansicht und Draufsicht trägt das Gehäuse alle vier Regionen."),
)
b.put_realistic("🔌️appliances", "electricity-meter", 500, b.authored_500(geometry, texts))
