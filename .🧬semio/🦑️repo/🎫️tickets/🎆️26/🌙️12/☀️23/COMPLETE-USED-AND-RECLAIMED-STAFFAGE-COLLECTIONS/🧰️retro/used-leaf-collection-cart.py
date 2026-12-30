"""🍂️ Retro: used leaf collection cart, an open wire cage on two barrow tyres with an autumn heap inside, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-leaf-collection-cart.md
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

SLUG, FOLDER = "used-leaf-collection-cart", "🪑️objects/used-leaf-collection-cart"
AX, CH, GA, LE, RA = "axle", "chassis", "gate", "leaves", "rake"
GALV, MESH, PLY, RUBBER, RED, LEAF, ASH, SPRING = "steel-galvanised", "mesh-galvanised", "plywood-film-faced", "rubber", "steel-red-paint", "leaf-litter", "ash-wood", "spring-steel"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
SIDES = (("r", -1), ("l", 1))
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used leaf collection cart: a teal tube frame, the cage as an open grid of brown-black wires so that the burnt-orange and mustard heap shows through, a mustard gate, brown-black tyres on an odd pair of rims (burnt orange right, cream left) and the leaf rake as a teal sunburst on a mustard handle.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Laubsammelwagens gezeichnet: ein petrolfarbener Rohrrahmen, der Korb als offenes Gitter braunschwarzer Drähte, sodass der rostorange und senfgelbe Haufen hindurchscheint, eine senfgelbe Klappe, braunschwarze Reifen auf einem ungleichen Felgenpaar (rechts rostorange, links creme) und der Laubbesen als petrolfarbener Strahlenfächer am senfgelben Stiel."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def cut(f, id, bone, outline, z0, z1, ink, material, **kw):
    """✂️ A plate with a hand-set side outline between two lateral positions, ordered by its own box."""
    z0, z1 = sorted((z0, z1))
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, max(p[0] for p in outline), max(p[1] for p in outline)), **kw)


def bar(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, **kw):
    """📏️ A square tube or plate given by its box."""
    cut(f, id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, **kw)


def rod(f, id, bone, points, r, ink, material, **kw):
    """🧵️ A round wire or tube of one radius through world points."""
    f.path(id, bone, [(*p, r) for p in points], ink, material, order(min(p[2] for p in points) - r, max(p[0] for p in points) + r, max(p[1] for p in points) + r), **kw)


def mound(f, id, xc, zc, levels, ink, up=None):
    """⛰️ One slumped mound of leaves: levels of (height, half depth, half width, squareness) about its own centre."""
    f.stack(id, LE, [(y, xc, d, w, n) for y, d, w, n in levels], ink, LEAF, order(zc - max(l[2] for l in levels), xc + max(l[1] for l in levels), up or levels[-1][0]), zc=zc)


def leaf(xc, yc, length, width, deg):
    """🍁️ The pointed outline of a single leaf about its centre, its tip turned by deg."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    shape = [(-.5, 0), (-.28, -.36), (.02, -.5), (.28, -.3), (.5, 0), (.28, .3), (.02, .5), (-.28, .36)]
    return [(xc + a * length * c - b * width * s, yc + a * length * s + b * width * c) for a, b in shape]


def sunburst(tines, tip, root, foot):
    """🌞️ The rake fan as one comb of wedge tines: tip half angle in degrees, radius of the notches, half width of its foot."""
    at = lambda r, a: (-.635 + r * math.sin(math.radians(a)), 1.4643 + r * math.cos(math.radians(a)))
    spread = 39.38
    step = 2 * (spread - tip) / (tines - 1)
    out = [(-.635 - foot, 1.4643)]
    for i in range(tines):
        a = -spread + tip + i * step
        out += [at(.3057, a - tip), at(.3057, a), at(.3057, a + tip)]
        if i < tines - 1:
            out.append(at(root, a + step / 2))
    return out + [(-.635 + foot, 1.4643)]


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    rod(f, "axle-rod", AX, [(0, .2, -.49), (0, .2, .49)], .0125, MU, GALV)
    for tag, m in SIDES:
        a, b = m * .32, m * .35
        cut(f, f"post-rear-{tag}", CH, [(-.646, .02), (-.626, .02), (-.62, .27), (-.62, .994), (-.626, 1), (-.65, 1), (-.65, .27)], a, b, TE, GALV)
        cut(f, f"post-front-{tag}", CH, [(.47, .26), (.5, .26), (.5, .994), (.494, 1), (.47, 1)], a, b, TE, GALV)
        bar(f, f"rail-bottom-{tag}", CH, -.62, .47, .26, .29, a, b, TE, GALV)
        bar(f, f"rail-top-{tag}", CH, -.62, .47, .97, 1, a, b, TE, GALV)
        cut(f, f"foot-{tag}", CH, [(-.655, 0), (-.615, 0), (-.62, .034), (-.65, .034)], m * .315, m * .355, BB, RUBBER)
        cut(f, f"skid-{tag}", CH, [(.4, .26), (.4, .236), (.418, .22), (.508, .22), (.53, .246), (.522, .26)], a, b, OR, GALV)
        cut(f, f"axle-bracket-{tag}", CH, [(-.058, .262), (-.02, .18), (.02, .18), (.058, .262)], m * .326, m * .346, MU, GALV)
        cut(f, f"handle-arm-{tag}", CH, [(-.62, .968), (-.62, 1), (-.655, 1.006), (-.772, 1.032), (-.788, 1.024), (-.78, 1.008), (-.655, .978)], m * .321, m * .349, TE, GALV)
    for name, x0, x1, y0, y1 in (("bottom-rear", -.65, -.62, .26, .29), ("bottom-mid-a", -.27, -.24, .26, .29), ("bottom-mid-b", .1, .13, .26, .29), ("bottom-front", .47, .5, .26, .29), ("top-rear", -.65, -.62, .97, 1), ("top-front", .47, .5, .97, 1)):
        bar(f, f"cross-{name}", CH, x0, x1, y0, y1, -.32, .32, TE, GALV)
    rod(f, "handle-bar", CH, [(-.78, 1.02, -.36), (-.78, 1.02, .36)], .0135, TE, GALV)
    rod(f, "grip-r", CH, [(-.78, 1.02, -.3), (-.78, 1.02, -.05)], .0175, BB, RUBBER)
    rod(f, "grip-l", CH, [(-.78, 1.02, .07), (-.78, 1.02, .3)], .0175, BB, RUBBER)
    bar(f, "deck", CH, -.62, .47, .29, .302, -.32, .32, MU, PLY)
    f.board("deck-worn", CH, [(-.42, -.1), (-.2, -.17), (.12, -.2), (.46, -.24), (.46, .2), (.2, .21), (-.06, .13), (-.3, .1)], .1, .104, CR, PLY, order(-.24, .46, .304), role="detail")
    uprights, levels = (-.521, -.422, -.323, -.224, -.125, -.025, .074, .173, .272, .371), (.387, .484, .581, .679, .776, .873)
    pushed = {3: (.93, -.318), 4: (.915, -.299), 5: (.932, -.323)}
    for i, x in enumerate(uprights):
        rod(f, f"wire-l-v{i + 1}", CH, [(x, .288, .335), (x, .972, .335)], .004, BB, MESH, slender=True)
        top, z = pushed.get(i, (.972, -.335))
        rod(f, f"wire-r-v{i + 1}", CH, [(x, .288, z), (x, top, z)], .004, BB, MESH, slender=True)
    for i, y in enumerate(levels):
        rod(f, f"wire-l-h{i + 1}", CH, [(-.622, y, .335), (.472, y, .335)], .004, BB, MESH, slender=True)
        rod(f, f"wire-r-h{i + 1}", CH, [(-.622, y, -.335), (-.28, y, -.335), (-.14, y - .006 * i, -.295), (.02, y, -.335), (.472, y, -.335)], .004, BB, MESH, slender=True)
        rod(f, f"wire-rear-h{i + 1}", CH, [(-.635, y, -.322), (-.635, y, .322)], .004, BB, MESH, slender=True)
        rod(f, f"wire-gate-h{i + 1}", GA, [(.485, y, -.292), (.485, y, .292)], .004, BB, MESH, slender=True)
    for i, z in enumerate((-.2, -.1, 0, .1, .2)):
        rod(f, f"wire-rear-v{i + 1}", CH, [(-.635, .288, z), (-.635, .972, z)], .004, BB, MESH, slender=True)
        rod(f, f"wire-gate-v{i + 1}", GA, [(.485, .322, z), (.485, .938, z)], .004, BB, MESH, slender=True)
    rod(f, "torn-edge", CH, [(-.3, .962, -.337), (-.2, .92, -.311), (-.135, .896, -.297), (-.06, .925, -.317), (.04, .962, -.337)], .006, OR, MESH)
    for tag, m in SIDES:
        bar(f, f"gate-stile-{tag}", GA, .475, .495, .325, .935, m * .284, m * .31, MU, GALV)
        bar(f, f"hinge-eye-{tag}", GA, .4755, .4945, .95, .972, m * .18, m * .22, OR, GALV)
        f.path(f"rust-run-{tag}", CH, [(.501, .966, m * .335, .006), (.501, .966 - (.13 if m < 0 else .08), m * .331, .005)], OR, GALV, order(m * .335 - .006, .507, .972))
    bar(f, "gate-top", GA, .475, .495, .932, .955, -.31, .31, MU, GALV)
    bar(f, "gate-bottom", GA, .475, .495, .305, .328, -.31, .31, MU, GALV)
    bar(f, "gate-bolt", GA, .495, .507, .3, .372, -.012, .012, OR, GALV)
    bar(f, "patch", GA, .489, .493, .41, .53, .108, .228, CR, MESH, role="detail")
    rod(f, "patch-tie-a", GA, [(.496, .422, .12), (.496, .518, .216)], .005, OR, MESH)
    rod(f, "patch-tie-b", GA, [(.496, .518, .12), (.496, .422, .216)], .005, OR, MESH)
    for tag, m in SIDES:
        b, face = f"wheel-{tag}", m * .469
        f.wheel(f"tyre-{tag}", b, .2, .108, m * .43 - .034, m * .43 + .034, BB, RUBBER, order(m * .43 - .034, .2, .4))
        f.wheel(f"tyre-wall-{tag}", b, .19, .108, m * .43 - .05, m * .43 + .05, BB, RUBBER, order(m * .43 - .05, .19, .39))
        f.wheel(f"rim-{tag}", b, .112, 0, m * .43 - .038, m * .43 + .038, OR if m < 0 else CR, RED if m < 0 else GALV, order(m * .43 - .038, .112, .312), role="body" if m < 0 else "detail")
        f.wheel(f"hub-{tag}", b, .036, 0, m * .43 - .048, m * .43 + .048, MU if m < 0 else TE, RED if m < 0 else GALV, order(m * .43 - .048, .036, .236), n=14)
        rod(f, f"valve-{tag}", b, [(.078, .2, face), (.092, .2, face)], .006, BB, RUBBER)
    for i, (x, y, rx, ry) in enumerate([(-.06, .255, .024, .012), (.03, .13, .016, .016), (-.075, .165, .012, .02)]):
        f.orb(f"rim-chip-{i + 1}", "wheel-r", (x, y, -.468), (rx, ry, .003), CR, RED, order(-.471, x + rx, y + ry), role="detail", steps=5)
    f.slab("mud", "wheel-r", [(-.128, .122), (-.09, .072), (-.035, .043), (.03, .044), (.024, .066), (-.02, .074), (-.062, .092), (-.1, .134)], -.483, -.478, MU, RUBBER, order(-.483, .03, .134))
    mound(f, "leaf-bed", -.075, 0, [(.302, .525, .285, 4), (.355, .505, .275, 3.4), (.41, .45, .245, 2.8), (.45, .36, .19, 2.4)], OR)
    mound(f, "leaf-hill-rear", -.3, .02, [(.34, .265, .245, 2), (.47, .25, .225, 2), (.57, .2, .18, 2), (.64, .13, .115, 2), (.674, .075, .065, 2), (.682, .04, .035, 2)], OR)
    mound(f, "leaf-hill-front", .19, -.03, [(.34, .225, .22, 2), (.45, .205, .195, 2), (.53, .155, .145, 2), (.578, .09, .085, 2), (.592, .045, .04, 2)], MU)
    mound(f, "leaf-lump-1", -.47, -.16, [(.32, .125, .125, 2), (.44, .105, .1, 2), (.5, .06, .055, 2), (.515, .025, .025, 2)], MU, .69)
    mound(f, "leaf-lump-2", -.05, -.17, [(.32, .125, .12, 2), (.46, .1, .095, 2), (.52, .055, .055, 2), (.535, .025, .025, 2)], MU, .69)
    mound(f, "leaf-lump-3", -.09, .17, [(.32, .13, .12, 2), (.45, .11, .1, 2), (.51, .06, .055, 2), (.525, .025, .025, 2)], MU, .69)
    mound(f, "leaf-lump-4", .35, -.15, [(.31, .1, .13, 2), (.4, .085, .11, 2), (.46, .05, .06, 2), (.475, .02, .025, 2)], OR, .6)
    mound(f, "leaf-lump-5", .33, .14, [(.31, .12, .14, 2), (.42, .1, .12, 2), (.49, .055, .07, 2), (.505, .025, .03, 2)], OR, .6)
    for i, (x, z, y, deg, ink) in enumerate([(-.3, .02, .682, 35, CR), (.19, -.03, .592, -50, BB), (-.47, -.16, .515, 80, BB), (-.09, .17, .525, 10, CR), (-.05, -.17, .535, -25, TE), (.33, .14, .505, 60, CR)]):
        f.board(f"leaf-{i + 1}", LE, [(a + .6, b) for a, b in leaf(x, z, .1, .052, deg)], y - .306, y - .298, ink, LEAF, order(z - .05, x + .05, y + .11), role="detail" if ink == CR else "body")
    for i, (x, y, deg, z, ink) in enumerate([(-.46, .72, 55, -.345, OR), (.3, .75, -35, -.345, MU), (.21, .42, 20, -.345, CR), (.12, .82, 70, .341, OR)]):
        cut(f, f"caught-leaf-{i + 1}", CH, leaf(x, y, .095, .046, deg), z, z + .005, ink, LEAF, role="detail" if ink == CR else "body")
    f.orb("caught-leaf-gate", GA, (.494, .74, -.13), (.005, .046, .021), OR, LEAF, order(-.16, .5, .79), rotation=kit.turn("x", 35), steps=7)
    cut(f, "rack-cup", CH, [(-.655, .162), (-.615, .162), (-.609, .24), (-.661, .24)], -.422, -.35, OR, GALV)
    bar(f, "rack-clip", CH, -.66, -.61, .892, .918, -.42, -.35, OR, GALV)
    cut(f, "rake-handle", RA, [(-.649, .17), (-.621, .17), (-.624, 1.39), (-.646, 1.39)], -.414, -.386, MU, ASH)
    cut(f, "handle-split", RA, [(-.638, .62), (-.63, .66), (-.632, .86), (-.637, .81), (-.641, .7)], -.4165, -.413, CR, ASH, role="detail")
    cut(f, "rake-ferrule", RA, [(-.652, 1.37), (-.618, 1.37), (-.622, 1.47), (-.648, 1.47)], -.417, -.383, BB, SPRING)
    cut(f, "rake-fan", RA, sunburst(9, 2.7, .1, .012), -.405, -.395, TE, SPRING)
    at = lambda r, a: (-.635 + r * math.sin(math.radians(a)), 1.4643 + r * math.cos(math.radians(a)))
    cut(f, "rake-brace", RA, [at(.17, a) for a in (-36, -18, 0, 18, 36)] + [at(.187, a) for a in (36, 18, 0, -18, -36)], -.41, -.405, OR, SPRING)
    drawn = decisions(
        ("A poster cut 27 x 35 mm on paper: a teal tube box with nothing in its panels but brown-black wires, so the burnt-orange and mustard heap is seen through the cage; one big brown-black tyre at mid length, the mustard gate inside the front posts, and the rake as a teal sunburst on a mustard handle standing a cage height above the rear corner.", "Ein Plakatschnitt, 27 x 35 mm auf dem Papier: ein petrolfarbener Rohrkasten, in dessen Feldern nur braunschwarze Drähte stehen, sodass der rostorange und senfgelbe Haufen durch den Korb zu sehen ist; ein grosser braunschwarzer Reifen in halber Länge, die senfgelbe Klappe zwischen den vorderen Pfosten und der Laubbesen als petrolfarbener Strahlenfächer am senfgelben Stiel, eine Korbhöhe über der hinteren Ecke."),
        ("Envelope 1.359 x 0.98 x 1.77 m. Frame tubes keep 30 mm, the rear legs taper to 20 mm at the rubber foot; wires are 8 mm at a pitch of about 100 mm instead of 4 mm at 50 mm; gate tubes 23 to 26 mm instead of 20 mm; bearing plates 20 mm thick instead of 8 mm; the fan has nine wedge tines from a common root to 29 mm at the tip and is 10 mm thick.", "Hüllmass 1,359 x 0,98 x 1,77 m. Die Rahmenrohre behalten 30 mm, die hinteren Stützen verjüngen sich auf 20 mm am Gummifuss; die Drähte sind 8 mm stark in rund 100 mm Teilung statt 4 mm in 50 mm; Klappenrohre 23 bis 26 mm statt 20 mm; Lagerplatten 20 mm stark statt 8 mm; der Fächer hat neun Keilzinken von einer gemeinsamen Wurzel bis 29 mm an der Spitze und ist 10 mm stark."),
        ("Every second wire is dropped. The heap is a flat bed, two hills and five lumps in two inks with six single leaves of 100 mm on top; five more leaves of 95 mm are caught in the mesh. Traces of use: the right field pushed in 40 mm with its torn upper edge sagging as a burnt-orange wire, the odd rims with three cream chips, the wire patch as one cream square of 120 mm with two crossed ties, two rust runs under the front welds, rusty skids, mud on the right tyre, a cream split in the rake handle, two separate torn grips.", "Jeder zweite Draht entfällt. Der Haufen ist ein flaches Bett, zwei Hügel und fünf Klumpen in zwei Farben mit sechs einzelnen Blättern von 100 mm obenauf; fünf weitere Blätter von 95 mm hängen im Gitter. Gebrauchsspuren: das rechte Feld 40 mm eingedrückt, seine abgerissene Oberkante hängt als rostoranger Draht durch, die ungleichen Felgen mit drei cremefarbenen Abplatzern, der Gitterflicken als ein cremefarbenes Quadrat von 120 mm mit zwei gekreuzten Bindedrähten, zwei Rostläufe unter den vorderen Schweissnähten, rostige Kufen, Schlamm am rechten Reifen, ein cremefarbener Riss im Besenstiel, zwei getrennte zerrissene Griffe."),
        ("The finer mesh of the patch, tyre tread, the rack lug, tube ends, weld seams and the scuffs on the legs.", "Das feinere Gitter des Flickens, das Reifenprofil, die Lasche des Halters, Rohrenden, Schweissnähte und die Schrammen an den Stützen."))
    modelled = decisions(
        (f"The same cut-out in the round with {len(f.body)} unlit solids: the cage is really open, floor, posts, rails and single wires, and the heap stands free inside it on its own bone.", f"Derselbe Scherenschnitt als Körper mit {len(f.body)} unbeleuchteten Volumen: der Korb ist wirklich offen, Boden, Pfosten, Holme und einzelne Drähte, und der Haufen steht frei darin an seinem eigenen Knochen."),
        ("Wires of 8 mm at about 100 mm on sides, rear and gate; the deck is 12 mm thick; tyres are two rings each, 400 mm with a crown of 68 mm and 380 mm with walls of 100 mm, so the shoulder steps like a lathe cut; rims are discs of 224 mm.", "Drähte von 8 mm in rund 100 mm Teilung an Seiten, Rückwand und Klappe; der Boden ist 12 mm stark; jeder Reifen besteht aus zwei Ringen, 400 mm mit 68 mm Lauffläche und 380 mm mit 100 mm breiten Flanken, sodass die Schulter wie gedrechselt absetzt; die Felgen sind Scheiben von 224 mm."),
        ("The mounds are soft lofts of four to six level sections sunk into the bed; leaves are pointed plates of 5 to 8 mm; chips, mud, patch and split lie 1 to 5 mm proud of their part; the worn deck is a cream plate of 4 mm, seen once the load is out.", "Die Hügel sind weiche Lofts aus vier bis sechs waagrechten Schnitten, in das Bett gesenkt; Blätter sind spitze Platten von 5 bis 8 mm; Abplatzer, Schlamm, Flicken und Riss liegen 1 bis 5 mm vor ihrem Teil; der abgenutzte Boden ist eine cremefarbene Platte von 4 mm, sichtbar, sobald die Ladung draussen ist."),
        ("Tubes are solid; the rack cup is a closed block round the handle; tread, welds and the inner wires of the patch have no solid.", "Die Rohre sind massiv; der Köcher ist ein geschlossener Block um den Stiel; Profil, Schweissnähte und die inneren Drähte des Flickens haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    rod(f, "axle-rod", AX, [(0, .2, -.49), (0, .2, .49)], .015, MU, GALV)
    for tag, m in SIDES:
        a, b = m * .316, m * .35
        cut(f, f"post-rear-{tag}", CH, [(-.65, 0), (-.622, 0), (-.616, .26), (-.616, 1), (-.65, 1)], a, b, TE, GALV)
        bar(f, f"post-front-{tag}", CH, .466, .5, .256, 1, a, b, TE, GALV)
        bar(f, f"rail-bottom-{tag}", CH, -.616, .466, .256, .29, a, b, TE, GALV)
        bar(f, f"rail-top-{tag}", CH, -.616, .466, .966, 1, a, b, TE, GALV)
        cut(f, f"skid-{tag}", CH, [(.39, .256), (.4, .22), (.506, .22), (.53, .256)], a, b, OR, GALV)
        cut(f, f"axle-bracket-{tag}", CH, [(-.07, .258), (-.024, .178), (.024, .178), (.07, .258)], m * .318, m * .348, MU, GALV)
        cut(f, f"handle-arm-{tag}", CH, [(-.62, .966), (-.62, 1), (-.77, 1.036), (-.79, 1.004), (-.65, .97)], m * .318, m * .35, TE, GALV)
    for name, x0, x1, y0, y1 in (("bottom-rear", -.65, -.616, .256, .29), ("bottom-front", .466, .5, .256, .29), ("top-rear", -.65, -.616, .966, 1), ("top-front", .466, .5, .966, 1)):
        bar(f, f"cross-{name}", CH, x0, x1, y0, y1, -.316, .316, TE, GALV)
    rod(f, "handle-bar", CH, [(-.78, 1.02, -.36), (-.78, 1.02, .36)], .016, TE, GALV)
    rod(f, "grip-r", CH, [(-.78, 1.02, -.3), (-.78, 1.02, -.05)], .02, BB, RUBBER)
    rod(f, "grip-l", CH, [(-.78, 1.02, .07), (-.78, 1.02, .3)], .02, BB, RUBBER)
    bar(f, "deck", CH, -.616, .466, .282, .304, -.316, .316, MU, PLY)
    for i, x in enumerate((-.464, -.309, -.153, .003, .159, .314)):
        rod(f, f"wire-l-v{i + 1}", CH, [(x, .288, .334), (x, .97, .334)], .0065, BB, MESH, slender=True)
        top, z = {1: (.97, -.334), 2: (.9, -.295), 3: (.94, -.328)}.get(i, (.97, -.334))
        rod(f, f"wire-r-v{i + 1}", CH, [(x, .288, z), (x, top, z)], .0065, BB, MESH, slender=True)
    for i, y in enumerate((.455, .625, .795)):
        rod(f, f"wire-l-h{i + 1}", CH, [(-.62, y, .334), (.47, y, .334)], .0065, BB, MESH, slender=True)
        rod(f, f"wire-r-h{i + 1}", CH, [(-.62, y, -.334), (-.29, y, -.334), (-.15, y - .01 * i, -.294), (.02, y, -.334), (.47, y, -.334)], .0065, BB, MESH, slender=True)
        rod(f, f"wire-rear-h{i + 1}", CH, [(-.633, y, -.32), (-.633, y, .32)], .0065, BB, MESH, slender=True)
        rod(f, f"wire-gate-h{i + 1}", GA, [(.484, y, -.29), (.484, y, .29)], .0065, BB, MESH, slender=True)
    for i, z in enumerate((-.155, 0, .155)):
        rod(f, f"wire-rear-v{i + 1}", CH, [(-.633, .288, z), (-.633, .97, z)], .0065, BB, MESH, slender=True)
        rod(f, f"wire-gate-v{i + 1}", GA, [(.484, .32, z), (.484, .94, z)], .0065, BB, MESH, slender=True)
    rod(f, "torn-edge", CH, [(-.33, .955, -.336), (-.15, .885, -.296), (.05, .955, -.336)], .01, OR, MESH, slender=True)
    for tag, m in SIDES:
        bar(f, f"gate-stile-{tag}", GA, .468, .497, .33, .93, m * .28, m * .31, MU, GALV)
    bar(f, "gate-top", GA, .468, .497, .925, .955, -.31, .31, MU, GALV)
    bar(f, "gate-bottom", GA, .468, .497, .305, .335, -.31, .31, MU, GALV)
    bar(f, "patch", GA, .476, .492, .39, .52, .09, .22, CR, MESH, role="detail")
    rod(f, "patch-tie", GA, [(.488, .405, .105), (.488, .505, .205)], .01, OR, MESH)
    for tag, m in SIDES:
        b = f"wheel-{tag}"
        f.wheel(f"tyre-{tag}", b, .2, .104, m * .43 - .036, m * .43 + .036, BB, RUBBER, order(m * .43 - .036, .2, .4), n=24)
        f.wheel(f"tyre-wall-{tag}", b, .186, .104, m * .43 - .05, m * .43 + .05, BB, RUBBER, order(m * .43 - .05, .186, .386), n=24)
        f.wheel(f"rim-{tag}", b, .11, 0, m * .43 - .04, m * .43 + .04, OR if m < 0 else CR, RED if m < 0 else GALV, order(m * .43 - .04, .11, .31), role="body" if m < 0 else "detail", n=20)
        f.wheel(f"hub-{tag}", b, .04, 0, m * .43 - .05, m * .43 + .05, MU if m < 0 else TE, RED if m < 0 else GALV, order(m * .43 - .05, .04, .24), n=12)
    f.orb("rim-chip", "wheel-r", (-.055, .255, -.47), (.03, .018, .005), CR, RED, order(-.475, -.025, .273), role="detail", steps=5)
    mound(f, "leaf-bed", -.075, 0, [(.302, .52, .285, 3.6), (.37, .49, .265, 3), (.44, .38, .2, 2.4)], OR)
    mound(f, "leaf-hill-rear", -.29, .02, [(.34, .27, .25, 2), (.5, .245, .22, 2), (.62, .16, .145, 2), (.68, .06, .055, 2)], OR)
    mound(f, "leaf-hill-front", .19, -.03, [(.34, .23, .22, 2), (.46, .205, .195, 2), (.56, .12, .11, 2), (.595, .045, .04, 2)], MU)
    mound(f, "leaf-lump-1", -.46, -.14, [(.32, .135, .14, 2), (.45, .105, .11, 2), (.52, .04, .04, 2)], MU, .69)
    mound(f, "leaf-lump-2", -.07, .16, [(.32, .15, .125, 2), (.46, .115, .1, 2), (.53, .045, .04, 2)], MU, .69)
    mound(f, "leaf-lump-3", .34, .12, [(.31, .11, .15, 2), (.43, .09, .12, 2), (.5, .035, .05, 2)], OR, .6)
    for i, (x, z, y, deg, ink) in enumerate([(-.29, .02, .68, 35, CR), (.19, -.03, .595, -50, BB), (-.07, .16, .53, 15, CR)]):
        f.board(f"leaf-{i + 1}", LE, [(a + .6, b) for a, b in leaf(x, z, .14, .075, deg)], y - .312, y - .297, ink, LEAF, order(z - .07, x + .07, y + .11), role="detail" if ink == CR else "body")
    cut(f, "caught-leaf-1", CH, leaf(-.44, .71, .13, .065, 55), -.352, -.342, OR, LEAF)
    cut(f, "caught-leaf-2", CH, leaf(.28, .73, .13, .065, -35), -.352, -.342, MU, LEAF)
    cut(f, "rack-cup", CH, [(-.658, .162), (-.612, .162), (-.604, .25), (-.666, .25)], -.424, -.35, OR, GALV)
    bar(f, "rack-clip", CH, -.665, -.605, .885, .918, -.424, -.35, OR, GALV)
    cut(f, "rake-handle", RA, [(-.65, .17), (-.62, .17), (-.623, 1.4), (-.647, 1.4)], -.415, -.385, MU, ASH)
    cut(f, "rake-ferrule", RA, [(-.654, 1.37), (-.616, 1.37), (-.62, 1.48), (-.65, 1.48)], -.419, -.381, BB, SPRING)
    cut(f, "rake-fan", RA, sunburst(5, 5, .11, .016), -.41, -.39, TE, SPRING)
    drawn = decisions(
        ("The cart 13.6 x 17.7 mm on paper: teal box, brown-black wires in fields as wide as a hand, the two-coloured heap behind them, one tyre with a coloured rim, the mustard gate frame and the rake as a sunburst of five broad rays.", "Der Wagen, 13,6 x 17,7 mm auf dem Papier: petrolfarbener Kasten, braunschwarze Drähte in handbreiten Feldern, der zweifarbige Haufen dahinter, ein Reifen mit farbiger Felge, der senfgelbe Klappenrahmen und der Besen als Strahlenfächer aus fünf breiten Strahlen."),
        ("Envelope 1.359 x 0.98 x 1.77 m. Frame tubes 34 mm instead of 30 mm, thickened inwards; wires 13 mm at a pitch of about 160 mm instead of 4 mm at 50 mm; gate tubes 30 mm instead of 20 mm; push bar 32 mm, grips 40 mm; deck 22 mm instead of 12 mm; fan 20 mm thick with tips of 53 mm.", "Hüllmass 1,359 x 0,98 x 1,77 m. Rahmenrohre 34 mm statt 30 mm, nach innen verdickt; Drähte 13 mm in rund 160 mm Teilung statt 4 mm in 50 mm; Klappenrohre 30 mm statt 20 mm; Schiebestange 32 mm, Griffe 40 mm; Boden 22 mm statt 12 mm; der Fächer 20 mm stark mit 53 mm breiten Spitzen."),
        ("Against 1:50: 30 wires instead of 54, two of six cross tubes dropped, feet merged into the legs, three lumps instead of five, three loose leaves of 140 mm instead of six and two caught ones of 130 mm instead of five, one chip of 60 mm instead of three, one patch tie instead of two; the dent stays 40 mm deep with a sagging edge wire of 20 mm.", "Gegenüber 1:50: 30 Drähte statt 54, zwei von sechs Querrohren entfallen, Füsse in die Stützen verschmolzen, drei Klumpen statt fünf, drei lose Blätter von 140 mm statt sechs und zwei hängende von 130 mm statt fünf, ein Abplatzer von 60 mm statt drei, ein Bindedraht statt zwei; die Beule bleibt 40 mm tief mit durchhängendem Randdraht von 20 mm."),
        ("Hinge eyes, drop bolt, valves, mud, rust runs, the split in the rake handle, the fan brace, the worn deck.", "Scharnierösen, Fallriegel, Ventile, Schlamm, Rostläufe, der Riss im Besenstiel, die Fächerstrebe, der abgenutzte Boden."))
    modelled = decisions(
        (f"The open cage in the round with {len(f.body)} unlit solids: one looks through wires onto the heap and from above onto its hills.", f"Der offene Korb als Körper mit {len(f.body)} unbeleuchteten Volumen: man sieht durch Drähte auf den Haufen und von oben auf seine Hügel."),
        ("Posts and rails 34 mm, wires 13 mm, deck 22 mm; tyres of two rings, 400 mm and 372 mm, 72 mm and 100 mm wide.", "Pfosten und Holme 34 mm, Drähte 13 mm, Boden 22 mm; Reifen aus zwei Ringen, 400 mm und 372 mm, 72 mm und 100 mm breit."),
        ("Mounds have three or four sections; leaves are plates of 10 to 15 mm; patch and chip stand 2 to 5 mm proud.", "Hügel haben drei oder vier Schnitte; Blätter sind Platten von 10 bis 15 mm; Flicken und Abplatzer stehen 2 bis 5 mm vor."),
        ("Tubes are solid, the rack cup is a closed block; hinges, bolt and valves have no solid.", "Die Rohre sind massiv, der Köcher ist ein geschlossener Block; Scharniere, Riegel und Ventile haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.13)
    rod(f, "axle-rod", AX, [(0, .2, -.49), (0, .2, .49)], .025, MU, GALV)
    for tag, m in SIDES:
        a, b = m * .302, m * .35
        bar(f, f"post-rear-{tag}", CH, -.65, -.602, 0, 1, a, b, TE, GALV)
        bar(f, f"post-front-{tag}", CH, .452, .5, .25, 1, a, b, TE, GALV)
        bar(f, f"rail-top-{tag}", CH, -.602, .452, .952, 1, a, b, TE, GALV)
        cut(f, f"skid-{tag}", CH, [(.37, .262), (.4, .22), (.506, .22), (.53, .246), (.525, .262)], a, b, OR, GALV)
        cut(f, f"axle-bracket-{tag}", CH, [(-.09, .26), (-.03, .17), (.03, .17), (.09, .26)], a, b, TE, GALV)
        cut(f, f"handle-arm-{tag}", CH, [(-.61, .952), (-.61, 1), (-.77, 1.044), (-.79, .996)], a, b, TE, GALV)
    bar(f, "cross-top-rear", CH, -.65, -.602, .952, 1, -.302, .302, TE, GALV)
    bar(f, "cross-top-front", CH, .452, .5, .952, 1, -.302, .302, TE, GALV)
    rod(f, "handle-bar", CH, [(-.775, 1.018, -.36), (-.775, 1.018, .36)], .026, BB, RUBBER)
    bar(f, "deck", CH, -.602, .452, .252, .302, -.345, .345, MU, PLY)
    for tag, m in SIDES:
        for i, x in enumerate((-.34, -.075, .19)):
            z = -.292 if (m, i) == (-1, 1) else m * .333
            rod(f, f"wire-{tag}-v{i + 1}", CH, [(x, .3, z), (x, .9 if (m, i) == (-1, 1) else .955, z)], .011, BB, MESH, slender=True)
    rod(f, "wire-l-h", CH, [(-.605, .627, .333), (.455, .627, .333)], .011, BB, MESH, slender=True)
    rod(f, "wire-r-h", CH, [(-.605, .627, -.333), (-.34, .627, -.333), (-.075, .627, -.292), (.19, .627, -.333), (.455, .627, -.333)], .011, BB, MESH, slender=True)
    rod(f, "torn-edge", CH, [(-.34, .945, -.333), (-.075, .87, -.292), (.19, .945, -.333)], .013, OR, MESH, slender=True)
    rod(f, "wire-rear-v", CH, [(-.63, .3, 0), (-.63, .955, 0)], .011, BB, MESH, slender=True)
    rod(f, "wire-rear-h", CH, [(-.63, .627, -.305), (-.63, .627, .305)], .011, BB, MESH, slender=True)
    rod(f, "wire-gate-v", GA, [(.478, .34, 0), (.478, .915, 0)], .011, BB, MESH, slender=True)
    rod(f, "wire-gate-h", GA, [(.478, .627, -.26), (.478, .627, .26)], .011, BB, MESH, slender=True)
    for tag, m in SIDES:
        bar(f, f"gate-stile-{tag}", GA, .455, .498, .352, .9, m * .256, m * .3, MU, GALV)
    bar(f, "gate-top", GA, .455, .498, .9, .948, -.3, .3, MU, GALV)
    bar(f, "gate-bottom", GA, .455, .498, .304, .352, -.3, .3, MU, GALV)
    bar(f, "patch", GA, .455, .487, .37, .52, .08, .23, CR, MESH, role="detail")
    for tag, m in SIDES:
        b = f"wheel-{tag}"
        f.wheel(f"tyre-{tag}", b, .2, .1, m * .43 - .05, m * .43 + .05, BB, RUBBER, order(m * .43 - .05, .2, .4), n=16)
        f.wheel(f"rim-{tag}", b, .108, 0, m * .43 - .052, m * .43 + .052, OR if m < 0 else CR, RED if m < 0 else GALV, order(m * .43 - .052, .108, .308), role="body" if m < 0 else "detail", n=14)
    mound(f, "leaf-bed", -.075, 0, [(.302, .515, .28, 3), (.39, .47, .25, 2.6), (.45, .33, .17, 2.2)], OR)
    mound(f, "leaf-hill-rear", -.27, .02, [(.34, .28, .245, 2), (.54, .23, .2, 2), (.68, .08, .07, 2)], OR)
    mound(f, "leaf-hill-front", .18, -.03, [(.34, .24, .22, 2), (.49, .2, .185, 2), (.6, .07, .06, 2)], MU)
    cut(f, "rack", CH, [(-.67, .17), (-.6, .17), (-.6, .25), (-.67, .25)], -.43, -.35, OR, GALV)
    bar(f, "rake-handle", RA, -.655, -.615, .17, 1.48, -.42, -.38, MU, ASH)
    cut(f, "rake-fan", RA, sunburst(3, 7.5, .085, .025), -.425, -.375, TE, SPRING)
    drawn = decisions(
        ("The cart 6.8 x 8.9 mm on paper: a teal box on a mustard floor, a dark cross of few wires before the orange and mustard hills, one black tyre with a coloured rim, and the three-rayed teal rake standing high on its mustard handle.", "Der Wagen, 6,8 x 8,9 mm auf dem Papier: ein petrolfarbener Kasten auf senfgelbem Boden, ein dunkles Kreuz weniger Drähte vor den orangen und senfgelben Hügeln, ein schwarzer Reifen mit farbiger Felge und der dreistrahlige petrolfarbene Besen hoch an seinem senfgelben Stiel."),
        ("Envelope 1.359 x 0.98 x 1.77 m. Frame tubes 48 mm instead of 30 mm, thickened inwards; wires 22 mm at a pitch of about 265 mm instead of 4 mm at 50 mm; gate tubes 44 to 48 mm instead of 20 mm; push bar 52 mm; rake handle 40 mm instead of 28 mm; deck and bottom rails one slab of 50 mm; axle 50 mm instead of 25 mm.", "Hüllmass 1,359 x 0,98 x 1,77 m. Rahmenrohre 48 mm statt 30 mm, nach innen verdickt; Drähte 22 mm in rund 265 mm Teilung statt 4 mm in 50 mm; Klappenrohre 44 bis 48 mm statt 20 mm; Schiebestange 52 mm; Besenstiel 40 mm statt 28 mm; Boden und untere Holme eine Platte von 50 mm; Achse 50 mm statt 25 mm."),
        ("Against 1:100: twelve wires instead of 30, bottom frame and deck merged, both grips and the bar one dark bar, ferrule merged into the fan, tyre one ring, hub merged into the rim, heap of a bed and two hills. Kept traces: the dent of 41 mm with its sagging orange edge wire of 26 mm, the odd rims, the patch as a cream square of 150 mm instead of 100 mm.", "Gegenüber 1:100: zwölf Drähte statt 30, unterer Rahmen und Boden verschmolzen, beide Griffe und die Stange ein dunkler Stab, Tülle in den Fächer verschmolzen, Reifen ein Ring, Nabe in die Felge verschmolzen, der Haufen aus Bett und zwei Hügeln. Erhaltene Spuren: die Beule von 41 mm mit durchhängendem orangem Randdraht von 26 mm, die ungleichen Felgen, der Flicken als cremefarbenes Quadrat von 150 mm statt 100 mm."),
        ("Loose and caught leaves, rim chips, patch ties, rack clip, lumps.", "Lose und hängende Blätter, Abplatzer, Bindedrähte, Halterklemme, Klumpen."))
    modelled = decisions(
        (f"Still an open cage: {len(f.body)} unlit solids, with the heap standing free between floor, posts and wires.", f"Noch immer ein offener Korb: {len(f.body)} unbeleuchtete Volumen, der Haufen steht frei zwischen Boden, Pfosten und Drähten."),
        ("Tubes 48 mm, wires 22 mm, floor 50 mm, tyres 400 x 100 mm with a rim disc 2 mm proud on both faces.", "Rohre 48 mm, Drähte 22 mm, Boden 50 mm, Reifen 400 x 100 mm mit beidseits 2 mm vorstehender Felgenscheibe."),
        ("Mounds have three sections; the fan is one plate of 50 mm with two notches; the patch is a cream plate let into the gate.", "Hügel haben drei Schnitte; der Fächer ist eine Platte von 50 mm mit zwei Kerben; der Flicken ist eine cremefarbene Platte in der Klappe."),
        ("The rounded tyre shoulder, the cup bore and all small marks.", "Die runde Reifenschulter, die Köcherbohrung und alle kleinen Spuren."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    rod(f, "axle-rod", AX, [(0, .2, -.49), (0, .2, .49)], .0425, TE, GALV)
    for tag, m in SIDES:
        a, b = m * .265, m * .35
        bar(f, f"post-rear-{tag}", CH, -.65, -.565, 0, 1, a, b, TE, GALV)
        bar(f, f"post-front-{tag}", CH, .415, .5, .22, 1, a, b, TE, GALV)
        bar(f, f"rail-top-{tag}", CH, -.565, .415, .915, 1, a, b, TE, GALV)
        cut(f, f"handle-arm-{tag}", CH, [(-.6, .915), (-.6, 1), (-.8, 1.055), (-.8, .97)], a, b, TE, GALV)
        rod(f, f"wire-{tag}", CH, [(-.57, .61, m * .32), (.42, .61, m * .32)], .024, BB, MESH, slender=True)
        bar(f, f"gate-stile-{tag}", GA, .41, .495, .39, .915, m * .175, m * .26, MU, GALV)
    bar(f, "cross-top-rear", CH, -.65, -.565, .915, 1, -.265, .265, TE, GALV)
    rod(f, "handle-bar", CH, [(-.775, 1.015, -.36), (-.775, 1.015, .36)], .0425, BB, RUBBER)
    cut(f, "deck", CH, [(-.565, .225), (.45, .225), (.53, .24), (.53, .3), (-.565, .3)], -.345, .345, MU, PLY)
    bar(f, "gate-top", GA, .41, .495, .915, 1, -.26, .26, MU, GALV)
    bar(f, "gate-bottom", GA, .41, .495, .305, .39, -.26, .26, MU, GALV)
    for tag, m in SIDES:
        f.wheel(f"tyre-{tag}", f"wheel-{tag}", .2, .1, m * .43 - .05, m * .43 + .05, BB, RUBBER, order(m * .43 - .05, .2, .4), n=12)
        f.wheel(f"rim-{tag}", f"wheel-{tag}", .11, 0, m * .43 - .055, m * .43 + .055, OR if m < 0 else CR, RED if m < 0 else GALV, order(m * .43 - .055, .11, .31), role="body" if m < 0 else "detail", n=10)
    mound(f, "leaf-heap", -.09, 0, [(.302, .48, .255, 2.6), (.52, .37, .21, 2.2), (.68, .13, .1, 2)], OR)
    bar(f, "rake-handle", RA, -.668, -.602, .17, 1.5, -.433, -.367, MU, ASH)
    cut(f, "rake-fan", RA, [(-.68, 1.4643), (-.829, 1.7), (-.735, 1.77), (-.535, 1.77), (-.441, 1.7), (-.59, 1.4643)], -.445, -.355, TE, SPRING)
    drawn = decisions(
        ("A pictogram 2.7 x 3.5 mm on paper: an open teal box with one dark wire before the orange heap, a black wheel with a coloured rim below, the mustard gate frame in the front view and the teal fan of the rake high on its mustard handle.", "Ein Piktogramm, 2,7 x 3,5 mm auf dem Papier: ein offener petrolfarbener Kasten mit einem dunklen Draht vor dem orangen Haufen, darunter ein schwarzes Rad mit farbiger Felge, der senfgelbe Klappenrahmen in der Vorderansicht und der petrolfarbene Besenfächer hoch an seinem senfgelben Stiel."),
        ("Envelope 1.359 x 0.98 x 1.77 m. Frame and gate tubes 85 mm instead of 30 and 20 mm, thickened inwards; the wire 48 mm instead of 4 mm; rake handle 66 mm instead of 28 mm; push bar and axle 85 mm; floor slab 75 mm instead of 12 mm on 30 mm tubes; fan 90 mm thick. The top bar of the gate is raised around its hinge, flush with the frame, so that the open gate stays joined to the posts.", "Hüllmass 1,359 x 0,98 x 1,77 m. Rahmen- und Klappenrohre 85 mm statt 30 und 20 mm, nach innen verdickt; der Draht 48 mm statt 4 mm; Besenstiel 66 mm statt 28 mm; Schiebestange und Achse 85 mm; Bodenplatte 75 mm statt 12 mm auf 30-mm-Rohren; Fächer 90 mm stark. Der obere Klappenstab ist um das Scharnier herum bis zur Rahmenoberkante angehoben, damit die offene Klappe an den Pfosten anschliesst."),
        ("One wire per long side stands for the mesh, one hill for the heap; nose skids and floor are one slab ending at the skid tips; the fan is one closed wedge. The one trace left is the odd pair of rims.", "Ein Draht je Längsseite steht für das Gitter, ein Hügel für den Haufen; Kippkufen und Boden sind eine Platte bis zu den Kufenspitzen; der Fächer ist ein geschlossener Keil. Die einzige verbliebene Spur ist das ungleiche Felgenpaar."),
        ("Rear and gate wires, the dent, the patch, rack, bearing plates, grips, leaves, the front top cross tube, whose place the gate bar takes.", "Drähte der Rückwand und der Klappe, die Beule, der Flicken, Halter, Lagerplatten, Griffe, Blätter, das vordere obere Querrohr, an dessen Stelle der Klappenstab tritt."))
    modelled = decisions(
        (f"The same pictogram in the round with {len(f.body)} unlit solids; the box stays open at the top and between its posts, the gate still swings, the heap still slides out.", f"Dasselbe Piktogramm als Körper mit {len(f.body)} unbeleuchteten Volumen; der Kasten bleibt oben und zwischen den Pfosten offen, die Klappe schwenkt noch, der Haufen rutscht noch heraus."),
        ("Tubes 85 mm, wires 48 mm, floor 75 mm, wheels 400 x 100 mm with rim discs 5 mm proud.", "Rohre 85 mm, Drähte 48 mm, Boden 75 mm, Räder 400 x 100 mm mit 5 mm vorstehenden Felgenscheiben."),
        ("The heap is one loft of three sections, wheels have twelve sides.", "Der Haufen ist ein Loft aus drei Schnitten, die Räder haben zwölf Seiten."),
        ("Tines, mesh fields and every small part.", "Zinken, Gitterfelder und alle Kleinteile."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
