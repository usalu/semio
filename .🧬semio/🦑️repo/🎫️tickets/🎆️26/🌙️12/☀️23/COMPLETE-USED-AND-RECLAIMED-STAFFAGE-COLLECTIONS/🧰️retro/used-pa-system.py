"""🔊️ Retro: used PA system of two passive speakers on tripods, a powered mixer and cables, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-pa-system.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-pa-system", "🔌️appliances/used-pa-system"
PLY, GRILLE, CORNER, BLACK, STAND, POLE, NYLON, RUBBER, VINYL, PANEL, KNOB, GRIP, CABLE, PLUG, TAPE = "painted-plywood", "grille-steel", "corner-plastic", "black-steel", "stand-steel", "pole-steel", "collar-nylon", "rubber", "case-vinyl", "panel-steel", "knob-plastic", "handle-rubber", "cable-rubber", "plug-metal", "gaffer-tape"
OR, MU, TE, BB, CR, HALF = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream", "teal"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used PA system: two teal wedge cabinets in halftone with mustard grilles, the woofer as a brown-black and mustard target and the horn as a dark slot, on brown-black tripods with tapered legs, burnt-orange collars and a mustard pole; between them the burnt-orange mixer with a teal panel, a field of mustard and cream knobs and brown-black masters; brown-black cables with a coil at each stand. Dents, scuffed corners, tape, labels and chipped paint are parts in the other ink.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Beschallungsanlage gezeichnet: zwei petrolfarbene Keilgehäuse im Raster mit senfgelben Gittern, der Tieftöner als braunschwarz-senfgelbe Zielscheibe und das Horn als dunkler Schlitz, auf braunschwarzen Dreibeinen mit verjüngten Beinen, gebranntorangen Muffen und senfgelbem Auszugsrohr; dazwischen das gebranntorange Mischpult mit petrolfarbenem Bedienfeld, einem Feld senfgelber und cremefarbener Knöpfe und braunschwarzen Summenreglern; braunschwarze Kabel mit einem Ring an jedem Stativ. Dellen, abgeschabte Ecken, Klebeband, Etiketten und abgeplatzter Lack sind Teile in der anderen Farbe."}
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
SIDES = [("l", -.85, 1), ("r", .85, -1)]
SPOKES = {"f": (0, -1), "a": (.866, .5), "b": (-.866, .5)}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def deep(f, id, bone, stations, ink, material, role="body", **kw):
    """🗄️ A body through sections that face the side elevation: (z, x, y, half width, half height, squareness), front first."""
    sections = [f.section(bone, (x, y, z), a, b, n, X, Y) for z, x, y, a, b, n in stations]
    f._loft(id, bone, sections, ink, material, order(stations[0][0], max(s[1] + s[3] for s in stations), max(s[2] + s[4] for s in stations)), role, kit.VIEWS, True, kw)


def wide(f, id, bone, stations, ink, material, role="body", **kw):
    """📏️ A body through upright sections along the row: (x, y, z, half height, half depth, squareness)."""
    sections = [f.section(bone, (x, y, z), b, c, n, Y, Z) for x, y, z, b, c, n in stations]
    f._loft(id, bone, sections, ink, material, order(min(s[2] - s[4] for s in stations), stations[-1][0], max(s[1] + s[3] for s in stations)), role, kit.VIEWS, True, kw)


def lying(f, id, bone, x, z, y0, y1, a, c, deg, n, ink, material, role="body", **kw):
    """🏷️ A plate lying on a top face: centre, two heights, half length, half width, turned by deg degrees in plan."""
    co, si = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    sections = [f.section(bone, (x, y, z), c, a, n, (si, 0, co), (co, 0, -si)) for y in (y0, y1)]
    f._loft(id, bone, sections, ink, material, order(z - a - c, x + a + c, y1), role, kit.VIEWS, True, kw)


def bar(f, id, bone, stations, ink, material, role="body", n=2, **kw):
    """🪈️ A round bar through world points (x, y, z, radius)."""
    f.path(id, bone, stations, ink, material, order(min(s[2] - s[3] for s in stations), max(s[0] + s[3] for s in stations), max(s[1] + s[3] for s in stations)), role=role, n=n, **kw)


def bead(f, id, bone, centre, radii, ink, material, role="body", **kw):
    """🔘️ A lens or ball: centre and radii ahead, up and across."""
    f.orb(id, bone, centre, radii, ink, material, order(centre[2] - radii[2], centre[0] + radii[0], centre[1] + radii[1]), role=role, **kw)


def lathe(f, id, bone, x, base, profile, ink, material, role="body", **kw):
    """🏺️ A part turned about the upright axis of its bone at x: profile (height above the bone origin, radius), base = height of that origin."""
    r = max(p[1] for p in profile)
    f.turned(id, bone, profile, ink, material, order(-r, x + r, base + max(p[0] for p in profile)), role=role, **kw)


def spoke(x, k, r, y, radius):
    """🦵️ A station on a tripod leg: stand axis x, leg k, metres out from the axis, height, bar radius."""
    return (x + SPOKES[k][0] * r, y, SPOKES[k][1] * r, radius)


def flank(f, id, bone, x, sx, zc, yc, a, b, n, proud, ink, material, role="body", **kw):
    """🩹️ A plate on a slanted cabinet side (sx = 1 towards +x): centre depth and height, half length, half height, squareness, metres proud."""
    k = math.hypot(.07, .335)
    along, out = (-.07 * sx / k, 0, .335 / k), (.335 * sx / k, 0, .07 / k)
    xs = x + sx * (.1925 - .07 * (zc + .1675) / .335)
    places = [(xs + out[0] * d, yc, zc + out[2] * d) for d in ((proud, -.004) if sx > 0 else (-.004, proud))]
    f._loft(id, bone, [f.section(bone, p, a, b, n, along, Y) for p in places], ink, material, order(zc - a, max(p[0] for p in places) + .07 * a, yc + b), role, kit.VIEWS, True, kw)


def ring(x, z, r, y, radius, n):
    """➰️ Stations of a cable coil lying on the floor."""
    return [(x + r * math.cos(2 * math.pi * i / n), y, z + r * math.sin(2 * math.pi * i / n), radius) for i in range(n + 1)]


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    marks = {"l": {"dent": (.095, 1.172), "scuff": "front-top-a", "label": 1.33, "scrape": (.05, 1.2), "tape": (-.02, -7), "chips": [(.82, .03), (.47, .018)]}, "r": {"dent": (-.1, 1.425), "scuff": "front-bottom-b", "label": 1.24, "scrape": (-.03, 1.38), "tape": (.075, 9), "chips": [(.9, .022), (.38, .028)]}}
    for s, x, m in SIDES:
        k, spk, stand, cable = marks[s], f"spk-{s}", f"stand-{s}", f"cable-{s}"
        deep(f, f"{spk}-cabinet", spk, [(-.1675, x, 1.3675, .1865, .3015, 10), (-.1595, x, 1.3675, .1908, .3075, 12), (.1595, x, 1.3675, .1242, .3075, 12), (.1675, x, 1.3675, .1185, .3015, 10)], HALF, PLY)
        deep(f, f"{spk}-grille", spk, [(-.1825, x, 1.3675, .15, .262, 5), (-.1675, x, 1.3675, .1725, .2825, 8)], MU, GRILLE)
        bead(f, f"{spk}-woofer-ring", spk, (x, 1.265, -.1825), (.135, .135, .003), BB, GRILLE)
        bead(f, f"{spk}-woofer-cone", spk, (x, 1.265, -.1825), (.098, .098, .0045), MU, GRILLE)
        bead(f, f"{spk}-woofer-cap", spk, (x, 1.265, -.1825), (.038, .038, .006), BB, GRILLE)
        deep(f, f"{spk}-horn", spk, [(-.1855, x, 1.53, .1, .046, 4), (-.18, x, 1.53, .1, .046, 4)], BB, GRILLE)
        bead(f, f"{spk}-horn-throat", spk, (x, 1.53, -.1855), (.03, .017, .002), MU, GRILLE)
        bead(f, f"{spk}-dent", spk, (x + k["dent"][0], k["dent"][1], -.1825), (.034, .02, .004), OR, GRILLE, rotation=kit.turn("z", 25 * m))
        for name, sx, y, z in [("front-top-a", -1, 1.663, -.1555), ("front-top-b", 1, 1.663, -.1555), ("front-bottom-a", -1, 1.072, -.1555), ("front-bottom-b", 1, 1.072, -.1555), ("rear-top-a", -1, 1.663, .1555), ("rear-top-b", 1, 1.663, .1555), ("rear-bottom-a", -1, 1.072, .1555), ("rear-bottom-b", 1, 1.072, .1555)]:
            scuffed = name == k["scuff"]
            bead(f, f"{spk}-corner-{name}", spk, (x + sx * (.1805 if z < 0 else .1125), y, z), (.02, .02, .02), CR if scuffed else BB, CORNER, role="detail" if scuffed else "body", steps=5)
        for sx, n in [(-1, "a"), (1, "b")]:
            flank(f, f"{spk}-handle-{n}", spk, x, sx, 0, 1.5, .07, .08, 5, .008, BB, BLACK)
            flank(f, f"{spk}-handle-{n}-grip", spk, x, sx, 0, 1.512, .046, .012, 3, .012, MU, BLACK)
        flank(f, f"{spk}-label", spk, x, 1, -.07, k["label"], .045, .03, 10, .002, CR, TAPE)
        flank(f, f"{spk}-scrape", spk, x, 1, k["scrape"][0], k["scrape"][1], .075, .007, 2, .002, CR, PLY, slender=True)
        lying(f, f"{spk}-tape", spk, x + k["tape"][0], -.1135, 1.675, 1.678, .052, .024, k["tape"][1], 10, CR, TAPE, role="detail")
        deep(f, f"{spk}-connector-plate", spk, [(.1675, x, 1.26, .05, .07, 8), (.1755, x, 1.26, .046, .066, 8)], BB, BLACK)
        deep(f, f"{spk}-plug", spk, [(.1755, x, 1.26, .009, .009, 2), (.2125, x, 1.26, .006, .006, 2)], MU, PLUG)
        bar(f, f"{spk}-cable-end", spk, [(x, 1.262, .2125, .005), (x, .596, .2125, .005)], BB, CABLE, slender=True)
        wide(f, f"{spk}-feet-front", spk, [(x - .149, 1.055, -.1175, .005, .019, 4), (x + .149, 1.055, -.1175, .005, .019, 4)], BB, RUBBER)
        wide(f, f"{spk}-feet-rear", spk, [(x - .104, 1.055, .1175, .005, .019, 4), (x + .104, 1.055, .1175, .005, .019, 4)], BB, RUBBER)
        lathe(f, f"{spk}-socket-flange", spk, x, 1.06, [(-.008, 0), (-.008, .05), (0, .05), (0, 0)], BB, BLACK)
        lathe(f, f"{stand}-mast", stand, x, 0, [(.12, 0), (.12, .021), (1, .017), (1, 0)], BB, STAND)
        lathe(f, f"{stand}-clamp", stand, x, 0, [(1, 0), (1, .024), (1.012, .029), (1.03, .029), (1.04, .02), (1.04, 0)], OR, NYLON)
        bar(f, f"{stand}-clamp-knob", stand, [(x - m * .068, 1.02, 0, .01), (x - m * .027, 1.02, 0, .014)] if m > 0 else [(x - m * .027, 1.02, 0, .014), (x - m * .068, 1.02, 0, .01)], BB, NYLON)
        lathe(f, f"{stand}-hinge", stand, x, 0, [(.572, 0), (.572, .03), (.585, .038), (.615, .038), (.628, .028), (.628, 0)], OR, NYLON)
        lathe(f, f"{stand}-slider", stand, x, 0, [(.278, 0), (.278, .026), (.29, .033), (.31, .033), (.322, .026), (.322, 0)], OR, NYLON)
        for leg in SPOKES:
            bar(f, f"{stand}-leg-{leg}", stand, [spoke(x, leg, .036, .6, .015), spoke(x, leg, .545, .024, .0095)], BB, STAND)
            bar(f, f"{stand}-brace-{leg}", stand, [spoke(x, leg, .03, .3, .005), spoke(x, leg, .285, .316, .005)], BB, STAND, slender=True)
            bead(f, f"{stand}-foot-cap-{leg}", stand, spoke(x, leg, .55, .016, 0)[:3], (.018, .016, .018), BB, RUBBER, steps=5)
        for i, (y, h) in enumerate(k["chips"]):
            bead(f, f"{stand}-chip-{i + 1}", stand, (x + .004 * m * i, y, -.019), (.007, h, .003), MU, STAND, steps=5)
        lathe(f, f"pole-{s}-tube", f"pole-{s}", x, .16, [(0, 0), (0, .0165), (.98, .014), (.98, 0)], MU, POLE)
        zf = .225 if m > 0 else .2
        bar(f, f"{cable}-drop", cable, [(x, 1.214, .2125, .005), (x, .005, .2125, .005)], BB, CABLE, slender=True)
        bar(f, f"{cable}-run", cable, [(x, .005, .2125, .005), (x + m * .3, .005, .236, .005), (x + m * .62, .005, .196, .005), (m * .104, .005, zf, .005), (m * .16, .07, .2, .005), (m * .2, .15, .185, .005)], BB, CABLE, slender=True)
        bar(f, f"{cable}-coil", cable, ring(x + m * .12, .2134, .119, .012, .012, 16), BB, CABLE)
        deep(f, f"{cable}-mixer-plug", cable, [(.14, m * .2, .15, .0065, .0065, 2), (.185, m * .2, .15, .0065, .0065, 2)], MU, PLUG)
    wide(f, "mixer-case", "mixer", [(-.24, .156, 0, .134, .13, 6), (-.226, .156, 0, .144, .14, 8), (.226, .156, 0, .144, .14, 8), (.24, .156, 0, .134, .13, 6)], OR, VINYL)
    deep(f, "mixer-panel", "mixer", [(-.1425, 0, .1595, .225, .1275, 10), (-.14, 0, .1595, .225, .1275, 10)], TE, PANEL)
    for r, y in enumerate([.118, .151, .184, .217, .25]):
        for c, x in enumerate([-.2, -.164, -.128, -.092, -.056, -.02, .016, .052]):
            bead(f, f"mixer-knob-{r + 1}-{c + 1}", "mixer", (x, y, -.1475), (.009, .009, .0075), MU if r < 3 else CR, KNOB, steps=5)
    deep(f, "mixer-scribble-strip", "mixer", [(-.144, -.074, .084, .136, .011, 10), (-.14, -.074, .084, .136, .011, 10)], CR, TAPE)
    deep(f, "mixer-worn-patch", "mixer", [(-.1438, .162, .112, .058, .026, 3), (-.14, .162, .112, .058, .026, 3)], MU, PANEL)
    for i, x in enumerate([.128, .162, .196]):
        bead(f, f"mixer-master-{i + 1}", "mixer", (x, .112, -.148), (.012, .012, .0085), BB, KNOB, steps=5)
    for i, (x, y) in enumerate([(.118, .222), (.14, .196), (.162, .232), (.184, .205), (.206, .184)]):
        deep(f, f"mixer-slot-{i + 1}", "mixer", [(-.1435, x, .21, .003, .042, 4), (-.14, x, .21, .003, .042, 4)], BB, PANEL, slender=True)
        bead(f, f"mixer-slider-{i + 1}", "mixer", (x, y, -.1465), (.008, .006, .006), CR, KNOB, steps=5)
    f.slab("mixer-handle", "mixer", [(-.082, .3), (-.082, .316), (-.062, .324), (.062, .324), (.082, .316), (.082, .3), (.064, .3), (.052, .312), (-.052, .312), (-.064, .3)], -.015, .015, BB, GRIP, order(-.015, .082, .324))
    wide(f, "mixer-feet-front", "mixer", [(-.206, .006, -.1, .006, .016, 4), (.206, .006, -.1, .006, .016, 4)], BB, RUBBER)
    wide(f, "mixer-feet-rear", "mixer", [(-.206, .006, .1, .006, .016, 4), (.206, .006, .1, .006, .016, 4)], BB, RUBBER)
    wide(f, "mixer-fan-grille", "mixer", [(.24, .17, .02, .07, .07, 8), (.2425, .17, .02, .07, .07, 8)], MU, PANEL)
    for i, y in enumerate([.138, .17, .202]):
        wide(f, f"mixer-fan-slot-{i + 1}", "mixer", [(.2425, y, .02, .007, .052, 4), (.2445, y, .02, .007, .052, 4)], BB, PANEL, slender=True)
    deep(f, "mixer-mains-inlet", "mixer", [(.14, .17, .06, .02, .018, 6), (.15, .17, .06, .02, .018, 6)], BB, KNOB)
    lying(f, "mixer-sticker", "mixer", -.155, .06, .3, .302, .045, .03, 6, 10, CR, TAPE)
    bar(f, "mixer-mains-cord", "mixer", [(.17, .06, .15, .005), (.17, .035, .215, .005), (.175, .006, .31, .005), (.3, .005, .372, .005), (.515, .005, .4, .005)], BB, CABLE, slender=True)
    wide(f, "mixer-mains-plug", "mixer", [(.512, .018, .403, .013, .013, 3), (.53, .018, .403, .018, .02, 5), (.565, .018, .403, .018, .02, 5)], BB, KNOB)
    drawn = decisions(
        ("A stage set in print: two teal wedge cabinets in halftone with bulged mustard grilles, each woofer a target of brown-black, mustard and brown-black, each horn a dark slot with a mustard throat; brown-black tripods with legs that thin to the floor, burnt-orange collars and a mustard pole; the burnt-orange mixer with cut ends, a teal panel, forty knobs in mustard and cream, five slots with cream sliders and three brown-black masters; brown-black cables that wave along the floor through a coil at each stand.", "Ein Bühnenbild im Druck: zwei petrolfarbene Keilgehäuse im Raster mit gewölbten senfgelben Gittern, jeder Tieftöner eine Zielscheibe aus Braunschwarz, Senfgelb und Braunschwarz, jedes Horn ein dunkler Schlitz mit senfgelbem Hals; braunschwarze Dreibeine mit Beinen, die zum Boden dünner werden, gebranntorangen Muffen und senfgelbem Auszugsrohr; das gebranntorange Mischpult mit gebrochenen Enden, petrolfarbenem Bedienfeld, vierzig Knöpfen in Senfgelb und Creme, fünf Schlitzen mit cremefarbenen Schiebern und drei braunschwarzen Summenreglern; braunschwarze Kabel, die in Wellen über den Boden durch einen Ring an jedem Stativ laufen."),
        ("Envelope 2.689 x 0.991 x 1.683 m. Cabinets 385 mm wide in front and 245 mm at the back with edges cut 8 mm; legs thin from 30 mm at the hinge to 19 mm at the foot (realistic 25 mm), the mast from 42 to 34 mm, the pole from 33 to 28 mm; the woofer target measures 270, 196 and 76 mm; knobs are 18 mm, masters 24 mm; cables are 10 mm instead of 8 mm.", "Hüllmass 2,689 x 0,991 x 1,683 m. Gehäuse vorn 385 mm und hinten 245 mm breit mit 8 mm gebrochenen Kanten; die Beine werden von 30 mm am Gelenk auf 19 mm am Fuss dünner (realistisch 25 mm), das Standrohr von 42 auf 34 mm, das Auszugsrohr von 33 auf 28 mm; die Zielscheibe des Tieftöners misst 270, 196 und 76 mm; Knöpfe sind 18 mm, Summenregler 24 mm gross; die Kabel messen 10 mm statt 8 mm."),
        ("Traces of use are parts in the other ink: one burnt-orange dent of 68 x 40 mm per grille, at a different place left and right; one scuffed ball corner per cabinet in cream; a cream tape strip of 104 x 48 mm stuck askew on each top; a cream inventory label and a cream scrape on one side of each cabinet; two mustard chips of bare steel on each mast; the scribble strip as a cream band under the knobs and the worn patch as a mustard lens under the masters; a cream sticker on the mixer. The three turns of each coil are one ring of 24 mm; handle dishes are brown-black plates with a mustard grip.", "Gebrauchsspuren sind Teile in der anderen Farbe: je Gitter eine gebranntorange Delle von 68 x 40 mm, links und rechts an anderer Stelle; je Gehäuse eine abgeschabte Kugelecke in Creme; ein cremefarbener Klebebandstreifen von 104 x 48 mm schief auf jedem Deckel; ein cremefarbenes Inventaretikett und eine cremefarbene Schramme an einer Seite jedes Gehäuses; zwei senfgelbe Abplatzer aus blankem Stahl an jedem Standrohr; der Beschriftungsstreifen als cremefarbenes Band unter den Knöpfen und die abgegriffene Stelle als senfgelbe Linse unter den Summenreglern; ein cremefarbener Aufkleber auf dem Mischpult. Die drei Windungen jedes Kabelrings sind ein Ring von 24 mm; die Griffschalen sind braunschwarze Platten mit senfgelbem Griff."),
        ("Drivers and electronics inside the housings, the mesh of the grilles, screws, safety pins, knob pointers, all lettering, the scratches on the grilles.", "Treiber und Elektronik in den Gehäusen, das Geflecht der Gitter, Schrauben, Sicherungsstifte, Knopfzeiger, alle Beschriftungen, die Kratzer auf den Gittern."))
    modelled = decisions(
        ("The same cut-out in the round: 168 unlit solids on the nine bones that carry something, so the poles extend, a speaker lifts off and the cable ends slide along their drops.", "Derselbe Scherenschnitt als Körper: 168 unbeleuchtete Volumen an den neun Knochen, die etwas tragen, so dass die Rohre ausfahren, ein Lautsprecher sich abhebt und die Kabelenden an ihren Strängen gleiten."),
        ("Cabinets, grilles, case and plates are boxy lofts with cut edges; masts, collars, poles and flanges are lathe work; legs, braces and cables are round bars, the coils closed rings of sixteen stations; knobs, corners, caps, dents and chips are lenses and balls.", "Gehäuse, Gitter, Pultgehäuse und Platten sind kantige Lofts mit gebrochenen Kanten; Standrohre, Muffen, Auszugsrohre und Flansche sind Drechselteile; Beine, Streben und Kabel sind Rundstäbe, die Ringe geschlossene Ringe aus sechzehn Stationen; Knöpfe, Ecken, Kappen, Dellen und Abplatzer sind Linsen und Kugeln."),
        ("Woofer target, horn, dents, labels, strips and patches stand 2 to 6 mm proud of their faces; braces and cables are slender bars of 10 mm; the halftone of the cabinets is a print effect and has no solid.", "Zielscheibe, Horn, Dellen, Etiketten, Streifen und Flecken stehen 2 bis 6 mm vor ihren Flächen; Streben und Kabel sind schlanke Stäbe von 10 mm; der Raster der Gehäuse ist ein Druckeffekt und hat kein Volumen."),
        ("Everything the drawing of this scale omits; hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Hände sind nur Lasten."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    marks = {"l": {"dent": (.1, 1.17), "scuff": "top-a", "label": 1.33, "tape": (-.02, -7), "chip": .8}, "r": {"dent": (-.1, 1.43), "scuff": "bottom-b", "label": 1.24, "tape": (.07, 9), "chip": .42}}
    for s, x, m in SIDES:
        k, spk, stand, cable = marks[s], f"spk-{s}", f"stand-{s}", f"cable-{s}"
        deep(f, f"{spk}-cabinet", spk, [(-.1675, x, 1.3675, .1925, .3075, 12), (.1675, x, 1.3675, .1225, .3075, 12)], HALF, PLY)
        deep(f, f"{spk}-grille", spk, [(-.1825, x, 1.3675, .152, .264, 5), (-.1675, x, 1.3675, .1725, .2825, 8)], MU, GRILLE)
        bead(f, f"{spk}-woofer-ring", spk, (x, 1.265, -.1825), (.14, .14, .004), BB, GRILLE)
        bead(f, f"{spk}-woofer-cone", spk, (x, 1.265, -.1825), (.1, .1, .006), MU, GRILLE)
        bead(f, f"{spk}-woofer-cap", spk, (x, 1.265, -.1825), (.042, .042, .008), BB, GRILLE)
        deep(f, f"{spk}-horn", spk, [(-.187, x, 1.53, .1, .05, 4), (-.18, x, 1.53, .1, .05, 4)], BB, GRILLE)
        bead(f, f"{spk}-dent", spk, (x + k["dent"][0], k["dent"][1], -.1825), (.045, .028, .005), OR, GRILLE, rotation=kit.turn("z", 25 * m))
        for name, sx, y in [("top-a", -1, 1.655), ("top-b", 1, 1.655), ("bottom-a", -1, 1.08), ("bottom-b", 1, 1.08)]:
            scuffed = name == k["scuff"]
            bead(f, f"{spk}-corner-{name}", spk, (x + sx * .1725, y, -.1475), (.03, .03, .03), CR if scuffed else BB, CORNER, role="detail" if scuffed else "body", steps=5)
        for sx, n in [(-1, "a"), (1, "b")]:
            flank(f, f"{spk}-handle-{n}", spk, x, sx, 0, 1.5, .075, .085, 5, .01, BB, BLACK)
        flank(f, f"{spk}-label", spk, x, 1, -.07, k["label"], .055, .038, 10, .004, CR, TAPE)
        lying(f, f"{spk}-tape", spk, x + k["tape"][0], -.11, 1.675, 1.68, .06, .03, k["tape"][1], 10, CR, TAPE, role="detail")
        deep(f, f"{spk}-plug", spk, [(.1675, x, 1.26, .015, .015, 3), (.2125, x, 1.26, .01, .01, 3)], MU, PLUG)
        bar(f, f"{spk}-cable-end", spk, [(x, 1.262, .2125, .01), (x, .596, .2125, .01)], BB, CABLE)
        lathe(f, f"{stand}-mast", stand, x, 0, [(.12, 0), (.12, .022), (1, .018), (1, 0)], BB, STAND)
        lathe(f, f"{stand}-clamp", stand, x, 0, [(1, 0), (1, .03), (1.04, .026), (1.04, 0)], OR, NYLON)
        lathe(f, f"{stand}-hinge", stand, x, 0, [(.57, 0), (.57, .034), (.6, .042), (.63, .034), (.63, 0)], OR, NYLON)
        lathe(f, f"{stand}-slider", stand, x, 0, [(.275, 0), (.275, .034), (.325, .03), (.325, 0)], OR, NYLON)
        for leg in SPOKES:
            bar(f, f"{stand}-leg-{leg}", stand, [spoke(x, leg, .04, .6, .015), spoke(x, leg, .54, .03, .011)], BB, STAND)
            bar(f, f"{stand}-brace-{leg}", stand, [spoke(x, leg, .03, .3, .01), spoke(x, leg, .29, .31, .01)], BB, STAND)
            bead(f, f"{stand}-foot-cap-{leg}", stand, spoke(x, leg, .546, .02, 0)[:3], (.022, .02, .022), BB, RUBBER, steps=5)
        bead(f, f"{stand}-chip", stand, (x, k["chip"], -.019), (.01, .04, .004), MU, STAND, steps=5)
        lathe(f, f"pole-{s}-tube", f"pole-{s}", x, .16, [(0, 0), (0, .0165), (.98, .0145), (.98, 0)], MU, POLE)
        zf = .23 if m > 0 else .195
        bar(f, f"{cable}-drop", cable, [(x, 1.214, .2125, .01), (x, .01, .2125, .01)], BB, CABLE)
        bar(f, f"{cable}-run", cable, [(x, .01, .2125, .01), (x + m * .45, .01, .24, .01), (m * .104, .01, zf, .01), (m * .17, .09, .19, .01), (m * .2, .15, .15, .01)], BB, CABLE)
        bar(f, f"{cable}-coil", cable, ring(x + m * .12, .2134, .115, .015, .015, 12), BB, CABLE)
    wide(f, "mixer-case", "mixer", [(-.24, .15, 0, .14, .13, 6), (-.224, .15, 0, .15, .14, 8), (.224, .15, 0, .15, .14, 8), (.24, .15, 0, .14, .13, 6)], OR, VINYL)
    deep(f, "mixer-panel", "mixer", [(-.143, 0, .1595, .225, .1275, 10), (-.14, 0, .1595, .225, .1275, 10)], TE, PANEL)
    for r, y in enumerate([.13, .185, .24]):
        for c, x in enumerate([-.196, -.146, -.096, -.046, .004, .054]):
            bead(f, f"mixer-knob-{r + 1}-{c + 1}", "mixer", (x, y, -.148), (.015, .015, .01), MU if r < 2 else CR, KNOB, steps=5)
    deep(f, "mixer-scribble-strip", "mixer", [(-.146, -.071, .082, .14, .015, 10), (-.14, -.071, .082, .14, .015, 10)], CR, TAPE)
    deep(f, "mixer-worn-patch", "mixer", [(-.145, .165, .112, .055, .032, 3), (-.14, .165, .112, .055, .032, 3)], MU, PANEL)
    for i, x in enumerate([.142, .19]):
        bead(f, f"mixer-master-{i + 1}", "mixer", (x, .112, -.148), (.018, .018, .01), BB, KNOB, steps=5)
    for i, (x, y) in enumerate([(.125, .228), (.165, .192), (.205, .245)]):
        bead(f, f"mixer-slider-{i + 1}", "mixer", (x, y, -.148), (.016, .015, .008), CR, KNOB, steps=5)
    f.slab("mixer-handle", "mixer", [(-.082, .3), (-.062, .33), (.062, .33), (.082, .3), (.058, .3), (.05, .314), (-.05, .314), (-.058, .3)], -.015, .015, BB, GRIP, order(-.015, .082, .33))
    wide(f, "mixer-fan-grille", "mixer", [(.24, .17, .02, .07, .07, 8), (.244, .17, .02, .07, .07, 8)], MU, PANEL)
    lying(f, "mixer-sticker", "mixer", -.155, .06, .3, .304, .05, .034, 6, 10, CR, TAPE)
    bar(f, "mixer-mains-cord", "mixer", [(.17, .06, .145, .01), (.175, .012, .3, .01), (.3, .01, .37, .01), (.515, .01, .4, .01)], BB, CABLE)
    wide(f, "mixer-mains-plug", "mixer", [(.512, .018, .403, .014, .016, 4), (.565, .018, .403, .018, .02, 5)], BB, KNOB)
    drawn = decisions(
        ("Poster cut: the two teal halftone cabinets with mustard grilles, woofer targets and dark horn slots on brown-black tripods with burnt-orange collars and mustard poles, the burnt-orange mixer with its teal panel and three rows of knobs, brown-black cables and coils.", "Plakatschnitt: die zwei petrolfarbenen Rastergehäuse mit senfgelben Gittern, Zielscheiben-Tieftönern und dunklen Hornschlitzen auf braunschwarzen Dreibeinen mit gebranntorangen Muffen und senfgelben Auszugsrohren, das gebranntorange Mischpult mit petrolfarbenem Bedienfeld und drei Knopfreihen, braunschwarze Kabel und Ringe."),
        ("Envelope 2.689 x 0.991 x 1.685 m. Legs thin from 30 to 22 mm, braces and cables are 20 mm instead of 10 and 8 mm so that they print; coils are rings of 30 mm; knobs are 30 mm instead of 16 mm, masters 36 mm; ball corners are 60 mm and stand 10 mm proud of the cabinet (the realistic drawing of this scale leaves them out); dents grow to 90 x 56 mm, the tape to 120 x 60 mm, the label to 110 x 76 mm, the chip to 80 mm.", "Hüllmass 2,689 x 0,991 x 1,685 m. Die Beine werden von 30 auf 22 mm dünner, Streben und Kabel messen 20 mm statt 10 und 8 mm, damit sie drucken; die Ringe sind 30 mm stark; Knöpfe sind 30 mm statt 16 mm gross, Summenregler 36 mm; die Kugelecken messen 60 mm und stehen 10 mm über das Gehäuse vor (die realistische Zeichnung dieses Massstabs lässt sie weg); die Dellen wachsen auf 90 x 56 mm, das Klebeband auf 120 x 60 mm, das Etikett auf 110 x 76 mm, der Abplatzer auf 80 mm."),
        ("Against 1:50: knobs are counted down from forty to eighteen, masters from three to two, sliders from five to three without their slots, ball corners from eight to the four in front, chips from two to one per mast; the handle dishes lose their grips, the clamp takes its knob in, the plug takes the connector plate in, the mixer plug goes into the cable, the feet go into the case; the cabinets lose their cut edges, the coil has twelve stations.", "Gegenüber 1:50: die Knöpfe sind von vierzig auf achtzehn reduziert, die Summenregler von drei auf zwei, die Schieber von fünf auf drei ohne ihre Schlitze, die Kugelecken von acht auf die vier vorderen, die Abplatzer von zwei auf einen je Standrohr; die Griffschalen verlieren ihre Griffe, die Klemme nimmt ihren Knopf auf, der Stecker die Anschlussplatte, der Pultstecker geht ins Kabel, die Füsse gehen ins Gehäuse; die Gehäuse verlieren ihre gebrochenen Kanten, der Ring hat zwölf Stationen."),
        ("Horn throat, scrape, cabinet feet, socket flange, fan slots, mains inlet.", "Hornhals, Schramme, Gehäusefüsse, Flansch, Lüfterschlitze, Netzbuchse."))
    modelled = decisions(
        ("The poster cut in the round: 102 unlit solids on the nine bones that carry something.", "Der Plakatschnitt als Körper: 102 unbeleuchtete Volumen an den neun Knochen, die etwas tragen."),
        ("Boxy lofts for cabinets, grilles, case and plates; lathe work for masts, collars and poles; round bars of at least 20 mm for legs, braces and cables; lenses and balls for knobs, corners, caps, dents and chips.", "Kantige Lofts für Gehäuse, Gitter, Pultgehäuse und Platten; Drechselteile für Standrohre, Muffen und Auszugsrohre; Rundstäbe von mindestens 20 mm für Beine, Streben und Kabel; Linsen und Kugeln für Knöpfe, Ecken, Kappen, Dellen und Abplatzer."),
        ("Target, horn, dents, labels, strip and patch stand 4 to 8 mm proud; the halftone has no solid.", "Zielscheibe, Horn, Dellen, Etiketten, Streifen und Fleck stehen 4 bis 8 mm vor; der Raster hat kein Volumen."),
        ("Everything the drawing of this scale omits; hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Hände sind nur Lasten."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.13)
    marks = {"l": {"dent": (.09, 1.16), "label": 1.32, "tape": -.02}, "r": {"dent": (-.09, 1.44), "label": 1.25, "tape": .06}}
    for s, x, m in SIDES:
        k, spk, stand, cable = marks[s], f"spk-{s}", f"stand-{s}", f"cable-{s}"
        deep(f, f"{spk}-cabinet", spk, [(-.1675, x, 1.3675, .1925, .3075, 14), (.1675, x, 1.3675, .1225, .3075, 14)], TE, PLY)
        deep(f, f"{spk}-grille", spk, [(-.1825, x, 1.3675, .16, .27, 6), (-.1675, x, 1.3675, .172, .282, 8)], MU, GRILLE)
        bead(f, f"{spk}-woofer-ring", spk, (x, 1.265, -.1825), (.14, .14, .004), BB, GRILLE, steps=5)
        bead(f, f"{spk}-woofer-cone", spk, (x, 1.265, -.1825), (.095, .095, .007), MU, GRILLE, steps=5)
        bead(f, f"{spk}-woofer-cap", spk, (x, 1.265, -.1825), (.045, .045, .01), BB, GRILLE, steps=5)
        deep(f, f"{spk}-horn", spk, [(-.189, x, 1.535, .1, .05, 6), (-.18, x, 1.535, .1, .05, 6)], BB, GRILLE)
        bead(f, f"{spk}-dent", spk, (x + k["dent"][0], k["dent"][1], -.1825), (.06, .04, .006), OR, GRILLE, steps=5)
        flank(f, f"{spk}-label", spk, x, 1, -.06, k["label"], .07, .05, 10, .006, CR, TAPE)
        lying(f, f"{spk}-tape", spk, x + k["tape"], -.105, 1.675, 1.681, .07, .035, 0, 10, CR, TAPE, role="detail")
        bar(f, f"{spk}-cable-end", spk, [(x, 1.262, .2125, .018), (x, .596, .2125, .018)], BB, CABLE)
        lathe(f, f"{stand}-mast", stand, x, 0, [(.12, 0), (.12, .024), (1, .019), (1, 0)], BB, STAND)
        lathe(f, f"{stand}-clamp", stand, x, 0, [(1, 0), (1, .034), (1.04, .03), (1.04, 0)], OR, NYLON)
        lathe(f, f"{stand}-hinge", stand, x, 0, [(.565, 0), (.565, .04), (.6, .05), (.635, .04), (.635, 0)], OR, NYLON)
        for leg in SPOKES:
            bar(f, f"{stand}-leg-{leg}", stand, [spoke(x, leg, .045, .6, .02), spoke(x, leg, .558, .0114, .018)], BB, STAND)
        lathe(f, f"pole-{s}-tube", f"pole-{s}", x, .16, [(0, 0), (0, .018), (.98, .018), (.98, 0)], MU, POLE)
        bar(f, f"{cable}-drop", cable, [(x, 1.214, .2125, .018), (x, .018, .2125, .018)], BB, CABLE)
        bar(f, f"{cable}-run", cable, [(x, .018, .2125, .018), (x + m * .45, .018, .24, .018), (m * .12, .018, .23 if m > 0 else .19, .018), (m * .2, .15, .158, .018)], BB, CABLE)
        bar(f, f"{cable}-coil", cable, ring(x + m * .12, .2134, .11, .018, .018, 10), BB, CABLE)
    wide(f, "mixer-case", "mixer", [(-.24, .15, 0, .136, .126, 6), (-.22, .15, 0, .15, .14, 8), (.22, .15, 0, .15, .14, 8), (.24, .15, 0, .136, .126, 6)], OR, VINYL)
    deep(f, "mixer-panel", "mixer", [(-.144, 0, .1595, .215, .1175, 10), (-.14, 0, .1595, .215, .1175, 10)], TE, PANEL)
    for r, y in enumerate([.125, .215]):
        for c, x in enumerate([-.18, -.108, -.036, .036]):
            bead(f, f"mixer-knob-{r + 1}-{c + 1}", "mixer", (x, y, -.148), (.025, .025, .012), MU if r < 1 else CR, KNOB, steps=5)
    bead(f, "mixer-master", "mixer", (.15, .13, -.148), (.03, .03, .012), BB, KNOB, steps=5)
    f.slab("mixer-handle", "mixer", [(-.08, .3), (-.06, .336), (.06, .336), (.08, .3)], -.018, .018, BB, GRIP, order(-.018, .08, .336))
    bar(f, "mixer-mains-cord", "mixer", [(.17, .06, .15, .018), (.2, .018, .3, .018), (.5, .018, .405, .018)], BB, CABLE)
    drawn = decisions(
        ("Stencil: teal wedge cabinets with a mustard grille, the woofer target and a dark horn bar, brown-black tripods with two burnt-orange collars and a mustard pole, the burnt-orange mixer with a teal panel and eight knobs, brown-black cables as ropes with a coil at each stand.", "Schablone: petrolfarbene Keilgehäuse mit senfgelbem Gitter, Zielscheibe und dunklem Hornbalken, braunschwarze Dreibeine mit zwei gebranntorangen Muffen und senfgelbem Auszugsrohr, das gebranntorange Mischpult mit petrolfarbenem Bedienfeld und acht Knöpfen, braunschwarze Kabel als Seile mit einem Ring an jedem Stativ."),
        ("Envelope 2.695 x 0.995 x 1.681 m. Every carrier is at least 36 mm: legs 40 to 36 mm instead of 25 mm, their foot points set 8 mm out and resting on the floor without caps, cables 36 mm instead of 8 mm, the pole 36 mm, the coil a ring of 36 mm; knobs are 50 mm, the master 60 mm; the dent is 120 x 80 mm, the tape 140 x 70 mm, the label 140 x 100 mm; the handle is a wedge of 36 mm.", "Hüllmass 2,695 x 0,995 x 1,681 m. Jeder Träger misst mindestens 36 mm: die Beine 40 bis 36 mm statt 25 mm, ihre Fusspunkte 8 mm nach aussen gesetzt und ohne Kappen auf dem Boden, die Kabel 36 mm statt 8 mm, das Auszugsrohr 36 mm, der Ring 36 mm; Knöpfe sind 50 mm, der Summenregler 60 mm gross; die Delle misst 120 x 80 mm, das Klebeband 140 x 70 mm, das Etikett 140 x 100 mm; der Griff ist ein Keil von 36 mm."),
        ("Against 1:100: knobs are counted down from eighteen to eight, masters to one; the halftone of the cabinets is flattened to solid teal; foot caps go into the legs, the plug into the cable end, the tape lies straight; four inks remain because grille and knobs keep their mustard.", "Gegenüber 1:100: die Knöpfe sind von achtzehn auf acht reduziert, die Summenregler auf einen; der Raster der Gehäuse ist zu vollem Petrol geglättet; die Fusskappen gehen in die Beine, der Stecker ins Kabelende, das Klebeband liegt gerade; vier Farben bleiben, weil Gitter und Knöpfe ihr Senfgelb behalten."),
        ("Ball corners, handle dishes, braces, sliding collars, chips, sliders, scribble strip, worn patch, sticker, fan grille, mains plug.", "Kugelecken, Griffschalen, Streben, Schiebemuffen, Abplatzer, Schieber, Beschriftungsstreifen, abgegriffene Stelle, Aufkleber, Lüftergitter, Netzstecker."))
    modelled = decisions(
        ("The stencil in the round: 53 unlit solids; poles, speakers and cable ends stay on their own bones.", "Die Schablone als Körper: 53 unbeleuchtete Volumen; Auszugsrohre, Lautsprecher und Kabelenden bleiben an ihren eigenen Knochen."),
        ("Boxy lofts for cabinets, grilles, case and panel; lathe work for masts, collars and poles; round bars of 36 mm for legs and cables; lenses for target, knobs and dents.", "Kantige Lofts für Gehäuse, Gitter, Pultgehäuse und Bedienfeld; Drechselteile für Standrohre, Muffen und Auszugsrohre; Rundstäbe von 36 mm für Beine und Kabel; Linsen für Zielscheibe, Knöpfe und Dellen."),
        ("Target, horn, dent, label and tape stand 6 to 10 mm proud.", "Zielscheibe, Horn, Delle, Etikett und Klebeband stehen 6 bis 10 mm vor."),
        ("Everything the drawing of this scale omits; hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Hände sind nur Lasten."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for s, x, m in SIDES:
        spk, stand, cable = f"spk-{s}", f"stand-{s}", f"cable-{s}"
        deep(f, f"{spk}-cabinet", spk, [(-.1825, x, 1.3675, .19, .3075, 14), (.1675, x, 1.3675, .125, .3075, 14)], TE, PLY)
        bead(f, f"{spk}-woofer", spk, (x, 1.25, -.1825), (.13, .13, .006), BB, GRILLE, steps=5)
        deep(f, f"{spk}-horn", spk, [(-.1885, x, 1.54, .11, .055, 6), (-.18, x, 1.54, .11, .055, 6)], BB, GRILLE)
        bar(f, f"{spk}-cable-end", spk, [(x, 1.26, .2125, .04), (x, .556, .2125, .04)], BB, CABLE)
        lathe(f, f"{stand}-mast", stand, x, 0, [(.12, 0), (.12, .045), (1.04, .04), (1.04, 0)], BB, STAND)
        for leg in SPOKES:
            bar(f, f"{stand}-leg-{leg}", stand, [spoke(x, leg, .06, .62, .045), spoke(x, leg, .541, .0252, .04)], BB, STAND)
        lathe(f, f"pole-{s}-tube", f"pole-{s}", x, .16, [(0, 0), (0, .04), (.98, .04), (.98, 0)], BB, POLE)
        bar(f, f"{cable}-drop", cable, [(x, .954, .2125, .04), (x, .04, .2125, .04), (x + m * .4, .04, .23, .04), (m * .14, .04, .2125, .04)], BB, CABLE)
    wide(f, "mixer-case", "mixer", [(-.24, .15, 0, .15, .14, 10), (.24, .15, 0, .15, .14, 10)], OR, VINYL)
    deep(f, "mixer-panel", "mixer", [(-.146, 0, .1595, .215, .1175, 10), (-.14, 0, .1595, .215, .1175, 10)], TE, PANEL)
    deep(f, "mixer-knob-bar", "mixer", [(-.152, -.06, .17, .13, .05, 6), (-.14, -.06, .17, .13, .05, 6)], CR, KNOB)
    bar(f, "mixer-mains-cord", "mixer", [(.17, .06, .15, .04), (.2, .04, .3, .04), (.5, .04, .383, .04)], BB, CABLE)
    drawn = decisions(
        ("Pictogram: two teal blocks, each with a dark woofer disc and a dark horn bar, on brown-black tripods, a burnt-orange block with a teal panel and one cream bar of knobs between them, and the cables as dark ropes along the floor.", "Piktogramm: zwei petrolfarbene Blöcke, jeder mit dunkler Tieftönerscheibe und dunklem Hornbalken, auf braunschwarzen Dreibeinen, dazwischen ein gebranntoranger Block mit petrolfarbenem Bedienfeld und einem cremefarbenen Knopfbalken, die Kabel als dunkle Seile über den Boden."),
        ("Envelope 2.695 x 0.995 x 1.675 m. Every carrier is 80 mm so that it prints: mast 90 to 80 mm instead of 38 mm, legs 90 to 80 mm instead of 25 mm with their foot points set 9 mm inwards and resting on the floor, pole 80 mm, cables and mains cord 80 mm instead of 8 mm; the woofer is a disc of 260 mm, the horn a bar of 220 x 110 mm, the knobs one bar of 260 x 100 mm.", "Hüllmass 2,695 x 0,995 x 1,675 m. Jeder Träger misst 80 mm, damit er druckt: das Standrohr 90 bis 80 mm statt 38 mm, die Beine 90 bis 80 mm statt 25 mm mit 9 mm nach innen gesetzten Fusspunkten auf dem Boden, das Auszugsrohr 80 mm, Kabel und Netzkabel 80 mm statt 8 mm; der Tieftöner ist eine Scheibe von 260 mm, das Horn ein Balken von 220 x 110 mm, die Knöpfe ein Balken von 260 x 100 mm."),
        ("Against 1:200: three inks remain, the mustard grille goes into the teal block, the pole turns brown-black, the knobs are one cream bar; drop and floor run of each cable are one rope, the collars go into the mast.", "Gegenüber 1:200: drei Farben bleiben, das senfgelbe Gitter geht im petrolfarbenen Block auf, das Auszugsrohr wird braunschwarz, die Knöpfe sind ein cremefarbener Balken; Strang und Bodenlauf jedes Kabels sind ein Seil, die Muffen gehen ins Standrohr."),
        ("Woofer cone and cap, dents, labels, tape, coils, master knob, handle.", "Tieftönermembran und Kappe, Dellen, Etiketten, Klebeband, Ringe, Summenregler, Griff."))
    modelled = decisions(
        ("The pictogram in the round: 24 unlit solids; poles, speakers and cable ends stay on their own bones.", "Das Piktogramm als Körper: 24 unbeleuchtete Volumen; Auszugsrohre, Lautsprecher und Kabelenden bleiben an ihren eigenen Knochen."),
        ("Three blocks and a panel as boxy lofts, masts and poles turned, legs and cables as round bars of 80 mm, woofers as lenses.", "Drei Blöcke und ein Bedienfeld als kantige Lofts, Standrohre und Auszugsrohre gedrechselt, Beine und Kabel als Rundstäbe von 80 mm, Tieftöner als Linsen."),
        ("Woofer, horn and knob bar stand 6 to 12 mm proud.", "Tieftöner, Horn und Knopfbalken stehen 6 bis 12 mm vor."),
        ("Everything the drawing of this scale omits; hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Hände sind nur Lasten."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
