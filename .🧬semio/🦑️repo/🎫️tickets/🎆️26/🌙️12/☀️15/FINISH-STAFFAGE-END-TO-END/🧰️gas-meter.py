"""🧯 Diaphragm gas meter at 1:500, realistic: the steel housing with its two pipe stubs on top and the light index plate, 0.39 mm by 0.49 mm. Every number typed by hand for this asset."""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
b = import_module("🧰️b09_edit")

STEEL = {"id": "housing", "bone": "body", "role": "body", "filled": True, "tone": 0.74, "material": "sheet-steel"}
INDEX = {"id": "index", "bone": "body", "role": "body", "filled": True, "tone": 0.9, "region": "index", "material": "abs-plastic"}
SEAM = {**STEEL, "id": "seam", "tone": 0.6, "region": "shell", "penMm": 0.2}
geometry = {
    "elevation": [
        # housing with chamfered corners and the two 30 mm stubs as prongs, 110 mm apart
        {**STEEL, "z": 3, "regions": ["shell", "pipes"], "kind": "poly", "points": [[-0.092, -0.085], [-0.077, -0.1], [0.077, -0.1], [0.092, -0.085], [0.092, 0.08], [0.077, 0.095], [0.07, 0.095], [0.07, 0.145], [0.04, 0.145], [0.04, 0.095], [-0.04, 0.095], [-0.04, 0.145], [-0.07, 0.145], [-0.07, 0.095], [-0.077, 0.095], [-0.092, 0.08]], "closed": True},
        {**INDEX, "z": 3.2, "kind": "rect", "x": -0.065, "y": 0.006, "w": 0.13, "h": 0.066},
        # the pressed seam of the two shell halves, 9 mm high, stands 4.5 mm proud all round
        {**SEAM, "z": 3.1, "kind": "rect", "x": -0.0965, "y": -0.0045, "w": 0.193, "h": 0.009},
    ],
    "front": [
        {**SEAM, "z": 3.1, "kind": "rect", "x": -0.067, "y": -0.0045, "w": 0.134, "h": 0.009},
        {**STEEL, "z": 3, "regions": ["shell", "pipes"], "kind": "poly", "points": [[-0.0625, -0.1], [0.0625, -0.1], [0.0625, 0.095], [0.015, 0.095], [0.015, 0.145], [-0.015, 0.145], [-0.015, 0.095], [-0.0625, 0.095]], "closed": True},
        {**INDEX, "z": 3.2, "kind": "rect", "x": -0.09, "y": 0.006, "w": 0.04, "h": 0.066},
    ],
    "plan": [
        # seen from above the pressed seam flange is the outline: 193 mm by 134 mm with cut corners
        {**STEEL, "z": 3, "regions": ["shell", "pipes"], "kind": "poly", "points": [[-0.0965, -0.049], [-0.0785, -0.067], [0.0785, -0.067], [0.0965, -0.049], [0.0965, 0.049], [0.0785, 0.067], [-0.0785, 0.067], [-0.0965, 0.049]], "closed": True},
        {**INDEX, "z": 3.2, "kind": "rect", "x": -0.065, "y": -0.09, "w": 0.13, "h": 0.04},
    ],
}
texts = b.decisions(
    silhouette=("A housing 0.37 mm wide and 0.39 mm tall with chamfered corners and two stub prongs on top, 0.49 mm in all, and the light index plate in its upper half. Front: the housing 0.25 mm deep with one stub and the index as a strip at the face. Plan: the housing block with the index strip in front.", "Ein Gehäuse von 0,37 mm Breite und 0,39 mm Höhe mit gefasten Ecken und zwei Stutzen obenauf, zusammen 0,49 mm, in der oberen Hälfte das helle Zählwerksschild. Vorderansicht: das Gehäuse 0,25 mm tief mit einem Stutzen und dem Zählwerk als Streifen an der Front. Draufsicht: der Gehäuseblock mit dem Zählwerksstreifen davor."),
    retained=("Housing 0.184 m by 0.195 m by 0.125 m, the two stubs 110 mm apart and 50 mm tall, the index of 130 mm by 66 mm standing 27 mm proud.", "Gehäuse 0,184 m mal 0,195 m mal 0,125 m, die zwei Stutzen im Abstand von 110 mm und 50 mm hoch, das Zählwerk von 130 mm mal 66 mm, das 27 mm vorsteht."),
    merged=("Housing halves and pipe stubs share one outline; the seam is one band.", "Gehäusehälften und Rohrstutzen teilen einen Umriss; der Falz ist ein Band."),
    omitted=("Counter band, dial and pointer, union nuts; the stubs in plan.", "Zählerband, Skala und Zeiger, Überwurfmuttern; die Stutzen in der Draufsicht."),
    thinElements=("The pressed seam is 9 mm high (0.02 mm) and carried by a 0.2 mm line across the housing; the stubs are 30 mm wide (0.06 mm) and part of the housing outline; the index is drawn 40 mm deep (0.08 mm) at the face in front view and plan, of which 27 mm stand proud.", "Der Falz ist 9 mm hoch (0,02 mm) und wird von einer 0,2-mm-Linie quer über das Gehäuse getragen; die Stutzen sind 30 mm breit (0,06 mm) und Teil des Gehäuseumrisses; das Zählwerk ist in Vorderansicht und Draufsicht 40 mm tief (0,08 mm) an der Front gezeichnet, davon stehen 27 mm vor."),
    hatching=("None.", "Keine."),
    styles=("Body pen 0.13 mm, the seam 0.2 mm; housing mid grey, seam darker, index light.", "Körperstift 0,13 mm, Falz 0,2 mm; Gehäuse mittelgrau, Falz dunkler, Zählwerk hell."),
    overlays=("The housing carries shell and pipes (labelled merged); the index keeps its region.", "Das Gehäuse trägt Hülle und Rohre (als zusammengefasst gekennzeichnet); das Zählwerk behält seine Region."),
)
b.put_realistic("🔌️appliances", "gas-meter", 500, b.authored_500(geometry, texts))
