"""🍳 Single-burner gas hob at 1:500, realistic: the enamel tray and the pan support standing on its burner, 0.6 mm by 0.23 mm; in plan the tray with the burner disc. Every number typed by hand for this asset."""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
b = import_module("🧰️b09_edit")

TRAY = {"id": "housing", "bone": "hob", "role": "body", "filled": True, "tone": 0.3, "region": "housing", "material": "steel-enamel"}
IRON = {"id": "trivet-block", "bone": "burner", "role": "body", "filled": True, "tone": 0.45, "regions": ["trivet", "burner", "flame"], "material": "cast-iron"}
PLATE = {"id": "plate", "bone": "hob", "role": "body", "filled": True, "tone": 0.2, "region": "plate", "material": "steel-enamel", "penMm": 0.2}
BRASS = {"id": "burner", "bone": "burner", "role": "body", "filled": True, "tone": 0.5, "regions": ["burner", "flame"], "material": "brass", "penMm": 0.2}
BAR = {"id": "trivet", "bone": "trivet", "role": "body", "filled": True, "tone": 0.45, "region": "trivet", "material": "cast-iron", "penMm": 0.2}
KNOB = {"id": "knob", "bone": "knob", "role": "body", "filled": True, "tone": 0.15, "region": "knob", "material": "bakelite", "penMm": 0.2}
geometry = {
    "elevation": [
        {**TRAY, "z": 3.6, "kind": "rect", "x": -0.15, "y": 0.0, "w": 0.3, "h": 0.046},
        # the 20 mm enamel top on the housing
        {**PLATE, "z": 3.7, "kind": "rect", "x": -0.15, "y": 0.046, "w": 0.3, "h": 0.02},
        # burner mound (cap 124 mm, crown 60 mm) and the 20 mm bar of the pan support above it, each in the frame of its bone (66 mm above the worktop)
        {**BRASS, "z": 3.8, "kind": "poly", "points": [[-0.062, 0.0], [0.062, 0.0], [0.062, 0.012], [0.03, 0.035], [-0.03, 0.035], [-0.062, 0.012]], "closed": True},
        {**BAR, "z": 3.9, "kind": "rect", "x": -0.135, "y": 0.028, "w": 0.27, "h": 0.02},
        # the knob on the right end, seen face-on: a 40 mm disc on its own axis
        {**KNOB, "z": 4, "kind": "ellipse", "cx": 0.0, "cy": 0.0, "rx": 0.02, "ry": 0.02},
    ],
    "front": [
        {**TRAY, "z": 3.6, "kind": "rect", "x": -0.236, "y": 0.0, "w": 0.496, "h": 0.046},
        {**PLATE, "z": 3.7, "kind": "rect", "x": -0.236, "y": 0.046, "w": 0.496, "h": 0.02},
        # the control knob stands 30 mm off the right end
        {**KNOB, "z": 3.5, "kind": "rect", "x": -0.26, "y": 0.011, "w": 0.03, "h": 0.04},
        {**BRASS, "z": 3.8, "kind": "poly", "points": [[-0.032, 0.066], [0.092, 0.066], [0.092, 0.078], [0.06, 0.101], [0.0, 0.101], [-0.032, 0.078]], "closed": True},
        {**BAR, "z": 3.9, "kind": "rect", "x": -0.105, "y": 0.094, "w": 0.27, "h": 0.02},
    ],
    "plan": [
        {"id": "plate", "bone": "hob", "role": "body", "filled": True, "tone": 0.2, "regions": ["plate", "housing", "trivet"], "material": "steel-enamel", "z": 1, "kind": "rect", "x": -0.15, "y": -0.236, "w": 0.3, "h": 0.496},
        {**KNOB, "z": 0.9, "kind": "rect", "x": 0.085, "y": -0.26, "w": 0.04, "h": 0.03},
        {**BRASS, "z": 2, "kind": "ellipse", "cx": 0.0, "cy": 0.03, "rx": 0.062, "ry": 0.062},
    ],
}
texts = b.decisions(
    silhouette=("A housing 0.6 mm long under its dark 20 mm top, 0.13 mm tall, with the burner mound and the bar of the pan support above it, 0.23 mm in all. Front: housing and top 1 mm wide with the knob at the right end, the burner and the bar. Plan: the top of 0.6 mm by 1 mm with the knob and the burner as a disc, the hob sign of a plan.", "Ein Gehäuse von 0,6 mm Länge unter seiner dunklen 20-mm-Platte, 0,13 mm hoch, darüber der Brennerhügel und der Balken des Topfträgers, zusammen 0,23 mm. Vorderansicht: Gehäuse und Platte 1 mm breit mit dem Knopf am rechten Ende, dem Brenner und dem Balken. Draufsicht: die Platte von 0,6 mm mal 1 mm mit dem Knopf und dem Brenner als Scheibe, dem Kochfeldzeichen eines Grundrisses."),
    retained=("Tray 0.3 m by 0.496 m by 0.066 m, the 0.27 m pan support 48 mm above it, the 124 mm burner and the knob at the face.", "Wanne 0,3 m mal 0,496 m mal 0,066 m, der 0,27 m breite Topfträger 48 mm darüber, der 124-mm-Brenner und der Knopf an der Front."),
    merged=("The four rails of the pan support are one bar; burner cap and crown are one mound that also stands for the flame.", "Die vier Stege des Topfträgers sind ein Balken; Brennerdeckel und Krone sind ein Hügel, der auch für die Flamme steht."),
    omitted=("The four posts of the pan support and its rails in plan, burner ports, the flame, feet and the rounded corners.", "Die vier Pfosten des Topfträgers und seine Stege in der Draufsicht, Düsen, die Flamme, Füße und die runden Ecken."),
    thinElements=("Top plate and support bar are 20 mm tall (0.04 mm), the burner 35 mm (0.07 mm), the knob 30 mm deep (0.06 mm); each is carried by a 0.2 mm line. The bar stands 28 mm above the plate on posts that are not drawn.", "Platte und Trägerbalken sind 20 mm hoch (0,04 mm), der Brenner 35 mm (0,07 mm), der Knopf 30 mm tief (0,06 mm); jede Form wird von einer 0,2-mm-Linie getragen. Der Balken steht 28 mm über der Platte auf Pfosten, die nicht gezeichnet sind."),
    hatching=("None.", "Keine."),
    styles=("Body pen 0.13 mm, plate, burner, bar and knob 0.2 mm; housing dark grey, top darker, cast iron mid grey, burner brass grey, knob black.", "Körperstift 0,13 mm, Platte, Brenner, Balken und Knopf 0,2 mm; Gehäuse dunkelgrau, Platte dunkler, Gusseisen mittelgrau, Brenner messinggrau, Knopf schwarz."),
    overlays=("Housing, plate, knob and trivet keep their regions, in plan the plate also carries housing and trivet; the burner carries burner and flame (labelled merged).", "Gehäuse, Platte, Knopf und Topfträger behalten ihre Regionen, in der Draufsicht trägt die Platte auch Gehäuse und Topfträger; der Brenner trägt Brenner und Flamme (als zusammengefasst gekennzeichnet)."),
)
b.put_realistic("🔌️appliances", "gas-hob", 500, b.authored_500(geometry, texts))
