"""🪑️ Retro: used folding balcony set, a slatted table and two chairs on two-ink scissor legs, stored as three leaning packs, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-balcony-furniture-set.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-balcony-furniture-set", "🪑️objects/used-balcony-furniture-set"
WOOD, FRESH, ZINC = "hardwood-weathered", "hardwood-oiled", "steel-galvanised"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
TABLE_C, TABLE_D, STILE, REAR = 56.35, 123.34, 117.91, 44.66
CHAIRS = [("chair-b", -1, TE, OR), ("chair-a", 1, OR, TE)]
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used folding balcony set: every scissor is an X of two inks, teal against burnt orange, its legs wedges that swell at the bolt and thin towards foot and tip; the two chairs swap their inks so that they stay apart in the stored stack. The table top is a barrel of mustard and burnt-orange boards, the chair backs are crowned bows. Traces of use kept as motifs: the replacement boards in cream, the broken table corner with its raw edge, a teal flowerpot ring, brown-black end checks and rust runs below the scissor bolts.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten klappbaren Balkonsets gezeichnet: jede Schere ist ein X aus zwei Farben, Petrol gegen Orangebraun, ihre Beine sind Keile, die am Bolzen anschwellen und zu Fuss und Spitze dünner werden; die zwei Stühle tauschen ihre Farben, damit sie im Lagerstapel unterscheidbar bleiben. Die Tischplatte ist eine tonnenförmige Fläche aus senfgelben und orangebraunen Brettern, die Stuhllehnen sind gewölbte Bögen. Gebrauchsspuren als Motive: die Ersatzbretter in Creme, die abgebrochene Tischecke mit roher Kante, ein petrolfarbener Blumentopfring, braunschwarze Endrisse und Rostläufe unter den Scherenbolzen."}


def rank(f, bone, points, near, lift=0.0):
    """🎚️ The paint order at rest: elevation by the lateral position, front and plan by the reach along the common normal of the leaning packs."""
    (u, v, _), o = f.basis(bone)
    reach = max((o[0] + a * u[0] + b * v[0]) * .9816 + (o[1] + a * u[1] + b * v[1]) * .1908 for a, b in points)
    tie = sum(len(s) for s in f.views.values()) * 1e-6
    return (20 - near + tie + lift, 20 + reach + tie + lift, 20 + reach + tie + lift)


def side(f, id, bone, points, z0, z1, ink, material, lift=0.0, **kw):
    """🦵️ A part with its outline in the (along, normal) plane of its bone, swept across from z0 to z1."""
    f.slab(id, bone, points, z0, z1, ink, material, rank(f, bone, points, z0, lift), world=False, **kw)


def both(f, id, bone, points, z0, z1, ink, material, **kw):
    """👯️ The same part on the left and on the right side."""
    side(f, f"{id}-l", bone, points, z0, z1, ink, material, **kw)
    side(f, f"{id}-r", bone, points, -z1, -z0, ink, material, **kw)


def deck(f, id, bone, points, v0, v1, ink, material, lift=0.0, **kw):
    """🫓️ A board with its outline in the (along, lateral) plane of its bone, between two heights along the bone normal."""
    v0, v1 = sorted((v0, v1))
    edge = [(u, v) for u, _ in points for v in (v0, v1)]
    f.board(id, bone, points, v0, v1, ink, material, rank(f, bone, edge, min(w for _, w in points), lift), **kw)


def even(*halves):
    """🪞️ A board outline that is the same left and right, from its half: (along, half width) stations."""
    return [(u, -w) for u, w in halves] + [(u, w) for u, w in reversed(halves)]


def wedge(foot, bolt, tip, h_foot, h_bolt, h_tip, deg, m=1):
    """🥕️ A leg that swells at its bolt: the foot cut level with the floor of the set-up state (the leg stands at deg degrees), the tip three straight cuts."""
    cut = h_foot / math.tan(math.radians(deg))
    p = [(foot + cut, -h_foot), (bolt, -h_bolt), (tip, -h_tip), (tip + .8 * h_tip, -.55 * h_tip), (tip + .8 * h_tip, .55 * h_tip), (tip, h_tip), (bolt, h_bolt), (foot - cut, h_foot)]
    return [(u, m * v) for u, v in p]


def flip(points, m):
    """🪞️ The outline of the mirrored chair."""
    return [(u, m * v) for u, v in points]


def dot(cu, cv, r, n):
    """🔩️ A round head."""
    return arc(cu, cv, r, r, n=n)


def ring(cu, cw, r0, r1, a0, a1, n):
    """🪴️ An open ring band, the print of a flowerpot."""
    return arc(cu, cw, r1, r1, a0, a1, n) + list(reversed(arc(cu, cw, r0, r0, a0, a1, n)))


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    for c, m, main, other in CHAIRS:
        back, legs, seat = f"{c}-back", f"{c}-legs", f"{c}-seat"
        z0, z1 = (.180, .199) if m < 0 else (.181, .201)
        both(f, f"{c}-stile", back, wedge(0, .356, .951, .014, .0225, .012, STILE, m), z0, z1, main, WOOD)
        deck(f, f"{c}-back-slat-0", back, [(.894, -.185), (.904, -.11), (.909, 0), (.904, .11), (.894, .185), (.927, .185), (.943, .11), (.949, 0), (.943, -.11), (.927, -.185)] if m < 0 else [(.886, -.185), (.896, -.11), (.901, 0), (.896, .11), (.886, .185), (.931, .185), (.947, .11), (.953, 0), (.947, -.11), (.931, -.185)], -.008, .008, CR if m < 0 else other, FRESH if m < 0 else WOOD, role="detail" if m < 0 else "body")
        deck(f, f"{c}-back-slat-1", back, [(.822, -.185), (.831, -.11), (.836, 0), (.831, .11), (.822, .185), (.866, .185), (.876, .11), (.881, 0), (.876, -.11), (.866, -.185)], -.008, .008, other, WOOD)
        deck(f, f"{c}-front-rail", back, even((.086, .2), (.127, .194)), -.0335 * m, -.0155 * m, MU, WOOD)
        both(f, f"{c}-leg", legs, wedge(-.4476, 0, .157, .014, .0205, .0115, REAR, m), .159, .1785, other, WOOD)
        deck(f, f"{c}-rear-rail", legs, even((-.359, .1585), (-.326, .152)), -.010, .010, MU, WOOD)
        both(f, f"{c}-seat-rail", seat, flip([(-.032, -.012), (.302, -.012), (.314, -.002), (.298, .013), (.08, .017), (-.022, .013), (-.036, .002)], m), .136, .1575, BB, WOOD)
        for j, (p, ink) in enumerate([(((-.045, .126), (-.03, .148), (.019, .157)), other), (((.029, .158), (.093, .158)), MU), (((.103, .158), (.167, .157)), other), (((.177, .156), (.241, .152)), MU), (((.251, .151), (.302, .143), (.315, .128)), other)]):
            deck(f, f"{c}-seat-slat-{j}", seat, even(*p), -.0265 * m, -.0125 * m, ink, WOOD)
        both(f, f"{c}-bolt-x", legs, dot(0, 0, .010, 12), .154, .207, MU, ZINC)
        both(f, f"{c}-bolt-hinge", seat, dot(0, 0, .008, 10), .132, .1835, MU, ZINC)
        both(f, f"{c}-rust", back, flip([(.338, -.006), (.338, .006), (.29, .0075), (.232, .001), (.225, -.002), (.262, -.005)], m), z1 - .001, z1 + .0015, BB, ZINC, lift=.003)
    seat = [(.031, -.156), (.045, -.156), (.041, -.09), (.036, -.03), (.033, -.09)]
    deck(f, "chair-a-check", "chair-a-seat", seat, -.0285, -.0255, BB, WOOD, lift=.001)
    top = "table-top"
    for i, (p, ink, material) in enumerate([
        ([(.425, -.297), (.5, -.292), (.52, -.278), (.52, .222), (.503, .231), (.496, .252), (.47, .258), (.459, .283), (.425, .297)], OR, WOOD),
        (even((.324, .3), (.419, .298)), MU, WOOD),
        (even((.223, .3), (.318, .3)), OR, WOOD),
        (even((.121, .3), (.217, .3)), CR, FRESH),
        (even((.021, .298), (.115, .3)), OR, WOOD),
        (even((-.08, .278), (-.062, .291), (.015, .297)), MU, WOOD)]):
        deck(f, f"table-slat-{i}", top, p, -.034 if i != 3 else -.0325, -.018, ink, material)
    deck(f, "table-raw-edge", top, [(.52, .222), (.503, .231), (.496, .252), (.47, .258), (.459, .283), (.446, .279), (.458, .247), (.484, .24), (.492, .221), (.52, .208)], -.0355, -.0165, MU, WOOD, lift=.002)
    both(f, "table-cleat", top, [(-.055, -.0185), (.462, -.0185), (.462, -.008), (.44, .004), (-.036, .004), (-.055, -.006)], .2615, .287, BB, WOOD)
    side(f, "table-rack", top, [(.225, -.0185), (.476, -.0185), (.476, .026), (.44, .031), (.431, .013), (.409, .013), (.4, .031), (.285, .027)], -.021, .021, BB, WOOD)
    both(f, "table-leg-c", "table-legs", wedge(0, .454, .848, .0175, .0235, .013, TABLE_C), .2405, .261, TE, WOOD)
    both(f, "table-leg-d", "table-cross", wedge(-.4522, 0, .3666, .0175, .0235, .0135, TABLE_D), .2175, .2395, OR, WOOD)
    deck(f, "table-rail-c", "table-legs", even((.096, .262), (.139, .254)), .0165, .0375, MU, WOOD)
    deck(f, "table-rail-d", "table-cross", even((-.364, .2185), (-.324, .2185)), -.0105, .0105, MU, WOOD)
    side(f, "table-dowel", "table-cross", dot(.3666, 0, .0128, 10), -.2185, .2185, MU, WOOD)
    both(f, "table-bolt-x", "table-cross", dot(0, 0, .0115, 12), .213, .2675, MU, ZINC)
    both(f, "table-bolt-hinge", top, dot(0, 0, .0095, 12), .236, .2935, MU, ZINC)
    both(f, "table-rust", "table-legs", [(.434, -.007), (.434, .006), (.385, .008), (.322, .001), (.312, -.002), (.354, -.006)], .26, .2625, OR, ZINC, lift=.003)
    deck(f, "table-ring", top, ring(.2, .09, .046, .061, 25, 335, 18), -.0365, -.0315, TE, WOOD, lift=.002)
    deck(f, "table-check-0", top, [(.364, -.299), (.38, -.299), (.376, -.22), (.369, -.165), (.367, -.22)], -.0355, -.0335, BB, WOOD, lift=.002)
    deck(f, "table-check-1", top, [(.06, .299), (.076, .299), (.074, .2), (.066, .14), (.064, .21)], -.0355, -.0335, BB, WOOD, lift=.002)
    drawn = decisions(
        ("Three leaning packs, stored; set up, a barrel-shaped table top of mustard and burnt-orange boards between two chairs that face each other. Every scissor is an X in two inks, teal against burnt orange, and chair B carries the inks of chair A the other way round.", "Gelagert drei lehnende Pakete; aufgestellt eine tonnenförmige Tischplatte aus senfgelben und orangebraunen Brettern zwischen zwei Stühlen, die einander gegenüberstehen. Jede Schere ist ein X in zwei Farben, Petrol gegen Orangebraun, und Stuhl B trägt die Farben von Stuhl A umgekehrt."),
        ("Envelope 0.35 x 0.60 x 1.06 m as built. Every leg is a wedge: table legs 35 mm at the foot, 47 mm at the bolt and 26 mm at the tip instead of 35 mm throughout, chair stiles 28, 45 and 24 mm, rear legs 28, 41 and 23 mm. Back slats crowned by 15 to 22 mm, bolt heads 16 to 23 mm instead of 8 to 10 mm.", "Hüllmass 0,35 x 0,60 x 1,06 m wie gebaut. Jedes Bein ist ein Keil: Tischbeine 35 mm am Fuss, 47 mm am Bolzen und 26 mm an der Spitze statt durchgehend 35 mm, Stuhlholme 28, 45 und 24 mm, Hinterbeine 28, 41 und 23 mm. Lehnenlatten um 15 bis 22 mm gewölbt, Bolzenköpfe 16 bis 23 mm statt 8 bis 10 mm."),
        ("Board ends are cut so that top and seat bulge like a barrel; leg tips are three straight cuts; the broken corner is one jagged cut of 60 x 75 mm with a mustard raw edge; a rust run is one pointed drop, a check one brown-black splinter. The replacement slat of chair B is a batten 37 to 40 mm high instead of 45 to 52 mm and alone keeps a key line; the cream table board has none, it is held by the boards beside it; every back slat runs 5 mm into its stiles.", "Die Brettenden sind so geschnitten, dass Platte und Sitz sich wie eine Tonne wölben; Beinspitzen sind drei gerade Schnitte; die abgebrochene Ecke ist ein zackiger Schnitt von 60 x 75 mm mit senfgelber roher Kante; ein Rostlauf ist ein spitzer Tropfen, ein Riss ein braunschwarzer Splitter. Die Ersatzlatte von Stuhl B ist eine Leiste von 37 bis 40 mm Höhe statt 45 bis 52 mm und trägt als einzige eine Konturlinie; das cremefarbene Tischbrett hat keine, es wird von den Brettern daneben gehalten; jede Lehnenlatte greift 5 mm in ihre Holme."),
        ("The steel pins of the seats in the stiles, the third check of the table, wood grain, the grey of the weathered timber.", "Die Stahlstifte der Sitze in den Holmen, der dritte Riss des Tisches, Holzmaserung, das Grau des verwitterten Holzes."))
    modelled = decisions(
        ("69 unlit solids, each on the bone of its frame, top or seat, so that all three pieces unfold.", "69 unbeleuchtete Volumen, jedes am Knochen seines Gestells, seiner Platte oder seines Sitzes, so dass sich alle drei Stücke aufklappen."),
        ("The numbers of the drawing: legs are plates of 20 to 22 mm nested side by side with 1 mm between them, boards 14 to 16 mm, rails 18 to 21 mm.", "Die Zahlen der Zeichnung: Beine sind Platten von 20 bis 22 mm, nebeneinander geschachtelt mit 1 mm Abstand, Bretter 14 bis 16 mm, Zargen 18 bis 21 mm."),
        ("Traces as parts: ring, checks and rust stand 1.5 to 2.5 mm proud, the replacement boards are cream and the one in the table lies 1.5 mm lower, the raw edge wraps the broken corner.", "Spuren als Teile: Ring, Risse und Rost stehen 1,5 bis 2,5 mm vor, die Ersatzbretter sind cremefarben und das im Tisch liegt 1,5 mm tiefer, die rohe Kante umfasst die abgebrochene Ecke."),
        ("Everything the drawing omits; the sitters and what stands on the table are loads at the anchors.", "Alles, was die Zeichnung weglässt; die Sitzenden und das Gedeck sind Lasten an den Ankern."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    for c, m, main, other in CHAIRS:
        back, legs, seat = f"{c}-back", f"{c}-legs", f"{c}-seat"
        z0, z1 = (.178, .2) if m < 0 else (.179, .202)
        both(f, f"{c}-stile", back, wedge(0, .35, .948, .015, .025, .0145, STILE, m), z0, z1, main, WOOD)
        deck(f, f"{c}-back-upper", back, [(.896, -.183), (.908, -.09), (.908, .09), (.896, .183), (.92, .183), (.942, .08), (.942, -.08), (.92, -.183)] if m < 0 else [(.888, -.183), (.9, -.09), (.9, .09), (.888, .183), (.924, .183), (.946, .08), (.946, -.08), (.924, -.183)], -.011, .011, CR if m < 0 else MU, FRESH if m < 0 else WOOD, role="detail" if m < 0 else "body")
        deck(f, f"{c}-back-lower", back, [(.826, -.183), (.838, -.09), (.838, .09), (.826, .183), (.894, .183), (.906, .09), (.906, -.09), (.894, -.183)] if m < 0 else [(.826, -.183), (.838, -.09), (.838, .09), (.826, .183), (.886, .183), (.898, .09), (.898, -.09), (.886, -.183)], -.0105, .0105, other, WOOD)
        deck(f, f"{c}-front-rail", back, even((.084, .2), (.13, .192)), -.0385 * m, -.0155 * m, MU, WOOD)
        both(f, f"{c}-leg", legs, wedge(-.4476, 0, .155, .014, .0235, .0145, REAR, m), .155, .1765, other, WOOD)
        deck(f, f"{c}-rear-rail", legs, even((-.364, .1545), (-.32, .1545)), -.0115, .0115, MU, WOOD)
        for j, (p, ink) in enumerate([(((-.045, .122), (-.022, .152), (.07, .158)), other), (((.07, .158), (.19, .157)), MU), (((.19, .157), (.29, .147), (.315, .122)), other)]):
            deck(f, f"{c}-seat-board-{j}", seat, even(*p), -.026 * m, .012 * m, ink, WOOD)
        both(f, f"{c}-bolt-x", legs, dot(0, 0, .015, 10), .15, .209, MU, ZINC)
    top = "table-top"
    for i, (p, ink, material) in enumerate([
        ([(.372, -.299), (.495, -.292), (.52, -.272), (.52, .212), (.492, .222), (.48, .256), (.446, .264), (.436, .297), (.372, .299)], OR, WOOD),
        (even((.236, .3), (.372, .299)), MU, WOOD),
        (even((.12, .3), (.236, .3)), CR, FRESH),
        (even((.02, .299), (.12, .3)), OR, WOOD),
        (even((-.08, .272), (-.056, .292), (.02, .299)), MU, WOOD)]):
        deck(f, f"table-board-{i}", top, p, -.035, -.0165, ink, material)
    both(f, "table-cleat", top, [(-.055, -.017), (.434, -.017), (.41, .006), (-.034, .006)], .2625, .288, BB, WOOD)
    side(f, "table-rack", top, [(.235, -.017), (.47, -.017), (.43, .031), (.275, .031)], -.024, .024, BB, WOOD)
    both(f, "table-leg-c", "table-legs", wedge(0, .45, .846, .0175, .0265, .0155, TABLE_C), .2395, .262, TE, WOOD)
    both(f, "table-leg-d", "table-cross", wedge(-.4522, 0, .3645, .0175, .0265, .0155, TABLE_D), .2155, .2385, OR, WOOD)
    deck(f, "table-rail-c", "table-legs", even((.094, .262), (.142, .25)), .0165, .041, MU, WOOD)
    deck(f, "table-rail-d", "table-cross", even((-.368, .215), (-.32, .215)), -.012, .012, MU, WOOD)
    side(f, "table-dowel", "table-cross", dot(.3645, 0, .0152, 8), -.215, .215, MU, WOOD)
    both(f, "table-bolt-x", "table-cross", dot(0, 0, .017, 10), .21, .2695, MU, ZINC)
    deck(f, "table-ring", top, ring(.19, .09, .036, .066, 48, 312, 12), -.038, -.033, TE, WOOD, lift=.002)
    drawn = decisions(
        ("Poster: the X of each scissor in teal and burnt orange with one mustard bolt, a table top of five boards with the cream replacement in the middle and the open teal ring on it, crowned chair backs, that of chair B with a cream upper board.", "Plakat: das X jeder Schere in Petrol und Orangebraun mit einem senfgelben Bolzen, eine Tischplatte aus fünf Brettern mit dem cremefarbenen Ersatzbrett in der Mitte und dem offenen petrolfarbenen Ring darauf, gewölbte Stuhllehnen, die von Stuhl B mit cremefarbenem oberem Brett."),
        ("Envelope 0.35 x 0.60 x 1.06 m. Table legs 35 mm at the foot, 53 mm at the bolt, 31 mm at the tip; chair stiles 30, 50 and 29 mm, rear legs 28, 47 and 29 mm; every leg 21 to 23 mm across; bolt heads enlarged to 30 and 34 mm, the ring band to 30 mm.", "Hüllmass 0,35 x 0,60 x 1,06 m. Tischbeine 35 mm am Fuss, 53 mm am Bolzen, 31 mm an der Spitze; Stuhlholme 30, 50 und 29 mm, Hinterbeine 28, 47 und 29 mm; jedes Bein 21 bis 23 mm breit; Bolzenköpfe auf 30 und 34 mm, das Ringband auf 30 mm vergrössert."),
        ("Against 1:50: six table boards counted down to five without joints, five seat slats to three boards that swallow the seat rails, two back slats closed up into two boards of different ink; the rack a plain wedge; the broken corner three cuts of 84 x 87 mm. The cream upper board of chair B is 24 to 34 mm high instead of 36 to 46 mm and alone keeps a key line; back boards run 4 to 5 mm into the stiles.", "Gegenüber 1:50: sechs Tischbretter auf fünf ohne Fugen reduziert, fünf Sitzlatten auf drei Bretter, die die Sitzleisten aufnehmen, zwei Lehnenlatten zu zwei Brettern verschiedener Farbe zusammengerückt; die Raste ein schlichter Keil; die abgebrochene Ecke drei Schnitte von 84 x 87 mm. Das cremefarbene obere Brett von Stuhl B ist 24 bis 34 mm hoch statt 36 bis 46 mm und trägt als einziges eine Konturlinie; die Lehnenbretter greifen 4 bis 5 mm in die Holme."),
        ("Rust runs, checks, the raw edge of the broken corner, hinge bolts, seat rails, joints.", "Rostläufe, Risse, die rohe Kante der abgebrochenen Ecke, Scharnierbolzen, Sitzleisten, Fugen."))
    modelled = decisions(
        ("44 unlit solids: thirteen per chair, eighteen for the table, open between the legs.", "44 unbeleuchtete Volumen: dreizehn je Stuhl, achtzehn für den Tisch, offen zwischen den Beinen."),
        ("As drawn: legs plates of 21 to 23 mm, table boards 18.5 mm, seat boards 38 mm with the rails in them, back boards 22 mm.", "Wie gezeichnet: Beine als Platten von 21 bis 23 mm, Tischbretter 18,5 mm, Sitzbretter 38 mm mit den Leisten darin, Lehnenbretter 22 mm."),
        ("The ring lies 3 mm proud on the cream board; the broken corner is a real cut through the far board.", "Der Ring liegt 3 mm erhaben auf dem cremefarbenen Brett; die abgebrochene Ecke ist ein echter Schnitt durch das hintere Brett."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for c, m, main, other in CHAIRS:
        back, legs, seat = f"{c}-back", f"{c}-legs", f"{c}-seat"
        z0, z1 = (.165, .2) if m < 0 else (.166, .202)
        both(f, f"{c}-stile", back, wedge(.004, .345, .944, .018, .0275, .018, STILE, m), z0, z1, main, WOOD)
        deck(f, f"{c}-back-board", back, [(.846, -.171), (.846, .171), (.9, .171), (.933, .07), (.933, -.07), (.9, -.171)] if m < 0 else [(.834, -.171), (.834, .171), (.908, .171), (.941, .07), (.941, -.07), (.908, -.171)], -.0155, .0155, CR if m < 0 else MU, FRESH if m < 0 else WOOD, role="detail" if m < 0 else "body")
        deck(f, f"{c}-front-rail", back, even((.08, .199), (.135, .199)), -.05 * m, -.016 * m, MU, WOOD)
        both(f, f"{c}-leg", legs, wedge(-.443, 0, .15, .017, .0265, .018, REAR, m), .128, .1635, other, WOOD)
        deck(f, f"{c}-seat", seat, even((-.045, .118), (-.012, .158), (.27, .158), (.315, .12)), -.027 * m, .015 * m, MU, WOOD)
    top = "table-top"
    for i, (p, ink, material) in enumerate([
        ([(.245, -.3), (.48, -.296), (.52, -.262), (.52, .225), (.445, .3), (.245, .3)], MU, WOOD),
        (even((.115, .3), (.245, .3)), CR, FRESH),
        (even((-.08, .262), (-.04, .296), (.115, .3)), MU, WOOD)]):
        deck(f, f"table-board-{i}", top, p, -.036, .005, ink, material)
    both(f, "table-leg-c", "table-legs", wedge(0, .445, .842, .018, .03, .019, TABLE_C), .2415, .276, TE, WOOD)
    both(f, "table-leg-d", "table-cross", wedge(-.45, 0, .362, .018, .03, .019, TABLE_D), .203, .2405, OR, WOOD)
    deck(f, "table-rail-c", "table-legs", even((.09, .27), (.148, .27)), .0165, .05, MU, WOOD)
    deck(f, "table-rail-d", "table-cross", even((-.375, .2025), (-.318, .2025)), -.0165, .0165, MU, WOOD)
    drawn = decisions(
        ("Stencil: three slim packs, set up three Xs of teal and burnt orange under mustard masses; the cream band across the table and the cream back of chair B say that boards were replaced.", "Schablone: drei schlanke Pakete, aufgestellt drei X aus Petrol und Orangebraun unter senfgelben Flächen; das cremefarbene Band quer über den Tisch und die cremefarbene Lehne von Stuhl B zeigen die ersetzten Bretter."),
        ("Envelope 0.35 x 0.60 x 1.06 m. Legs thickened inwards to the carrier minimum of about 36 mm across and at foot and tip, 53 to 60 mm at the bolt; rails 55 to 58 mm high; the table top 41 mm with its cleats, the seat 42 mm.", "Hüllmass 0,35 x 0,60 x 1,06 m. Beine nach innen auf das Trägerminimum von rund 36 mm verdickt, quer sowie an Fuss und Spitze, 53 bis 60 mm am Bolzen; Zargen 55 bis 58 mm hoch; die Tischplatte 41 mm mit ihren Leisten, der Sitz 42 mm."),
        ("Against 1:100: two mustard fields and one cream band of 130 mm make the table top, one board each seat and back; the cream board of chair B stands for its one replaced slat and fills the whole back; the broken corner is one straight cut of 75 x 75 mm. The cream back is 12 mm shorter below and 8 mm lower at the crown than the mustard one and alone keeps a key line; back boards run 5 mm into the stiles.", "Gegenüber 1:100: zwei senfgelbe Felder und ein cremefarbenes Band von 130 mm bilden die Tischplatte, je ein Brett Sitz und Lehne; das cremefarbene Brett von Stuhl B steht für die eine ersetzte Latte und füllt die ganze Lehne; die abgebrochene Ecke ist ein gerader Schnitt von 75 x 75 mm. Die cremefarbene Lehne ist unten 12 mm kürzer und am Scheitel 8 mm niedriger als die senfgelbe und trägt als einzige eine Konturlinie; die Lehnenbretter greifen 5 mm in die Holme."),
        ("Bolts, flowerpot ring, rack, cleats, dowel and the rear rails of the chairs.", "Bolzen, Blumentopfring, Raste, Leisten, Rundholz und die hinteren Zargen der Stühle."))
    modelled = decisions(
        ("23 unlit solids: seven per chair, nine for the table; the legs stay single wedges, so the light falls through.", "23 unbeleuchtete Volumen: sieben je Stuhl, neun für den Tisch; die Beine bleiben einzelne Keile, das Licht fällt hindurch."),
        ("As drawn: legs plates of 35 to 38 mm, side by side with 1 mm between the two frames of a scissor.", "Wie gezeichnet: Beine als Platten von 35 bis 38 mm, nebeneinander mit 1 mm zwischen den zwei Rahmen einer Schere."),
        ("The two frames of a scissor differ in ink instead of in a gap; the cream band runs through the whole thickness of the top.", "Die zwei Rahmen einer Schere unterscheiden sich durch die Farbe statt durch eine Fuge; das cremefarbene Band geht durch die ganze Dicke der Platte."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    for c, m, main, other in CHAIRS:
        back, legs, seat = f"{c}-back", f"{c}-legs", f"{c}-seat"
        z0, z1 = (.122, .199) if m < 0 else (.123, .201)
        both(f, f"{c}-stile", back, wedge(.004, .34, .94, .02, .032, .024, STILE, m), z0, z1, main, WOOD)
        deck(f, f"{c}-back-board", back, [(.82, -.122), (.82, .122), (.957, .122), (.957, -.122)], -.02, .02, MU, WOOD)
        both(f, f"{c}-leg", legs, wedge(-.44, 0, .148, .02, .03, .023, REAR, m), .112, .19, other, WOOD)
        deck(f, f"{c}-seat", seat, even((-.045, .11), (.0, .157), (.255, .157), (.315, .11)), -.03 * m, .018 * m, MU, WOOD)
    deck(f, "table-slab", "table-top", even((-.08, .24), (-.02, .3), (.46, .3), (.52, .24)), -.04, .006, MU, WOOD)
    both(f, "table-leg-c", "table-legs", wedge(0, .44, .838, .02, .034, .024, TABLE_C), .213, .29, TE, WOOD)
    both(f, "table-leg-d", "table-cross", wedge(-.449, 0, .358, .02, .034, .024, TABLE_D), .203, .28, OR, WOOD)
    drawn = decisions(
        ("Pictogram: three mustard plates on crossed legs, one leg of each X teal, the other burnt orange; stored, three leaning bars.", "Piktogramm: drei senfgelbe Platten auf gekreuzten Beinen, ein Bein jedes X petrol, das andere orangebraun; gelagert drei lehnende Balken."),
        ("Envelope 0.35 x 0.60 x 1.06 m. Every leg 77 mm across so that it prints in front view and plan; in side view 40 mm at the foot, 60 to 68 mm at the bolt and 46 to 48 mm at the tip, below the 80 mm of the rule, because the three packs have only 0.35 m of depth.", "Hüllmass 0,35 x 0,60 x 1,06 m. Jedes Bein 77 mm breit, damit es in Vorderansicht und Grundriss druckt; in der Seitenansicht 40 mm am Fuss, 60 bis 68 mm am Bolzen und 46 bis 48 mm an der Spitze, unter den 80 mm der Regel, weil die drei Pakete nur 0,35 m Tiefe haben."),
        ("Against 1:200: the table top one plate with cut corners, seat and back one plate each in the same mustard; the two frames of a scissor overlap across instead of lying side by side.", "Gegenüber 1:200: die Tischplatte eine Platte mit geschnittenen Ecken, Sitz und Lehne je eine Platte im selben Senfgelb; die zwei Rahmen einer Schere überlappen sich quer, statt nebeneinander zu liegen."),
        ("Rails, the cream replacement boards, the broken corner and every other trace of use.", "Zargen, die cremefarbenen Ersatzbretter, die abgebrochene Ecke und jede andere Gebrauchsspur."))
    modelled = decisions(
        ("17 unlit solids: six per chair, five for the table, open between left and right legs.", "17 unbeleuchtete Volumen: sechs je Stuhl, fünf für den Tisch, offen zwischen linken und rechten Beinen."),
        ("As drawn: legs 77 mm across, the gap between them 0.24 m at the chairs and 0.41 m at the table.", "Wie gezeichnet: Beine 77 mm breit, der Abstand dazwischen 0,24 m bei den Stühlen und 0,41 m beim Tisch."),
        ("The crossing legs of a side pass through each other at the bolt, the outer one 10 mm proud, so that the X keeps both inks from the side.", "Die sich kreuzenden Beine einer Seite durchdringen sich am Bolzen, das äussere steht 10 mm vor, so dass das X von der Seite beide Farben behält."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


s50()
s100()
s200()
s500()
