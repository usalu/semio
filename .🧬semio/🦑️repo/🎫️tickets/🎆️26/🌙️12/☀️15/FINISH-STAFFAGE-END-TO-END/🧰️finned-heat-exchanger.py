"""🌡️ Finned heat exchanger at 1:500, realistic: a coil 0.2 mm wide and 1.04 mm tall in section, 1.07 mm long in the front view.

The casing as one bar with the fin block as the light mass in it; in front view and plan the header block at the end.
Every number of the realistic drawing is typed by hand here; the styled drawings restate each rendition's own body (see 🧰️b04_kit.py).
Usage: python3 🧰️finned-heat-exchanger.py [--png <dir>] [--write]
"""
from importlib import import_module
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
kit = import_module("🧰️b04_kit")

CASING = {"id": "casing", "bone": "frame", "role": "body", "filled": True, "tone": 0.5, "material": "galvanised-steel", "z": 3.2}
COIL = {"id": "coil", "bone": "fins", "role": "body", "filled": True, "tone": 0.78, "regions": ["fins", "tubes"], "material": "aluminium-fin", "z": 3.3}
HEADERS = {"id": "headers", "bone": "tubes", "role": "body", "filled": True, "tone": 0.4, "region": "headers", "material": "copper", "z": 3.1, "penMm": 0.18}

geometry = {
    # the frame bone stands upright: u runs up, v to the left
    "elevation": [
        {**CASING, "regions": ["casing", "headers"], "kind": "poly", "closed": True, "points": [[0.0, 0.05], [0.0, -0.05], [0.52, -0.05], [0.52, 0.05]]},
        {**COIL, "kind": "poly", "closed": True, "points": [[0.01, 0.035], [0.01, -0.035], [0.47, -0.035], [0.47, 0.035]]},
    ],
    "front": [
        {**HEADERS, "kind": "rect", "x": 0.23, "y": 0.012, "w": 0.066, "h": 0.496},
        {**CASING, "region": "casing", "kind": "rect", "x": -0.239, "y": 0.0, "w": 0.469, "h": 0.52},
        {**COIL, "kind": "rect", "x": -0.2, "y": 0.03, "w": 0.4, "h": 0.46},
    ],
    "plan": [
        {**HEADERS, "kind": "rect", "x": -0.035, "y": 0.23, "w": 0.07, "h": 0.066},
        {**CASING, "regions": ["casing", "fins", "tubes"], "kind": "rect", "x": -0.05, "y": -0.239, "w": 0.1, "h": 0.469},
    ],
}
texts = kit.decisions(
    silhouette=("A coil 0.2 mm wide and 1.04 mm tall in section: the casing as one upright bar with the fin block as the light mass inside. Front: the casing as a plate 0.94 mm long with the fin block in it and the header block at its end. Plan: the casing bar with the header block at its end.",
                "Ein Register, im Schnitt 0,2 mm breit und 1,04 mm hoch: das Gehäuse als ein stehender Balken mit dem Lamellenblock als heller Masse darin. Vorderansicht: das Gehäuse als 0,94 mm lange Platte mit dem Lamellenblock darin und dem Sammlerblock am Ende. Grundriss: der Gehäusebalken mit dem Sammlerblock am Ende."),
    retained=("Casing, fin block and, in front view and plan, the header block.", "Gehäuse, Lamellenblock und, in Vorderansicht und Grundriss, der Sammlerblock."),
    merged=("Top and bottom bars and both end plates are one casing; fins and tubes one block; headers, return bends and both stubs one header block.",
            "Ober- und Unterholm und beide Stirnplatten sind ein Gehäuse; Lamellen und Rohre ein Block; Sammler, Umkehrbögen und beide Stutzen ein Sammlerblock."),
    omitted=("The single fins and tubes, the cut bars of the section, flanges, stubs and holes.", "Die einzelnen Lamellen und Rohre, die geschnittenen Holme des Schnitts, Flansche, Stutzen und Löcher."),
    thinElements=("The 66 mm header block carries its own 0.18 mm pen so that it prints to the end of the range; no element is drawn thicker than it is.",
                  "Der 66 mm breite Sammlerblock trägt einen eigenen 0,18-mm-Stift, damit er bis zum Ende des Bereichs druckt; kein Element ist dicker gezeichnet, als es ist."),
    hatching=("None; the fins are a light tone, not lines.", "Keine; die Lamellen sind ein heller Ton, keine Linien."),
    styles=("Light fin block in the middle-grey casing, the copper header block darker; body pen 0.15 mm, no detail pen, ground 0.25 mm.",
            "Heller Lamellenblock im mittelgrauen Gehäuse, der kupferne Sammlerblock dunkler; Körperstift 0,15 mm, kein Detailstift, Boden 0,25 mm."),
    overlays=("Fins and tubes share the fin block; in the section casing and headers share the casing bar, in front view and plan the headers have their own block.",
              "Lamellen und Rohre teilen sich den Lamellenblock; im Schnitt teilen sich Gehäuse und Sammler den Gehäusebalken, in Vorderansicht und Grundriss haben die Sammler ihren eigenen Block."),
)
drawings = {500: kit.representation(500, {"body": 0.15, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.25}, geometry, texts, [])}
if __name__ == "__main__":
    kit.run("🏗️machinery", "finned-heat-exchanger", drawings, 0.0006, sys.argv)
