"""🏢️ Retro: reclaimed unitised aluminium facade element leaning in its steel stillage, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-facade-element.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, blob
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "reclaimed-facade-element", "🧱️components/reclaimed-facade-element"
ST, PA, PB, EL = "stillage", "pad-a", "pad-b", "element"
CAP, INNER, PLY, GLASS, SHEET, ZINC, HOOK, EPDM, STEEL, RUBBER, PINE = "anodised-aluminium", "inner-aluminium", "polyamide", "float-glass", "coated-aluminium-sheet", "galvanised-steel", "bracket-aluminium", "epdm", "stillage-steel", "rubber-strip", "pad-softwood"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed facade element: a mustard aluminium frame around a teal pane and a cream spandrel sheet, burnt-orange hooks and stillage posts, brown-black runners, rubber and gasket cords.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Fassadenelements gezeichnet: ein senfgelber Aluminiumrahmen um eine petrolfarbene Scheibe und ein cremefarbenes Brüstungsblech, gebranntorange Haken und Gestellpfosten, braunschwarze Kufen, Gummi und Dichtungsschnüre."}


def rank(near, ahead, top):
    """🧭️ Paint order of a part: elevation by its outer (lowest lateral) face, front by its forward face, plan by its top."""
    return (3 - near, ahead, top)


def rise(f, id, bone, stations, swatch, material, z, role="body", **kw):
    """🗼️ A boxy bar through level stations (height, centre ahead, centre lateral, half ahead, half lateral, squareness): leaning posts, hooks."""
    f._loft(id, bone, [f.section(bone, (x, y, zc), hz, hx, n, kit.Z, kit.X) for y, x, zc, hx, hz, n in stations], swatch, material, z, role, kit.VIEWS, True, kw)


def lay(f, id, bone, stations, swatch, material, z, role="body", **kw):
    """🛷️ A boxy bar through upright stations standing across the lateral axis (lateral, centre ahead, centre height, half ahead, half height, squareness): runners."""
    f._loft(id, bone, [f.section(bone, (x, y, zc), hx, hy, n, kit.X, kit.Y) for zc, x, y, hx, hy, n in stations], swatch, material, z, role, kit.VIEWS, True, kw)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for tag, x in [("a", .03), ("b", 1.32)]:
        lay(f, f"runner-{tag}", ST, [(-.25, x, .052, .034, .028, 9), (-.19, x, .04, .04, .04, 9), (.89, x, .04, .04, .04, 9), (.95, x, .052, .034, .028, 9)], BB, STEEL, rank(-.25, x + .04, .08))
        px = .03 if tag == "a" else 1.32
        inner = .008 if tag == "a" else -.008
        rise(f, f"post-{tag}", ST, [(.08, px, .1095, .03, .03, 9), (2.6, px - inner, .2757, .022, .02, 9)], OR, STEEL, rank(.0794, px + .03, 2.6))
        rise(f, f"rubber-strip-{tag}", ST, [(.45, px, .1003, .025, .005, 9), (2.55, px, .2471, .025, .005, 9)], BB, RUBBER, rank(.0953, px + .025, 2.55))
        f.path(f"brace-{tag}", ST, [(px, .08, .893, .033), (px, 1.02, .5665, .027), (px, 1.9, .261, .021)], MU, STEEL, rank(.24, px + .03, 1.95), n=9)
    f.slab("cross-beam-front", ST, [(.07, 0), (1.28, 0), (1.28, .08), (.07, .08)], -.075, .005, OR, STEEL, rank(-.075, 1.28, .08))
    f.slab("cross-beam-rear", ST, [(.07, 0), (1.28, 0), (1.28, .08), (.07, .08)], .87, .95, OR, STEEL, rank(.87, 1.28, .08))
    f.slab("top-rail", ST, [(0, 2.6), (1.35, 2.6), (1.35, 2.652), (1.342, 2.66), (.008, 2.66), (0, 2.652)], .2557, .3157, MU, STEEL, rank(.2557, 1.35, 2.66))
    for bone in (PA, PB):
        f.board(bone, bone, [(0, -.164), (.008, -.172), (.072, -.172), (.08, -.164), (.08, .07), (.072, .078), (.008, .078), (0, .07)], 0, .08, CR, PINE, rank(-.172, 1.36 if bone == PB else .07, .16), role="detail")
    for tag, a, b in [("left", 0, .04), ("right", 1.31, 1.35)]:
        o, i = (a, b) if tag == "left" else (b, a)
        cut = .008 if tag == "left" else -.008
        f.slab(f"cap-{tag}", EL, [(o, .168), (o + cut, .16), (i, .16), (i, 3.66), (o + cut, 3.66), (o, 3.652)], -.075, -.061, MU, CAP, rank(-.075, b, 3.66))
        f.slab(f"break-{tag}", EL, [(a, .16), (b, .16), (b, 3.66), (a, 3.66)], -.061, -.033, BB, PLY, rank(-.061, b, 3.66))
        f.slab(f"mullion-{tag}", EL, [(a, .16), (b, .16), (b, 3.66), (a, 3.66)], -.033, .075, MU, INNER, rank(-.033, b, 3.66))
    for tag, y0, y1 in [("sill", .16, .2), ("middle", 1.22, 1.28), ("head", 3.62, 3.66)]:
        f.slab(f"cap-{tag}", EL, [(.04, y0), (1.31, y0), (1.31, y1), (.04, y1)], -.075, -.061, MU, CAP, rank(-.075, 1.31, y1))
        f.slab(f"transom-{tag}", EL, [(.04, y0), (1.31, y0), (1.31, y1), (.04, y1)], -.033, .075, MU, INNER, rank(-.033, 1.31, y1))
        if tag != "middle":
            f.slab(f"break-{tag}", EL, [(.04, y0), (1.31, y0), (1.31, y1), (.04, y1)], -.061, -.033, BB, PLY, rank(-.061, 1.31, y1))
    f.slab("glass", EL, [(.025, 1.265), (1.325, 1.265), (1.325, 3.635), (.025, 3.635)], -.061, -.033, TE, GLASS, rank(-.061, 1.325, 3.635))
    f.slab("spandrel-sheet", EL, [(.025, .185), (1.325, .185), (1.325, 1.235), (.025, 1.235)], -.061, -.045, CR, SHEET, rank(-.061, 1.325, 1.235), role="detail")
    f.slab("spandrel-tray", EL, [(.04, .2), (1.31, .2), (1.31, 1.22), (.04, 1.22)], -.045, .044, TE, ZINC, rank(-.045, 1.31, 1.22))
    f.slab("reflex-a", EL, [(.33, 1.88), (.41, 1.88), (.86, 2.78), (.78, 2.78)], -.064, -.061, CR, GLASS, rank(-.064, .86, 2.78), role="detail")
    f.slab("reflex-b", EL, [(.53, 1.82), (.575, 1.82), (.875, 2.42), (.83, 2.42)], -.064, -.061, CR, GLASS, rank(-.064, .875, 2.42), role="detail")
    f.slab("tape-residue", EL, [(.14, 3.36), (.36, 3.36), (.36, 3.45), (.31, 3.43), (.26, 3.45), (.2, 3.425), (.14, 3.45)], -.064, -.061, MU, GLASS, rank(-.064, .36, 3.45), role="detail")
    f.slab("sealant-residue-left", EL, [(0, .56), (.01, .6), (.012, 1.2), (.007, 1.26), (.012, 1.32), (.011, 2.0), (0, 2.06)], -.078, -.075, BB, EPDM, rank(-.078, .012, 2.06), role="detail")
    f.slab("sealant-residue-right", EL, [(1.35, 1.66), (1.34, 1.7), (1.338, 2.4), (1.343, 2.46), (1.338, 2.52), (1.339, 3.4), (1.35, 3.46)], -.078, -.075, BB, EPDM, rank(-.078, 1.35, 3.46), role="detail")
    for i, x in enumerate([.3, 1.05]):
        f.orb(f"blind-fixing-hole-{i + 1}", EL, (x, 1.25, -.075), (.011, .011, .002), BB, CAP, rank(-.077, x + .011, 1.261), role="detail", steps=5)
    f.path("scratch-a", EL, [(.22, .94, -.062, .004), (.52, .82, -.062, .005), (.83, .77, -.062, .004)], TE, SHEET, rank(-.066, .83, .94), role="texture", slender=True)
    f.path("scratch-b", EL, [(.92, .49, -.062, .004), (1.14, .38, -.062, .004)], TE, SHEET, rank(-.066, 1.14, .49), role="texture", slender=True)
    f.slab("dent", EL, blob([(.5, .46), (.58, .425), (.655, .465), (.62, .54), (.53, .535)], 4), -.063, -.061, TE, SHEET, rank(-.063, .655, .54), role="detail")
    for i, (x, y) in enumerate([(.36, 1.1), (.71, 1.045), (.99, .985)]):
        f.slab(f"run-off-streak-{i + 1}", EL, [(x - .009, 1.22), (x + .009, 1.22), (x + .003, y)], -.064, -.061, OR, SHEET, rank(-.064, x + .009, 1.22), role="texture")
    for tag, x in [("a", .02), ("b", 1.33)]:
        rise(f, f"hook-bracket-{tag}", EL, [(3.36, x, .09, .008, .015, 9), (3.47, x, .096, .008, .021, 9), (3.5, x, .135, .008, .06, 9), (3.54, x, .135, .008, .06, 9)], OR, HOOK, rank(.075, x + .008, 3.54))
        rise(f, f"hook-lip-{tag}", EL, [(3.43, x, .1865, .008, .0085, 9), (3.5, x, .183, .008, .012, 9)], OR, HOOK, rank(.172, x + .008, 3.5))
        f.path(f"jacking-bolt-{tag}", EL, [(x, 3.54, .145, .008), (x, 3.652, .145, .006)], BB, HOOK, rank(.137, x + .008, 3.652), role="detail")
    f.path("gasket-head", EL, [(.2, 3.668, .012, .007), (.45, 3.668, .024, .008), (.7, 3.668, .002, .008), (.95, 3.668, .014, .007)], BB, EPDM, rank(-.006, .95, 3.676), role="detail", slender=True)
    f.path("gasket-loose", EL, [(.03, 3.6, -.083, .007), (.05, 3.5, -.083, .007), (.088, 3.38, -.083, .007), (.074, 3.28, -.083, .007), (.1, 3.215, -.083, .006)], BB, EPDM, rank(-.09, .1, 3.6), role="detail", slender=True)
    for tag, x in [("a", 0), ("b", 1.35)]:
        f.orb(f"lifting-hole-{tag}", EL, (x, 3.6, .02), (.002, .011, .011), BB, INNER, rank(.009, x + .002, 3.611), role="detail", steps=5)
    drawn = decisions(
        ("A tall thin slab of 1.35 x 3.50 m leaning 4 degrees in a triangular stillage, cut from four inks: a mustard aluminium frame with one transom at a third of the height, a teal pane above a cream spandrel sheet, burnt-orange posts and hooks, brown-black runners, rubber and gasket cords.", "Eine hohe dünne Scheibe von 1,35 x 3,50 m, 4 Grad geneigt in einem dreieckigen Gestell, aus vier Farben geschnitten: ein senfgelber Aluminiumrahmen mit einem Riegel auf einem Drittel der Höhe, eine petrolfarbene Scheibe über einem cremefarbenen Brüstungsblech, gebranntorange Pfosten und Haken, braunschwarze Kufen, Gummi und Dichtungsschnüre."),
        ("Envelope kept at 1.37 x 1.2 x 3.67 m. Posts taper from 60 x 60 mm at the runner to 44 x 40 mm under the rail and braces from 66 to 42 mm, all thinned towards the inside; the runners are sleds with tips raised by 24 mm; cap corners and rail ends are cut by 8 mm; each hook is a boomerang that widens from 30 to 120 mm.", "Hüllmass 1,37 x 1,2 x 3,67 m gehalten. Die Pfosten verjüngen sich von 60 x 60 mm an der Kufe auf 44 x 40 mm unter dem Holm, die Streben von 66 auf 42 mm, alle nach innen; die Kufen sind Schlitten mit um 24 mm angehobenen Spitzen; Deckschalenecken und Holmenden sind um 8 mm gebrochen; jeder Haken ist ein Bumerang, der sich von 30 auf 120 mm weitet."),
        ("The frame is a sandwich of mustard cap, brown-black thermal break and mustard inner profile without gasket lines; the pane is opaque teal with two cream reflection bars and a mustard tape remnant with a torn edge; the spandrel is a 16 mm cream sheet in front of a teal tray block. Traces of use: black sealant strips 12 mm wide on both mullion edges, two fixing holes as 22 mm dots in the transom, two teal scratches, the dent as a teal kidney, three burnt-orange run-off wedges, the gasket cord on the head and the curled one hanging at the top left, both 14 mm thick, lifting holes as 22 mm dots.", "Der Rahmen ist ein Sandwich aus senfgelber Deckschale, braunschwarzer thermischer Trennung und senfgelbem Innenprofil ohne Dichtungslinien; die Scheibe ist deckend petrol mit zwei cremefarbenen Spiegelungen und einem senfgelben Klebebandrest mit Risskante; die Brüstung ist ein 16 mm starkes cremefarbenes Blech vor einem petrolfarbenen Wannenblock. Gebrauchsspuren: schwarze, 12 mm breite Dichtstoffstreifen an beiden Pfostenkanten, zwei Befestigungslöcher als 22-mm-Punkte im Riegel, zwei petrolfarbene Kratzer, die Delle als petrolfarbene Niere, drei gebranntorange Ablaufkeile, die Dichtungsschnur auf dem Kopf und die geringelte, oben links hängende, beide 14 mm stark, Hebebohrungen als 22-mm-Punkte."),
        ("Glazing gaskets, cap joints, interlock leg, spacer and second pane, mineral wool, bracket screws, shackle wear, foil remnant, pad grain; the stillage does not show through the pane.", "Verglasungsdichtungen, Deckschalenstösse, Kupplungssteg, Abstandhalter und zweite Scheibe, Mineralwolle, Konsolenschrauben, Schäkelspuren, Folienrest, Maserung der Unterlagen; das Gestell scheint nicht durch die Scheibe."))
    modelled = decisions(
        ("The same cut-out in the round: 53 unlit solids, one per drawn part, on stillage, pads and element, so the element tilts and lifts off as one slab.", "Derselbe Scherenschnitt als Körper: 53 unbeleuchtete Volumen, eines je gezeichnetem Teil, an Gestell, Unterlagen und Element, sodass das Element als eine Scheibe kippt und abhebt."),
        ("Posts, runners and hooks are boxy lofts with the tapers of the drawing, braces squared tapered bars, frame members and panels extruded plates with 8 mm cut corners.", "Pfosten, Kufen und Haken sind kantige Lofts mit den Verjüngungen der Zeichnung, die Streben kantige verjüngte Stäbe, Rahmenteile und Füllungen extrudierte Platten mit 8 mm gebrochenen Ecken."),
        ("Reflections, tape, dent, streaks and sealant are plates 2 to 3 mm proud of their surface, holes flat discs, scratches and cords thin round bars; the glass is one 28 mm plate, the spandrel a 16 mm sheet on an 89 mm block.", "Spiegelungen, Klebeband, Delle, Läufe und Dichtstoff sind 2 bis 3 mm vorstehende Platten, Löcher flache Scheiben, Kratzer und Schnüre dünne Rundstäbe; das Glas ist eine 28-mm-Platte, die Brüstung ein 16-mm-Blech auf einem 89-mm-Block."),
        ("Gaskets, joints, interlock leg, spacer, cavity, wool and screws have no solid.", "Dichtungen, Stösse, Kupplungssteg, Abstandhalter, Scheibenzwischenraum, Wolle und Schrauben haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)
    for tag, x, inner in [("a", .03, .006), ("b", 1.32, -.006)]:
        lay(f, f"runner-{tag}", ST, [(-.25, x, .055, .04, .025, 9), (-.16, x, .04, .04, .04, 9), (.86, x, .04, .04, .04, 9), (.95, x, .055, .04, .025, 9)], BB, STEEL, rank(-.25, x + .04, .08))
        rise(f, f"post-{tag}", ST, [(.08, x, .1045, .03, .035, 9), (2.6, x - inner, .2686, .024, .023, 9)], OR, STEEL, rank(.0694, x + .03, 2.6))
        f.path(f"brace-{tag}", ST, [(x, .08, .895, .032), (x, 1.9, .262, .022)], MU, STEEL, rank(.24, x + .03, 1.95), n=9)
    f.slab("cross-beam-front", ST, [(.07, 0), (1.28, 0), (1.28, .08), (.07, .08)], -.075, .005, OR, STEEL, rank(-.075, 1.28, .08))
    f.slab("cross-beam-rear", ST, [(.07, 0), (1.28, 0), (1.28, .08), (.07, .08)], .87, .95, OR, STEEL, rank(.87, 1.28, .08))
    f.slab("top-rail", ST, [(0, 2.6), (1.35, 2.6), (1.35, 2.66), (0, 2.66)], .2557, .3157, MU, STEEL, rank(.2557, 1.35, 2.66))
    for bone in (PA, PB):
        f.board(bone, bone, [(0, -.172), (.08, -.172), (.08, .078), (0, .078)], 0, .08, CR, PINE, rank(-.172, 1.36 if bone == PB else .07, .16), role="detail")
    for tag, a, b in [("left", 0, .04), ("right", 1.31, 1.35)]:
        f.slab(f"mullion-{tag}", EL, [(a, .16), (b, .16), (b, 3.66), (a, 3.66)], -.075, .075, MU, CAP, rank(-.075, b, 3.66))
    for tag, y0, y1 in [("sill", .16, .2), ("middle", 1.22, 1.28), ("head", 3.62, 3.66)]:
        f.slab(f"transom-{tag}", EL, [(.04, y0), (1.31, y0), (1.31, y1), (.04, y1)], -.075, .075, MU, CAP, rank(-.075, 1.31, y1))
    f.slab("glass", EL, [(.03, 1.27), (1.32, 1.27), (1.32, 3.63), (.03, 3.63)], -.061, -.031, TE, GLASS, rank(-.061, 1.32, 3.63))
    f.slab("spandrel-sheet", EL, [(.03, .19), (1.32, .19), (1.32, 1.23), (.03, 1.23)], -.061, -.031, CR, SHEET, rank(-.061, 1.32, 1.23), role="detail")
    f.slab("spandrel-tray", EL, [(.04, .2), (1.31, .2), (1.31, 1.22), (.04, 1.22)], -.031, .044, TE, ZINC, rank(-.031, 1.31, 1.22))
    f.slab("reflex-a", EL, [(.34, 1.9), (.43, 1.9), (.86, 2.76), (.77, 2.76)], -.065, -.061, CR, GLASS, rank(-.065, .86, 2.76), role="detail")
    f.slab("reflex-b", EL, [(.55, 1.84), (.61, 1.84), (.87, 2.36), (.81, 2.36)], -.065, -.061, CR, GLASS, rank(-.065, .87, 2.36), role="detail")
    f.slab("tape-residue", EL, [(.14, 3.36), (.36, 3.36), (.36, 3.45), (.27, 3.42), (.14, 3.45)], -.065, -.061, MU, GLASS, rank(-.065, .36, 3.45), role="detail")
    f.orb("blind-fixing-hole", EL, (.3, 1.25, -.075), (.015, .015, .003), BB, CAP, rank(-.078, .315, 1.265), role="detail", steps=5)
    f.path("scratch", EL, [(.22, .94, -.064, .008), (.55, .81, -.064, .009), (.83, .77, -.064, .008)], TE, SHEET, rank(-.072, .83, .94), role="texture", slender=True)
    f.slab("dent", EL, blob([(.49, .46), (.58, .42), (.67, .465), (.63, .55), (.52, .545)], 3), -.065, -.061, TE, SHEET, rank(-.065, .67, .55), role="detail")
    for i, (x, y) in enumerate([(.36, 1.08), (.85, 1.0)]):
        f.slab(f"run-off-streak-{i + 1}", EL, [(x - .015, 1.22), (x + .015, 1.22), (x + .004, y)], -.065, -.061, OR, SHEET, rank(-.065, x + .015, 1.22), role="texture")
    for tag, x in [("a", .02), ("b", 1.33)]:
        rise(f, f"hook-bracket-{tag}", EL, [(3.36, x, .095, .01, .02, 9), (3.48, x, .095, .01, .02, 9), (3.5, x, .135, .01, .06, 9), (3.54, x, .135, .01, .06, 9)], OR, HOOK, rank(.075, x + .01, 3.54))
    f.path("gasket-head", EL, [(.2, 3.67, .012, .01), (.58, 3.67, 0, .01), (.95, 3.67, .014, .01)], BB, EPDM, rank(-.01, .95, 3.68), role="detail", slender=True)
    f.path("gasket-loose", EL, [(.03, 3.6, -.086, .01), (.085, 3.4, -.086, .01), (.09, 3.23, -.086, .01)], BB, EPDM, rank(-.096, .1, 3.6), role="detail", slender=True)
    drawn = decisions(
        ("The leaning slab as a poster: one mustard frame around the teal pane and the cream spandrel sheet, burnt-orange posts and hooks, mustard braces and rail, brown-black sled runners.", "Die geneigte Scheibe als Plakat: ein senfgelber Rahmen um die petrolfarbene Scheibe und das cremefarbene Brüstungsblech, gebranntorange Pfosten und Haken, senfgelbe Streben und Holm, braunschwarze Schlittenkufen."),
        ("Envelope kept. Posts taper from 60 x 70 mm (with the rubber strip) to 48 x 46 mm and braces from 64 to 44 mm, thinned inwards; the hooks are thickened from 16 to 20 mm and both gasket cords from 12 to 20 mm so they print.", "Hüllmass gehalten. Die Pfosten verjüngen sich von 60 x 70 mm (mit dem Gummistreifen) auf 48 x 46 mm, die Streben von 64 auf 44 mm, nach innen; die Haken sind von 16 auf 20 mm und beide Dichtungsschnüre von 12 auf 20 mm verstärkt, damit sie drucken."),
        ("Merged against 1:50: cap, thermal break and inner profile into one mustard section of 150 mm, rubber strips into the posts, hook and lip into one L. Counted down: scratches 2 to 1 (16 mm wide), run-off wedges 3 to 2 (30 mm wide), fixing holes 2 to 1 (30 mm dot); the tape remnant keeps one tear, the dent kidney grows to 180 mm, corner cuts are dropped.", "Gegenüber 1:50 verschmolzen: Deckschale, thermische Trennung und Innenprofil zu einem senfgelben Querschnitt von 150 mm, die Gummistreifen in die Pfosten, Haken und Nase zu einem L. Heruntergezählt: Kratzer 2 auf 1 (16 mm breit), Ablaufkeile 3 auf 2 (30 mm breit), Befestigungslöcher 2 auf 1 (30-mm-Punkt); der Klebebandrest behält einen Riss, die Dellenniere wächst auf 180 mm, die Eckschnitte entfallen."),
        ("Thermal break line, sealant strips, jacking bolts, lifting holes, second scratch, third streak and everything 1:50 already omits.", "Linie der thermischen Trennung, Dichtstoffstreifen, Stellschrauben, Hebebohrungen, zweiter Kratzer, dritter Lauf und alles, was 1:50 schon weglässt."))
    modelled = decisions(
        ("31 unlit solids, one per drawn part, on stillage, pads and element.", "31 unbeleuchtete Volumen, eines je gezeichnetem Teil, an Gestell, Unterlagen und Element."),
        ("Posts, runners and L hooks are boxy lofts with the tapers of the drawing, braces squared tapered bars, the frame five extruded bars 150 mm deep.", "Pfosten, Kufen und L-Haken sind kantige Lofts mit den Verjüngungen der Zeichnung, die Streben kantige verjüngte Stäbe, der Rahmen fünf extrudierte, 150 mm tiefe Stäbe."),
        ("Glass and sheet are 30 mm plates, the tray a 75 mm block; reflections, tape, dent and streaks are 4 mm plates proud of the face, the hole a flat disc, scratch and cords round bars of 16 and 20 mm.", "Glas und Blech sind 30-mm-Platten, die Wanne ein 75-mm-Block; Spiegelungen, Klebeband, Delle und Läufe sind 4 mm vorstehende Platten, das Loch eine flache Scheibe, Kratzer und Schnüre Rundstäbe von 16 und 20 mm."),
        ("Thermal break, rubber strips, bolts, sealant and lifting holes have no solid.", "Thermische Trennung, Gummistreifen, Schrauben, Dichtstoff und Hebebohrungen haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200)
    for tag, x, inner in [("a", .03, .015), ("b", 1.32, -.015)]:
        lay(f, f"runner-{tag}", ST, [(-.25, x, .05, .04, .03, 9), (-.15, x, .04, .04, .04, 9), (.95, x, .04, .04, .04, 9)], BB, STEEL, rank(-.25, x + .04, .08))
        rise(f, f"post-{tag}", ST, [(.08, x, .1045, .04, .035, 9), (2.6, x - inner, .2707, .025, .025, 9)], OR, STEEL, rank(.0694, x + .04, 2.6))
        f.path(f"brace-{tag}", ST, [(x, .08, .895, .03), (x, 1.92, .262, .02)], MU, STEEL, rank(.24, x + .03, 1.95), n=9)
    f.slab("cross-beam-front", ST, [(.07, 0), (1.28, 0), (1.28, .08), (.07, .08)], -.075, .005, OR, STEEL, rank(-.075, 1.28, .08))
    f.slab("cross-beam-rear", ST, [(.07, 0), (1.28, 0), (1.28, .08), (.07, .08)], .87, .95, OR, STEEL, rank(.87, 1.28, .08))
    f.slab("top-rail", ST, [(0, 2.6), (1.35, 2.6), (1.35, 2.66), (0, 2.66)], .2457, .3157, MU, STEEL, rank(.2457, 1.35, 2.66))
    for bone in (PA, PB):
        f.board(bone, bone, [(0, -.172), (.08, -.172), (.08, .078), (0, .078)], 0, .08, CR, PINE, rank(-.172, 1.36 if bone == PB else .07, .16), role="detail")
    for tag, a, b in [("left", 0, .04), ("right", 1.31, 1.35)]:
        f.slab(f"mullion-{tag}", EL, [(a, .16), (b, .16), (b, 3.66), (a, 3.66)], -.075, .075, MU, CAP, rank(-.075, b, 3.66))
    for tag, y0, y1 in [("sill", .16, .2), ("middle", 1.22, 1.28), ("head", 3.62, 3.66)]:
        f.slab(f"transom-{tag}", EL, [(.04, y0), (1.31, y0), (1.31, y1), (.04, y1)], -.075, .075, MU, CAP, rank(-.075, 1.31, y1))
    f.slab("glass", EL, [(.04, 1.28), (1.31, 1.28), (1.31, 3.62), (.04, 3.62)], -.065, -.015, TE, GLASS, rank(-.065, 1.31, 3.62))
    f.slab("spandrel", EL, [(.04, .2), (1.31, .2), (1.31, 1.22), (.04, 1.22)], -.065, -.015, CR, SHEET, rank(-.065, 1.31, 1.22), role="detail")
    f.slab("tape-residue", EL, [(.13, 3.35), (.37, 3.35), (.37, 3.46), (.13, 3.46)], -.07, -.065, MU, GLASS, rank(-.07, .37, 3.46), role="detail")
    f.slab("dent", EL, [(.48, .47), (.58, .41), (.69, .47), (.64, .56), (.51, .55)], -.07, -.065, TE, SHEET, rank(-.07, .69, .56), role="detail")
    for tag, x in [("a", .018), ("b", 1.332)]:
        rise(f, f"hook-bracket-{tag}", EL, [(3.36, x, .1, .018, .025, 9), (3.45, x, .135, .018, .06, 9), (3.54, x, .135, .018, .06, 9)], OR, HOOK, rank(.075, x + .018, 3.54))
    f.path("gasket-head", EL, [(.2, 3.674, .01, .018), (.95, 3.674, .01, .018)], BB, EPDM, rank(-.008, .95, 3.692), role="detail", slender=True)
    drawn = decisions(
        ("The stencil: a mustard frame with its one transom, a teal pane over a cream spandrel, leaning in an open triangle of burnt-orange post and mustard brace on a brown-black runner per side.", "Die Schablone: ein senfgelber Rahmen mit seinem einen Riegel, eine petrolfarbene Scheibe über einer cremefarbenen Brüstung, angelehnt in ein offenes Dreieck aus gebranntorangem Pfosten und senfgelber Strebe auf einer braunschwarzen Kufe je Seite."),
        ("Envelope kept. Posts taper from 80 x 70 mm to 50 x 50 mm and braces from 60 to 40 mm, thinned inwards; hooks are wedges 36 mm thick instead of 16 mm; the gasket cord on the head is drawn 36 mm thick so it prints.", "Hüllmass gehalten. Die Pfosten verjüngen sich von 80 x 70 mm auf 50 x 50 mm, die Streben von 60 auf 40 mm, nach innen; die Haken sind 36 mm starke Keile statt 16 mm; die Dichtungsschnur auf dem Kopf ist 36 mm stark gezeichnet, damit sie druckt."),
        ("Merged against 1:100: sheet and tray into one cream spandrel plate, the L hook into a wedge, the runner keeps one raised tip. The dent is a five-cornered teal patch enlarged to 210 x 150 mm, the tape remnant a plain mustard patch of 240 x 110 mm: the one accent on the pane.", "Gegenüber 1:100 verschmolzen: Blech und Wanne zu einer cremefarbenen Brüstungsplatte, der L-Haken zu einem Keil, die Kufe behält eine angehobene Spitze. Die Delle ist ein fünfeckiger petrolfarbener Fleck, vergrössert auf 210 x 150 mm, der Klebebandrest ein schlichter senfgelber Fleck von 240 x 110 mm: der eine Akzent auf der Scheibe."),
        ("Reflections, scratch, run-off streaks, fixing hole, hanging gasket cord and everything 1:100 already omits.", "Spiegelungen, Kratzer, Abläufe, Befestigungsloch, hängende Dichtungsschnur und alles, was 1:100 schon weglässt."))
    modelled = decisions(
        ("23 unlit solids, one per drawn part, on stillage, pads and element.", "23 unbeleuchtete Volumen, eines je gezeichnetem Teil, an Gestell, Unterlagen und Element."),
        ("Posts, runners and hook wedges are boxy lofts, braces squared tapered bars, the frame five extruded bars 150 mm deep.", "Pfosten, Kufen und Hakenkeile sind kantige Lofts, die Streben kantige verjüngte Stäbe, der Rahmen fünf extrudierte, 150 mm tiefe Stäbe."),
        ("Pane and spandrel are 50 mm plates; dent and tape are 5 mm plates proud of the face; the gasket cord is a round bar of 36 mm.", "Scheibe und Brüstung sind 50-mm-Platten; Delle und Klebeband sind 5 mm vorstehende Platten; die Dichtungsschnur ist ein Rundstab von 36 mm."),
        ("Reflections, scratch, streaks, hole and the hanging cord have no solid.", "Spiegelungen, Kratzer, Läufe, Loch und die hängende Schnur haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for tag, x in [("a", .03), ("b", 1.32)]:
        rise(f, f"side-frame-{tag}", ST, [(0, x, .35, .04, .6, 9), (.08, x, .35, .04, .6, 9), (.09, x, .4997, .04, .4303, 9), (1.95, x, .2352, .04, .0351, 9), (2.6, x, .2807, .04, .035, 9)], OR, STEEL, rank(-.25, x + .04, 2.6))
    f.slab("cross-beam-front", ST, [(.07, 0), (1.28, 0), (1.28, .08), (.07, .08)], -.075, .005, OR, STEEL, rank(-.075, 1.28, .08))
    f.slab("cross-beam-rear", ST, [(.07, 0), (1.28, 0), (1.28, .08), (.07, .08)], .87, .95, OR, STEEL, rank(.87, 1.28, .08))
    f.slab("top-rail", ST, [(0, 2.6), (1.35, 2.6), (1.35, 2.68), (0, 2.68)], .2457, .3257, MU, STEEL, rank(.2457, 1.35, 2.68))
    for bone in (PA, PB):
        f.board(bone, bone, [(0, -.172), (.08, -.172), (.08, .078), (0, .078)], 0, .08, CR, PINE, rank(-.172, 1.36 if bone == PB else .07, .16), role="detail")
    f.slab("frame", EL, [(0, .16), (1.35, .16), (1.35, 3.66), (0, 3.66)], -.075, .075, MU, CAP, rank(-.075, 1.35, 3.66))
    f.slab("glass", EL, [(.075, 1.29), (1.275, 1.29), (1.275, 3.585), (.075, 3.585)], -.08, .08, TE, GLASS, rank(-.08, 1.275, 3.585))
    f.slab("spandrel", EL, [(.075, .235), (1.275, .235), (1.275, 1.21), (.075, 1.21)], -.08, .08, CR, SHEET, rank(-.08, 1.275, 1.21), role="detail")
    for tag, x in [("a", .0375), ("b", 1.3125)]:
        rise(f, f"hook-bracket-{tag}", EL, [(3.36, x, .105, .0375, .03, 9), (3.46, x, .135, .0375, .06, 9), (3.54, x, .135, .0375, .06, 9)], OR, HOOK, rank(.075, x + .0375, 3.54))
    drawn = decisions(
        ("The pictogram, 2.7 x 7 mm on paper: a mustard slab with a teal field over a cream field, leaning on two burnt-orange fins, a mustard rail across them and two orange hook wedges at the head.", "Das Piktogramm, 2,7 x 7 mm auf dem Papier: eine senfgelbe Scheibe mit einem petrolfarbenen Feld über einem cremefarbenen Feld, angelehnt an zwei gebranntorange Flossen, darüber ein senfgelber Holm und zwei orange Hakenkeile am Kopf."),
        ("Envelope kept. Widened for print inside the widening of the realistic 1:500: frame members 40 to 75 mm, middle transom 60 to 80 mm, top rail 60 to 80 mm, hook wedges 16 to 75 mm; pen 0.1 mm.", "Hüllmass gehalten. Für den Druck innerhalb der Verbreiterung des realistischen 1:500 verbreitert: Rahmenteile 40 auf 75 mm, Mittelriegel 60 auf 80 mm, Holm 60 auf 80 mm, Hakenkeile 16 auf 75 mm; Stift 0,1 mm."),
        ("Merged against 1:200: the five frame bars into one slab with pane and spandrel as fields, runner, post and brace of each side into one filled fin that narrows from 1.2 m at the floor to 70 mm at the rail. Inks reduced to mustard, teal and burnt orange.", "Gegenüber 1:200 verschmolzen: die fünf Rahmenstäbe zu einer Scheibe mit Glas und Brüstung als Feldern, Kufe, Pfosten und Strebe jeder Seite zu einer gefüllten Flosse, die sich von 1,2 m am Boden auf 70 mm am Holm verjüngt. Farben reduziert auf Senf, Petrol und Gebranntorange."),
        ("Every trace of use, the gasket cord, the opening of the side frames and brown-black.", "Jede Gebrauchsspur, die Dichtungsschnur, die Öffnung der Seitenrahmen und Braunschwarz."))
    modelled = decisions(
        ("12 unlit solids, one per drawn part: two fins, two beams, rail, two pads, slab, two fields, two hook wedges.", "12 unbeleuchtete Volumen, eines je gezeichnetem Teil: zwei Flossen, zwei Träger, Holm, zwei Unterlagen, Scheibe, zwei Felder, zwei Hakenkeile."),
        ("Fins and hook wedges are boxy lofts 80 and 75 mm thick, everything else extruded plates.", "Flossen und Hakenkeile sind kantige, 80 und 75 mm starke Lofts, alles andere extrudierte Platten."),
        ("The slab is one 150 mm plate; pane and spandrel are plates 5 mm proud of both faces so both sides show the fields.", "Die Scheibe ist eine 150-mm-Platte; Glas und Brüstung sind Platten, die auf beiden Seiten 5 mm vorstehen, sodass beide Seiten die Felder zeigen."),
        ("Traces of use and the gasket cord have no solid.", "Gebrauchsspuren und Dichtungsschnur haben kein Volumen."))
    f.write(drawn, modelled)


SCALES = {50: s50, 100: s100, 200: s200, 500: s500}
if __name__ == "__main__":
    for scale in SCALES.values():
        scale()
