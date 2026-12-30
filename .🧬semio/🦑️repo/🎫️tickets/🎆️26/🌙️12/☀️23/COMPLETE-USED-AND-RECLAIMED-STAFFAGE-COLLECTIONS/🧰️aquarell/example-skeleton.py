"""🎨 Skeleton of an aquarell sheet (asset used-litter-bin-post, 1:200 only): copy to <slug>.py, replace every number, add s50, s100, s500."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-23"
PATH, ROOT = "🪑️objects/used-litter-bin-post", "footing"
INK = {"zinc": ("zinc-weathered", "ultramarine-pale", .8), "zinc2": ("zinc-weathered", "neutral-tint", .55), "rust": ("steel-rusted", "burnt-sienna", .6), "stone": ("concrete-weathered", "neutral-tint-pale", .8)}
NOTES = text("Zinc litter bin on a post, painted wet: pale ultramarine zinc, a neutral touch on the shadow side, a sienna rust bloom at the heel.", "Zinkabfallkorb am Pfosten, nass gemalt: helles Ultramarin für Zink, ein neutraler Tupfer auf der Schattenseite, eine Rostblüte in Siena am Boden.")


def s200(p):
    p.cloud("footing", "footing", "stone", 1, (0.004, -0.6, 0, 0.14, 0.14, 5), (-0.004, -0.3, 0.003, 0.152, 0.15, 5), (0, 0.015, 0, 0.146, 0.15, 5))
    p.cloud("post", "post", "zinc", 2, (0, 0.0, 0, 0.03, 0.03), (0.004, 0.6, 0, 0.032, 0.03), (-0.002, 1.2, 0, 0.03, 0.03))
    p.cloud("liner", "liner-body", "zinc", 3, (0.249, 0.43, 0, 0.148, 0.15), (0.243, 0.62, 0.004, 0.18, 0.176), (0.252, 0.85, -0.003, 0.184, 0.186), (0.25, 1.055, 0, 0.195, 0.195))
    p.cloud("hood", "hood", "zinc", 4, (0.25, 1.21, 0, 0.214, 0.215), (0.252, 1.235, 0, 0.16, 0.16), (0.25, 1.279, 0, 0.03, 0.03))
    p.cloud("liner-shade", "liner-body", "zinc2", 3.2, (0.33, 0.5, 0.07, 0.08, 0.09), (0.345, 0.7, 0.08, 0.095, 0.105), (0.335, 0.95, 0.07, 0.07, 0.08))
    p.dab("heel-rust", "liner-body", "rust", 3.4, (0.3, 0.47, 0.05), (0.09, 0.04, 0.1))
    pool(p, {"liner-shade", "heel-rust"})
    p.s.glaze(E_, "liner-cool", "liner-body", [(0.33, 0.46), (0.43, 0.47, K), (0.44, 0.62), (0.4, 0.56)], "shadow-blue", .75, 3.6)
    p.s.glaze(F_, "liner-cool", "liner-body", [(0.05, 0.46), (0.17, 0.47, K), (0.18, 0.62), (0.12, 0.55)], "shadow-blue", .75, 3.6)
    p.s.pencil(E_, "dent", "liner-body", [(0.12, 0.8), (0.15, 0.76), (0.13, 0.7)], 3.8)
    print(p.s.ruler[str(p.s.scale)])
    p.s.ground(E_, "ground", ROOT, [(-0.2, 0.0), (0.1, 0.012), (0.5, 0.0), (0.62, -0.05), (0.2, -0.1), (-0.12, -0.07)])
    p.s.ground(F_, "ground", ROOT, [(-0.25, 0.0), (0.0, 0.012), (0.3, 0.0), (0.42, -0.05), (0.1, -0.1), (-0.15, -0.07)])
    p.s.ground(P_, "ground", ROOT, [(0.1, -0.2), (0.4, -0.3), (0.62, -0.2), (0.6, 0.05), (0.5, -0.1), (0.3, -0.22)])


SHEETS = [(200, s200,
           [("One wash per mass: footing, post, liner, hood; one neutral touch and one rust bloom low on the shadow side.", "Eine Lavierung je Masse: Fundament, Pfosten, Einsatz, Haube; ein neutraler Tupfer und eine Rostblüte unten auf der Schattenseite."), ("Post painted 60 mm wide (0.3 mm on paper) instead of 76 mm tube with band.", "Pfosten 60 mm breit gemalt (0,3 mm auf dem Papier)."), ("Carrier ring and pivot merge into the liner wash.", "Tragring und Drehbolzen gehen in der Lavierung des Einsatzes auf."), ("Label, latch, drip marks, pencil details.", "Etikett, Verschluss, Laufspuren, Bleistiftdetails.")],
           [("Four soft bodies and two second-wash bodies proud by 20 to 40 mm on the shadow side.", "Vier weiche Körper und zwei Körper der zweiten Lavierung, 20 bis 40 mm vorstehend auf der Schattenseite."), ("As the 1:200 drawing.", "Wie die Zeichnung 1:200."), ("The liner is one swelling loft.", "Der Einsatz ist ein schwellender Loft."), ("Ground wash (paint on the paper).", "Bodenlavierung (Farbe auf dem Papier).")])]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
