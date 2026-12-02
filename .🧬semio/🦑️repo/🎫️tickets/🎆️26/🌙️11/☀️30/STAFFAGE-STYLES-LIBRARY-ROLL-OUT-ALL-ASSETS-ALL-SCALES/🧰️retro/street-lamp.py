"""💡 Retro street lamp at 1:100, 1:200 and 1:500: every number set by hand per scale (rest-pose world metres).

Run: python3 street-lamp.py [100 200 500]
"""
import sys

from board import Atelier, Bench, arc, bez, pts

ASSET, FOLDER = "street-lamp", "🪑️objects/street-lamp"
E, F, P = "elevation", "front", "plan"
EF = f"{E} {F}"


def poster():
    a = Atelier(ASSET, FOLDER, 100)
    a.poly(EF, "plinth", "foundation", [(-0.25, 0), (0.25, 0), (0.17, 0.15), (-0.17, 0.15)], "cream", 1, role="detail")
    a.poly(EF, "pole", "pole", [(-0.12, 0.12), (0.12, 0.12), (0.042, 5.9), (-0.042, 5.9)], "teal-flat", 2)
    a.poly(EF, "pole-sleeve", "pole", [(-0.124, 0.12), (0.124, 0.12), (0.111, 1.0), (-0.111, 1.0)], "brown-black", 2.2)
    a.poly(EF, "pole-band", "pole", [(-0.114, 1.0), (0.114, 1.0), (0.111, 1.18), (-0.111, 1.18)], "mustard-flat", 2.3)
    a.poly(EF, "finial", "pole", arc(0, 5.93, 0.07, 0.07, n=14), "mustard-flat", 2.4)
    wing = bez((-0.03, 5.33), (0.27, 5.37), (0.6, 5.57), (0.82, 5.775), 7) + [(0.82, 5.775), (0.82, 5.845)] + bez((0.82, 5.845), (0.54, 5.84), (0.24, 5.79), (-0.03, 5.62), 7) + [(-0.03, 5.62)]
    a.poly(E, "arm-boomerang", "arm", wing, "mustard-flat", 3)
    a.poly(E, "arm-eye", "arm", arc(0.15, 5.52, 0.055, 0.055, n=10), "cream", 3.1, role="detail")
    a.poly(E, "head-saucer", "head", bez((0.69, 5.8), (0.79, 5.87), (1.125, 5.87), (1.225, 5.8), 8) + [(1.225, 5.8), (1.17, 5.775), (0.745, 5.775)], "teal-flat", 4)
    a.poly(E, "head-lens", "head", [(0.8, 5.775), (1.12, 5.775)] + bez((1.12, 5.775), (1.05, 5.74), (0.87, 5.74), (0.8, 5.775), 5), "cream", 4.1, role="detail")
    a.poly(F, "arm-boomerang", "arm", [(-0.05, 5.33), (0.05, 5.33), (0.05, 5.845), (-0.05, 5.845)], "mustard-flat", 3)
    a.poly(F, "head-saucer", "head", bez((-0.137, 5.8), (-0.09, 5.87), (0.09, 5.87), (0.137, 5.8), 8) + [(0.137, 5.8), (0.105, 5.775), (-0.105, 5.775)], "teal-flat", 4)
    a.poly(F, "head-lens", "head", [(-0.085, 5.775), (0.085, 5.775)] + bez((0.085, 5.775), (0.05, 5.74), (-0.05, 5.74), (-0.085, 5.775), 5), "cream", 4.1, role="detail")
    a.poly(P, "plinth", "foundation", [(-0.25, -0.2), (-0.2, -0.25), (0.2, -0.25), (0.25, -0.2), (0.25, 0.2), (0.2, 0.25), (-0.2, 0.25), (-0.25, 0.2)], "cream", 1, role="detail")
    a.poly(P, "pole-sleeve", "pole", arc(0, 0, 0.124, 0.124, n=16), "brown-black", 2)
    a.poly(P, "arm-boomerang", "arm", [(0.0, -0.05), (0.82, -0.05), (0.82, 0.05), (0.0, 0.05)], "mustard-flat", 3)
    a.poly(P, "finial", "pole", arc(0, 0, 0.07, 0.07, n=14), "mustard-flat", 3.2)
    a.poly(P, "head-saucer", "head", arc(0.9575, 0, 0.2675, 0.137, n=24), "teal-flat", 4)
    a.write(
        {
            "essence": {"en": "Atomic street lamp as a poster cut-out: needle mast with a dark sleeve and a mustard band, boomerang bracket with its eye, saucer lantern with a lens.", "de": "Atomzeitalter-Strassenleuchte als Plakatschnitt: Nadelmast mit dunkler Hülse und senfgelbem Band, Bumerang-Ausleger mit Auge, Untertassenleuchte mit Linse."},
            "proportions": {"en": "Height 6 m, outreach 1.225 m and plinth 0.5 m as measured; the mast tapers from 240 mm to 84 mm, 2.4 to 0.8 mm on paper.", "de": "Höhe 6 m, Ausladung 1,225 m und Sockel 0,5 m wie gemessen; der Mast verjüngt sich von 240 auf 84 mm, 2,4 bis 0,8 mm auf dem Papier."},
            "simplified": {"en": "Against 1:50: the plinth is one trapezoid, the saucer one arc and an oval in plan, the bracket is a plain bar from the front; every ink is printed solid: no part is 3 mm thick on paper.", "de": "Gegenüber 1:50: der Sockel ist ein Trapez, die Untertasse ein Bogen und im Grundriss ein Oval, der Ausleger von vorn ein einfacher Stab; jede Farbe ist im Vollton gedruckt: kein Teil ist auf dem Papier 3 mm dick."},
            "omitted": {"en": "The halftone shadow strip of the mast and the crest stroke of the plan; service door, bolts and screws.", "de": "Der Rasterschattenstreifen des Masts und der Kammstrich des Grundrisses; Wartungstür, Bolzen und Schrauben."},
        }
    )
    b = Bench(ASSET, FOLDER, 100)
    foot = [(-0.2, -0.25), (-0.25, -0.2), (-0.25, 0.2), (-0.2, 0.25), (0.2, 0.25), (0.25, 0.2), (0.25, -0.2), (0.2, -0.25)]
    b.plate("plinth", "foundation", "zx", foot, 0.0, 0.15, "cream", "concrete", role="detail", taper=(1, 0.68))
    b.turned("pole", "pole", [(0, 0), (0, 0.12), (5.78, 0.042), (5.78, 0)], "teal-flat", "galv-steel")
    b.turned("pole-sleeve", "pole", [(0, 0), (0, 0.124), (0.88, 0.111), (0.88, 0)], "brown-black", "galv-steel")
    b.turned("pole-band", "pole", [(0.88, 0), (0.88, 0.114), (1.06, 0.111), (1.06, 0)], "mustard-flat", "galv-steel")
    b.ball("finial", "pole", (0, 5.93, 0), (0.07, 0.07, 0.07), "mustard-flat", "galv-steel")
    wing = bez((-0.03, 5.33), (0.27, 5.37), (0.6, 5.57), (0.82, 5.775), 7) + [(0.82, 5.775)] + bez((0.82, 5.845), (0.54, 5.84), (0.24, 5.79), (-0.03, 5.62), 7) + [(-0.03, 5.62)]
    b.plate("arm-boomerang", "arm", "xy", wing, -0.05, 0.05, "mustard-flat", "aluminium-anodised", holes=[arc(0.15, 5.52, 0.055, 0.055, n=12)])
    b.add("head-saucer", "revolve", "head", "teal-flat", "aluminium-anodised", "body", {"profile": pts([(0, 0), (0, 0.105), (0.025, 0.137), (0.06, 0.105), (0.085, 0.05), (0.094, 0)]), "axis": [0, 1, 0], "origin": [0.2375, -0.025, 0], "lateralScale": 1.953})
    b.ball("head-lens", "head", (0.96, 5.776, 0), (0.16, 0.034, 0.085), "cream", "polycarbonate", role="detail")
    b.write(
        {
            "essence": {"en": "The poster lamp in the round: turned needle mast with sleeve and band, a boomerang plate with a real eye, a turned saucer with a lens underneath.", "de": "Die Plakatleuchte als Körper: gedrechselter Nadelmast mit Hülse und Band, Bumerangplatte mit echtem Auge, gedrechselte Untertasse mit Linse an der Unterseite."},
            "proportions": {"en": "Height 6 m, outreach and plinth as in the drawing of 1:100; mast 240 to 84 mm; saucer an oval of 535 by 274 mm.", "de": "Höhe 6 m, Ausladung und Sockel wie in der Zeichnung 1:100; Mast 240 bis 84 mm; die Untertasse ein Oval von 535 auf 274 mm."},
            "simplified": {"en": "Against 1:50: the plinth is one frustum instead of slab and cone, the saucer profile has six stations, the bracket is 100 mm thick.", "de": "Gegenüber 1:50: der Sockel ist ein Pyramidenstumpf statt Platte und Kegel, das Untertassenprofil hat sechs Stützpunkte, der Ausleger ist 100 mm dick."},
            "omitted": {"en": "Print effects, service door, anchor bolts and screws.", "de": "Druckeffekte, Wartungstür, Ankerbolzen und Schrauben."},
        }
    )


def stencil():
    a = Atelier(ASSET, FOLDER, 200)
    a.poly(EF, "plinth", "foundation", [(-0.25, 0), (0.25, 0), (0.18, 0.15), (-0.18, 0.15)], "cream", 1, role="detail")
    a.poly(EF, "pole", "pole", [(-0.12, 0.12), (0.12, 0.12), (0.044, 5.9), (-0.044, 5.9)], "teal-flat", 2)
    a.poly(EF, "pole-collar", "pole", [(-0.128, 0.12), (0.128, 0.12), (0.112, 1.15), (-0.112, 1.15)], "brown-black", 2.2)
    a.poly(EF, "finial", "pole", arc(0, 5.92, 0.08, 0.08, n=10), "mustard-flat", 2.4)
    wing = [(-0.03, 5.32), (0.33, 5.43), (0.62, 5.6), (0.82, 5.77), (0.82, 5.845), (0.5, 5.83), (0.2, 5.76), (-0.03, 5.63)]
    a.poly(E, "arm-boomerang", "arm", wing, "mustard-flat", 3)
    a.poly(E, "head-saucer", "head", bez((0.69, 5.8), (0.8, 5.875), (1.115, 5.875), (1.225, 5.8), 5) + [(1.225, 5.8), (1.16, 5.77), (0.755, 5.77)], "teal-flat", 4)
    a.poly(E, "head-lens", "head", [(0.8, 5.77), (1.12, 5.77), (1.04, 5.725), (0.88, 5.725)], "cream", 4.1, role="detail")
    a.poly(F, "arm-boomerang", "arm", [(-0.055, 5.32), (0.055, 5.32), (0.055, 5.845), (-0.055, 5.845)], "mustard-flat", 3)
    a.poly(F, "head-saucer", "head", bez((-0.14, 5.8), (-0.09, 5.875), (0.09, 5.875), (0.14, 5.8), 5) + [(0.14, 5.8), (0.105, 5.77), (-0.105, 5.77)], "teal-flat", 4)
    a.poly(F, "head-lens", "head", [(-0.085, 5.77), (0.085, 5.77), (0.05, 5.725), (-0.05, 5.725)], "cream", 4.1, role="detail")
    a.poly(P, "plinth", "foundation", [(-0.25, -0.19), (-0.19, -0.25), (0.19, -0.25), (0.25, -0.19), (0.25, 0.19), (0.19, 0.25), (-0.19, 0.25), (-0.25, 0.19)], "cream", 1, role="detail")
    a.poly(P, "pole-collar", "pole", arc(0, 0, 0.128, 0.128, n=12), "brown-black", 2)
    a.poly(P, "arm-boomerang", "arm", [(0.0, -0.055), (0.82, -0.055), (0.82, 0.055), (0.0, 0.055)], "mustard-flat", 3)
    a.poly(P, "finial", "pole", arc(0, 0, 0.08, 0.08, n=10), "mustard-flat", 3.2)
    a.poly(P, "head-saucer", "head", arc(0.9575, 0, 0.2675, 0.14, n=16), "teal-flat", 4)
    a.write(
        {
            "essence": {"en": "Atomic street lamp as a stencil: needle mast with one dark collar, a mustard boomerang and finial, a teal saucer with a cream lens.", "de": "Atomzeitalter-Strassenleuchte als Schablone: Nadelmast mit einer dunklen Manschette, senfgelber Bumerang und Kugel, petrolfarbene Untertasse mit cremefarbener Linse."},
            "proportions": {"en": "Height 6 m, outreach and plinth as measured; the mast is 240 to 88 mm (1.2 to 0.44 mm on paper), the finial 160 mm so it prints as a dot of 0.8 mm.", "de": "Höhe 6 m, Ausladung und Sockel wie gemessen; der Mast misst 240 bis 88 mm (1,2 bis 0,44 mm auf dem Papier), die Kugel 160 mm, damit sie als Punkt von 0,8 mm druckt."},
            "simplified": {"en": "Against 1:100: sleeve and mustard band merged into one brown-black collar, the boomerang is eight straight cuts without its eye, the lens is a flat trapezoid; every ink is printed solid.", "de": "Gegenüber 1:100: Hülse und senfgelbes Band zu einer braunschwarzen Manschette verschmolzen, der Bumerang besteht aus acht geraden Schnitten ohne Auge, die Linse ist ein flaches Trapez; jede Farbe ist im Vollton gedruckt."},
            "omitted": {"en": "The eye of the bracket, the mustard band, every halftone; service door, bolts and screws.", "de": "Das Auge des Auslegers, das senfgelbe Band, jeder Raster; Wartungstür, Bolzen und Schrauben."},
        }
    )
    b = Bench(ASSET, FOLDER, 200)
    foot = [(-0.19, -0.25), (-0.25, -0.19), (-0.25, 0.19), (-0.19, 0.25), (0.19, 0.25), (0.25, 0.19), (0.25, -0.19), (0.19, -0.25)]
    b.plate("plinth", "foundation", "zx", foot, 0.0, 0.15, "cream", "concrete", role="detail", taper=(1, 0.72))
    b.turned("pole", "pole", [(0, 0), (0, 0.12), (5.78, 0.044), (5.78, 0)], "teal-flat", "galv-steel")
    b.turned("pole-collar", "pole", [(0, 0), (0, 0.128), (1.03, 0.112), (1.03, 0)], "brown-black", "galv-steel")
    b.ball("finial", "pole", (0, 5.92, 0), (0.08, 0.08, 0.08), "mustard-flat", "galv-steel")
    wing = [(-0.03, 5.32), (0.33, 5.43), (0.62, 5.6), (0.82, 5.77), (0.82, 5.845), (0.5, 5.83), (0.2, 5.76), (-0.03, 5.63)]
    b.plate("arm-boomerang", "arm", "xy", wing, -0.055, 0.055, "mustard-flat", "aluminium-anodised")
    b.add("head-saucer", "revolve", "head", "teal-flat", "aluminium-anodised", "body", {"profile": pts([(0, 0), (0, 0.105), (0.03, 0.14), (0.075, 0.09), (0.105, 0)]), "axis": [0, 1, 0], "origin": [0.2375, -0.03, 0], "lateralScale": 1.911})
    b.plate("head-lens", "head", "xy", [(0.8, 5.77), (1.12, 5.77), (1.04, 5.725), (0.88, 5.725)], -0.085, 0.085, "cream", "polycarbonate", role="detail")
    b.write(
        {
            "essence": {"en": "The stencil lamp in the round: a turned needle with one dark collar, a flat boomerang plate, a turned saucer on a lens block.", "de": "Die Schablonenleuchte als Körper: gedrechselte Nadel mit einer dunklen Manschette, ebene Bumerangplatte, gedrechselte Untertasse auf einem Linsenblock."},
            "proportions": {"en": "Height 6 m, outreach and plinth as in the drawing of 1:200; mast 240 to 88 mm, finial ball 160 mm, bracket 110 mm thick.", "de": "Höhe 6 m, Ausladung und Sockel wie in der Zeichnung 1:200; Mast 240 bis 88 mm, Kugel 160 mm, Ausleger 110 mm dick."},
            "simplified": {"en": "Against 1:100: one collar instead of sleeve and band, the bracket without its eye, the saucer profile with five stations, the lens a wedge-sided block.", "de": "Gegenüber 1:100: eine Manschette statt Hülse und Band, der Ausleger ohne Auge, das Untertassenprofil mit fünf Stützpunkten, die Linse ein Block mit schrägen Seiten."},
            "omitted": {"en": "Print effects, the eye of the bracket, service door, bolts and screws.", "de": "Druckeffekte, das Auge des Auslegers, Wartungstür, Bolzen und Schrauben."},
        }
    )


def pictogram():
    a = Atelier(ASSET, FOLDER, 500)
    a.poly(EF, "plinth", "foundation", [(-0.25, 0), (0.25, 0), (0.2, 0.16), (-0.2, 0.16)], "cream", 1, role="detail")
    a.poly(EF, "pole", "pole", [(-0.125, 0.12), (0.125, 0.12), (0.05, 5.88), (-0.05, 5.88)], "teal-flat", 2)
    a.poly(EF, "finial", "pole", arc(0, 5.9, 0.1, 0.1, n=8), "mustard-flat", 2.4)
    a.poly(E, "arm-boomerang", "arm", [(-0.03, 5.3), (0.45, 5.5), (0.82, 5.76), (0.82, 5.85), (0.35, 5.8), (-0.03, 5.64)], "mustard-flat", 3)
    a.poly(E, "head-saucer", "head", [(0.69, 5.8), (0.83, 5.875), (1.085, 5.875), (1.225, 5.8), (1.12, 5.74), (0.795, 5.74)], "teal-flat", 4)
    a.poly(F, "arm-boomerang", "arm", [(-0.06, 5.3), (0.06, 5.3), (0.06, 5.85), (-0.06, 5.85)], "mustard-flat", 3)
    a.poly(F, "head-saucer", "head", [(-0.15, 5.8), (-0.08, 5.875), (0.08, 5.875), (0.15, 5.8), (0.09, 5.74), (-0.09, 5.74)], "teal-flat", 4)
    a.poly(P, "plinth", "foundation", [(-0.25, -0.25), (0.25, -0.25), (0.25, 0.25), (-0.25, 0.25)], "cream", 1, role="detail")
    a.poly(P, "pole", "pole", arc(0, 0, 0.125, 0.125, n=8), "teal-flat", 2)
    a.poly(P, "arm-boomerang", "arm", [(0.0, -0.06), (0.82, -0.06), (0.82, 0.06), (0.0, 0.06)], "mustard-flat", 3)
    a.poly(P, "finial", "pole", arc(0, 0, 0.1, 0.1, n=8), "mustard-flat", 3.2)
    a.poly(P, "head-saucer", "head", arc(0.9575, 0, 0.2675, 0.15, n=10), "teal-flat", 4)
    a.write(
        {
            "essence": {"en": "Atomic street lamp as a pictogram of 12 mm: a teal needle on a cream foot, a mustard boomerang with a dot on top, a teal saucer.", "de": "Atomzeitalter-Strassenleuchte als Piktogramm von 12 mm: petrolfarbene Nadel auf cremefarbenem Fuss, senfgelber Bumerang mit Punkt obenauf, petrolfarbene Untertasse."},
            "proportions": {"en": "Height 6 m, outreach and plinth as measured; the mast is drawn 250 to 100 mm (0.5 to 0.2 mm on paper), the finial 200 mm, the bracket 120 mm and the saucer 135 mm thick so they print.", "de": "Höhe 6 m, Ausladung und Sockel wie gemessen; der Mast ist 250 bis 100 mm stark gezeichnet (0,5 bis 0,2 mm auf dem Papier), die Kugel 200 mm, der Ausleger 120 mm und die Untertasse 135 mm dick, damit sie drucken."},
            "simplified": {"en": "Against 1:200: collar and lens are gone into mast and saucer, the bracket is six cuts, the saucer a flat hexagon, the plinth a square in plan; three inks, all solid.", "de": "Gegenüber 1:200: Manschette und Linse sind in Mast und Untertasse aufgegangen, der Ausleger besteht aus sechs Schnitten, die Untertasse ist ein flaches Sechseck, der Sockel im Grundriss ein Quadrat; drei Farben, alle im Vollton."},
            "omitted": {"en": "Collar, lens, eye, every halftone and every fitting.", "de": "Manschette, Linse, Auge, jeder Raster und jedes Beschlagteil."},
        }
    )
    b = Bench(ASSET, FOLDER, 500)
    b.plate("plinth", "foundation", "zx", [(-0.25, -0.25), (-0.25, 0.25), (0.25, 0.25), (0.25, -0.25)], 0.0, 0.16, "cream", "concrete", role="detail", taper=(1, 0.8))
    b.turned("pole", "pole", [(0, 0), (0, 0.125), (5.76, 0.05), (5.76, 0)], "teal-flat", "galv-steel")
    b.ball("finial", "pole", (0, 5.9, 0), (0.1, 0.1, 0.1), "mustard-flat", "galv-steel")
    b.plate("arm-boomerang", "arm", "xy", [(-0.03, 5.3), (0.45, 5.5), (0.82, 5.76), (0.82, 5.85), (0.35, 5.8), (-0.03, 5.64)], -0.06, 0.06, "mustard-flat", "aluminium-anodised")
    b.add("head-saucer", "revolve", "head", "teal-flat", "aluminium-anodised", "body", {"profile": pts([(0, 0), (0, 0.09), (0.06, 0.15), (0.135, 0.08), (0.135, 0)]), "axis": [0, 1, 0], "origin": [0.2375, -0.06, 0], "lateralScale": 1.783})
    b.write(
        {
            "essence": {"en": "The pictogram lamp in the round: a needle, a foot, a boomerang plate with a ball, a saucer; five solids.", "de": "Die Piktogrammleuchte als Körper: Nadel, Fuss, Bumerangplatte mit Kugel, Untertasse; fünf Körper."},
            "proportions": {"en": "Height 6 m, outreach and plinth as in the drawing of 1:500; mast 250 to 100 mm, finial 200 mm, bracket 120 mm thick, saucer 535 by 300 by 135 mm.", "de": "Höhe 6 m, Ausladung und Sockel wie in der Zeichnung 1:500; Mast 250 bis 100 mm, Kugel 200 mm, Ausleger 120 mm dick, Untertasse 535 auf 300 auf 135 mm."},
            "simplified": {"en": "Against 1:200: no collar and no lens; the saucer is a double cone, the plinth a square frustum.", "de": "Gegenüber 1:200: keine Manschette und keine Linse; die Untertasse ist ein Doppelkegel, der Sockel ein quadratischer Pyramidenstumpf."},
            "omitted": {"en": "Collar, lens, eye and every fitting.", "de": "Manschette, Linse, Auge und jedes Beschlagteil."},
        }
    )


if __name__ == "__main__":
    makers = {"100": poster, "200": stencil, "500": pictogram}
    for name in sys.argv[1:] or list(makers):
        makers[name]()
