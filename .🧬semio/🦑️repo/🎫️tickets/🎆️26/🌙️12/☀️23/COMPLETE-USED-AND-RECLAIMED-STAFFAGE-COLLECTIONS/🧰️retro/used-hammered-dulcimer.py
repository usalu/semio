"""🪕️ Retro: used trapezoid hammered dulcimer with its two hammers on a folding scissor stand, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-hammered-dulcimer.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, pts
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-hammered-dulcimer", "🪑️objects/used-hammered-dulcimer"
TOP, PLY, MAPLE, BRIDGE, BARE, STRING, NICKEL, LEATHER, HAMMER, BEECH, WEB = "birch-top-aged", "birch-plywood", "maple-lacquered", "maple-bridge", "bare-worn", "string-steel", "nickel-steel", "leather-worn", "maple-hammer", "beech-oiled", "cotton-webbing"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used hammered dulcimer: a burnt-orange trapezoid frame with a mustard soundboard and a teal back, two open sound holes that show the teal inside, two brown-black bridges running oblique, cream treble and burnt-orange bass strings in turn, a cream strip of tuning pins, a teal hammer rack and a brown-black handle; two cream hammers with dark heads lie across the strings. The scissor stand has brown-black legs that swell at the pivot and thin to both ends, mustard feet, burnt-orange rest bars and stretchers and mustard straps. The bare strips beside the bridges, the knocked-off corner, the scuffed long rail and the scuffed feet are parts in the other ink.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Hackbretts gezeichnet: ein gebranntoranger Trapezrahmen mit senfgelber Decke und petrolfarbenem Boden, zwei offene Schalllöcher, die das petrolfarbene Innere zeigen, zwei braunschwarze, schräg laufende Stege, abwechselnd cremefarbene Diskant- und gebranntorange Basssaiten, ein cremefarbener Wirbelstreifen, ein petrolfarbener Schlägelhalter und ein braunschwarzer Griff; zwei cremefarbene Schlägel mit dunklen Köpfen liegen quer über den Saiten. Der Scherenständer hat braunschwarze Beine, die am Gelenk anschwellen und zu beiden Enden dünner werden, senfgelbe Füsse, gebranntorange Auflagestäbe und Streben und senfgelbe Gurte. Die blanken Streifen neben den Stegen, die abgestossene Ecke, die gescheuerte lange Zarge und die abgestossenen Füsse sind Teile in der anderen Farbe."}
X, Z = (1, 0, 0), (0, 0, 1)
BOX = ("dulcimer", "hammer-l", "hammer-r")


def at(f, bone, u, v, w):
    """📍️ A point of a bone frame (along, normal, lateral) in world rest metres."""
    r = f.rest[bone]
    return tuple(r["o"][i] + u * r["u"][i] + v * r["v"][i] + w * r["w"][i] for i in range(3))


def rank(f, bone, world, top, lift=(0, 0, 0)):
    """🧭️ Paint order (elevation from -z, front from +x, plan): parts of the box stack by their height over the back, the stand by depth and height."""
    ahead = 10 + max(p[0] for p in world)
    if bone in BOX:
        return (10 + top + lift[0], ahead + lift[1], 11 + top + lift[2])
    return (5 - min(p[2] for p in world) + lift[0], ahead + lift[1], 9 + max(p[1] for p in world) + lift[2])


def plate(f, id, bone, outline, v0, v1, ink, material, role="body", lift=(0, 0, 0), top=None, **kw):
    """🍽️ A plate with an outline (along, lateral) in its bone frame between two heights over the bone."""
    world = [at(f, bone, u, v, w) for u, w in outline for v in (v0, v1)]
    f.board(id, bone, outline, v0, v1, ink, material, rank(f, bone, world, v1 if top is None else top, lift), role=role, **kw)


def spar(f, id, bone, stations, ink, material, role="body", lift=(0, 0, 0), top=None, **kw):
    """📏️ A body through sections standing across the long axis of its bone: (along, normal, lateral, half height, half depth, squareness)."""
    r = f.rest[bone]
    world = [at(f, bone, u, v, w) for u, v, w, a, b, n in stations]
    sections = [f.section(bone, world[i], a, b, n, r["v"], r["w"]) for i, (u, v, w, a, b, n) in enumerate(stations)]
    f._loft(id, bone, sections, ink, material, rank(f, bone, world, max(s[1] + s[3] for s in stations) if top is None else top, lift), role, kit.VIEWS, True, kw)


def leg(f, id, bone, x, top, foot, stations, sole, ink, material, shoe=None, lift=(0, 0, 0)):
    """🦵️ A leg of the scissor stand from its top (y, z) to its foot (y, z): stations (share of the way down, half thickness, half width) across the leg, then a level sole (height, z, half thickness, half length); `shoe` splits the last piece off as a foot in its own ink."""
    r = f.rest[bone]
    way = lambda s: (x, top[0] + s * (foot[0] - top[0]), top[1] + s * (foot[1] - top[1]))
    across = [(way(s), f.section(bone, way(s), a, b, 8, X, r["w"])) for s, a, b in stations]
    level = ((x, sole[0], sole[1]), f.section(bone, (x, sole[0], sole[1]), sole[2], sole[3], 8, X, Z))
    world = [p for p, _ in across] + [level[0]]
    z = rank(f, bone, world, 0, lift)
    if shoe:
        f._loft(id, bone, [s for _, s in across], ink, material, z, "body", kit.VIEWS, True, {})
        f._loft(id.replace("leg", "foot"), bone, [across[-1][1], level[1]], shoe[0], shoe[1], tuple(k + .01 for k in z), "body", kit.VIEWS, True, {})
    else:
        f._loft(id, bone, [s for _, s in across] + [level[1]], ink, material, z, "body", kit.VIEWS, True, {})


def bar(f, id, bone, stations, ink, material, role="body", n=2, lift=(0, 0, 0), top=0, frame=None, **kw):
    """🪈️ A bar through points (along, normal, lateral, radius) of the frame of `frame` (world rest metres when None)."""
    world = [(*(at(f, frame, u, v, w) if frame else (u, v, w)), r) for u, v, w, r in stations]
    f.path(id, bone, world, ink, material, rank(f, bone, world, top, lift), role=role, n=n, **kw)


def ring(u, w, r, n):
    """⭕️ A round hole of the soundboard as an n-gon (along, lateral)."""
    return [(u + r * math.cos(2 * math.pi * k / n), w + r * math.sin(2 * math.pi * k / n)) for k in range(n)]


def pierced(f, id, outline, holes, v0, v1, ink, material, hole_ink):
    """🕳️ The soundboard: a plate whose sound holes are open in the body and discs of the inside ink in the drawing."""
    plate(f, id, "dulcimer", outline, v0, v1, ink, material, d3=False)
    f.solid(id, "extrude", "dulcimer", ink, material, "body", {"profile": pts([(w, u) for u, w in outline]), "holes": [pts([(w, u) for u, w in h][::-1]) for h in holes], "plane": "zx", "from": v0, "to": v1})
    for i, h in enumerate(holes):
        plate(f, f"sound-hole-{i + 1}", "dulcimer", h, v1 - .0005, v1 + .0005, hole_ink, material, role="detail", d3=False)


def left(w):
    """↙️ Outer edge of the left pin block at a depth (lateral) of the box."""
    return .28 * (w + .225) / .45


def right(w):
    """↘️ Outer edge of the right pin block at a depth (lateral) of the box."""
    return 1.05 - .28 * (w + .225) / .45


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for side, s in (("r", 1), ("l", -1)):
        leg(f, "leg-a-" + side, "frame-a", s * .270, (.890, -.168), (0, .292), [(0, .011, .015), (.326, .011, .024), (.95, .011, .016)], (0, .2915, .011, .030), BB, BEECH, shoe=(MU, BARE))
        leg(f, "leg-b-" + side, "frame-b", s * .248, (.972, .162), (0, -.304), [(0, .011, .015), (.383, .011, .024), (.955, .011, .016)], (0, -.302, .011, .021), BB, BEECH, shoe=(MU, BARE))
        bar(f, "pivot-bolt-" + side, "frame-a", [(s * .233, .600, -.0103, .007), (s * .286, .600, -.0103, .007)], CR, NICKEL, lift=(.02, .02, .02))
        plate(f, "strap-a-" + side, "strap-a", [(s * .0975, 0), (s * .1425, 0), (s * .1425, .150), (s * .0975, .150)], .008, .018, MU, WEB)
        plate(f, "strap-b-" + side, "strap-b", [(s * .0975, -.160), (s * .1425, -.160), (s * .1425, 0), (s * .0975, 0)], .008, .018, MU, WEB)
    bar(f, "rest-a", "frame-a", [(-.286, .8607, -.1451, .012), (-.280, .8607, -.1451, .016), (.280, .8607, -.1451, .016), (.286, .8607, -.1451, .012)], OR, BEECH)
    bar(f, "rest-b", "frame-b", [(-.264, .9410, .1544, .012), (-.258, .9410, .1544, .016), (.258, .9410, .1544, .016), (.264, .9410, .1544, .012)], OR, BEECH)
    bar(f, "stretcher-a", "frame-a", [(-.282, .2270, .1826, .012), (0, .2270, .1826, .010), (.282, .2270, .1826, .012)], OR, BEECH)
    bar(f, "stretcher-b", "frame-b", [(-.260, .2218, -.1929, .012), (0, .2218, -.1929, .010), (.260, .2218, -.1929, .012)], OR, BEECH)
    d = "dulcimer"
    plate(f, "back", d, [(0, -.225), (1.018, -.225), (1.037, -.204), (.77, .225), (.28, .225)], 0, .010, TE, PLY)
    plate(f, "frame-near", d, [(.078, -.225), (.972, -.225), (.9583, -.203), (.0917, -.203)], .010, .078, OR, MAPLE)
    plate(f, "frame-far", d, [(.358, .225), (.3443, .203), (.7057, .203), (.692, .225)], .010, .078, OR, MAPLE)
    plate(f, "frame-left", d, [(0, -.225), (.078, -.225), (.358, .225), (.28, .225)], .010, .078, OR, MAPLE)
    plate(f, "frame-right", d, [(.972, -.225), (1.018, -.225), (1.037, -.204), (.77, .225), (.692, .225)], .010, .078, OR, MAPLE)
    pierced(f, "soundboard", [(.0917, -.203), (.9583, -.203), (.7057, .203), (.3443, .203)], [ring(.335, -.02, .035, 16), ring(.60, -.02, .035, 16)], .066, .078, MU, TOP, TE)
    plate(f, "corner-chip", d, [(1.016, -.2265), (1.039, -.203), (1.026, -.203), (1.008, -.2215)], .008, .080, CR, BARE, role="detail", lift=(0, .01, 0))
    spar(f, "rail-scuffs", d, [(.33, .040, -.225, .004, .003, 2), (.42, .042, -.225, .020, .003, 2), (.55, .037, -.225, .011, .003, 2), (.66, .040, -.225, .022, .003, 2), (.77, .041, -.225, .004, .003, 2)], MU, BARE, lift=(.1, 0, 0), top=.079)
    plate(f, "side-bridge-l", d, [(left(-.195) + .036, -.195), (left(-.195) + .056, -.195), (left(.195) + .056, .195), (left(.195) + .036, .195)], .078, .092, BB, MAPLE)
    plate(f, "side-bridge-r", d, [(right(-.195) - .056, -.195), (right(-.195) - .036, -.195), (right(.195) - .036, .195), (right(.195) - .056, .195)], .078, .092, BB, MAPLE)
    plate(f, "hitch-pins", d, [(left(-.19) + .010, -.19), (left(-.19) + .024, -.19), (left(.19) + .024, .19), (left(.19) + .010, .19)], .078, .090, CR, NICKEL)
    plate(f, "tuning-pins", d, [(right(-.19) - .031, -.19), (right(-.19) - .009, -.19), (right(.19) - .009, .19), (right(.19) - .031, .19)], .078, .092, CR, NICKEL)
    plate(f, "treble-bridge", d, [(.431, -.180), (.447, -.180), (.495, .190), (.479, .190)], .078, .106, BB, BRIDGE)
    plate(f, "bass-bridge", d, [(.769, -.180), (.785, -.180), (.655, .185), (.639, .185)], .078, .106, BB, BRIDGE)
    plate(f, "worn-treble", d, [(.398, -.180), (.425, -.180), (.467, .135), (.447, .125)], .068, .081, CR, BARE)
    plate(f, "worn-bass", d, [(.737, -.180), (.763, -.180), (.698, .020), (.677, .020)], .068, .081, CR, BARE)
    for i in range(12):
        w = -.165 + .030 * i
        if i % 2:
            crest, ink, name = .786 - (w + .205) * .3564, OR, f"bass-{i // 2 + 1}"
        else:
            crest, ink, name = .436 + (w + .205) * .1291, CR, f"treble-{i // 2 + 1}"
        bar(f, name, d, [(left(w) + .046, .095, w, .003), (crest, .1075, w, .003), (right(w) - .046, .095, w, .003)], ink, STRING, frame=d, top=.111, slender=True)
    plate(f, "hammer-rack-sill", d, [(.4355, -.200), (.5115, -.200), (.5115, -.186), (.4355, -.186)], .078, .104, TE, MAPLE)
    for name, u0, u1 in (("l", .4355, .4455), ("m", .4585, .4885), ("r", .5015, .5115)):
        plate(f, "hammer-rack-post-" + name, d, [(u0, -.200), (u1, -.200), (u1, -.186), (u0, -.186)], .104, .118, TE, MAPLE)
    plate(f, "hammer-rack-cap", d, [(.4355, -.200), (.5115, -.200), (.5115, -.186), (.4355, -.186)], .118, .129, TE, MAPLE)
    bar(f, "handle", d, [(.455, .040, -.222, .007), (.472, .040, -.246, .007), (.525, .040, -.251, .008), (.578, .040, -.246, .007), (.595, .040, -.222, .007)], BB, LEATHER, n=3, frame=d, top=.3)
    plate(f, "cleat-1", d, [(.295, -.137), (.355, -.137), (.355, -.111), (.295, -.111)], -.024, 0, OR, MAPLE)
    plate(f, "cleat-2", d, [(.695, -.137), (.755, -.137), (.755, -.111), (.695, -.111)], -.024, 0, OR, MAPLE)
    for side in ("l", "r"):
        h = "hammer-" + side
        bar(f, h, h, [(0, .006, .060, .005), (0, .006, .150, .0045), (0, .006, .262, .004)], CR, HAMMER, frame=h, top=.135, slender=True)
        bar(f, "hammer-pad-" + side, h, [(0, .006, .257, .006), (0, .006, .262, .008), (0, .006, .276, .008), (0, .006, .281, .006)], BB, LEATHER, frame=h, top=.14)
    drawn = decisions(
        ("A flat cut-out in five inks: the burnt-orange trapezoid with slanted pin blocks, tilted 15 degrees on the X of two brown-black frames; mustard soundboard, two teal sound holes, two oblique brown-black bridges, strings in cream and burnt orange in turn.", "Ein flacher Scherenschnitt in fünf Farben: das gebranntorange Trapez mit schrägen Wirbelstöcken, 15 Grad geneigt auf dem X zweier braunschwarzer Rahmen; senfgelbe Decke, zwei petrolfarbene Schalllöcher, zwei schräge braunschwarze Stege, Saiten abwechselnd in Creme und Gebranntorange."),
        ("Envelope 1.038 x 0.645 x 1.068 m. Legs are 22 mm thick and swell from 30 mm at the ends to 48 mm at the pivot (realistic 40 mm, parallel); back 10 mm instead of 6 mm, soundboard 12 mm instead of 6 mm, straps 10 mm instead of 2 mm; strings are 6 mm bars instead of 0.8 mm wire; hammer shafts 10 to 8 mm, heads 16 mm.", "Hüllmass 1,038 x 0,645 x 1,068 m. Die Beine sind 22 mm stark und schwellen von 30 mm an den Enden auf 48 mm am Gelenk an (realistisch 40 mm, parallel); Boden 10 mm statt 6 mm, Decke 12 mm statt 6 mm, Gurte 10 mm statt 2 mm; die Saiten sind 6 mm starke Stäbe statt 0,8 mm Draht; Schlägelstiele 10 bis 8 mm, Köpfe 16 mm."),
        ("The 62 strings in 31 courses are counted down to six treble and six bass strings 30 mm apart, each breaking over its own bridge; 62 tuning pins are one cream strip, the hitch pins a narrower one. Traces of use are parts in the other ink: the bare strips left of both bridges are cream plates, the knocked-off corner is a 20 mm cut with a cream face, the scuffed long rail a mustard lens with two bellies, the scuffed feet mustard shoes, the leather pads dark hammer heads.", "Die 62 Saiten in 31 Chören sind auf sechs Diskant- und sechs Basssaiten im Abstand von 30 mm reduziert, jede bricht über ihren Steg; 62 Stimmwirbel sind ein cremefarbener Streifen, die Anhängestifte ein schmalerer. Gebrauchsspuren sind Teile in der anderen Farbe: die blanken Streifen links der beiden Stege sind cremefarbene Platten, die abgestossene Ecke ist ein 20-mm-Schnitt mit cremefarbener Fläche, die gescheuerte lange Zarge eine senfgelbe Linse mit zwei Bäuchen, die abgestossenen Füsse senfgelbe Schuhe, die Lederauflagen dunkle Schlägelköpfe."),
        ("Rosettes, inner bracing, single pins, course markers, screws, wing nuts and the wrap of the straps round the rest bars.", "Rosetten, Beleistung, einzelne Wirbel, Chormarken, Schrauben, Flügelmuttern und die Schlaufen der Gurte um die Auflagestäbe."))
    modelled = decisions(
        ("The same cut-out in the round: 58 unlit solids on both frames, the four strap halves, the box and the two hammers, so that the stand folds, the box is carried by its handle and the hammers strike and hang in the rack.", "Derselbe Scherenschnitt als Körper: 58 unbeleuchtete Volumen an beiden Rahmen, den vier Gurthälften, dem Kasten und den zwei Schlägeln, so dass der Ständer klappt, der Kasten am Griff getragen wird und die Schlägel schlagen und im Halter hängen."),
        ("Back, the four frame members, soundboard, bridges, pin strips, worn strips, rack and cleats are outlines on the tilted plane of the box pushed along its normal; legs are boxy lofts cut level at the floor; bars, strings, handle and hammers are round bars.", "Boden, die vier Rahmenteile, Decke, Stege, Wirbelstreifen, blanke Streifen, Halter und Leisten sind Umrisse auf der geneigten Ebene des Kastens, entlang ihrer Normalen geschoben; die Beine sind kantige Lofts, am Boden waagrecht geschnitten; Stäbe, Saiten, Griff und Schlägel sind Rundstäbe."),
        ("The box is hollow: a back, four walls and a soundboard with two open round holes of 70 mm through which the teal back shows; the rack is a sill, three posts and a cap with two open slots of 13 mm; worn strips stand 3 mm proud of the soundboard, the scuff 3 mm proud of the rail; strings and hammer shafts are slender.", "Der Kasten ist hohl: ein Boden, vier Wände und eine Decke mit zwei offenen runden Löchern von 70 mm, durch die der petrolfarbene Boden scheint; der Halter besteht aus Schwelle, drei Pfosten und Deckleiste mit zwei offenen Schlitzen von 13 mm; die blanken Streifen stehen 3 mm über der Decke, die Scheuerstelle 3 mm vor der Zarge; Saiten und Schlägelstiele sind schlank."),
        ("Everything the drawing of this scale omits; the hands of the player are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; die Hände der Spielerin sind nur Lasten."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for side, s in (("r", 1), ("l", -1)):
        leg(f, "leg-a-" + side, "frame-a", s * .270, (.888, -.167), (0, .292), [(0, .011, .017), (.324, .011, .027), (.94, .011, .018)], (0, .290, .011, .032), BB, BEECH)
        leg(f, "leg-b-" + side, "frame-b", s * .248, (.970, .157), (0, -.308), [(0, .011, .017), (.381, .011, .027), (.945, .011, .018)], (0, -.305, .011, .027), BB, BEECH)
        plate(f, "strap-a-" + side, "strap-a", [(s * .090, 0), (s * .150, 0), (s * .150, .150), (s * .090, .150)], -.012, .018, MU, WEB)
        plate(f, "strap-b-" + side, "strap-b", [(s * .090, -.160), (s * .150, -.160), (s * .150, 0), (s * .090, 0)], -.012, .018, MU, WEB)
    bar(f, "rest-a", "frame-a", [(-.286, .8600, -.1451, .017), (.286, .8600, -.1451, .017)], OR, BEECH)
    bar(f, "rest-b", "frame-b", [(-.264, .9400, .1544, .017), (.264, .9400, .1544, .017)], OR, BEECH)
    bar(f, "stretcher-a", "frame-a", [(-.282, .2270, .1826, .015), (.282, .2270, .1826, .015)], OR, BEECH)
    bar(f, "stretcher-b", "frame-b", [(-.260, .2218, -.1929, .015), (.260, .2218, -.1929, .015)], OR, BEECH)
    d = "dulcimer"
    plate(f, "back", d, [(0, -.225), (1.012, -.225), (1.036, -.202), (.77, .225), (.28, .225)], 0, .015, TE, PLY)
    plate(f, "frame-near", d, [(.085, -.225), (.965, -.225), (.9463, -.195), (.1037, -.195)], .015, .078, OR, MAPLE)
    plate(f, "frame-far", d, [(.365, .225), (.3463, .195), (.7037, .195), (.685, .225)], .015, .078, OR, MAPLE)
    plate(f, "frame-left", d, [(0, -.225), (.085, -.225), (.365, .225), (.28, .225)], .015, .078, OR, MAPLE)
    plate(f, "frame-right", d, [(.965, -.225), (1.012, -.225), (1.036, -.202), (.77, .225), (.685, .225)], .015, .078, OR, MAPLE)
    pierced(f, "soundboard", [(.1037, -.195), (.9463, -.195), (.7037, .195), (.3463, .195)], [ring(.335, -.02, .040, 12), ring(.60, -.02, .040, 12)], .058, .078, MU, TOP, TE)
    spar(f, "rail-scuffs", d, [(.34, .040, -.225, .006, .004, 2), (.46, .042, -.225, .024, .004, 2), (.64, .040, -.225, .020, .004, 2), (.76, .040, -.225, .006, .004, 2)], MU, BARE, lift=(.1, 0, 0), top=.079)
    plate(f, "side-bridge-l", d, [(left(-.19) + .028, -.19), (left(-.19) + .058, -.19), (left(.19) + .058, .19), (left(.19) + .028, .19)], .078, .094, BB, MAPLE)
    plate(f, "tuning-pins", d, [(right(-.19) - .056, -.19), (right(-.19) - .014, -.19), (right(.19) - .014, .19), (right(.19) - .056, .19)], .078, .094, CR, NICKEL)
    plate(f, "treble-bridge", d, [(.428, -.165), (.452, -.165), (.498, .185), (.474, .185)], .078, .108, BB, BRIDGE)
    plate(f, "bass-bridge", d, [(.760, -.165), (.784, -.165), (.660, .180), (.636, .180)], .078, .108, BB, BRIDGE)
    plate(f, "worn-treble", d, [(.386, -.165), (.422, -.165), (.462, .130), (.434, .120)], .060, .082, CR, BARE)
    for i in range(7):
        w = -.150 + .050 * i
        if i % 2:
            crest, ink, name = .772 - (w + .165) * .3594, OR, f"bass-{i // 2 + 1}"
        else:
            crest, ink, name = .440 + (w + .165) * .1314, CR, f"treble-{i // 2 + 1}"
        bar(f, name, d, [(left(w) + .050, .098, w, .006), (crest, .112, w, .006), (right(w) - .050, .098, w, .006)], ink, STRING, frame=d, top=.118, slender=True)
    plate(f, "hammer-rack", d, [(.4355, -.203), (.5115, -.203), (.5115, -.177), (.4355, -.177)], .078, .128, TE, MAPLE)
    bar(f, "handle", d, [(.450, .040, -.220, .010), (.475, .040, -.246, .010), (.575, .040, -.246, .010), (.600, .040, -.220, .010)], BB, LEATHER, n=3, frame=d, top=.3)
    for side in ("l", "r"):
        h = "hammer-" + side
        bar(f, h, h, [(0, .012, .066, .007), (0, .012, .250, .006), (0, .012, .258, .012), (0, .012, .280, .012)], CR, HAMMER, frame=h, top=.14, slender=True)
    drawn = decisions(
        ("At 10.5 mm on paper the cut-out keeps its five inks: burnt-orange trapezoid on the brown-black X, mustard soundboard with two teal holes, two dark oblique bridges, seven strings in cream and burnt orange.", "Bei 10,5 mm auf dem Papier behält der Scherenschnitt seine fünf Farben: gebranntoranges Trapez auf dem braunschwarzen X, senfgelbe Decke mit zwei petrolfarbenen Löchern, zwei dunkle schräge Stege, sieben Saiten in Creme und Gebranntorange."),
        ("Envelope 1.036 x 0.645 x 1.068 m. Legs 22 mm thick, 34 mm at the ends and 54 mm at the pivot; rest bars 34 mm, stretchers 30 mm; back 15 mm, soundboard 20 mm, rails 30 mm, pin blocks 85 mm; bridges 24 mm wide and 30 mm high; strings are 12 mm bars; straps 60 x 30 mm instead of 45 x 2 mm; sound holes 80 mm instead of 70 mm; handle 20 mm thick.", "Hüllmass 1,036 x 0,645 x 1,068 m. Beine 22 mm stark, 34 mm an den Enden und 54 mm am Gelenk; Auflagestäbe 34 mm, Streben 30 mm; Boden 15 mm, Decke 20 mm, Zargen 30 mm, Wirbelstöcke 85 mm; Stege 24 mm breit und 30 mm hoch; die Saiten sind 12 mm starke Stäbe; Gurte 60 x 30 mm statt 45 x 2 mm; Schalllöcher 80 mm statt 70 mm; Griff 20 mm stark."),
        ("Strings are counted down from twelve to four treble and three bass strings 50 mm apart; tuning pins and right side bridge are one cream strip of 42 mm, the left side bridge one dark strip; each foot joins its leg; the rack is one teal block of 76 x 26 x 50 mm; each hammer is one cream stick with a 24 mm head. Kept traces, halved: one bare strip of 36 mm left of the treble bridge, the corner as a 30 mm cut, the scuff of the long rail as one mustard lens 4 mm proud.", "Die Saiten sind von zwölf auf vier Diskant- und drei Basssaiten im Abstand von 50 mm reduziert; Stimmwirbel und rechter Seitensteg sind ein cremefarbener Streifen von 42 mm, der linke Seitensteg ein dunkler Streifen; jeder Fuss gehört zu seinem Bein; der Halter ist ein petrolfarbener Block von 76 x 26 x 50 mm; jeder Schlägel ist ein cremefarbener Stab mit 24-mm-Kopf. Erhaltene Spuren, halbiert: ein blanker Streifen von 36 mm links des Diskantstegs, die Ecke als 30-mm-Schnitt, die Scheuerstelle der langen Zarge als eine senfgelbe Linse, 4 mm vorstehend."),
        ("Pivot bolts, cleats, hitch pins, the bare strip at the bass bridge, the cream face of the chipped corner, scuffed feet, hammer pads and the slots of the rack.", "Gelenkschrauben, Leisten, Anhängestifte, der blanke Streifen am Basssteg, die cremefarbene Fläche der abgestossenen Ecke, abgestossene Füsse, Schlägelleder und die Schlitze des Halters."))
    modelled = decisions(
        ("35 unlit solids: two frames of two legs, a rest bar and a stretcher each, four strap halves, the hollow box and two hammers on their own bones.", "35 unbeleuchtete Volumen: zwei Rahmen aus je zwei Beinen, Auflagestab und Strebe, vier Gurthälften, der hohle Kasten und zwei Schlägel an ihren eigenen Knochen."),
        ("Plates on the tilted plane of the box pushed along its normal; each leg is one boxy loft from its top to a level sole; bars, strings, handle and hammers are round bars with the thickness stated for the drawing.", "Platten auf der geneigten Ebene des Kastens, entlang ihrer Normalen geschoben; jedes Bein ist ein kantiger Loft von oben bis zu einer waagrechten Sohle; Stäbe, Saiten, Griff und Schlägel sind Rundstäbe in der Stärke der Zeichnung."),
        ("The box stays hollow: back, four walls and a soundboard with two open twelve-sided holes of 80 mm over a cavity of 43 mm; the rack is a closed block; the bare strip stands 4 mm proud; strings and hammers are slender.", "Der Kasten bleibt hohl: Boden, vier Wände und eine Decke mit zwei offenen zwölfeckigen Löchern von 80 mm über einem Hohlraum von 43 mm; der Halter ist ein geschlossener Block; der blanke Streifen steht 4 mm vor; Saiten und Schlägel sind schlank."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for side, s in (("r", 1), ("l", -1)):
        leg(f, "leg-a-" + side, "frame-a", s * .263, (.884, -.169), (0, .287), [(0, .018, .022), (.32, .018, .031), (.93, .018, .023)], (0, .286, .018, .036), BB, BEECH)
        leg(f, "leg-b-" + side, "frame-b", s * .227, (.966, .1495), (0, -.3125), [(0, .018, .022), (.378, .018, .031), (.935, .018, .023)], (0, -.3074, .018, .030), BB, BEECH)
        plate(f, "strap-a-" + side, "strap-a", [(s * .085, 0), (s * .155, 0), (s * .155, .150), (s * .085, .150)], -.030, .018, MU, WEB)
        plate(f, "strap-b-" + side, "strap-b", [(s * .085, -.160), (s * .155, -.160), (s * .155, 0), (s * .085, 0)], -.020, .018, MU, WEB)
    bar(f, "rest-a", "frame-a", [(-.286, .8560, -.1451, .021), (.286, .8560, -.1451, .021)], OR, BEECH)
    bar(f, "rest-b", "frame-b", [(-.264, .9350, .1504, .021), (.264, .9350, .1504, .021)], OR, BEECH)
    d = "dulcimer"
    plate(f, "back", d, [(0, -.225), (.985, -.225), (1.025, -.185), (.77, .225), (.28, .225)], 0, .020, TE, PLY)
    plate(f, "frame-near", d, [(.10, -.225), (.95, -.225), (.925, -.185), (.125, -.185)], .020, .078, OR, MAPLE)
    plate(f, "frame-far", d, [(.38, .225), (.355, .185), (.695, .185), (.67, .225)], .020, .078, OR, MAPLE)
    plate(f, "frame-left", d, [(0, -.225), (.10, -.225), (.38, .225), (.28, .225)], .020, .078, OR, MAPLE)
    plate(f, "frame-right", d, [(.95, -.225), (.985, -.225), (1.025, -.185), (.77, .225), (.67, .225)], .020, .078, OR, MAPLE)
    pierced(f, "soundboard", [(.125, -.185), (.925, -.185), (.695, .185), (.355, .185)], [ring(.330, -.02, .050, 8), ring(.61, -.02, .050, 8)], .050, .078, MU, TOP, TE)
    plate(f, "tuning-pins", d, [(right(-.18) - .075, -.18), (right(-.18) - .020, -.18), (right(.18) - .020, .18), (right(.18) - .075, .18)], .078, .100, CR, NICKEL)
    plate(f, "treble-bridge", d, [(.425, -.150), (.465, -.150), (.510, .175), (.470, .175)], .078, .110, BB, BRIDGE)
    plate(f, "bass-bridge", d, [(.735, -.150), (.775, -.150), (.665, .170), (.625, .170)], .078, .110, BB, BRIDGE)
    plate(f, "worn-treble", d, [(.265, -.150), (.315, -.150), (.345, -.085), (.290, -.085)], .052, .084, CR, BARE)
    for i, w in enumerate((-.125, -.045, .055, .135)):
        bar(f, f"string-{i + 1}", d, [(left(w) + .060, .104, w, .010), ((.447, .710, .493, .650)[i], .120, w, .010), (right(w) - .085, .104, w, .010)], CR, STRING, frame=d, top=.13, slender=True)
    plate(f, "hammer-rack", d, [(.425, -.222), (.525, -.222), (.525, -.172), (.425, -.172)], .078, .128, TE, MAPLE)
    for side in ("l", "r"):
        h = "hammer-" + side
        bar(f, h, h, [(0, .026, .070, .010), (0, .026, .245, .010), (0, .026, .256, .016), (0, .026, .280, .016)], CR, HAMMER, frame=h, top=.15, slender=True)
    drawn = decisions(
        ("At 5.3 mm the dulcimer is a burnt-orange trapezoid tilted on a brown-black X: mustard soundboard with two teal holes, two dark bridges, four cream strings and two cream hammers.", "Bei 5,3 mm ist das Hackbrett ein gebranntoranges Trapez, geneigt auf einem braunschwarzen X: senfgelbe Decke mit zwei petrolfarbenen Löchern, zwei dunkle Stege, vier cremefarbene Saiten und zwei cremefarbene Schlägel."),
        ("Envelope 1.025 x 0.645 x 1.068 m. Legs thickened inwards from 22 to 36 mm, 44 mm wide at the ends and 62 mm at the pivot; rest bars 42 mm; rails 40 mm, pin blocks 100 mm, back 20 mm, soundboard 28 mm; bridges 40 mm wide and 32 mm high; strings and hammers 20 mm bars, hammer heads 32 mm; straps 70 x 48 mm; sound holes 100 mm.", "Hüllmass 1,025 x 0,645 x 1,068 m. Die Beine sind nach innen von 22 auf 36 mm verstärkt, 44 mm breit an den Enden und 62 mm am Gelenk; Auflagestäbe 42 mm; Zargen 40 mm, Wirbelstöcke 100 mm, Boden 20 mm, Decke 28 mm; Stege 40 mm breit und 32 mm hoch; Saiten und Schlägel 20 mm starke Stäbe, Schlägelköpfe 32 mm; Gurte 70 x 48 mm; Schalllöcher 100 mm."),
        ("Seven strings become four of one ink, two over each bridge; the pins are one cream strip of 55 mm; the rack is one teal block of 100 x 50 x 50 mm. Kept traces: the knocked-off corner as a cut of 40 mm and one bare cream patch of 50 x 65 mm near the first sound hole.", "Aus sieben Saiten werden vier in einer Farbe, zwei über jedem Steg; die Wirbel sind ein cremefarbener Streifen von 55 mm; der Halter ist ein petrolfarbener Block von 100 x 50 x 50 mm. Erhaltene Spuren: die abgestossene Ecke als Schnitt von 40 mm und eine blanke cremefarbene Stelle von 50 x 65 mm beim ersten Schallloch."),
        ("Stretchers, handle, side bridges, the scuff of the long rail, cleats, bolts and the burnt-orange ink of the bass strings.", "Streben, Griff, Seitenstege, die Scheuerstelle der langen Zarge, Leisten, Schrauben und das Gebranntorange der Basssaiten."))
    modelled = decisions(
        ("27 unlit solids: four legs, two rest bars, four strap halves, the hollow box with its fittings and two hammers on their own bones.", "27 unbeleuchtete Volumen: vier Beine, zwei Auflagestäbe, vier Gurthälften, der hohle Kasten mit seinen Beschlägen und zwei Schlägel an ihren eigenen Knochen."),
        ("The same plates and bars as the drawing with the thickenings stated there; the legs stay four separate boxy lofts, so that the X stays open.", "Dieselben Platten und Stäbe wie die Zeichnung mit den dort genannten Verstärkungen; die Beine bleiben vier getrennte kantige Lofts, damit das X offen bleibt."),
        ("The box is still hollow: back, four walls and a soundboard with two open eight-sided holes of 100 mm over a cavity of 30 mm; strings and hammers are slender.", "Der Kasten ist noch hohl: Boden, vier Wände und eine Decke mit zwei offenen achteckigen Löchern von 100 mm über einem Hohlraum von 30 mm; Saiten und Schlägel sind schlank."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for side, s in (("r", 1), ("l", -1)):
        leg(f, "leg-a-" + side, "frame-a", s * .260, (.872, -.1735), (0, .2705), [(0, .040, .0375), (.31, .040, .042), (.90, .040, .0375)], (0, .272, .040, .050), BB, BEECH)
        leg(f, "leg-b-" + side, "frame-b", s * .180, (.950, .1185), (0, -.3295), [(0, .040, .0375), (.37, .040, .042), (.91, .040, .0375)], (0, -.315, .040, .0375), BB, BEECH)
    bar(f, "rest-a", "frame-a", [(-.300, .838, -.153, .038), (.300, .838, -.153, .038)], OR, BEECH)
    bar(f, "rest-b", "frame-b", [(-.220, .912, .121, .038), (.220, .912, .121, .038)], OR, BEECH)
    plate(f, "strap-a", "strap-a", [(-.150, 0), (.150, 0), (.150, .150), (-.150, .150)], -.035, .018, MU, WEB)
    plate(f, "strap-b", "strap-b", [(-.150, -.160), (.150, -.160), (.150, 0), (-.150, 0)], -.020, .018, MU, WEB)
    d = "dulcimer"
    plate(f, "dulcimer-plate", d, [(0, -.225), (1.05, -.225), (.77, .225), (.28, .225)], 0, .085, OR, MAPLE)
    plate(f, "soundboard", d, [(.167, -.150), (.883, -.150), (.697, .150), (.353, .150)], .030, .100, MU, TOP)
    plate(f, "treble-bridge", d, [(.385, -.140), (.475, -.140), (.525, .130), (.435, .130)], .050, .120, BB, BRIDGE)
    plate(f, "bass-bridge", d, [(.740, -.140), (.830, -.140), (.700, .130), (.610, .130)], .050, .120, BB, BRIDGE)
    bar(f, "hammer-l", "hammer-l", [(-.150, .040, .080, .024), (-.150, .040, .280, .024)], CR, HAMMER, frame="hammer-l", top=.17)
    bar(f, "hammer-r", "hammer-r", [(.095, .040, .080, .024), (.095, .040, .280, .024)], CR, HAMMER, frame="hammer-r", top=.17)
    drawn = decisions(
        ("At 2.1 mm a burnt-orange trapezoid plate tilted on four stout brown-black legs: a mustard soundboard, two dark oblique bridges and two cream hammer sticks.", "Bei 2,1 mm eine gebranntorange Trapezplatte, geneigt auf vier kräftigen braunschwarzen Beinen: eine senfgelbe Decke, zwei dunkle schräge Stege und zwei cremefarbene Schlägelstäbe."),
        ("Envelope 1.05 x 0.645 x 1.07 m. Widened inside the widening the realistic 1:500 states: legs from 22 x 40 to 80 x 80 to 100 mm side by side, rest bars from 32 to 76 mm, the box one plate of 85 mm, the soundboard a field 100 mm inside the edge, bridges 90 mm wide; the hammers are 48 mm sticks moved 150 mm left and 95 mm right of their wrists so that each stands alone.", "Hüllmass 1,05 x 0,645 x 1,07 m. Verbreitert innerhalb der Verbreiterung, die das realistische 1:500 nennt: Beine von 22 x 40 auf 80 x 80 bis 100 mm nebeneinander, Auflagestäbe von 32 auf 76 mm, der Kasten eine Platte von 85 mm, die Decke ein Feld 100 mm innerhalb des Rands, Stege 90 mm breit; die Schlägel sind 48 mm starke Stäbe, 150 mm links und 95 mm rechts ihrer Handgelenke versetzt, damit jeder für sich steht."),
        ("The two strap halves of each rest bar are one mustard band of 300 mm under the plate; box, back and frame are one plate; no trace of use is drawn.", "Die zwei Gurthälften jedes Auflagestabs sind ein senfgelbes Band von 300 mm unter der Platte; Kasten, Boden und Rahmen sind eine Platte; keine Gebrauchsspur ist gezeichnet."),
        ("Strings, sound holes, pins, rack, handle, stretchers, the knocked-off corner and every trace of use.", "Saiten, Schalllöcher, Wirbel, Halter, Griff, Streben, die abgestossene Ecke und jede Gebrauchsspur."))
    modelled = decisions(
        ("14 unlit solids: four legs, two rest bars, two strap bands, the plate with soundboard and bridges, two hammers on their own bones.", "14 unbeleuchtete Volumen: vier Beine, zwei Auflagestäbe, zwei Gurtbänder, die Platte mit Decke und Stegen, zwei Schlägel an ihren eigenen Knochen."),
        ("The same widened plates, lofts and bars as the drawing, every one at least 48 mm thick.", "Dieselben verbreiterten Platten, Lofts und Stäbe wie die Zeichnung, jedes mindestens 48 mm stark."),
        ("The box is a closed plate at this scale; the soundboard stands 15 mm proud of it, the bridges 20 mm above the soundboard.", "Der Kasten ist in diesem Massstab eine geschlossene Platte; die Decke steht 15 mm darüber, die Stege 20 mm über der Decke."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
