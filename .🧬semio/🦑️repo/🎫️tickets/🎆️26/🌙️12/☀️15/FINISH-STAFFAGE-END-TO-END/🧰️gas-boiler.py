"""🔥 Wall-hung gas boiler at 1:500, realistic: the casing with flue collar and pipe skirt in one outline and the dark control band, 0.88 mm by 1.64 mm. Every number typed by hand for this asset."""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
b = import_module("🧰️b09_edit")

CASE = {"bone": "casing", "role": "body", "filled": True, "tone": 0.88, "material": "painted-steel", "regions": ["casing", "sight-glass", "burner"]}
PANEL = {"id": "panel", "bone": "casing", "role": "body", "filled": True, "tone": 0.35, "region": "controls", "material": "polycarbonate"}
COLLAR = {"id": "collar", "bone": "collar", "role": "body", "filled": True, "tone": 0.6, "region": "flue-collar", "material": "flue-pipe"}
STUBS = {"id": "stubs", "bone": "connections", "role": "body", "filled": True, "tone": 0.5, "region": "connections", "material": "brass"}
geometry = {
    "elevation": [
        {"id": "casing", **CASE, "z": 3, "kind": "rect", "x": -0.22, "y": 0.05, "w": 0.44, "h": 0.72},
        {**PANEL, "z": 3.1, "kind": "rect", "x": -0.2, "y": 0.065, "w": 0.4, "h": 0.145},
        # flue collar in the frame of its bone (770 mm up) and the row of pipe stubs below the casing
        {**COLLAR, "z": 3.2, "kind": "rect", "x": -0.0625, "y": 0.0, "w": 0.125, "h": 0.05},
        {**STUBS, "z": 3.05, "kind": "rect", "x": -0.17, "y": 0.0, "w": 0.34, "h": 0.052},
    ],
    "front": [
        {"id": "casing", **CASE, "z": 3, "kind": "rect", "x": -0.15, "y": 0.05, "w": 0.325, "h": 0.72},
        # the control panel stands 16 mm proud of the casing front
        {**PANEL, "z": 3.1, "penMm": 0.2, "kind": "rect", "x": -0.165, "y": 0.065, "w": 0.016, "h": 0.145},
        {**COLLAR, "z": 3.2, "kind": "rect", "x": -0.0225, "y": 0.77, "w": 0.125, "h": 0.05},
        {**STUBS, "z": 3.05, "penMm": 0.2, "kind": "rect", "x": 0.05, "y": 0.0, "w": 0.04, "h": 0.052},
    ],
    "plan": [
        {"id": "casing", **CASE, "z": 3, "kind": "rect", "x": -0.22, "y": -0.15, "w": 0.44, "h": 0.325},
        {**PANEL, "z": 3.1, "penMm": 0.2, "kind": "rect", "x": -0.2, "y": -0.165, "w": 0.4, "h": 0.016},
        {**COLLAR, "z": 3.5, "kind": "ellipse", "cx": 0, "cy": 0.04, "rx": 0.0625, "ry": 0.0625},
    ],
}
texts = b.decisions(
    silhouette=("A casing 0.88 mm wide and 1.44 mm tall with the flue collar on top and the row of pipe stubs below, 1.64 mm in all, and the dark control band across its foot. Front: the casing 0.65 mm deep with collar and stubs and the band as a thin strip on the face. Plan: the casing, the band strip at the face and the flue collar as a disc.", "Ein Gehäuse von 0,88 mm Breite und 1,44 mm Höhe mit dem Abgasstutzen oben und der Reihe der Rohrstutzen unten, zusammen 1,64 mm, quer über den Fuß das dunkle Bedienband. Vorderansicht: das Gehäuse 0,65 mm tief mit Stutzen und Rohrreihe und dem Band als dünnem Streifen an der Front. Draufsicht: das Gehäuse, der Bandstreifen an der Front und der Abgasstutzen als Scheibe."),
    retained=("Casing 0.44 m by 0.72 m by 0.325 m, the 125 mm flue collar, the 0.34 m row of connections and the 145 mm control band.", "Gehäuse 0,44 m mal 0,72 m mal 0,325 m, der 125-mm-Abgasstutzen, die 0,34 m breite Anschlussreihe und das 145 mm hohe Bedienband."),
    merged=("The five pipe stubs are one row; sight glass and burner lie in the casing.", "Die fünf Rohrstutzen sind eine Reihe; Schauglas und Brenner liegen im Gehäuse."),
    omitted=("Knobs, display, pressure gauge, sight glass, flame, the single pipes and the rounded corners.", "Knöpfe, Anzeige, Manometer, Schauglas, Flamme, die einzelnen Rohre und die runden Ecken."),
    thinElements=("The flue collar is 50 mm tall (0.1 mm) and the pipe row 52 mm tall and 40 mm deep (0.08 mm); the control band stands 16 mm proud (0.03 mm) and is carried by a 0.2 mm line in front view and plan.", "Der Abgasstutzen ist 50 mm hoch (0,1 mm), die Rohrreihe 52 mm hoch und 40 mm tief (0,08 mm); das Bedienband steht 16 mm vor (0,03 mm) und wird in Vorderansicht und Draufsicht von einer 0,2-mm-Linie getragen."),
    hatching=("None.", "Keine."),
    styles=("Body pen 0.13 mm, the band and the pipe row seen edge-on 0.2 mm; casing light, control band dark, collar and pipes mid grey.", "Körperstift 0,13 mm, Band und Rohrreihe von der Kante gesehen 0,2 mm; Gehäuse hell, Bedienband dunkel, Stutzen und Rohre mittelgrau."),
    overlays=("The casing carries casing, sight glass and burner (labelled merged); band, collar and pipe row keep their regions.", "Das Gehäuse trägt Gehäuse, Schauglas und Brenner (als zusammengefasst gekennzeichnet); Band, Stutzen und Rohrreihe behalten ihre Regionen."),
)
b.put_realistic("🔌️appliances", "gas-boiler", 500, b.authored_500(geometry, texts))
