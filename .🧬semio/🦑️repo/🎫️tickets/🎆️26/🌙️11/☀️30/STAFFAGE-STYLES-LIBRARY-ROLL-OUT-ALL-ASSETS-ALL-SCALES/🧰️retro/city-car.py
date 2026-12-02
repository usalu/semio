"""🚗 Retro city car at 1:100, 1:200 and 1:500: every number set by hand per scale (rest-pose world metres: x ahead, y up, z left; lids in the frame of their hinge bone).

Run: python3 city-car.py [100 200 500]
"""
import sys

from board import Atelier, Bench, arc, bez, blob, flip, pts

ASSET, FOLDER = "city-car", "🚜️vehicles/city-car"
E, F, P = "elevation", "front", "plan"
ALL = f"{E} {F} {P}"
SIDES = (("l", 1), ("r", -1))
AXLES = (("f", 1.15), ("r", -1.3))


def wheel(b, id, end, s, profile, swatch, material, role="body"):
    b.add(f"{id}-{end}{'l' if s > 0 else 'r'}", "revolve", f"wheel-{end}", swatch, material, role, {"profile": pts(profile), "axis": [0, 0, s], "origin": [0, 0, s * 0.8675]})


def poster():
    a = Atelier(ASSET, FOLDER, 100)
    hull = [(-1.93, 0.36)] + bez((-1.93, 0.36), (-1.955, 0.55), (-1.95, 0.8), (-1.86, 0.885), 5) + [(-1.86, 0.885), (0.95, 0.955)] + bez((0.95, 0.955), (1.45, 0.93), (1.9, 0.82), (1.95, 0.51), 7) + [(1.95, 0.51), (1.9, 0.33), (1.8, 0.24), (1.52, 0.19)] + arc(1.15, 0.3, 0.37, 0.37, 0, 180, 10) + [(0.78, 0.19), (-0.93, 0.19)] + arc(-1.3, 0.3, 0.37, 0.37, 0, 180, 10) + [(-1.67, 0.19), (-1.86, 0.25)]
    a.poly(E, "hull", "chassis", hull, "burnt-orange", 2)
    cabin = [(0.97, 0.95)] + bez((0.97, 0.95), (0.72, 1.25), (0.55, 1.44), (0.3, 1.47), 6) + bez((0.3, 1.47), (-0.3, 1.51), (-1.0, 1.5), (-1.5, 1.44), 7) + [(-1.5, 1.44), (-1.89, 0.895), (-1.89, 0.8), (0.97, 0.8)]
    a.poly(E, "cabin", "chassis", cabin, "cream", 1.5, role="detail")
    a.poly(E, "window-front", "chassis", [(0.8, 0.97)] + bez((0.8, 0.97), (0.62, 1.2), (0.48, 1.36), (0.3, 1.385), 5) + [(0.3, 1.385), (-0.26, 1.4), (-0.26, 0.97)], "teal", 3, role="glazing")
    a.poly(E, "window-rear", "chassis", [(-0.38, 0.97), (-0.38, 1.4)] + bez((-0.38, 1.4), (-0.8, 1.4), (-1.1, 1.38), (-1.22, 1.33), 4) + [(-1.22, 1.33), (-1.4, 0.97)], "teal", 3, role="glazing")
    a.poly(E, "door-line", "chassis", [(-0.32, 0.955), (-0.32, 0.3)], "brown-black", 3.1, closed=False, role="detail", pen=0.1)
    a.poly(E, "flash", "chassis", [(1.6, 0.7), (-1.25, 0.66), (-1.6, 0.6), (1.6, 0.64)], "cream", 3.2)
    a.poly(E, "fin", "chassis", [(-1.38, 0.9), (-1.95, 1.0), (-1.92, 0.74), (-1.8, 0.8)], "burnt-orange-flat", 4.5, role="detail")
    a.poly(E, "tail-lamp", "chassis", [(-1.945, 0.975), (-1.89, 0.965), (-1.88, 0.8), (-1.93, 0.78)], "mustard-flat", 4.6, role="detail")
    a.poly(E, "headlamp", "chassis", arc(1.82, 0.7, 0.075, 0.1, n=10), "mustard-flat", 4.6, role="detail")
    a.poly(E, "bumper-front", "chassis", arc(1.885, 0.36, 0.065, 0.06, n=10), "cream", 4.7, role="detail")
    a.poly(E, "bumper-rear", "chassis", arc(-1.885, 0.36, 0.065, 0.06, n=10), "cream", 4.7, role="detail")
    a.slab(ALL, "bonnet-lid", "bonnet", [(0.02, -0.024), (0.88, -0.03), (0.91, -0.005), (0.6, 0.022), (0.02, 0.016)], -0.7, 0.7, "burnt-orange-flat", 2.6, world=False, role="detail")
    a.slab(ALL, "hatch-lid", "hatch", [(0.0, 0.0), (0.73, 0.0), (0.72, 0.055), (0.0, 0.055)], -0.6, 0.6, "cream", (2.6, 1.4, 2.6), world=False, role="detail")
    a.slab(ALL, "hatch-window", "hatch", [(0.08, 0.0), (0.46, 0.0), (0.46, 0.055), (0.08, 0.055)], -0.5, 0.5, "teal", (2.7, 1.45, 2.7), world=False, role="glazing")
    for end, x in AXLES:
        a.poly(E, f"tyre-{end}", f"wheel-{end}", arc(0, 0, 0.3, 0.3, n=20), "brown-black", 5, world=False)
        a.poly(E, f"whitewall-{end}", f"wheel-{end}", arc(0, 0, 0.215, 0.215, n=16), "cream", 5.1, world=False)
        a.poly(E, f"hubcap-{end}", f"wheel-{end}", arc(0, 0, 0.125, 0.125, n=12), "mustard-flat", 5.2, world=False)
        for side, s in SIDES:
            x0, x1 = sorted((s * 0.775, s * 0.96))
            a.poly(F, f"tyre-{end}{side}", f"axle-{end}", [(x0, 0.04), (x0 + 0.04, 0), (x1 - 0.04, 0), (x1, 0.04), (x1, 0.56), (x1 - 0.04, 0.6), (x0 + 0.04, 0.6), (x0, 0.56)], "brown-black", 0.6 if end == "f" else 0.5)
            a.poly(P, f"tyre-{end}{side}", f"axle-{end}", [(x - 0.3, x0), (x + 0.3, x0), (x + 0.3, x1), (x - 0.3, x1)], "brown-black", 0.5)
    a.poly(F, "hull", "chassis", blob([(-0.9, 0.24), (-0.6, 0.19), (0.6, 0.19), (0.9, 0.24), (0.95, 0.5), (0.93, 0.8), (0.82, 0.93), (0.0, 0.955), (-0.82, 0.93), (-0.93, 0.8), (-0.95, 0.5)], 4, 0.4), "burnt-orange", 2)
    cabin_f = [(-0.8, 0.93)] + bez((-0.8, 0.93), (-0.75, 1.25), (-0.68, 1.42), (-0.5, 1.48), 5) + bez((-0.5, 1.48), (-0.2, 1.505), (0.2, 1.505), (0.5, 1.48), 4) + bez((0.5, 1.48), (0.68, 1.42), (0.75, 1.25), (0.8, 0.93), 5, last=True)
    a.poly(F, "cabin", "chassis", cabin_f, "cream", 1.5, role="detail")
    a.poly(F, "windscreen", "chassis", [(-0.69, 0.99), (0.69, 0.99)] + bez((0.69, 0.99), (0.66, 1.25), (0.6, 1.4), (0.5, 1.4), 4) + [(0.5, 1.4), (-0.5, 1.4)] + bez((-0.5, 1.4), (-0.6, 1.4), (-0.66, 1.25), (-0.69, 0.99), 4), "teal", 3, role="glazing")
    a.poly(F, "grille", "chassis", arc(0, 0.53, 0.44, 0.065, n=14), "cream", 4, role="detail")
    a.poly(F, "bumper-front", "chassis", arc(0, 0.36, 0.8, 0.06, n=16), "cream", 4.4, role="detail")
    for side, s in SIDES:
        a.poly(F, f"headlamp-{side}", "chassis", arc(s * 0.62, 0.7, 0.105, 0.105, n=12), "mustard-flat", 4.2, role="detail")
        a.poly(F, f"fin-{side}", "chassis", [(s * 0.8, 0.9), (s * 0.9, 1.0), (s * 0.93, 0.8)], "burnt-orange-flat", 1.2, role="detail")
        a.poly(P, f"fin-{side}", "chassis", [(-1.38, s * 0.86), (-1.95, s * 0.91), (-1.92, s * 0.8)], "burnt-orange-flat", 3.4, role="detail")
        a.poly(P, f"headlamp-{side}", "chassis", arc(1.76, s * 0.62, 0.1, 0.09, n=10), "mustard-flat", 3.5, role="detail")
    half = [(-1.95, 0.0), (-1.94, 0.62), (-1.88, 0.87), (-1.5, 0.93), (-0.3, 0.95), (0.95, 0.93), (1.55, 0.86), (1.86, 0.64), (1.95, 0.3), (1.95, 0.0)]
    a.poly(P, "hull", "chassis", blob(half + flip(half)[1:-1], 4, 0.42), "burnt-orange", 2)
    a.poly(P, "bumper-front", "chassis", arc(1.885, 0, 0.065, 0.8, n=16), "cream", 1.8, role="detail")
    a.poly(P, "bumper-rear", "chassis", arc(-1.885, 0, 0.065, 0.84, n=16), "cream", 1.8, role="detail")
    a.poly(P, "glasshouse", "chassis", blob([(-1.8, 0.0), (-1.72, 0.6), (-1.5, 0.76), (-0.3, 0.8), (0.6, 0.76), (0.93, 0.6), (0.97, 0.0), (0.93, -0.6), (0.6, -0.76), (-0.3, -0.8), (-1.5, -0.76), (-1.72, -0.6)], 4, 0.4), "teal", 3, role="glazing")
    roof = [(-1.5, 0.0), (-1.5, 0.5), (-1.35, 0.62), (-0.3, 0.64), (0.25, 0.6), (0.43, 0.45), (0.46, 0.0)]
    a.poly(P, "roof", "chassis", blob(roof + flip(roof)[1:-1], 4, 0.4), "cream", 3.2, role="detail")
    a.write(
        {
            "essence": {"en": "Finned bubble car as a poster cut-out: burnt-orange hull with round arches and tail fins, cream cabin, roof and bumpers, teal glass, a cream speed flash, whitewall tyres with mustard hubcaps.", "de": "Kugelauto mit Flossen als Plakatschnitt: gebranntoranger Rumpf mit runden Radhäusern und Heckflossen, cremefarbene Kabine, Dach und Stossstangen, petrolfarbenes Glas, cremefarbener Zierstreifen, Weisswandreifen mit senfgelben Radkappen."},
            "proportions": {"en": "Length 3.9 m, width 1.9 m, height 1.5 m, wheelbase and tyre diameter as measured; bonnet and tailgate are swept plates on their hinges.", "de": "Länge 3,9 m, Breite 1,9 m, Höhe 1,5 m, Radstand und Reifendurchmesser wie gemessen; Motorhaube und Heckklappe sind gezogene Platten an ihren Scharnieren."},
            "simplified": {"en": "Against 1:50: bumpers are plain oval bars, the grille is one cream oval without ruling, lamps and hubcaps are solid mustard, the door line is the one open stroke left.", "de": "Gegenüber 1:50: die Stossstangen sind einfache ovale Stäbe, der Kühlergrill ist ein cremefarbenes Oval ohne Linienraster, Leuchten und Radkappen sind Vollton-Senfgelb, die Türfuge ist der einzige verbliebene offene Strich."},
            "omitted": {"en": "Hub stars, door handle, wiper, the halftone of the sill and the ruled tint of the grille; mirrors, exhaust, number plates.", "de": "Radkappensterne, Türgriff, Scheibenwischer, der Raster am Schweller und das Linienraster des Kühlergrills; Spiegel, Auspuff, Nummernschilder."},
        }
    )
    b = Bench(ASSET, FOLDER, 100)
    b.along("hull", "chassis", [(-1.95, 0.56, 0.17, 0.64, 4), (-1.86, 0.57, 0.31, 0.89, 5), (-1.5, 0.55, 0.355, 0.93, 5), (-0.3, 0.56, 0.37, 0.95, 5), (0.95, 0.573, 0.382, 0.93, 5), (1.5, 0.54, 0.345, 0.87, 4.5), (1.8, 0.52, 0.28, 0.72, 3.5), (1.93, 0.51, 0.16, 0.42, 2.5), (1.95, 0.51, 0.08, 0.18, 2)], "burnt-orange", "paint", fine=2)
    for end, cx, face in (("f", 1.15, 0.925), ("r", -1.3, 0.95)):
        b.plate(f"wheel-well-{end}", "chassis", "xy", arc(cx, 0.3, 0.37, 0.37, 0, 180, 10) + [(cx - 0.37, 0.27), (cx + 0.37, 0.27)], -face, face, "brown-black", "plastic-trim")
    b.along("glasshouse", "chassis", [(0.97, 0.93, 0.05, 0.66, 4), (0.7, 1.04, 0.2, 0.75, 4), (0.3, 1.12, 0.31, 0.8, 4), (-1.3, 1.12, 0.32, 0.78, 4), (-1.55, 1.04, 0.25, 0.75, 4), (-1.82, 0.85, 0.05, 0.62, 4)], "teal", "glass", role="glazing", fine=2)
    b.along("roof", "chassis", [(0.45, 1.44, 0.02, 0.44, 2.5), (0.2, 1.447, 0.045, 0.6, 2.5), (-0.5, 1.447, 0.052, 0.64, 2.5), (-1.35, 1.44, 0.05, 0.63, 2.5), (-1.5, 1.425, 0.03, 0.56, 2.5)], "cream", "paint", role="detail", fine=2)
    b.along("pillar-b", "chassis", [(-0.38, 1.13, 0.33, 0.807, 4), (-0.26, 1.13, 0.33, 0.807, 4)], "cream", "paint", role="detail")
    b.along("flash", "chassis", [(-1.84, 0.62, 0.006, 0.905, 6), (-1.2, 0.64, 0.02, 0.944, 6), (-0.3, 0.66, 0.03, 0.958, 6), (0.95, 0.67, 0.03, 0.938, 6), (1.4, 0.67, 0.03, 0.895, 6), (1.62, 0.67, 0.01, 0.85, 6)], "cream", "paint")
    for side, s in SIDES:
        z0, z1 = sorted((s * 0.83, s * 0.91))
        b.plate(f"fin-{side}", "chassis", "xy", [(-1.3, 0.8), (-1.95, 1.0), (-1.92, 0.7), (-1.5, 0.7)], z0, z1, "burnt-orange-flat", "paint", role="detail")
        z0, z1 = sorted((s * 0.815, s * 0.925))
        b.plate(f"tail-lamp-{side}", "chassis", "xy", [(-1.945, 0.975), (-1.89, 0.965), (-1.88, 0.8), (-1.93, 0.78)], z0, z1, "mustard-flat", "glass", role="detail")
        b.ball(f"headlamp-{side}", "chassis", (1.8, 0.7, s * 0.62), (0.09, 0.105, 0.105), "mustard-flat", "glass", role="detail")
    b.ball("bumper-front", "chassis", (1.885, 0.36, 0), (0.065, 0.06, 0.8), "cream", "alloy", role="detail")
    b.ball("bumper-rear", "chassis", (-1.885, 0.36, 0), (0.065, 0.06, 0.84), "cream", "alloy", role="detail")
    b.ball("grille", "chassis", (1.885, 0.53, 0), (0.06, 0.065, 0.44), "cream", "alloy", role="detail")
    b.plate_local("bonnet-lid", "bonnet", "zx", [(-0.7, 0.02), (-0.7, 0.45), (-0.6, 0.75), (-0.35, 0.9), (0.35, 0.9), (0.6, 0.75), (0.7, 0.45), (0.7, 0.02)], -0.028, 0.02, "burnt-orange-flat", "paint", role="detail", taper=(1, 0.97))
    b.plate_local("hatch-lid", "hatch", "xy", [(0.0, 0.0), (0.73, 0.0), (0.72, 0.055), (0.0, 0.055)], -0.6, 0.6, "cream", "paint", role="detail")
    b.plate_local("hatch-window", "hatch", "xy", [(0.08, -0.008), (0.46, -0.008), (0.46, 0.03), (0.08, 0.03)], -0.5, 0.5, "teal", "glass", role="glazing")
    for end, _ in AXLES:
        for _, s in SIDES:
            wheel(b, "tyre", end, s, [(-0.0925, 0), (-0.0925, 0.255), (-0.07, 0.3), (0.07, 0.3), (0.0925, 0.255), (0.0925, 0)], "brown-black", "rubber")
            wheel(b, "whitewall", end, s, [(0.08, 0), (0.08, 0.215), (0.1, 0.215), (0.1, 0)], "cream", "rubber")
            wheel(b, "hubcap", end, s, [(0.095, 0), (0.095, 0.125), (0.112, 0.08), (0.118, 0)], "mustard-flat", "alloy")
    b.write(
        {
            "essence": {"en": "The poster car in the round: one soft burnt-orange hull, a teal glass canopy under a cream floating roof, two tail fins with mustard lamps, pontoon headlamps, bullet bumpers and whitewall wheels in dark round arches.", "de": "Das Plakatauto als Körper: ein weicher gebranntoranger Rumpf, eine petrolfarbene Glaskuppel unter schwebendem cremefarbenem Dach, zwei Heckflossen mit senfgelben Leuchten, Pontonscheinwerfer, Zigarrenstossstangen und Weisswandräder in dunklen runden Radhäusern."},
            "proportions": {"en": "Length 3.9 m, body width 1.9 m, height 1.5 m as the drawing of 1:100; wheels stand in front of the round body; bonnet and tailgate on their hinges.", "de": "Länge 3,9 m, Karosseriebreite 1,9 m, Höhe 1,5 m wie die Zeichnung 1:100; die Räder stehen vor dem runden Körper; Motorhaube und Heckklappe an ihren Scharnieren."},
            "simplified": {"en": "Against 1:50: the hull has nine stations instead of twelve, each bumper is one long ellipsoid instead of three bars, only the B pillar remains, the wheels have no star.", "de": "Gegenüber 1:50: der Rumpf hat neun statt zwölf Spanten, jede Stossstange ist ein langes Ellipsoid statt dreier Stäbe, nur die B-Säule bleibt, die Räder haben keinen Stern."},
            "omitted": {"en": "Door line and handles, C pillar, hub stars; print effects; mirrors, exhaust, number plates.", "de": "Türfuge und Griffe, C-Säule, Radkappensterne; Druckeffekte; Spiegel, Auspuff, Nummernschilder."},
        }
    )


def stencil():
    a = Atelier(ASSET, FOLDER, 200)
    hull = [(-1.93, 0.36), (-1.95, 0.7), (-1.84, 0.885), (0.95, 0.955), (1.5, 0.9), (1.82, 0.78), (1.95, 0.52), (1.9, 0.33), (1.78, 0.24), (1.52, 0.19)] + arc(1.15, 0.3, 0.37, 0.37, 0, 180, 6) + [(0.78, 0.19), (-0.93, 0.19)] + arc(-1.3, 0.3, 0.37, 0.37, 0, 180, 6) + [(-1.67, 0.19), (-1.86, 0.25)]
    a.poly(E, "hull", "chassis", hull, "burnt-orange", 2)
    a.poly(E, "cabin", "chassis", [(0.97, 0.9), (0.72, 1.24), (0.5, 1.44), (0.2, 1.495), (-1.0, 1.5), (-1.5, 1.44), (-1.86, 0.9)], "cream", 1.5, role="detail")
    a.poly(E, "window", "chassis", [(0.8, 0.98), (0.58, 1.25), (0.38, 1.38), (-1.15, 1.38), (-1.38, 0.98)], "teal", 3, role="glazing")
    a.poly(E, "flash", "chassis", [(1.6, 0.71), (-1.3, 0.67), (-1.6, 0.6), (1.6, 0.63)], "cream", 3.2)
    a.poly(E, "fin", "chassis", [(-1.36, 0.9), (-1.95, 1.0), (-1.92, 0.74), (-1.8, 0.8)], "burnt-orange-flat", 4.5, role="detail")
    a.poly(E, "tail-lamp", "chassis", [(-1.95, 0.98), (-1.87, 0.965), (-1.87, 0.8), (-1.93, 0.78)], "mustard-flat", 4.6, role="detail")
    a.poly(E, "headlamp", "chassis", arc(1.81, 0.7, 0.085, 0.11, n=8), "mustard-flat", 4.6, role="detail")
    a.poly(E, "bumper-front", "chassis", arc(1.88, 0.36, 0.07, 0.065, n=8), "cream", 4.7, role="detail")
    a.poly(E, "bumper-rear", "chassis", arc(-1.88, 0.36, 0.07, 0.065, n=8), "cream", 4.7, role="detail")
    a.slab(ALL, "bonnet-lid", "bonnet", [(0.02, -0.03), (0.9, -0.03), (0.9, 0.0), (0.6, 0.025), (0.02, 0.025)], -0.7, 0.7, "burnt-orange-flat", 2.6, world=False, role="detail")
    a.slab(ALL, "hatch-lid", "hatch", [(0.0, 0.0), (0.73, 0.0), (0.72, 0.06), (0.0, 0.06)], -0.6, 0.6, "cream", (2.6, 1.4, 2.6), world=False, role="detail")
    for end, x in AXLES:
        a.poly(E, f"tyre-{end}", f"wheel-{end}", arc(0, 0, 0.3, 0.3, n=14), "brown-black", 5, world=False)
        a.poly(E, f"hubcap-{end}", f"wheel-{end}", arc(0, 0, 0.14, 0.14, n=10), "mustard-flat", 5.2, world=False)
        for side, s in SIDES:
            x0, x1 = sorted((s * 0.775, s * 0.96))
            a.poly(F, f"tyre-{end}{side}", f"axle-{end}", [(x0, 0.0), (x1, 0.0), (x1, 0.6), (x0, 0.6)], "brown-black", 0.6 if end == "f" else 0.5)
            a.poly(P, f"tyre-{end}{side}", f"axle-{end}", [(x - 0.3, x0), (x + 0.3, x0), (x + 0.3, x1), (x - 0.3, x1)], "brown-black", 0.5)
    a.poly(F, "hull", "chassis", [(-0.88, 0.22), (-0.6, 0.19), (0.6, 0.19), (0.88, 0.22), (0.95, 0.5), (0.93, 0.82), (0.8, 0.93), (0.0, 0.955), (-0.8, 0.93), (-0.93, 0.82), (-0.95, 0.5)], "burnt-orange", 2)
    a.poly(F, "cabin", "chassis", [(-0.8, 0.93), (-0.74, 1.3), (-0.6, 1.46), (-0.3, 1.5), (0.3, 1.5), (0.6, 1.46), (0.74, 1.3), (0.8, 0.93)], "cream", 1.5, role="detail")
    a.poly(F, "windscreen", "chassis", [(-0.69, 0.99), (0.69, 0.99), (0.64, 1.3), (0.52, 1.4), (-0.52, 1.4), (-0.64, 1.3)], "teal", 3, role="glazing")
    a.poly(F, "bumper-front", "chassis", arc(0, 0.36, 0.8, 0.065, n=12), "cream", 4.4, role="detail")
    for side, s in SIDES:
        a.poly(F, f"headlamp-{side}", "chassis", arc(s * 0.62, 0.7, 0.11, 0.11, n=8), "mustard-flat", 4.2, role="detail")
        a.poly(F, f"fin-{side}", "chassis", [(s * 0.8, 0.9), (s * 0.9, 1.0), (s * 0.93, 0.8)], "burnt-orange-flat", 1.2, role="detail")
        a.poly(P, f"fin-{side}", "chassis", [(-1.36, s * 0.86), (-1.95, s * 0.91), (-1.92, s * 0.8)], "burnt-orange-flat", 3.4, role="detail")
        a.poly(P, f"headlamp-{side}", "chassis", arc(1.76, s * 0.62, 0.1, 0.1, n=8), "mustard-flat", 3.5, role="detail")
    half = [(-1.95, 0.0), (-1.95, 0.6), (-1.86, 0.88), (-1.4, 0.94), (-0.3, 0.95), (0.95, 0.93), (1.55, 0.85), (1.85, 0.62), (1.95, 0.25), (1.95, 0.0)]
    a.poly(P, "hull", "chassis", half + flip(half)[1:-1], "burnt-orange", 2)
    a.poly(P, "bumper-front", "chassis", arc(1.88, 0, 0.07, 0.8, n=12), "cream", 1.8, role="detail")
    a.poly(P, "bumper-rear", "chassis", arc(-1.88, 0, 0.07, 0.84, n=12), "cream", 1.8, role="detail")
    glass = [(-1.8, 0.0), (-1.72, 0.62), (-1.45, 0.78), (-0.3, 0.8), (0.6, 0.76), (0.92, 0.6), (0.97, 0.0)]
    a.poly(P, "glasshouse", "chassis", glass + flip(glass)[1:-1], "teal", 3, role="glazing")
    roof = [(-1.5, 0.0), (-1.5, 0.52), (-1.32, 0.63), (-0.3, 0.64), (0.25, 0.6), (0.44, 0.44), (0.46, 0.0)]
    a.poly(P, "roof", "chassis", roof + flip(roof)[1:-1], "cream", 3.2, role="detail")
    a.write(
        {
            "essence": {"en": "Finned bubble car as a stencil of 20 mm: burnt-orange hull with fins, cream cabin with one band of teal glass, a speed flash, mustard lamps and hubcaps on dark tyres.", "de": "Kugelauto mit Flossen als Schablone von 20 mm: gebranntoranger Rumpf mit Flossen, cremefarbene Kabine mit einem Band petrolfarbenen Glases, Zierstreifen, senfgelbe Leuchten und Radkappen auf dunklen Reifen."},
            "proportions": {"en": "Length 3.9 m, width 1.9 m, height 1.5 m, wheelbase and tyre diameter as measured; lids 55 to 60 mm thick, hubcaps 0.28 m so they print as dots of 1.4 mm.", "de": "Länge 3,9 m, Breite 1,9 m, Höhe 1,5 m, Radstand und Reifendurchmesser wie gemessen; Hauben 55 bis 60 mm dick, Radkappen 0,28 m, damit sie als Punkte von 1,4 mm drucken."},
            "simplified": {"en": "Against 1:100: the two side windows are one band of glass, hull, cabin and plan outlines are straight cuts, the whitewalls are gone into the tyres, the tailgate has no window; small parts are solid ink.", "de": "Gegenüber 1:100: die beiden Seitenfenster sind ein Glasband, Rumpf, Kabine und Grundrissumrisse sind gerade Schnitte, die Weisswände sind in den Reifen aufgegangen, die Heckklappe hat kein Fenster; kleine Teile sind Vollton."},
            "omitted": {"en": "Door line, grille, whitewalls, tailgate window, B pillar; mirrors, exhaust, number plates.", "de": "Türfuge, Kühlergrill, Weisswände, Heckklappenfenster, B-Säule; Spiegel, Auspuff, Nummernschilder."},
        }
    )
    b = Bench(ASSET, FOLDER, 200)
    b.along("hull", "chassis", [(-1.95, 0.56, 0.18, 0.66, 4), (-1.82, 0.57, 0.315, 0.9, 5), (-0.3, 0.56, 0.37, 0.95, 5), (1.0, 0.573, 0.38, 0.93, 5), (1.6, 0.535, 0.33, 0.84, 4), (1.85, 0.52, 0.25, 0.62, 3), (1.95, 0.51, 0.12, 0.3, 2.5)], "burnt-orange", "paint")
    for end, cx, face in (("f", 1.15, 0.925), ("r", -1.3, 0.95)):
        b.plate(f"wheel-well-{end}", "chassis", "xy", arc(cx, 0.3, 0.37, 0.37, 0, 180, 6) + [(cx - 0.37, 0.27), (cx + 0.37, 0.27)], -face, face, "brown-black", "plastic-trim")
    b.along("glasshouse", "chassis", [(0.97, 0.93, 0.05, 0.66, 4), (0.6, 1.08, 0.24, 0.76, 4), (0.25, 1.12, 0.32, 0.8, 4), (-1.3, 1.12, 0.32, 0.78, 4), (-1.82, 0.86, 0.06, 0.62, 4)], "teal", "glass", role="glazing")
    b.along("roof", "chassis", [(0.46, 1.44, 0.025, 0.44, 2.5), (0.2, 1.445, 0.05, 0.6, 2.5), (-1.3, 1.445, 0.055, 0.63, 2.5), (-1.5, 1.43, 0.03, 0.54, 2.5)], "cream", "paint", role="detail")
    b.along("flash", "chassis", [(-1.82, 0.63, 0.01, 0.908, 6), (-0.3, 0.665, 0.035, 0.958, 6), (1.0, 0.67, 0.035, 0.938, 6), (1.6, 0.67, 0.012, 0.85, 6)], "cream", "paint")
    for side, s in SIDES:
        z0, z1 = sorted((s * 0.83, s * 0.91))
        b.plate(f"fin-{side}", "chassis", "xy", [(-1.3, 0.8), (-1.95, 1.0), (-1.92, 0.7), (-1.5, 0.7)], z0, z1, "burnt-orange-flat", "paint", role="detail")
        z0, z1 = sorted((s * 0.815, s * 0.925))
        b.plate(f"tail-lamp-{side}", "chassis", "xy", [(-1.95, 0.98), (-1.87, 0.965), (-1.87, 0.8), (-1.93, 0.78)], z0, z1, "mustard-flat", "glass", role="detail")
        b.ball(f"headlamp-{side}", "chassis", (1.78, 0.7, s * 0.62), (0.11, 0.11, 0.11), "mustard-flat", "glass", role="detail")
    b.ball("bumper-front", "chassis", (1.88, 0.36, 0), (0.07, 0.065, 0.8), "cream", "alloy", role="detail")
    b.ball("bumper-rear", "chassis", (-1.88, 0.36, 0), (0.07, 0.065, 0.84), "cream", "alloy", role="detail")
    b.plate_local("bonnet-lid", "bonnet", "zx", [(-0.7, 0.02), (-0.7, 0.5), (-0.5, 0.82), (-0.3, 0.9), (0.3, 0.9), (0.5, 0.82), (0.7, 0.5), (0.7, 0.02)], -0.03, 0.025, "burnt-orange-flat", "paint", role="detail")
    b.plate_local("hatch-lid", "hatch", "xy", [(0.0, 0.0), (0.73, 0.0), (0.72, 0.06), (0.0, 0.06)], -0.6, 0.6, "cream", "paint", role="detail")
    for end, _ in AXLES:
        for _, s in SIDES:
            wheel(b, "tyre", end, s, [(-0.0925, 0), (-0.0925, 0.26), (-0.06, 0.3), (0.06, 0.3), (0.0925, 0.26), (0.0925, 0)], "brown-black", "rubber")
            wheel(b, "hubcap", end, s, [(0.08, 0), (0.08, 0.14), (0.115, 0.08), (0.12, 0)], "mustard-flat", "alloy")
    b.write(
        {
            "essence": {"en": "The stencil car in the round: a faceted burnt-orange hull, a glass canopy under a cream roof, fins with lamps, bullet bumpers, dark wheels with mustard caps.", "de": "Das Schablonenauto als Körper: ein facettierter gebranntoranger Rumpf, eine Glaskuppel unter cremefarbenem Dach, Flossen mit Leuchten, Zigarrenstossstangen, dunkle Räder mit senfgelben Kappen."},
            "proportions": {"en": "Length 3.9 m, width 1.9 m, height 1.5 m as the drawing of 1:200; lids 55 to 60 mm thick, hubcaps 0.28 m.", "de": "Länge 3,9 m, Breite 1,9 m, Höhe 1,5 m wie die Zeichnung 1:200; Hauben 55 bis 60 mm dick, Radkappen 0,28 m."},
            "simplified": {"en": "Against 1:100: hull of seven stations without fairing, no pillar, no grille, no whitewall, no tailgate window.", "de": "Gegenüber 1:100: Rumpf aus sieben Spanten ohne Straken, keine Säule, kein Kühlergrill, keine Weisswand, kein Heckklappenfenster."},
            "omitted": {"en": "Pillars, grille, whitewalls, tailgate window; mirrors, exhaust, number plates.", "de": "Säulen, Kühlergrill, Weisswände, Heckklappenfenster; Spiegel, Auspuff, Nummernschilder."},
        }
    )


def pictogram():
    a = Atelier(ASSET, FOLDER, 500, pen=0.1)
    hull = [(-1.93, 0.3), (-1.95, 1.0), (-1.4, 0.9), (0.95, 0.955), (1.8, 0.83), (1.95, 0.62), (1.95, 0.42), (1.86, 0.25), (1.5, 0.19), (-1.7, 0.19)]
    a.poly(E, "hull", "chassis", hull, "burnt-orange-flat", 2)
    a.poly(E, "cabin", "chassis", [(0.97, 0.9), (0.6, 1.36), (0.25, 1.5), (-1.1, 1.5), (-1.5, 1.42), (-1.84, 0.9)], "cream", 1.5, role="detail")
    a.poly(E, "window", "chassis", [(0.78, 0.98), (0.5, 1.3), (0.3, 1.38), (-1.15, 1.38), (-1.4, 0.98)], "teal-flat", 3, role="glazing")
    a.slab(ALL, "bonnet-lid", "bonnet", [(0.02, -0.04), (0.9, -0.04), (0.9, 0.04), (0.02, 0.04)], -0.7, 0.7, "burnt-orange-flat", 2.6, world=False)
    a.slab(ALL, "hatch-lid", "hatch", [(0.0, 0.0), (0.72, 0.0), (0.72, 0.08), (0.0, 0.08)], -0.6, 0.6, "cream", (2.6, 1.4, 2.6), world=False, role="detail")
    for end, x in AXLES:
        a.poly(E, f"tyre-{end}", f"wheel-{end}", arc(0, 0, 0.3, 0.3, n=10), "brown-black", 5, world=False)
        a.poly(E, f"hubcap-{end}", f"wheel-{end}", arc(0, 0, 0.14, 0.14, n=8), "mustard-flat", 5.2, world=False)
        for side, s in SIDES:
            x0, x1 = sorted((s * 0.76, s * 0.95))
            a.poly(F, f"tyre-{end}{side}", f"axle-{end}", [(x0, 0.0), (x1, 0.0), (x1, 0.6), (x0, 0.6)], "brown-black", 0.6 if end == "f" else 0.5)
            a.poly(P, f"tyre-{end}{side}", f"axle-{end}", [(x - 0.3, x0), (x + 0.3, x0), (x + 0.3, x1), (x - 0.3, x1)], "brown-black", 0.5)
    a.poly(F, "hull", "chassis", [(-0.86, 0.19), (0.86, 0.19), (0.95, 0.5), (0.91, 1.0), (0.82, 0.92), (0.0, 0.955), (-0.82, 0.92), (-0.91, 1.0), (-0.95, 0.5)], "burnt-orange-flat", 2)
    a.poly(F, "cabin", "chassis", [(-0.8, 0.93), (-0.72, 1.36), (-0.5, 1.5), (0.5, 1.5), (0.72, 1.36), (0.8, 0.93)], "cream", 1.5, role="detail")
    a.poly(F, "windscreen", "chassis", [(-0.68, 0.99), (0.68, 0.99), (0.6, 1.36), (-0.6, 1.36)], "teal-flat", 3, role="glazing")
    half = [(-1.95, 0.0), (-1.95, 0.91), (-1.3, 0.95), (0.95, 0.93), (1.6, 0.83), (1.95, 0.3), (1.95, 0.0)]
    a.poly(P, "hull", "chassis", half + flip(half)[1:-1], "burnt-orange-flat", 2)
    glass = [(-1.8, 0.0), (-1.7, 0.66), (-1.3, 0.79), (0.6, 0.77), (0.97, 0.5), (0.97, 0.0)]
    a.poly(P, "glasshouse", "chassis", glass + flip(glass)[1:-1], "teal-flat", 3, role="glazing")
    roof = [(-1.5, 0.0), (-1.5, 0.55), (-1.3, 0.64), (0.25, 0.6), (0.46, 0.4), (0.46, 0.0)]
    a.poly(P, "roof", "chassis", roof + flip(roof)[1:-1], "cream", 3.2, role="detail")
    a.write(
        {
            "essence": {"en": "Finned bubble car as a pictogram of 8 mm: a burnt-orange hull with a fin, a cream cabin with a teal glass band, two dark wheels with a mustard dot.", "de": "Kugelauto mit Flossen als Piktogramm von 8 mm: gebranntoranger Rumpf mit Flosse, cremefarbene Kabine mit petrolfarbenem Glasband, zwei dunkle Räder mit senfgelbem Punkt."},
            "proportions": {"en": "Length 3.9 m, width 1.9 m, height 1.5 m, wheelbase and tyre diameter as measured; the fin is part of the hull outline, the lids are drawn 80 mm thick so they print.", "de": "Länge 3,9 m, Breite 1,9 m, Höhe 1,5 m, Radstand und Reifendurchmesser wie gemessen; die Flosse ist Teil des Rumpfumrisses, die Hauben sind 80 mm dick gezeichnet, damit sie drucken."},
            "simplified": {"en": "Against 1:200: no arches (the wheels stand in front of the hull), the fin merged into the hull, no flash, no lamps, no bumpers; three inks and cream, all solid.", "de": "Gegenüber 1:200: keine Radhäuser (die Räder stehen vor dem Rumpf), die Flosse im Rumpf aufgegangen, kein Zierstreifen, keine Leuchten, keine Stossstangen; drei Farben und Creme, alle im Vollton."},
            "omitted": {"en": "Flash, lamps, bumpers, wheel arches, grille, door line.", "de": "Zierstreifen, Leuchten, Stossstangen, Radhäuser, Kühlergrill, Türfuge."},
        }
    )
    b = Bench(ASSET, FOLDER, 500)
    b.along("hull", "chassis", [(-1.95, 0.56, 0.2, 0.7, 4), (-1.7, 0.56, 0.35, 0.93, 5), (0.9, 0.572, 0.382, 0.95, 5), (1.6, 0.535, 0.345, 0.83, 4), (1.8, 0.53, 0.3, 0.7, 3.5), (1.95, 0.52, 0.1, 0.3, 2.5)], "burnt-orange-flat", "paint")
    b.along("glasshouse", "chassis", [(0.97, 0.93, 0.05, 0.66, 4), (0.4, 1.1, 0.3, 0.79, 4), (-1.3, 1.12, 0.32, 0.79, 4), (-1.82, 0.88, 0.06, 0.64, 4)], "teal-flat", "glass", role="glazing")
    b.along("roof", "chassis", [(0.46, 1.44, 0.03, 0.42, 2.5), (0.2, 1.44, 0.06, 0.6, 2.5), (-1.3, 1.44, 0.06, 0.64, 2.5), (-1.5, 1.42, 0.04, 0.55, 2.5)], "cream", "paint", role="detail")
    for side, s in SIDES:
        z0, z1 = sorted((s * 0.83, s * 0.91))
        b.plate(f"fin-{side}", "chassis", "xy", [(-1.3, 0.8), (-1.95, 1.0), (-1.93, 0.7), (-1.5, 0.7)], z0, z1, "burnt-orange-flat", "paint")
    b.plate_local("bonnet-lid", "bonnet", "zx", [(-0.7, 0.02), (-0.7, 0.6), (-0.4, 0.9), (0.4, 0.9), (0.7, 0.6), (0.7, 0.02)], -0.04, 0.04, "burnt-orange-flat", "paint")
    b.plate_local("hatch-lid", "hatch", "xy", [(0.0, 0.0), (0.72, 0.0), (0.72, 0.08), (0.0, 0.08)], -0.6, 0.6, "cream", "paint", role="detail")
    for end, _ in AXLES:
        for _, s in SIDES:
            b.add(f"tyre-{end}{'l' if s > 0 else 'r'}", "revolve", f"wheel-{end}", "brown-black", "rubber", "body", {"profile": pts([(-0.095, 0), (-0.095, 0.3), (0.095, 0.3), (0.095, 0)]), "axis": [0, 0, s], "origin": [0, 0, s * 0.855]})
            b.add(f"hubcap-{end}{'l' if s > 0 else 'r'}", "revolve", f"wheel-{end}", "mustard-flat", "alloy", "body", {"profile": pts([(0.06, 0), (0.06, 0.14), (0.1, 0.14), (0.1, 0)]), "axis": [0, 0, s], "origin": [0, 0, s * 0.855]})
    b.write(
        {
            "essence": {"en": "The pictogram car in the round: a hull of six stations with two fins, a glass canopy under a roof slab, four plain wheels with a mustard cap.", "de": "Das Piktogrammauto als Körper: ein Rumpf aus sechs Spanten mit zwei Flossen, eine Glaskuppel unter einer Dachplatte, vier schlichte Räder mit senfgelber Kappe."},
            "proportions": {"en": "Length 3.9 m, width 1.9 m, height 1.5 m as the drawing of 1:500; lids 80 mm thick; the wheels are plain cylinders flush with the body width.", "de": "Länge 3,9 m, Breite 1,9 m, Höhe 1,5 m wie die Zeichnung 1:500; Hauben 80 mm dick; die Räder sind schlichte Zylinder, bündig mit der Karosseriebreite."},
            "simplified": {"en": "Against 1:200: no wheel wells, no flash, no lamps, no bumpers; tyres are cylinders, caps are discs.", "de": "Gegenüber 1:200: keine Radhäuser, kein Zierstreifen, keine Leuchten, keine Stossstangen; die Reifen sind Zylinder, die Kappen Scheiben."},
            "omitted": {"en": "Flash, lamps, bumpers, wheel wells, grille.", "de": "Zierstreifen, Leuchten, Stossstangen, Radhäuser, Kühlergrill."},
        }
    )


if __name__ == "__main__":
    makers = {"100": poster, "200": stencil, "500": pictogram}
    for name in sys.argv[1:] or list(makers):
        makers[name]()
