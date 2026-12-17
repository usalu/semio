"""🔁️ MVHR unit at 1:500, realistic: the casing square with its dark service window and the spigot row as one band on top, 1.2 mm by 1.33 mm; four spigot discs in plan. Every number typed by hand for this asset."""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
b = import_module("🧰️b09_edit")

CASE = {"id": "casing", "bone": "casing", "role": "body", "filled": True, "tone": 0.82, "region": "casing", "material": "painted-steel"}
DUCT = {"bone": "spigots", "role": "body", "filled": True, "tone": 0.62, "region": "ducts", "material": "galvanised-steel"}
spigot = lambda n, cx, cy: {"id": f"spigot-{n}", **DUCT, "z": 3.1 + n / 100, "kind": "ellipse", "cx": cx, "cy": cy, "rx": 0.045, "ry": 0.045}
geometry = {
    # casing and spigots stand upright: x of a side-elevation shape runs up, y across the face
    "elevation": [
        {**CASE, "z": 3, "kind": "rect", "x": 0.0, "y": -0.3, "w": 0.6, "h": 0.6},
        {"id": "spigots", **DUCT, "z": 3.1, "kind": "rect", "x": 0.0, "y": -0.27, "w": 0.062, "h": 0.54},
        {"id": "window", "bone": "casing", "role": "body", "filled": True, "tone": 0.16, "regions": ["window", "impeller"], "material": "polycarbonate", "z": 3.4, "kind": "ellipse", "cx": 0.3, "cy": 0.0, "rx": 0.127, "ry": 0.127},
    ],
    "front": [
        # the inspection window stands 3 mm proud of the service face, at mid height
        {**CASE, "z": 3, "kind": "poly", "points": [[-0.148, 0.0], [0.15, 0.0], [0.15, 0.6], [-0.148, 0.6], [-0.148, 0.427], [-0.151, 0.427], [-0.151, 0.173], [-0.148, 0.173]], "closed": True},
        {"id": "spigots", **DUCT, "z": 3.1, "kind": "rect", "x": -0.115, "y": 0.6, "w": 0.23, "h": 0.062},
    ],
    "plan": [
        {**CASE, "z": 3, "kind": "poly", "points": [[-0.3, -0.148], [-0.127, -0.148], [-0.127, -0.151], [0.127, -0.151], [0.127, -0.148], [0.3, -0.148], [0.3, 0.15], [-0.3, 0.15]], "closed": True},
        spigot(1, -0.225, 0.07), spigot(2, -0.075, -0.07), spigot(3, 0.075, 0.07), spigot(4, 0.225, -0.07),
    ],
}
texts = b.decisions(
    silhouette=("Face-on a square of 1.2 mm with the dark service window of 0.5 mm in its middle and the spigot row as one band of 0.12 mm on top. Front: the casing 0.6 mm deep under the band. Plan: the casing of 1.2 mm by 0.6 mm with the four spigots as discs of 0.18 mm, two front and two back.", "Von vorn ein Quadrat von 1,2 mm mit dem dunklen Wartungsfenster von 0,5 mm in der Mitte und der Stutzenreihe als ein Band von 0,12 mm obenauf. Vorderansicht: das Gehäuse 0,6 mm tief unter dem Band. Draufsicht: das Gehäuse von 1,2 mm mal 0,6 mm mit den vier Stutzen als Scheiben von 0,18 mm, zwei vorn und zwei hinten."),
    retained=("Casing 0.6 m by 0.6 m by 0.298 m, the 254 mm window, the four 90 mm spigots at their places in plan and their height of 62 mm.", "Gehäuse 0,6 m mal 0,6 m mal 0,298 m, das 254-mm-Fenster, die vier 90-mm-Stutzen an ihren Plätzen in der Draufsicht und ihre Höhe von 62 mm."),
    merged=("The four spigots are one band in both elevations, because the 60 mm gaps between them (0.12 mm) do not print; window and impeller are one dark disc.", "Die vier Stutzen sind in beiden Ansichten ein Band, weil die 60-mm-Lücken dazwischen (0,12 mm) nicht drucken; Fenster und Laufrad sind eine dunkle Scheibe."),
    omitted=("Impeller shroud, casing corners and seams, door latches, condensate drain and the control panel.", "Laufradkranz, Gehäuseecken und Fugen, Türverschlüsse, Kondensatablauf und das Bedienfeld."),
    thinElements=("The spigot band is 62 mm tall (0.12 mm), the thinnest filled part.", "Das Stutzenband ist 62 mm hoch (0,12 mm), die dünnste gefüllte Form."),
    hatching=("None.", "Keine."),
    styles=("Body pen 0.13 mm; casing light, spigots mid grey, window dark.", "Körperstift 0,13 mm; Gehäuse hell, Stutzen mittelgrau, Fenster dunkel."),
    overlays=("The window carries window and impeller (labelled merged); casing and ducts keep their regions.", "Das Fenster trägt Fenster und Laufrad (als zusammengefasst gekennzeichnet); Gehäuse und Kanäle behalten ihre Regionen."),
)
b.put_realistic("🔌️appliances", "mvhr-unit", 500, b.authored_500(geometry, texts))
