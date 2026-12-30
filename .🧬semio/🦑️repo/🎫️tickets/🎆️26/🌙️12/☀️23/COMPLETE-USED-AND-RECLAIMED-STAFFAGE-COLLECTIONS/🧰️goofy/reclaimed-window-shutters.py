"""🪟 Goofy reclaimed window shutters: every number placed by hand (rest-pose metres: ahead, up, left; the two leaves lie stacked on bearers, bottom rails at x = 0, outer faces up).

Usage: python3 reclaimed-window-shutters.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/reclaimed-window-shutters.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/reclaimed-window-shutters"
PAINT, BARE, IRON, SOFT = "pine-painted", "pine-bare", "wrought-iron", "softwood"
LOWER, UPPER = ("left", -1), ("right", 1)


def ahead(k, id, bone, sw, mat, x0, x1, y, z, ry, rz, s):
    """🧼 A soap bar lying along the leaf: from and to ahead, centre up and left, half thickness and half width."""
    k.egg(id, bone, sw, mat, "x", [(x0, y, ry * 0.95, rz * 0.95), (x0 + s, y, ry, rz), (x1 - s, y, ry, rz), (x1, y, ry * 0.95, rz * 0.95)], exponent=7, cz=z)


def across(k, id, bone, sw, mat, z0, z1, x, y, rx, ry, s, exponent=7):
    """🧈 A bar lying across the leaf: from and to left, centre ahead and up, half width and half thickness."""
    k.egg(id, bone, sw, mat, "z", [(z0, x, rx * 0.9, ry * 0.9), (z0 + s, x, rx, ry), (z1 - s, x, rx, ry), (z1, x, rx * 0.9, ry * 0.9)], exponent=exponent, cz=y)


def frame(k, leaf, y, ry, inner, s, rails, horn=0.0):
    """🖼️ Two stiles and three rails of one leaf: centre up, half thickness, inner face of the stiles, rails as (name, from, to)."""
    side, sign = leaf
    mid = (inner + 0.275) / 2
    ahead(k, "stile-hinge-" + side, "leaf-" + side, "grass", PAINT, 0.0, 1.5, y, sign * mid, ry, 0.275 - mid, s)
    ahead(k, "stile-free-" + side, "leaf-" + side, "grass", PAINT, horn, 1.5, y, -sign * mid, ry, 0.275 - mid, s)
    for name, x0, x1 in rails:
        across(k, "rail-" + name + "-" + side, "leaf-" + side, "grass", PAINT, -inner, inner, (x0 + x1) / 2, y, (x1 - x0) / 2, ry, s)


def block(k, id, bone, sw, mat, x0, x1, y0, y1, z0, z1, exponent=7):
    """🍬 A cut candy bar: from and to ahead, up and left, upright walls, round corners in plan."""
    x, z = (x0 + x1) / 2, (z0 + z1) / 2
    k.egg(id, bone, sw, mat, "y", [(y0, x, x1 - x, z1 - z), (y1, x, x1 - x, z1 - z)], exponent=exponent, cz=z)


def louvres(k, leaf, y, rx, ry, half, places, fresh=None):
    """🥒 The slats of one leaf, one fat gherkin each with air between: centre up, half width, half thickness, half length, places ahead by name."""
    side, _ = leaf
    for name, x in places:
        across(k, "slat-" + side + "-" + name, "louvres-" + side, "sunflower" if name == fresh else "grass", BARE if name == fresh else PAINT, -half, half, x, y, rx, ry, 0.02, exponent=2)


def strap(k, leaf, name, x, y, ry, rows):
    """🗡️ One strap hinge lying on the outer face: place ahead, centre up, half thickness, rows of (distance from the leaf centre towards the pintle, half width)."""
    side, sign = leaf
    sections = sorted((sign * t, x, rx, ry * (0.6 if i in (0, len(rows) - 1) else 1.0)) for i, (t, rx) in enumerate(rows))
    k.egg("strap-" + side + "-" + name, "hinge-" + side, "shade", IRON, "z", sections, cz=y)


def dog(k, side, x, y, r, knob):
    """🐕 One S-shaped shutter dog lying loose between the leaves: a slanted hose with a swollen scroll at each end."""
    k.bar("dog-" + side, "dog-" + side, "shade", IRON, (x - 0.045, y, -0.252), (x + 0.045, y, -0.228), r)
    k.bead("dog-" + side + "-head", "dog-" + side, "shade", IRON, (x - 0.058, y, -0.236), (knob, r, knob))
    k.bead("dog-" + side + "-tail", "dog-" + side, "shade", IRON, (x + 0.058, y, -0.244), (knob, r, knob))


def tucked(k):
    """🥪 Paint order of the coarse stack: spacers and dogs lie between the touching leaves, the upper leaf covers the lower one."""
    for solid in k.solids:
        if solid["bone"] in ("spacers", "dog-left", "dog-right"):
            k.near[solid["id"]] = dict(e=-1.0, f=-1.0)
        elif solid["bone"] == "hinge-left":
            k.near[solid["id"]] = dict(p=-0.02)
        elif solid["bone"] in ("leaf-right", "louvres-right"):
            k.near[solid["id"]] = dict(e=0.01, f=0.01)


def character(k):
    k.pen = 0.07
    across(k, "bearer-front", "stack", "sunflower", SOFT, -0.35, 0.35, 0.28, 0.030, 0.036, 0.030, 0.03)
    across(k, "bearer-rear", "stack", "sunflower", SOFT, -0.35, 0.35, 1.22, 0.030, 0.036, 0.030, 0.03)
    across(k, "spacer-front", "spacers", "sunflower", SOFT, -0.30, 0.30, 0.28, 0.108, 0.028, 0.012, 0.03)
    across(k, "spacer-rear", "spacers", "sunflower", SOFT, -0.30, 0.30, 1.22, 0.108, 0.028, 0.012, 0.03)
    rails = (("bottom", 0.0, 0.13), ("mid", 0.72, 0.81), ("top", 1.41, 1.5))
    lower = (("1", 0.167), ("2", 0.241), ("3", 0.315), ("4", 0.389), ("5", 0.463), ("6", 0.537), ("7", 0.611), ("8", 0.685))
    upper = (("9", 0.848), ("10", 0.923), ("11", 0.998), ("12", 1.073), ("13", 1.148), ("14", 1.223), ("15", 1.298), ("16", 1.373))
    frame(k, LOWER, 0.078, 0.018, 0.205, 0.03, rails, horn=0.06)
    frame(k, UPPER, 0.138, 0.018, 0.205, 0.03, rails)
    louvres(k, LOWER, 0.078, 0.026, 0.013, 0.200, lower + upper, fresh="11")
    louvres(k, UPPER, 0.138, 0.026, 0.013, 0.200, lower[:5] + lower[6:] + upper)
    k.bead("horn-break", "leaf-left", "cream", BARE, (0.058, 0.078, 0.240), (0.005, 0.015, 0.030))
    band = ((0.283, 0.024), (0.255, 0.028), (0.000, 0.012), (-0.040, 0.022), (-0.070, 0.004))
    for leaf, top, axis in ((LOWER, 0.096, 0.090), (UPPER, 0.156, 0.150)):
        side, sign = leaf
        for name, x in (("1", 0.055), ("2", 1.455)):
            strap(k, leaf, name, x, top + 0.003, 0.005, band)
            k.bead("eye-" + side + "-" + name, "hinge-" + side, "shade", IRON, (x, axis, sign * 0.292), (0.026, 0.015, 0.015))
            for bolt, t in (("1", 0.229), ("2", 0.129), ("3", 0.029)):
                k.bead("bolt-" + side + "-" + name + "-" + bolt, "hinge-" + side, "ink", IRON, (x, top + 0.009, sign * t), (0.008, 0.003, 0.008))
        k.bar("hook-" + side, "hinge-" + side, "ink", IRON, (0.100, top - 0.044, -sign * 0.08), (0.100, top - 0.044, -sign * 0.25), 0.008)
        for mark, t in (("1", 0.115), ("2", 0.145), ("3", 0.175)):
            k.bead("pair-mark-" + side + "-" + mark, "leaf-" + side, "ink", PAINT, (1.455, top + 0.002, -sign * t), (0.022, 0.003, 0.007))
    k.bead("rust-right", "hinge-right", "cherry", IRON, (0.055, 0.166, 0.180), (0.018, 0.003, 0.030))
    k.bead("flake-left-1", "leaf-left", "cream", BARE, (1.300, 0.097, -0.238), (0.070, 0.003, 0.022))
    k.bead("flake-left-2", "leaf-left", "cream", BARE, (0.600, 0.097, 0.240), (0.085, 0.003, 0.024))
    k.bead("flake-left-3", "leaf-left", "cream", BARE, (0.765, 0.097, 0.050), (0.026, 0.003, 0.070))
    k.bead("flake-right-1", "leaf-right", "cream", BARE, (1.290, 0.157, 0.238), (0.075, 0.003, 0.022))
    k.bead("flake-right-2", "leaf-right", "cream", BARE, (0.450, 0.157, -0.240), (0.095, 0.003, 0.024))
    k.bead("flake-right-3", "leaf-right", "cream", BARE, (0.070, 0.157, -0.140), (0.032, 0.003, 0.045))
    dog(k, "left", 0.55, 0.108, 0.010, 0.018)
    dog(k, "right", 0.95, 0.108, 0.010, 0.018)
    return (
        text("The character: two green shutter leaves stacked on yellow bearers, each louvre field a row of eight fat gherkin slats with air between, cocoa strap hinges with spear points, swollen eyes and black bolt heads, two cocoa S dogs lying loose in the gap.", "Die Figur: zwei grüne Ladenflügel auf gelben Lagerhölzern gestapelt, jedes Lamellenfeld eine Reihe von acht dicken Gurkenlamellen mit Luft dazwischen, kakaobraune Langbänder mit Spiessspitze, geschwollenen Augen und schwarzen Schraubenköpfen, zwei kakaobraune S-Halter lose im Spalt."),
        text("Eight slats of 52 mm per field instead of twenty of 40 mm; bottom rail 130 mm against 90 mm; straps 56 mm wide at the eye tapering to 24 mm with a 44 mm spear; eyes 30 mm balls 52 mm long; bolt heads 16 mm; bearers 72 mm wide; dogs hoses of 20 mm with 36 mm scrolls; pen 0.07 (0.175 mm contour), the leaves are 36 mm thick.", "Acht Lamellen von 52 mm je Feld statt zwanzig von 40 mm; unteres Querholz 130 mm gegen 90 mm; Bänder am Auge 56 mm breit, auf 24 mm verjüngt, mit 44 mm Spiess; Augen 30-mm-Kugeln von 52 mm Länge; Schraubenköpfe 16 mm; Lagerhölzer 72 mm breit; Halter Schläuche von 20 mm mit 36-mm-Schnecken; Stift 0,07 (0,175 mm Kontur), die Flügel sind 36 mm dick."),
        text("Slats lie flat as round bars instead of tilted boards. Traces of use: the sixth slat of the lower field of the upper leaf is missing (a through gap), the third slat of the upper field of the lower leaf is a fresh yellow one, the horn of the lower leaf's meeting stile is broken off with a cream break, three cream flakes per leaf, the pair mark III as three ink strokes on each top rail, one cherry rust bloom on the lower strap of the upper leaf.", "Die Lamellen liegen flach als runde Stäbe statt als geneigte Brettchen. Gebrauchsspuren: die sechste Lamelle im unteren Feld des oberen Flügels fehlt (durchgehende Lücke), die dritte Lamelle im oberen Feld des unteren Flügels ist eine frische gelbe, das Horn am Schlagholm des unteren Flügels ist abgebrochen mit cremefarbener Bruchstelle, drei cremefarbene Abplatzungen je Flügel, das Paarzeichen III als drei Tuschestriche auf jedem oberen Querholz, eine kirschrote Rostblüte auf dem unteren Band des oberen Flügels."),
        text("Slat tilt and housings, tenon marks, pivot holes of the dogs, two of five flakes per leaf.", "Lamellenneigung und Nuten, Zapfenzeichen, Drehlöcher der Halter, zwei von fünf Abplatzungen je Flügel."),
    )


def toy(k):
    k.pen = 0.05
    across(k, "bearer-front", "stack", "sunflower", SOFT, -0.35, 0.35, 0.28, 0.030, 0.040, 0.030, 0.04)
    across(k, "bearer-rear", "stack", "sunflower", SOFT, -0.35, 0.35, 1.22, 0.030, 0.040, 0.030, 0.04)
    across(k, "spacer-front", "spacers", "sunflower", SOFT, -0.30, 0.30, 0.28, 0.108, 0.032, 0.012, 0.04)
    across(k, "spacer-rear", "spacers", "sunflower", SOFT, -0.30, 0.30, 1.22, 0.108, 0.032, 0.012, 0.04)
    rails = (("bottom", 0.0, 0.14), ("mid", 0.715, 0.815), ("top", 1.40, 1.5))
    lower = (("1", 0.188), ("2", 0.284), ("3", 0.380), ("4", 0.475), ("5", 0.571), ("6", 0.667))
    upper = (("7", 0.864), ("8", 0.961), ("9", 1.059), ("10", 1.156), ("11", 1.254), ("12", 1.351))
    frame(k, LOWER, 0.078, 0.018, 0.205, 0.04, rails, horn=0.07)
    frame(k, UPPER, 0.138, 0.018, 0.205, 0.04, rails)
    louvres(k, LOWER, 0.078, 0.036, 0.014, 0.200, lower + upper, fresh="9")
    louvres(k, UPPER, 0.138, 0.036, 0.014, 0.200, lower[:4] + lower[5:] + upper)
    k.bead("horn-break", "leaf-left", "cream", BARE, (0.068, 0.078, 0.240), (0.006, 0.016, 0.032))
    band = ((0.283, 0.028), (0.250, 0.034), (0.000, 0.016), (-0.040, 0.028), (-0.075, 0.005))
    for leaf, top, axis in ((LOWER, 0.096, 0.090), (UPPER, 0.156, 0.148)):
        side, sign = leaf
        for name, x in (("1", 0.065), ("2", 1.450)):
            strap(k, leaf, name, x, top + 0.003, 0.005, band)
            k.bead("eye-" + side + "-" + name, "hinge-" + side, "shade", IRON, (x, axis, sign * 0.293), (0.032, 0.016, 0.017))
    k.bead("rust-right", "hinge-right", "cherry", IRON, (0.065, 0.165, 0.170), (0.024, 0.003, 0.040))
    k.bead("flake-left-1", "leaf-left", "cream", BARE, (1.290, 0.097, -0.238), (0.090, 0.003, 0.026))
    k.bead("flake-left-2", "leaf-left", "cream", BARE, (0.600, 0.097, 0.240), (0.100, 0.003, 0.026))
    k.bead("flake-right-1", "leaf-right", "cream", BARE, (1.280, 0.157, 0.238), (0.095, 0.003, 0.026))
    k.bead("flake-right-2", "leaf-right", "cream", BARE, (0.450, 0.157, -0.240), (0.110, 0.003, 0.026))
    dog(k, "left", 0.55, 0.108, 0.011, 0.022)
    dog(k, "right", 0.95, 0.108, 0.011, 0.022)
    return (
        text("The toy: the two green leaves on yellow bearers with six gherkin slats per field, cocoa strap hinges with spear and eye, the S dogs in the gap.", "Das Spielzeug: die zwei grünen Flügel auf gelben Lagerhölzern mit sechs Gurkenlamellen je Feld, kakaobraune Langbänder mit Spiess und Auge, die S-Halter im Spalt."),
        text("Six slats of 72 mm per field (two thirds of the eight at 1:50); bottom rail 140 mm; straps 68 mm at the eye tapering to 32 mm, spear 56 mm; eyes 34 mm balls 64 mm long; bearers 80 mm wide; dogs hoses of 22 mm with 44 mm scrolls; pen 0.05 (0.125 mm contour).", "Sechs Lamellen von 72 mm je Feld (zwei Drittel der acht von 1:50); unteres Querholz 140 mm; Bänder am Auge 68 mm, auf 32 mm verjüngt, Spiess 56 mm; Augen 34-mm-Kugeln von 64 mm Länge; Lagerhölzer 80 mm breit; Halter Schläuche von 22 mm mit 44-mm-Schnecken; Stift 0,05 (0,125 mm Kontur)."),
        text("Traces of use: the fifth slat of the lower field of the upper leaf is missing, the third slat of the upper field of the lower leaf is fresh yellow, the broken horn with its cream break, two cream flakes per leaf, the rust bloom on the lower strap of the upper leaf.", "Gebrauchsspuren: die fünfte Lamelle im unteren Feld des oberen Flügels fehlt, die dritte Lamelle im oberen Feld des unteren Flügels ist frisch gelb, das abgebrochene Horn mit cremefarbener Bruchstelle, zwei cremefarbene Abplatzungen je Flügel, die Rostblüte auf dem unteren Band des oberen Flügels."),
        text("Bolt heads, storm hooks, pair marks, the third flake per leaf and everything omitted at 1:50.", "Schraubenköpfe, Sturmhaken, Paarzeichen, die dritte Abplatzung je Flügel und alles bei 1:50 Weggelassene."),
    )


def pictogram(k):
    k.pen = 0.04
    across(k, "bearer-front", "stack", "sunflower", SOFT, -0.35, 0.35, 0.28, 0.029, 0.045, 0.029, 0.05)
    across(k, "bearer-rear", "stack", "sunflower", SOFT, -0.35, 0.35, 1.22, 0.029, 0.045, 0.029, 0.05)
    across(k, "spacer-front", "spacers", "sunflower", SOFT, -0.30, 0.30, 0.28, 0.108, 0.036, 0.010, 0.05)
    across(k, "spacer-rear", "spacers", "sunflower", SOFT, -0.30, 0.30, 1.22, 0.108, 0.036, 0.010, 0.05)
    rails = (("bottom", 0.0, 0.16), ("mid", 0.70, 0.83), ("top", 1.38, 1.5))
    lower = (("1", 0.250), ("2", 0.430), ("3", 0.610))
    upper = (("4", 0.922), ("5", 1.105), ("6", 1.288))
    frame(k, LOWER, 0.082, 0.026, 0.185, 0.05, rails)
    frame(k, UPPER, 0.134, 0.026, 0.185, 0.05, rails)
    louvres(k, LOWER, 0.082, 0.068, 0.020, 0.180, lower + upper, fresh="5")
    louvres(k, UPPER, 0.134, 0.068, 0.020, 0.180, lower[:2] + upper)
    band = ((0.312, 0.022), (0.292, 0.045), (0.262, 0.042), (0.020, 0.025), (-0.020, 0.036), (-0.055, 0.006))
    for leaf, top in ((LOWER, 0.108), (UPPER, 0.160)):
        for name, x in (("1", 0.080), ("2", 1.440)):
            strap(k, leaf, name, x, top + 0.002, 0.005, band)
    k.bead("flake-left-1", "leaf-left", "cream", BARE, (0.600, 0.109, 0.230), (0.130, 0.003, 0.034))
    k.bead("flake-right-2", "leaf-right", "cream", BARE, (0.470, 0.161, -0.230), (0.140, 0.003, 0.034))
    k.bead("dog-left", "dog-left", "shade", IRON, (0.55, 0.108, -0.240), (0.085, 0.008, 0.032))
    k.bead("dog-right", "dog-right", "shade", IRON, (0.95, 0.108, -0.240), (0.085, 0.008, 0.032))
    tucked(k)
    return (
        text("The pictogram: two green leaves on two yellow bearers, three fat slats per field, four cocoa straps whose swollen root stands outside the leaf edge.", "Das Piktogramm: zwei grüne Flügel auf zwei gelben Lagerhölzern, drei dicke Lamellen je Feld, vier kakaobraune Bänder, deren geschwollene Wurzel über die Flügelkante steht."),
        text("Three slats of 136 mm per field; stiles 90 mm, bottom rail 160 mm, leaves 52 mm thick instead of 36 mm, so that they touch in the stack and keep their green between the contours; straps 90 mm at the root (2.2 times), 50 mm in the run; bearers 90 mm wide; dogs flat lozenges 170 by 64 mm; pen 0.04 (0.1 mm contour, the print floor).", "Drei Lamellen von 136 mm je Feld; Holme 90 mm, unteres Querholz 160 mm, Flügel 52 mm dick statt 36 mm, sodass sie sich im Stapel berühren und ihr Grün zwischen den Konturen behalten; Bänder an der Wurzel 90 mm (2,2-fach), im Lauf 50 mm; Lagerhölzer 90 mm breit; Halter flache Rauten 170 auf 64 mm; Stift 0,04 (0,1 mm Kontur, die Druckgrenze)."),
        text("Eye and strap are one body, each dog one flat bead. Traces of use: the third slat of the lower field of the upper leaf is missing, the middle slat of the upper field of the lower leaf is fresh yellow, one cream flake per leaf.", "Auge und Band sind ein Körper, jeder Halter eine flache Perle. Gebrauchsspuren: die dritte Lamelle im unteren Feld des oberen Flügels fehlt, die mittlere Lamelle im oberen Feld des unteren Flügels ist frisch gelb, eine cremefarbene Abplatzung je Flügel."),
        text("Broken horn, rust bloom, second flake and everything omitted at 1:100.", "Abgebrochenes Horn, Rostblüte, zweite Abplatzung und alles bei 1:100 Weggelassene."),
    )


def confetti(k):
    k.pen = 0.04
    for name, x in (("front", 0.28), ("rear", 1.22)):
        block(k, "bearer-" + name, "stack", "sunflower", SOFT, x - 0.075, x + 0.075, 0.0, 0.075, -0.35, 0.35)
        block(k, "spacer-" + name, "spacers", "sunflower", SOFT, x - 0.05, x + 0.05, 0.085, 0.135, -0.20, 0.20)
    for leaf, y0, y1 in ((LOWER, 0.030, 0.108), (UPPER, 0.108, 0.186)):
        side, sign = leaf
        for name, x0, x1 in (("bottom", 0.0, 0.21), ("mid", 0.71, 0.91), ("top", 1.29, 1.5)):
            block(k, "rail-" + name + "-" + side, "leaf-" + side, "grass", PAINT, x0, x1, y0, y1, -0.25, 0.25)
        for name, x0, x1 in (("1", 0.19, 0.43), ("2", 0.42, 0.73), ("3", 0.89, 1.31)):
            if (side, name) == ("right", "2"):
                continue
            fresh = (side, name) == ("left", "3")
            block(k, "slat-" + side + "-" + name, "louvres-" + side, "sunflower" if fresh else "grass", BARE if fresh else PAINT, x0, x1, y0 + 0.002, y1 - 0.004, -0.245, 0.245)
        if side == "right":
            for name, z0, z1 in (("hinge", 0.12, 0.25), ("free", -0.25, -0.12)):
                block(k, "stile-" + name + "-" + side, "leaf-" + side, "grass", PAINT, 0.41, 0.73, y0 + 0.004, y1 - 0.008, z0, z1)
        for name, x in (("1", 0.105), ("2", 1.395)):
            lo, hi = sorted((sign * 0.14, sign * 0.35))
            block(k, "strap-" + side + "-" + name, "hinge-" + side, "shade", IRON, x - 0.09, x + 0.09, y0 + 0.004, y1 + 0.004, lo, hi)
    k.bead("dog-left", "dog-left", "shade", IRON, (0.55, 0.108, -0.190), (0.095, 0.02, 0.045))
    k.bead("dog-right", "dog-right", "shade", IRON, (0.95, 0.108, -0.190), (0.095, 0.02, 0.045))
    tucked(k)
    return (
        text("The confetti: two thick green mattresses of fat cross bars stacked on two yellow blocks, a cocoa cube at every hinge corner; one bar of the top leaf is missing.", "Das Konfetti: zwei dicke grüne Matratzen aus fetten Querriegeln, gestapelt auf zwei gelben Klötzen, ein kakaobrauner Würfel an jeder Bandecke; ein Riegel des oberen Flügels fehlt."),
        text("Bars instead of a frame: three rails of 200 mm and slats of 220 to 380 mm run over the full width and touch, so that one contour of 0.1 mm divides two colours in every 3D view. Leaves 78 mm thick (1:50: 36 mm) lying on each other, the stack 190 mm high against 156 mm, 500 mm wide against 550 mm so that the bearers show; bearers 150 mm wide and 75 mm high, sunk into the lower leaf by 45 mm; straps cubes of 180 by 210 mm; pen 0.04 (0.1 mm contour, the print floor).", "Riegel statt Rahmen: drei Querhölzer von 200 mm und Lamellen von 220 bis 380 mm laufen über die ganze Breite und berühren sich, sodass in jeder 3D-Ansicht eine einzige Kontur von 0,1 mm zwei Farben trennt. Flügel 78 mm dick (1:50: 36 mm), aufeinanderliegend, der Stapel 190 mm hoch gegen 156 mm, 500 mm breit gegen 550 mm, damit die Lagerhölzer vorschauen; Lagerhölzer 150 mm breit und 75 mm hoch, 45 mm in den unteren Flügel eingesunken; Bänder Würfel von 180 auf 210 mm; Stift 0,04 (0,1 mm Kontur, die Druckgrenze)."),
        text("Two slats in the lower field, one in the upper; the stiles merge into the bars and show only beside the gap of the missing slat, strap and eye are one cube. Every part that moves alone keeps its figure: two leaves with their slats and straps, two dogs, two spacers, which hide between the leaves until these part. Traces of use: the upper slat of the lower field of the upper leaf is missing, the slat of the upper field of the lower leaf is fresh yellow and shows when the leaves part or hang.", "Zwei Lamellen im unteren Feld, eine im oberen; die Holme gehen in den Riegeln auf und zeigen sich nur neben der Lücke der fehlenden Lamelle, Band und Auge sind ein Würfel. Jedes allein bewegte Teil behält seine Figur: zwei Flügel mit ihren Lamellen und Bändern, zwei Halter, zwei Zwischenhölzer, die zwischen den Flügeln verborgen sind, bis diese sich trennen. Gebrauchsspuren: die obere Lamelle im unteren Feld des oberen Flügels fehlt, die Lamelle im oberen Feld des unteren Flügels ist frisch gelb und zeigt sich, wenn die Flügel sich trennen oder hängen."),
        text("Both cream flakes, the full-length stiles and everything omitted at 1:200.", "Beide cremefarbenen Abplatzungen, die durchlaufenden Holme und alles bei 1:200 Weggelassene."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
