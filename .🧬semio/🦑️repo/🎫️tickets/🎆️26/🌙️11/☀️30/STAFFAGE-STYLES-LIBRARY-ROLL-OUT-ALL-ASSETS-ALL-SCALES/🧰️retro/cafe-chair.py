"""🪑 Retro café chair at 1:100, 1:200 and 1:500: every number set by hand per scale (rest-pose world metres or the frame of the bone).

Run: python3 cafe-chair.py [100 200 500]
"""
import math
import sys

from board import Atelier, Bench, arc, blob, mirror

ASSET, FOLDER = "cafe-chair", "🛋️furniture/cafe-chair"
E, F, P = "elevation", "front", "plan"
SIDES = (("l", 1), ("r", -1))


def about(deg):
    """🪃 The turn of a back lobe about the back bone, as a unit quaternion."""
    return [round(math.sin(math.radians(deg / 2)), 6), 0, 0, round(math.cos(math.radians(deg / 2)), 6)]


def poster():
    a = Atelier(ASSET, FOLDER, 100)
    a.poly(E, "leg-rear", "leg-rear", [(0.003, -0.01), (0.449, -0.021), (0.449, 0.021), (0.003, 0.01)], "brown-black", 1, world=False)
    a.poly(E, "leg-front", "leg-front", [(0.003, -0.01), (0.448, -0.021), (0.448, 0.021), (0.003, 0.01)], "brown-black", 1.1, world=False)
    a.poly(E, "stretcher", "stretcher", [(0.004, -0.01), (0.424, -0.01), (0.424, 0.01), (0.004, 0.01)], "brown-black", 0.9, world=False)
    a.poly(E, "back-post", "back", [(0.0, -0.016), (0.365, -0.02), (0.365, 0.0), (0.0, 0.016)], "brown-black", 1.2, world=False)
    a.poly(E, "seat", "seat", [(0.048, 0.424), (0.474, 0.424), (0.4526, 0.474), (0.0692, 0.474)], "teal-flat", 2)
    a.poly(E, "back-shell", "back", [(0.205, 0.014), (0.428, 0.014), (0.444, -0.006), (0.425, -0.036), (0.33, -0.04), (0.215, -0.034), (0.186, -0.012)], "mustard-flat", 3, world=False)
    for side, s in SIDES:
        a.poly(F, f"leg-rear-{side}", "leg-rear", [(s * 0.193, 0), (s * 0.213, 0), (s * 0.197, 0.445), (s * 0.155, 0.445)], "brown-black", 1)
        a.poly(F, f"leg-front-{side}", "leg-front", [(s * 0.203, 0), (s * 0.223, 0), (s * 0.204, 0.448), (s * 0.162, 0.448)], "brown-black", 2)
        a.poly(F, f"back-post-{side}", "back", [(s * 0.052, 0.445), (s * 0.084, 0.445), (s * 0.131, 0.8), (s * 0.111, 0.8)], "brown-black", 3)
        a.poly(P, f"leg-rear-{side}", "leg-rear", arc(0.001, s * 0.203, 0.011, 0.011, n=8), "brown-black", 1)
        a.poly(P, f"leg-front-{side}", "leg-front", arc(0.454, s * 0.213, 0.011, 0.011, n=8), "brown-black", 1)
        a.poly(P, f"stretcher-{side}", "stretcher", [(0.02, s * 0.186), (0.448, s * 0.1945), (0.448, s * 0.2145), (0.02, s * 0.206)], "brown-black", 0.9)
    a.poly(F, "seat", "seat", [(-0.213, 0.424), (0.213, 0.424), (0.192, 0.474), (-0.192, 0.474)], "teal-flat", 4)
    half = [(0.0, 0.866), (0.109, 0.881), (0.193, 0.851), (0.202, 0.772), (0.168, 0.668), (0.089, 0.633), (0.0, 0.655)]
    a.poly(F, "back-shell", "back", blob(half + mirror(half)[1:-1], 4, 0.42), "mustard-flat", 5)
    pad = [(-0.15, -0.212), (-0.195, -0.14), (-0.213, 0.05), (-0.2, 0.18), (-0.11, 0.214), (0.11, 0.214), (0.2, 0.18), (0.213, 0.05), (0.195, -0.14), (0.15, -0.212)]
    a.poly(P, "seat", "seat", [(0.26 + x, z) for z, x in blob(pad, 4, 0.4)], "teal-flat", 2)
    wing = [(-0.012, 0.0), (-0.006, 0.1), (0.014, 0.2), (0.03, 0.206), (0.052, 0.2), (0.046, 0.1), (0.042, 0.0)]
    a.poly(P, "back-shell", "back", wing + [(x, -y) for x, y in reversed(wing)][1:-1], "mustard-flat", 3)
    a.write(
        {
            "essence": {"en": "Atomic-age café chair as a poster cut-out: four splayed tapered legs, a teal pillow pad, a mustard kidney back on a V of two posts.", "de": "Caféstuhl des Atomzeitalters als Plakatschnitt: vier gespreizte konische Beine, petrolfarbenes Kissenpolster, senfgelbe Nierenlehne auf einem V aus zwei Stützen."},
            "proportions": {"en": "Seat height, depth, width and overall height as measured; legs taper from 42 mm under the seat to 20 mm at the floor (drawn 20 mm so they print 0.2 mm), stretchers 20 mm.", "de": "Sitzhöhe, Tiefe, Breite und Gesamthöhe wie gemessen; die Beine verjüngen sich von 42 mm unter dem Sitz auf 20 mm am Boden (20 mm gezeichnet, damit sie 0,2 mm drucken), Zargen 20 mm."},
            "simplified": {"en": "Against 1:50: the pad is one bevelled cushion without its welt, the kidney is drawn from the side as the bent shell it is, pad and back are solid ink: the pad is 0.5 mm thick on paper and the back shell thinner, so neither carries a halftone.", "de": "Gegenüber 1:50: das Polster ist ein gefastes Kissen ohne Keder, die Niere ist von der Seite als die gebogene Schale gezeichnet, die sie ist; Polster und Lehne sind Vollton: das Polster ist auf dem Papier 0,5 mm dick und die Lehnenschale dünner, also trägt keines einen Raster."},
            "omitted": {"en": "Welt line, the two buttons, screws and glides.", "de": "Kederlinie, die beiden Knöpfe, Schrauben und Gleiter."},
        }
    )
    b = Bench(ASSET, FOLDER, 100)
    for side, s in SIDES:
        b.lathe(f"leg-rear-{side}", "leg-rear", (0.001, 0.0, s * 0.203), (0.06, 0.445, s * 0.176), [(0, 0), (0, 0.01), (0.45, 0.021), (0.45, 0)], "brown-black", "steel-tube")
        b.lathe(f"leg-front-{side}", "leg-front", (0.454, 0.0, s * 0.213), (0.435, 0.448, s * 0.183), [(0, 0), (0, 0.01), (0.45, 0.021), (0.45, 0)], "brown-black", "steel-tube")
        b.rod(f"stretcher-{side}", "stretcher", (0.02, 0.15, s * 0.196), (0.448, 0.15, s * 0.2045), 0.01, 0.01, "brown-black", "steel-tube")
        b.lathe_local(f"back-post-{side}", "back", (0.0, 0.0, s * 0.068), (0.36, -0.01, s * 0.121), [(0, 0), (0, 0.016), (0.365, 0.01), (0.365, 0)], "brown-black", "steel-tube")
        lobe = [(-0.004, 0.424), (0.11, 0.44), (0.195, 0.41), (0.204, 0.33), (0.17, 0.225), (0.09, 0.19), (-0.004, 0.212)]
        b.plate_local(f"back-shell-{side}", "back", "zx", blob([(s * w, u) for w, u in lobe], 4, 0.42), -0.011, 0.011, "mustard-flat", "beech-timber", transform={"rotation": about(s * 8), "translation": [0, 0.003, 0]})
    b.plate("seat", "seat", "zx", blob(pad, 4, 0.4), 0.424, 0.474, "teal-flat", "beech-timber", taper=(1, 0.9), at=(0.26, 0, 0))
    b.write(
        {
            "essence": {"en": "The poster chair in the round: four splayed legs turned as tapers, a bevelled teal cushion, a mustard kidney of two lobes bent like a boomerang on a V of two posts.", "de": "Der Plakatstuhl als Körper: vier gespreizte, konisch gedrechselte Beine, ein gefastes petrolfarbenes Kissen, eine senfgelbe Niere aus zwei Lappen, wie ein Bumerang gebogen, auf einem V aus zwei Stützen."},
            "proportions": {"en": "As the drawing of 1:100: legs 42 to 20 mm, stretchers 20 mm, pad 50 mm thick, the two lobes of the back turned 8 degrees each towards the sitter.", "de": "Wie die Zeichnung 1:100: Beine 42 bis 20 mm, Zargen 20 mm, Polster 50 mm dick, die beiden Lappen der Lehne je 8 Grad zum Sitzenden gedreht."},
            "simplified": {"en": "Against 1:50: one cushion plate instead of two, no buttons, fewer points in every outline.", "de": "Gegenüber 1:50: eine Kissenplatte statt zwei, keine Knöpfe, weniger Punkte in jedem Umriss."},
            "omitted": {"en": "Buttons, welt, screws and glides.", "de": "Knöpfe, Keder, Schrauben und Gleiter."},
        }
    )


def stencil():
    a = Atelier(ASSET, FOLDER, 200, pen=0.1)
    a.poly(E, "leg-rear", "leg-rear", [(0.004, -0.018), (0.449, -0.027), (0.449, 0.027), (0.004, 0.018)], "brown-black", 1, world=False)
    a.poly(E, "leg-front", "leg-front", [(0.004, -0.018), (0.448, -0.027), (0.448, 0.027), (0.004, 0.018)], "brown-black", 1.1, world=False)
    a.poly(E, "stretcher", "stretcher", [(0.004, -0.018), (0.424, -0.018), (0.424, 0.018), (0.004, 0.018)], "brown-black", 0.9, world=False)
    a.poly(E, "back-post", "back", [(0.0, -0.02), (0.36, -0.026), (0.36, 0.01), (0.0, 0.02)], "brown-black", 1.2, world=False)
    a.poly(E, "seat", "seat", [(0.05, 0.42), (0.474, 0.42), (0.45, 0.476), (0.07, 0.476)], "teal-flat", 2)
    a.poly(E, "back-shell", "back", [(0.2, 0.02), (0.43, 0.02), (0.444, -0.01), (0.42, -0.046), (0.22, -0.042), (0.186, -0.015)], "mustard-flat", 3, world=False)
    for side, s in SIDES:
        a.poly(F, f"leg-rear-{side}", "leg-rear", [(s * 0.19, 0), (s * 0.226, 0), (s * 0.208, 0.445), (s * 0.154, 0.445)], "brown-black", 1)
        a.poly(F, f"leg-front-{side}", "leg-front", [(s * 0.19, 0), (s * 0.226, 0), (s * 0.208, 0.448), (s * 0.154, 0.448)], "brown-black", 2)
        a.poly(P, f"stretcher-{side}", "stretcher", [(0.02, s * 0.182), (0.448, s * 0.182), (0.448, s * 0.218), (0.02, s * 0.218)], "brown-black", 0.9)
        a.poly(F, f"back-post-{side}", "back", [(s * 0.046, 0.445), (s * 0.086, 0.445), (s * 0.136, 0.79), (s * 0.1, 0.79)], "brown-black", 3)
        a.poly(P, f"leg-rear-{side}", "leg-rear", arc(0.004, s * 0.208, 0.02, 0.02, n=6), "brown-black", 1)
        a.poly(P, f"leg-front-{side}", "leg-front", arc(0.452, s * 0.208, 0.02, 0.02, n=6), "brown-black", 1)
    a.poly(F, "seat", "seat", [(-0.213, 0.42), (0.213, 0.42), (0.192, 0.476), (-0.192, 0.476)], "teal-flat", 4)
    a.poly(F, "back-shell", "back", [(0.0, 0.862), (0.12, 0.882), (0.2, 0.84), (0.2, 0.74), (0.15, 0.65), (0.07, 0.63), (0.0, 0.652), (-0.07, 0.63), (-0.15, 0.65), (-0.2, 0.74), (-0.2, 0.84), (-0.12, 0.882)], "mustard-flat", 5)
    pad = [(-0.16, -0.21), (-0.213, -0.1), (-0.205, 0.16), (-0.12, 0.214), (0.12, 0.214), (0.205, 0.16), (0.213, -0.1), (0.16, -0.21)]
    a.poly(P, "seat", "seat", [(0.26 + x, z) for z, x in pad], "teal-flat", 2)
    wing = [(-0.018, 0.0), (-0.006, 0.11), (0.012, 0.198), (0.058, 0.198), (0.056, 0.11), (0.05, 0.0)]
    a.poly(P, "back-shell", "back", wing + [(x, -y) for x, y in reversed(wing)][1:-1], "mustard-flat", 3)
    a.write(
        {
            "essence": {"en": "Atomic-age café chair as a stencil of 4 mm: splayed dark legs, a teal cushion, a mustard kidney on two posts.", "de": "Caféstuhl des Atomzeitalters als Schablone von 4 mm: gespreizte dunkle Beine, petrolfarbenes Kissen, senfgelbe Niere auf zwei Stützen."},
            "proportions": {"en": "Seat height, depth, width and overall height as measured; legs drawn 54 to 36 mm, stretchers and posts 36 to 40 mm, the back shell 36 mm thick so they print at 0.18 mm.", "de": "Sitzhöhe, Tiefe, Breite und Gesamthöhe wie gemessen; Beine 54 bis 36 mm gezeichnet, Zargen und Stützen 36 bis 40 mm, die Lehnenschale 36 mm dick, damit sie mit 0,18 mm drucken."},
            "simplified": {"en": "Against 1:100: front and rear legs splay alike and cover each other in the front view, the kidney is twelve straight cuts, the pad an octagon in plan; every ink solid.", "de": "Gegenüber 1:100: Vorder- und Hinterbeine spreizen gleich und decken sich in der Vorderansicht, die Niere besteht aus zwölf geraden Schnitten, das Polster ist im Grundriss ein Achteck; jede Farbe im Vollton."},
            "omitted": {"en": "Halftone, welt, buttons, screws and glides.", "de": "Raster, Keder, Knöpfe, Schrauben und Gleiter."},
        }
    )
    b = Bench(ASSET, FOLDER, 200)
    for side, s in SIDES:
        b.lathe(f"leg-rear-{side}", "leg-rear", (0.002, 0.0, s * 0.208), (0.06, 0.445, s * 0.181), [(0, 0), (0, 0.018), (0.45, 0.027), (0.45, 0)], "brown-black", "steel-tube")
        b.lathe(f"leg-front-{side}", "leg-front", (0.453, 0.0, s * 0.208), (0.435, 0.448, s * 0.181), [(0, 0), (0, 0.018), (0.45, 0.027), (0.45, 0)], "brown-black", "steel-tube")
        b.rod(f"stretcher-{side}", "stretcher", (0.02, 0.15, s * 0.2), (0.448, 0.15, s * 0.2), 0.018, 0.018, "brown-black", "steel-tube")
        b.lathe_local(f"back-post-{side}", "back", (0.0, 0.0, s * 0.066), (0.36, -0.008, s * 0.118), [(0, 0), (0, 0.02), (0.36, 0.018), (0.36, 0)], "brown-black", "steel-tube")
        lobe = [(-0.004, 0.42), (0.12, 0.441), (0.2, 0.4), (0.2, 0.3), (0.15, 0.207), (0.07, 0.187), (-0.004, 0.21)]
        b.plate_local(f"back-shell-{side}", "back", "zx", [(s * w, u) for w, u in lobe], -0.018, 0.018, "mustard-flat", "beech-timber", transform={"rotation": about(s * 8), "translation": [0, 0.002, 0]})
    b.plate("seat", "seat", "zx", pad, 0.42, 0.476, "teal-flat", "beech-timber", taper=(1, 0.9), at=(0.26, 0, 0))
    b.write(
        {
            "essence": {"en": "The stencil chair in the round: four stout turned tapers, a bevelled octagonal cushion, a kidney of two flat lobes on two posts.", "de": "Der Schablonenstuhl als Körper: vier kräftige gedrechselte Kegel, ein gefastes achteckiges Kissen, eine Niere aus zwei ebenen Lappen auf zwei Stützen."},
            "proportions": {"en": "As the drawing of 1:200: legs 54 to 36 mm, stretchers 36 mm, posts 40 to 36 mm, back lobes 36 mm thick and turned 8 degrees each.", "de": "Wie die Zeichnung 1:200: Beine 54 bis 36 mm, Zargen 36 mm, Stützen 40 bis 36 mm, Lehnenlappen 36 mm dick und je 8 Grad gedreht."},
            "simplified": {"en": "Against 1:100: front and rear legs splay alike, straight-cut outlines, everything thickened to the printable minimum.", "de": "Gegenüber 1:100: Vorder- und Hinterbeine spreizen gleich, gerade geschnittene Umrisse, alles auf das druckbare Minimum verstärkt."},
            "omitted": {"en": "Buttons, welt, screws and glides.", "de": "Knöpfe, Keder, Schrauben und Gleiter."},
        }
    )


def pictogram():
    a = Atelier(ASSET, FOLDER, 500, pen=0.07)
    a.poly(E, "leg-rear", "leg-rear", [(0.004, -0.07), (0.424, -0.08), (0.424, 0.02), (0.004, 0.01)], "brown-black", 1, world=False)
    a.poly(E, "leg-front", "leg-front", [(0.001, -0.015), (0.421, -0.025), (0.421, 0.075), (0.001, 0.065)], "brown-black", 1.1, world=False)
    a.poly(E, "back-post", "back", [(-0.02, -0.07), (0.25, -0.07), (0.25, 0.01), (-0.02, 0.01)], "brown-black", 1.2, world=False)
    a.poly(E, "seat", "seat", [(0.04, 0.4), (0.474, 0.4), (0.474, 0.48), (0.04, 0.48)], "teal-flat", 2)
    a.poly(E, "back-shell", "back", [(0.19, -0.07), (0.44, -0.07), (0.44, 0.01), (0.19, 0.01)], "mustard-flat", 3, world=False)
    for side, s in SIDES:
        a.poly(F, f"leg-rear-{side}", "leg-rear", [(s * 0.125, 0), (s * 0.205, 0), (s * 0.2, 0.416), (s * 0.1, 0.416)], "brown-black", 1)
        a.poly(F, f"leg-front-{side}", "leg-front", [(s * 0.125, 0), (s * 0.205, 0), (s * 0.2, 0.42), (s * 0.1, 0.42)], "brown-black", 2)
        a.poly(P, f"leg-rear-{side}", "leg-rear", arc(0.03, s * 0.165, 0.04, 0.04, n=6), "brown-black", 1)
        a.poly(P, f"leg-front-{side}", "leg-front", arc(0.43, s * 0.165, 0.04, 0.04, n=6), "brown-black", 1)
    a.poly(F, "back-post", "back", [(-0.06, 0.44), (0.06, 0.44), (0.13, 0.69), (-0.13, 0.69)], "brown-black", 3)
    a.poly(F, "seat", "seat", [(-0.214, 0.4), (0.214, 0.4), (0.214, 0.48), (-0.214, 0.48)], "teal-flat", 4)
    a.poly(F, "back-shell", "back", [(0.0, 0.855), (0.13, 0.88), (0.21, 0.82), (0.19, 0.69), (0.09, 0.635), (0.0, 0.66), (-0.09, 0.635), (-0.19, 0.69), (-0.21, 0.82), (-0.13, 0.88)], "mustard-flat", 5)
    a.poly(P, "seat", "seat", [(0.04, -0.17), (0.1, -0.214), (0.42, -0.214), (0.474, -0.16), (0.474, 0.16), (0.42, 0.214), (0.1, 0.214), (0.04, 0.17)], "teal-flat", 2)
    a.poly(P, "back-shell", "back", [(-0.011, -0.21), (0.103, -0.21), (0.103, 0.21), (-0.011, 0.21)], "mustard-flat", 3)
    a.write(
        {
            "essence": {"en": "Atomic-age café chair as a pictogram of 1.8 mm: two dark splayed legs per view, a teal slab, a mustard kidney on a dark wedge.", "de": "Caféstuhl des Atomzeitalters als Piktogramm von 1,8 mm: zwei dunkle gespreizte Beine je Ansicht, eine petrolfarbene Platte, eine senfgelbe Niere auf einem dunklen Keil."},
            "proportions": {"en": "Seat height, depth, width and overall height as measured; legs drawn 100 to 80 mm, pad, post wedge and back 80 mm thick so they print at 0.16 mm.", "de": "Sitzhöhe, Tiefe, Breite und Gesamthöhe wie gemessen; Beine 100 bis 80 mm gezeichnet, Polster, Stützenkeil und Lehne 80 mm dick, damit sie mit 0,16 mm drucken."},
            "simplified": {"en": "Against 1:200: the two posts are one wedge, the back is one flat kidney plate (a bar in plan), the pad a plain slab, the legs stand under the pad and show in plan only when the chair tilts; three inks, all solid.", "de": "Gegenüber 1:200: die beiden Stützen sind ein Keil, die Lehne ist eine ebene Nierenplatte (im Grundriss ein Balken), das Polster eine einfache Platte, die Beine stehen unter dem Polster und erscheinen im Grundriss erst, wenn der Stuhl kippt; drei Farben, alle im Vollton."},
            "omitted": {"en": "Stretchers, the bend of the back, every bevel and fitting.", "de": "Zargen, die Biegung der Lehne, jede Fase und jedes Beschlagteil."},
        }
    )
    b = Bench(ASSET, FOLDER, 500)
    for side, s in SIDES:
        b.lathe(f"leg-rear-{side}", "leg-rear", (0.03, 0.0, s * 0.165), (0.086, 0.416, s * 0.15), [(0, 0), (0, 0.04), (0.42, 0.05), (0.42, 0)], "brown-black", "steel-tube")
        b.lathe(f"leg-front-{side}", "leg-front", (0.43, 0.0, s * 0.165), (0.412, 0.42, s * 0.15), [(0, 0), (0, 0.04), (0.42, 0.05), (0.42, 0)], "brown-black", "steel-tube")
    b.plate_local("back-post", "back", "zx", [(-0.06, -0.02), (0.06, -0.02), (0.13, 0.25), (-0.13, 0.25)], -0.07, 0.01, "brown-black", "steel-tube")
    b.plate_local("back-shell", "back", "zx", [(0.0, 0.414), (0.13, 0.44), (0.21, 0.38), (0.19, 0.248), (0.09, 0.19), (0.0, 0.217), (-0.09, 0.19), (-0.19, 0.248), (-0.21, 0.38), (-0.13, 0.44)], -0.07, 0.01, "mustard-flat", "beech-timber")
    b.plate("seat", "seat", "zx", [(-0.17, 0.04), (-0.214, 0.1), (-0.214, 0.42), (-0.16, 0.474), (0.16, 0.474), (0.214, 0.42), (0.214, 0.1), (0.17, 0.04)], 0.4, 0.48, "teal-flat", "beech-timber")
    b.write(
        {
            "essence": {"en": "The pictogram chair in the round: four stout tapers under a slab, a kidney plate on one wedge; seven solids.", "de": "Der Piktogrammstuhl als Körper: vier kräftige Kegel unter einer Platte, eine Nierenplatte auf einem Keil; sieben Körper."},
            "proportions": {"en": "As the drawing of 1:500: legs 100 to 80 mm, pad, wedge and back plate 80 mm thick.", "de": "Wie die Zeichnung 1:500: Beine 100 bis 80 mm, Polster, Keil und Lehnenplatte 80 mm dick."},
            "simplified": {"en": "Against 1:200: one post wedge, one flat back plate, no stretchers, no bevels.", "de": "Gegenüber 1:200: ein Stützenkeil, eine ebene Lehnenplatte, keine Zargen, keine Fasen."},
            "omitted": {"en": "Stretchers, the bend of the back and every fitting.", "de": "Zargen, die Biegung der Lehne und jedes Beschlagteil."},
        }
    )


if __name__ == "__main__":
    makers = {"100": poster, "200": stencil, "500": pictogram}
    for name in sys.argv[1:] or list(makers):
        makers[name]()
