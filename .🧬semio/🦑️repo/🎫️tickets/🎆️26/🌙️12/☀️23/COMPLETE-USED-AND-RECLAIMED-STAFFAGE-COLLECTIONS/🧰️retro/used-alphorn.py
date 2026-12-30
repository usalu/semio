"""📯️ Retro: used three-part alphorn taken apart on two notched bearers, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-alphorn.md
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

SLUG, FOLDER = "used-alphorn", "🪑️objects/used-alphorn"
H, M, B, C, F, P, BA, BB_ = "hand", "middle", "bell", "bell-cup", "foot", "mouthpiece", "bearer-a", "bearer-b"
SPRUCE, RATTAN, BRASS, MAPLE, TAPE, PAINT, SOFT = "spruce-oiled", "rattan-binding", "brass-tarnished", "maple-turned", "linen-tape", "paint-worn", "softwood-raw"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used alphorn: a burnt-orange hand tube, a teal middle tube and a burnt-orange bell tube with mustard brass joints, a mustard bare grip and orange tape, a mustard bell with a teal paint band and a teal inside, a dark wedge foot and two mustard sawtooth bearers.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Alphorns gezeichnet: ein gebranntoranges Handrohr, ein petrolfarbenes Mittelrohr und ein gebranntoranges Becherrohr mit senfgelben Messingverbindungen, ein senfgelber blanker Griff und oranges Band, ein senfgelber Becher mit petrolfarbenem Farbband und petrolfarbenem Inneren, ein dunkler Keilfuss und zwei senfgelbe Lagerhölzer mit Sägezahn."}


def batten(f, id, bone, profile, u0, u1, swatch, z, role="body"):
    """🪚️ A bearer: its cross outline (up, lateral) in the bone frame, pushed along the horn from u0 to u1."""
    f.shape(kit.VIEWS, {**f.base(id, bone, swatch, z, role), "kind": "poly", "points": pts(profile, kit.r4), "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": u0, "z1": u1}})
    f.solid(id, "extrude", bone, swatch, SOFT, role, {"profile": pts(profile), "plane": "yz", "from": u0, "to": u1})


def bend(f, id, stations, swatch, material, z):
    """🌙️ A piece of the bend of the bell tube through stations (degrees along the bend, tube radius)."""
    f.path(id, B, [(.186 + .3 * math.sin(math.radians(a)), .1, .08 - .3 * (1 - math.cos(math.radians(a))), r) for a, r in stations], swatch, material, z)


def ahead_last(f):
    """🔭️ Paint order of the front view: what stands further along its tube hides what lies behind it."""
    for shape in f.views["front"]:
        if shape["bone"] in (H, M, B) and shape["kind"] == "poly" and shape["solid"]["kind"] == "revolved":
            shape["z"] = kit.r5({H: 1, M: 2, B: 3}[shape["bone"]] + .1 * max(u for u, _ in shape["points"]))


def daisy(f, id, u, r, deg, radii, z):
    """🌼️ A cream paint dot on the bell at u along it, on radius r, deg degrees round from the top; radii along, out of and round the bell. Dots of the far side stay under the band: seen from the side as the joined horn stands, from ahead and above as it lies apart."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    ahead, out = (.5, 0, -.866025), (.866025 * s, c, .5 * s)
    round_ = kit.cross(ahead, out)
    centre = [.445808 + u * ahead[0] + r * out[0], .1 + r * out[1], -.07 + u * ahead[2] + r * out[2]]
    f.orb(id, C, centre, radii, CR, PAINT, tuple(z if near else 4.1 for near in (c < .2, s > -.2, c > -.2)), rotation=[[ahead[i], out[i], round_[i]] for i in range(3)])


def cup(f, neck, band, flare, outer, inner, skin, funnel, mouth):
    """🔔️ The hollow bell: a mustard shell, a teal skin behind the lip and a dark funnel in the throat; drawn as neck, paint band and flare stacked towards the rim, with mouth and throat as discs on it."""
    for id, profile, ink, z in [("bell-neck", neck, MU, 4.12), ("bell-paint", band, TE, 4.15), ("bell-flare", flare, MU, 4.3)]:
        f.turned(id, C, [(profile[0][0], 0)] + profile + [(profile[-1][0], 0)], ink, PAINT if ink == TE else SPRUCE, z, d3=False)
    f.turned("bell", C, outer + inner, MU, SPRUCE, 0, views=())
    f.turned("bell-inside", C, [(.2502, 0), (.2502, mouth[0]), (.2508, mouth[0]), (.2508, 0)], TE, SPRUCE, 4.5, d3=False)
    f.turned("bell-inside", C, skin, TE, SPRUCE, 0, views=())
    f.turned("bell-throat", C, [(.2508, 0), (.2508, mouth[1]), (.2514, mouth[1]), (.2514, 0)], BB, SPRUCE, 4.6, d3=False)
    f.turned("bell-throat", C, funnel, BB, SPRUCE, 0, views=())


def socket(f, id, bone, outer, inner, depth, z):
    """🥁️ A brass socket open to the narrow end with a dark bottom behind the tenon it takes."""
    f.turned(id, bone, [(outer[0][0], 0)] + outer + [(outer[-1][0], 0)], MU, BRASS, z, d3=False)
    f.turned(id, bone, outer + [(outer[-1][0], inner), (outer[0][0], inner)], MU, BRASS, 0, views=())
    f.turned(id + "-bore", bone, [(depth, 0), (depth, inner), (depth + .01, inner), (depth + .01, 0)], BB, SPRUCE, 0, views=())


def tenon(f, id, bone, profile, bore, end, z, ink=OR):
    """🔩️ A brass tenon with a dark bore, open to the bell end; the bore is drawn from ahead only."""
    f.turned(id, bone, [(profile[0][0], 0)] + profile + [(end, 0)], ink, BRASS, z, d3=False)
    f.turned(id, bone, [(profile[0][0], 0)] + profile + [(end, bore), (end - .012, bore), (end - .012, 0)], ink, BRASS, 0, views=())
    f.turned(id + "-bore", bone, [(end + .0002, 0), (end + .0002, bore), (end + .0008, bore), (end + .0008, 0)], BB, SPRUCE, z + .05, views=("front",), d3=False)
    f.turned(id + "-bore", bone, [(end - .012, 0), (end - .012, bore), (end - .006, bore), (end - .006, 0)], BB, SPRUCE, 0, views=())


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    batten(f, "bearer-a", BA, [(0, -.01), (0, .39), (.074, .39), (.09, .374), (.09, .358), (.072, .34), (.09, .322), (.09, .299), (.061, .27), (.09, .241), (.09, .122), (.048, .08), (.09, .038), (.09, .006), (.074, -.01)], -.025, .025, MU, (5.0, .1, .1))
    batten(f, "bearer-b", BB_, [(0, -.004), (0, .39), (.074, .39), (.09, .374), (.09, .361), (.069, .34), (.09, .319), (.09, .304), (.056, .27), (.09, .236), (.09, .134), (.036, .08), (.09, .026), (.09, .006), (.08, -.004)], -.025, .025, MU, (5.0, .2, .2))
    batten(f, "bearer-b-saw-cut", BB_, [(0, -.01), (0, -.004), (.08, -.004), (.074, -.01)], -.025, .025, CR, (5.1, .19, .19), role="detail")
    for view in ("front", "plan"):
        f.views[view][-1]["role"] = "body"
    f.slab("bearer-a-split", BA, [(-.374, 0), (-.362, 0), (-.356, .03), (-.361, .064), (-.369, .034)], -.0105, -.004, BB, SOFT, (5.1, .11, .09))

    f.turned("mouthpiece", P, [(-.038, 0), (-.055, .0105), (-.055, .016), (-.041, .016), (-.024, .0095), (-.008, .0095), (0, .012), (0, 0)], TE, MAPLE, 1.0)
    f.turned("hand-ferrule-mouth", H, [(0, 0), (0, .0165), (.034, .0168), (.036, .0195), (.046, .0195), (.046, 0)], MU, BRASS, 1.2)
    f.turned("hand-binding-a", H, [(.046, 0), (.046, .0168), (.23, .0184), (.415, .0202), (.42, .0188), (.42, 0)], OR, RATTAN, 1.1)
    f.turned("hand-grip", H, [(.42, 0), (.42, .0162), (.47, .0155), (.52, .017), (.52, 0)], MU, SPRUCE, 1.09)
    f.turned("hand-binding-b", H, [(.52, 0), (.52, .0195), (.526, .0211), (.8, .023), (1.118, .025), (1.118, 0)], OR, RATTAN, 1.11)
    for i, (u, r) in enumerate([(.14, .0192), (.33, .021), (.66, .0238), (.93, .0256)]):
        f.turned(f"hand-whipping-{i + 1}", H, [(u, 0), (u, r), (u + .016, r + .0002), (u + .016, 0)], BB, RATTAN, 1.15)
    f.path("grip-fray-1", H, [(-.314, .117, .334, .0052), (-.294, .125, .331, .005), (-.268, .134, .322, .005)], OR, RATTAN, (1.16, 1.04, 1.16), n=4)
    f.path("grip-fray-2", H, [(-.314, .084, .328, .0052), (-.291, .073, .322, .005), (-.264, .074, .315, .005)], OR, RATTAN, (1.17, 1.04, 1.17), n=4)
    f.path("grip-fray-3", H, [(-.186, .114, .355, .0052), (-.213, .123, .361, .005), (-.236, .118, .37, .005)], OR, RATTAN, (1.18, 1.04, 1.18), n=4)
    f.turned("hand-ferrule-end", H, [(1.118, 0), (1.118, .0275), (1.13, .0275), (1.134, .0245), (1.18, .0245), (1.18, 0)], MU, BRASS, 1.2001)
    tenon(f, "hand-tenon", H, [(1.18, .0148), (1.23, .0148)], .0098, 1.23, 1.05)

    socket(f, "middle-socket", M, [(0, .0245), (.004, .0275), (.014, .0275), (.018, .0255), (.056, .0255)], .0158, .056, 2.2)
    f.turned("middle-binding-a", M, [(.056, 0), (.056, .0248), (.3, .0268), (.598, .0298), (.598, 0)], TE, RATTAN, 2.1)
    f.turned("middle-tape", M, [(.594, 0), (.594, .0318), (.612, .0335), (.655, .034), (.676, .0322), (.676, 0)], OR, TAPE, 2.15)
    f.slab("middle-tape-tongue", M, [(-.142, .104), (-.098, .108), (-.092, .067), (-.108, .076), (-.128, .064)], .2335, .2395, OR, TAPE, (2.16, 2.09, 2.09))
    f.turned("middle-binding-b", M, [(.672, 0), (.672, .0306), (.9, .0328), (1.138, .035), (1.138, 0)], TE, RATTAN, 2.11)
    for i, (u, r) in enumerate([(.17, .0275), (.31, .0286), (.45, .03), (.8, .0335), (.97, .035)]):
        f.turned(f"middle-whipping-{i + 1}", M, [(u, 0), (u, r), (u + .016, r + .0002), (u + .016, 0)], BB, RATTAN, 2.13)
    f.turned("middle-ferrule-end", M, [(1.138, 0), (1.138, .0375), (1.15, .0375), (1.154, .0345), (1.2, .0345), (1.2, 0)], MU, BRASS, 2.2001)
    tenon(f, "middle-tenon", M, [(1.2, .0245), (1.25, .0245)], .0175, 1.25, 2.05)

    f.board("foot", F, [(.014, .04), (.086, .04), (.1, .0842), (.012, .1271), (0, .118)], -.019, .019, BB, MAPLE, 2.9)
    f.board("foot-heel-wear", F, [(0, .118), (.012, .1271), (.046, .1105), (.036, .1), (.004, .1)], -.0205, .0205, CR, MAPLE, 2.91, role="detail")
    socket(f, "bell-socket", B, [(0, .035), (.004, .0385), (.016, .0385), (.02, .0362), (.068, .0362)], .0255, .056, 3.2)
    f.turned("bell-binding", B, [(.068, 0), (.068, .0355), (.3, .0412), (.5, .0462), (.64, .0488), (.64, 0)], OR, RATTAN, 3.1)
    for i, (u, r) in enumerate([(.16, .0392), (.3, .0428), (.44, .0463)]):
        f.turned(f"bell-whipping-{i + 1}", B, [(u, 0), (u, r), (u + .018, r + .0004), (u + .018, 0)], BB, RATTAN, 3.15)
    bend(f, "bend-binding-1", [(0, .0488), (6, .0491), (12, .0494)], OR, RATTAN, 3.12)
    bend(f, "bend-binding-2", [(12, .0494), (20, .0497), (29, .05), (38, .0502)], OR, RATTAN, 3.14)
    bend(f, "bend-binding-3", [(38, .0502), (46, .0504), (53, .0505), (60, .0505)], OR, RATTAN, 3.16)
    for i, (a, r) in enumerate([(12, .0508), (38, .0518)]):
        bend(f, f"bend-whipping-{i + 1}", [(a - 1.9, r), (a, r), (a + 1.9, r)], BB, RATTAN, 3.13 + .02 * i)

    f.turned("bell-ring", C, [(-.01, 0), (-.01, .0505), (-.005, .0565), (.011, .0565), (.016, .0505), (.016, 0)], TE, MAPLE, 4.05, d3=False)
    f.turned("bell-ring", C, [(-.01, .044), (-.01, .0505), (-.005, .0565), (.011, .0565), (.016, .0505), (.016, .044)], TE, MAPLE, 0, views=())
    cup(f, [(.016, .0478), (.06, .0472), (.09, .0486)], [(.088, .0502), (.105, .0512), (.145, .0572), (.166, .0624)], [(.164, .0604), (.18, .0648), (.21, .0775), (.234, .0925), (.244, .1), (.25, .1)],
        [(.004, .0478), (.06, .0472), (.105, .0495), (.145, .0555), (.18, .0648), (.21, .0775), (.234, .0925), (.244, .1), (.25, .1)], [(.25, .0885), (.234, .0798), (.21, .068), (.18, .0563), (.145, .0475), (.105, .0418), (.06, .0395), (.004, .0395)],
        [(.249, .0878), (.234, .0798), (.21, .068), (.186, .0585), (.186, .0535), (.21, .0632), (.234, .075), (.249, .084)],
        [(.186, .0585), (.18, .0563), (.145, .0475), (.105, .0418), (.06, .0395), (.052, 0), (.058, 0), (.066, .0345), (.105, .0368), (.145, .0425), (.18, .0513), (.186, .0535)], (.0885, .053))
    f.turned("bell-paint", C, [(.088, .0475), (.088, .0502), (.105, .0512), (.145, .0572), (.166, .0624), (.166, .0595), (.145, .0535), (.105, .0475)], TE, PAINT, 0, views=())
    for i, (deg, a, b) in enumerate([(-8, .0135, .0135), (37, .0125, .0145), (82, .0095, .012), (172, .0125, .0135), (217, .0105, .0105), (307, .0135, .0135)]):
        daisy(f, f"paint-dot-{i + 1}", .127, .0535, deg, (a, .005, b), 4.17 + .001 * i)
    ahead_last(f)
    drawn = decisions(
        ("Three lathe-turned cones as a colour bar of 29 mm on paper: burnt orange, teal and burnt orange with mustard joints and dark whippings, laid on two mustard sawtooth bearers; the bell tube hooks out and opens in a mustard flare with a teal inside, a dark throat and a teal band of cream paint dots. Put together it is one very long striped stroke with a hook.", "Drei gedrechselte Kegel als Farbbalken von 29 mm auf dem Papier: gebranntorange, petrol und gebranntorange mit senfgelben Verbindungen und dunklen Wickelringen, auf zwei senfgelben Lagerhölzern mit Sägezahn; das Becherrohr hakt aus und öffnet sich in einem senfgelben Trichter mit petrolfarbenem Inneren, dunklem Schlund und einem petrolfarbenen Band mit cremefarbenen Farbtupfen. Zusammengesteckt ist es ein sehr langer gestreifter Strich mit Haken."),
        ("Envelope kept at 1.43 x 0.73 x 0.20 m. The taper is stressed: hand tube 34 to 50 mm, middle tube 50 to 70 mm, bell tube 71 to 101 mm to the end of the bend; the bell narrows behind the band and flares late to 200 mm with a 12 mm lip; ferrules carry a bead, the ring is 113 mm wide; pen 0.13 mm.", "Hüllmass 1,43 x 0,73 x 0,20 m gehalten. Die Verjüngung ist betont: Handrohr 34 bis 50 mm, Mittelrohr 50 bis 70 mm, Becherrohr 71 bis 101 mm bis zum Ende des Bogens; der Becher ist hinter dem Band eingezogen und lädt spät auf 200 mm aus, mit einer Lippe von 12 mm; die Zwingen tragen einen Wulst, der Ring ist 113 mm breit; Stift 0,13 mm."),
        ("The rattan turns became fourteen dark whipping rings of 16 to 18 mm on flat sleeves; the frayed edges of the bare grip are three loose canes; the rubbed flower band keeps six of eight dots of unequal size; the loose tape hangs as a swallow-tailed tongue; the worn heel of the foot, the fresh saw cut and the split of the bearers are one patch each.", "Die Peddigrohrwindungen wurden zu vierzehn dunklen Wickelringen von 16 bis 18 mm auf glatten Hülsen; die ausgefransten Ränder des blanken Griffs sind drei lose Rohrenden; das abgeriebene Blumenband behält sechs von acht ungleich grossen Tupfen; das lose Band hängt als Zunge mit Schwalbenschwanz; die abgelaufene Ferse des Fusses, der frische Sägeschnitt und der Riss der Lagerhölzer sind je ein Fleck."),
        ("Glue seam, single cane turns, pencil marks, grain and growth rings, the bore of the mouthpiece as a drawn mark.", "Leimfuge, einzelne Windungen, Bleistiftmarken, Maserung und Jahrringe, die Bohrung des Mundstücks als gezeichnetes Zeichen."))
    modelled = decisions(
        ("The same cones, rings and flare in the round, unlit spot colours without outline; the horn comes apart at the two joints and every tube keeps its own bone.", "Dieselben Kegel, Ringe und der Trichter als Körper, unbeleuchtete Schmuckfarben ohne Kontur; das Horn lässt sich an den zwei Verbindungen trennen, jedes Rohr behält seinen eigenen Knochen."),
        ("Tubes, ferrules, mouthpiece and bell are lathe work about their bones, the bend three round lofts between its whippings, bearers and foot are extruded plates, paint dots ellipsoids.", "Rohre, Zwingen, Mundstück und Becher sind Drehteile um ihre Knochen, der Bogen sind drei runde Lofts zwischen seinen Wickelringen, Lagerhölzer und Fuss sind extrudierte Platten, die Farbtupfen Ellipsoide."),
        ("The bell is a shell with a teal skin and a dark funnel closed 0.2 m behind the rim; both sockets are open rings deep enough for the tenons, with a dark bottom; the tenons end in a dark bore 6 mm deep; the bound tubes between them are solid.", "Der Becher ist eine Schale mit petrolfarbener Haut und dunklem, 0,2 m hinter dem Rand geschlossenem Trichter; beide Buchsen sind offene Ringe, tief genug für die Zapfen, mit dunklem Boden; die Zapfen enden in einer 6 mm tiefen dunklen Bohrung; die umwickelten Rohre dazwischen sind massiv."),
        ("Through bores of the tubes, seam, single turns and pencil marks have no solid.", "Durchgehende Bohrungen der Rohre, Leimfuge, einzelne Windungen und Bleistiftmarken haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    batten(f, "bearer-a", BA, [(0, -.01), (0, .39), (.09, .39), (.09, .362), (.068, .34), (.09, .318), (.09, .302), (.058, .27), (.09, .238), (.09, .126), (.044, .08), (.09, .034), (.09, -.01)], -.025, .025, MU, (5.0, .1, .1))
    batten(f, "bearer-b", BB_, [(0, -.01), (0, .39), (.09, .39), (.09, .365), (.065, .34), (.09, .315), (.09, .307), (.053, .27), (.09, .233), (.09, .138), (.032, .08), (.09, .022), (.09, -.01)], -.025, .025, MU, (5.0, .2, .2))
    f.turned("mouthpiece", P, [(-.055, 0), (-.055, .016), (-.036, .0165), (-.014, .012), (0, .012), (0, 0)], TE, MAPLE, 1.0)
    f.turned("hand-binding-a", H, [(0, 0), (0, .018), (.415, .021), (.415, 0)], OR, RATTAN, 1.1)
    f.turned("hand-grip", H, [(.415, 0), (.415, .0165), (.535, .0175), (.535, 0)], MU, SPRUCE, 1.09)
    f.turned("hand-binding-b", H, [(.535, 0), (.535, .0218), (1.115, .026), (1.115, 0)], OR, RATTAN, 1.11)
    for i, (u, r) in enumerate([(.2, .0215), (.8, .0258)]):
        f.turned(f"hand-whipping-{i + 1}", H, [(u, 0), (u, r), (u + .03, r + .0003), (u + .03, 0)], BB, RATTAN, 1.15)
    tenon(f, "hand-joint", H, [(1.115, .0282), (1.18, .0282), (1.18, .0155), (1.23, .0155)], .0095, 1.23, 1.2, MU)
    socket(f, "middle-socket", M, [(0, .0282), (.06, .0282)], .0165, .056, 2.2)
    f.turned("middle-binding-a", M, [(.06, 0), (.06, .0255), (.59, .0302), (.59, 0)], TE, RATTAN, 2.1)
    f.turned("middle-tape", M, [(.59, 0), (.59, .034), (.68, .035), (.68, 0)], OR, TAPE, 2.15)
    f.turned("middle-binding-b", M, [(.68, 0), (.68, .0312), (1.135, .0355), (1.135, 0)], TE, RATTAN, 2.11)
    for i, (u, r) in enumerate([(.24, .0288), (.42, .0306), (.88, .035)]):
        f.turned(f"middle-whipping-{i + 1}", M, [(u, 0), (u, r), (u + .03, r + .0003), (u + .03, 0)], BB, RATTAN, 2.13)
    tenon(f, "middle-joint", M, [(1.135, .0382), (1.2, .0382), (1.2, .025), (1.25, .025)], .0165, 1.25, 2.2, MU)
    f.board("foot", F, [(.01, .04), (.09, .04), (.1, .0842), (.012, .1271), (0, .118)], -.02, .02, BB, MAPLE, 2.9)
    socket(f, "bell-socket", B, [(0, .0388), (.07, .0388)], .026, .056, 3.2)
    f.turned("bell-binding", B, [(.07, 0), (.07, .0362), (.36, .0432), (.64, .0492), (.64, 0)], OR, RATTAN, 3.1)
    for i, (u, r) in enumerate([(.22, .0418), (.42, .0464)]):
        f.turned(f"bell-whipping-{i + 1}", B, [(u, 0), (u, r), (u + .032, r + .0007), (u + .032, 0)], BB, RATTAN, 3.15)
    bend(f, "bend-binding-1", [(0, .0492), (12, .0496), (25, .05)], OR, RATTAN, 3.12)
    bend(f, "bend-whipping", [(22, .0525), (25, .0525), (28, .0525)], BB, RATTAN, 3.13)
    bend(f, "bend-binding-2", [(25, .05), (37, .0503), (49, .0505), (60, .0506)], OR, RATTAN, 3.14)
    f.turned("bell-ring", C, [(-.012, 0), (-.012, .0575), (.02, .0575), (.02, 0)], TE, MAPLE, 4.05, d3=False)
    f.turned("bell-ring", C, [(-.012, .044), (-.012, .0575), (.02, .0575), (.02, .044)], TE, MAPLE, 0, views=())
    cup(f, [(.018, .049), (.087, .0498)], [(.085, .053), (.16, .0635), (.168, .0665)], [(.166, .0625), (.205, .077), (.24, .1), (.25, .1)],
        [(.004, .049), (.1, .05), (.16, .06), (.205, .077), (.24, .1), (.25, .1)], [(.25, .086), (.205, .0655), (.16, .05), (.1, .041), (.004, .04)],
        [(.249, .0855), (.205, .0655), (.178, .0562), (.178, .05), (.205, .0592), (.249, .0785)],
        [(.178, .0562), (.16, .05), (.1, .041), (.06, .0405), (.05, 0), (.058, 0), (.07, .0345), (.1, .035), (.16, .044), (.178, .05)], (.086, .05))
    f.turned("bell-paint", C, [(.085, .048), (.085, .053), (.16, .0635), (.168, .0665), (.168, .0605), (.16, .0575), (.1, .049)], TE, PAINT, 0, views=())
    for i, (deg, a) in enumerate([(12, .019), (84, .016), (190, .018), (300, .019)]):
        daisy(f, f"paint-dot-{i + 1}", .126, .056, deg, (a, .0065, a), 4.17 + .001 * i)
    ahead_last(f)
    drawn = decisions(
        ("The poster cut of 14 mm: an orange, a teal and an orange cone with mustard joints on two mustard sawtooth bearers, the bell hooking out with a teal ring, a teal band with four cream dots and an open teal and dark mouth.", "Der Plakatschnitt von 14 mm: ein oranger, ein petrolfarbener und ein oranger Kegel mit senfgelben Verbindungen auf zwei senfgelben Lagerhölzern mit Sägezahn, der Becher hakt aus mit petrolfarbenem Ring, petrolfarbenem Band mit vier cremefarbenen Tupfen und offener Mündung in Petrol und Dunkel."),
        ("Envelope kept. Hand tube 36 to 52 mm, joints 56 and 76 mm, whippings widened to 30 mm, ring to 32 x 115 mm, dots to 32 to 38 mm, lip of the bell 14 mm; notches cut 4 mm deeper; pen 0.1 mm.", "Hüllmass gehalten. Handrohr 36 bis 52 mm, Verbindungen 56 und 76 mm, Wickelringe auf 30 mm verbreitert, Ring auf 32 x 115 mm, Tupfen auf 32 bis 38 mm, Lippe des Bechers 14 mm; Kerben 4 mm tiefer geschnitten; Stift 0,1 mm."),
        ("Ferrule and tenon are one stepped mustard figure per joint, the mouth ferrule went into the hand tube; fourteen whippings counted down to eight, six dots to four; the bare grip stays as a plain mustard band, the tape as an orange one.", "Zwinge und Zapfen sind je Verbindung eine abgesetzte senfgelbe Figur, die Mundzwinge ging im Handrohr auf; vierzehn Wickelringe auf acht verringert, sechs Tupfen auf vier; der blanke Griff bleibt als schlichtes senfgelbes Band, das Leinenband als oranges."),
        ("Loose canes, tape tongue, worn heel, saw cut and split of the bearers, beads of the ferrules.", "Lose Rohrenden, Bandzunge, abgelaufene Ferse, Sägeschnitt und Riss der Lagerhölzer, Wülste der Zwingen."))
    modelled = decisions(
        ("The cones, joints and flare of the drawing in the round, each tube on its own bone.", "Die Kegel, Verbindungen und der Trichter der Zeichnung als Körper, jedes Rohr auf seinem eigenen Knochen."),
        ("Lathe work with two to six stations, the bend two lofts, bearers and foot extruded plates.", "Drehteile mit zwei bis sechs Stationen, der Bogen zwei Lofts, Lagerhölzer und Fuss extrudierte Platten."),
        ("The bell is a hollow shell with a teal skin and a dark funnel, the sockets are open rings with a dark bottom, the tenons carry a dark bore; the bound tubes are solid.", "Der Becher ist eine hohle Schale mit petrolfarbener Haut und dunklem Trichter, die Buchsen sind offene Ringe mit dunklem Boden, die Zapfen tragen eine dunkle Bohrung; die umwickelten Rohre sind massiv."),
        ("Loose canes, tongue, heel, saw cut, split and through bores have no solid.", "Lose Rohrenden, Zunge, Ferse, Sägeschnitt, Riss und durchgehende Bohrungen haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    batten(f, "bearer-a", BA, [(0, -.01), (0, .39), (.09, .39), (.055, .335), (.09, .305), (.05, .265), (.09, .222), (.09, .135), (.035, .08), (.09, .025), (.09, -.01)], -.03, .03, MU, (5.0, .1, .1))
    batten(f, "bearer-b", BB_, [(0, -.01), (0, .39), (.09, .39), (.055, .335), (.09, .305), (.045, .265), (.09, .218), (.09, .142), (.025, .08), (.09, .018), (.09, -.01)], -.03, .03, MU, (5.0, .2, .2))
    f.turned("hand-tube", H, [(-.055, 0), (-.055, .016), (.2, .0235), (1.11, .026), (1.11, 0)], OR, RATTAN, 1.1)
    f.turned("hand-grip", H, [(.4, 0), (.4, .0232), (.54, .024), (.54, 0)], MU, SPRUCE, 1.15)
    f.turned("hand-joint", H, [(1.11, 0), (1.11, .0295), (1.18, .0295), (1.18, .018), (1.23, .018), (1.23, 0)], MU, BRASS, 1.2)
    f.turned("middle-socket", M, [(0, 0), (0, .0295), (.075, .0295), (.075, 0)], MU, BRASS, 2.2, d3=False)
    f.turned("middle-socket", M, [(0, .0185), (0, .0295), (.075, .0295), (.075, .0185)], MU, BRASS, 0, views=())
    f.turned("middle-tube", M, [(.06, 0), (.06, .0265), (1.13, .036), (1.13, 0)], TE, RATTAN, 2.1)
    f.turned("middle-tape", M, [(.57, 0), (.57, .0345), (.69, .0355), (.69, 0)], OR, TAPE, 2.15)
    f.turned("middle-joint", M, [(1.13, 0), (1.13, .0395), (1.2, .0395), (1.2, .0255), (1.25, .0255), (1.25, 0)], MU, BRASS, 2.2001)
    f.board("foot", F, [(.005, .035), (.095, .035), (.1, .0842), (.012, .1271), (0, .118)], -.022, .022, BB, MAPLE, 2.9)
    f.turned("bell-socket", B, [(0, 0), (0, .0398), (.085, .0398), (.085, 0)], MU, BRASS, 3.2, d3=False)
    f.turned("bell-socket", B, [(0, .026), (0, .0398), (.085, .0398), (.085, .026)], MU, BRASS, 0, views=())
    f.turned("bell-tube", B, [(.06, 0), (.06, .036), (.64, .0495), (.64, 0)], OR, RATTAN, 3.1)
    bend(f, "bell-bend", [(0, .0495), (15, .05), (30, .0503), (45, .0506), (60, .0508)], OR, RATTAN, 3.11)
    cup(f, [(-.004, .054), (.072, .0533)], [(.07, .057), (.1, .057), (.155, .0665)], [(.153, .0628), (.17, .066), (.235, .1), (.25, .1)],
        [(-.004, .054), (.1, .053), (.17, .066), (.235, .1), (.25, .1)], [(.25, .082), (.17, .052), (.1, .042), (-.004, .042)],
        [(.249, .0815), (.19, .0595), (.19, .0515), (.249, .0725)],
        [(.19, .0595), (.17, .052), (.1, .042), (.06, .042), (.05, 0), (.062, 0), (.075, .034), (.1, .034), (.17, .044), (.19, .0515)], (.082, .049))
    f.turned("bell-paint", C, [(.07, .05), (.07, .057), (.1, .057), (.155, .0665), (.155, .0585), (.1, .0495)], TE, PAINT, 0, views=())
    ahead_last(f)
    drawn = decisions(
        ("The stencil of 7 mm: three cones in orange, teal and orange with mustard joints, a mustard band on the first and an orange one on the second, two mustard sawteeth under them, the bell hooking out with one teal band and a teal and dark mouth.", "Die Schablone von 7 mm: drei Kegel in Orange, Petrol und Orange mit senfgelben Verbindungen, einem senfgelben Band auf dem ersten und einem orangen auf dem zweiten, darunter zwei senfgelbe Sägezähne, der Becher hakt aus mit einem petrolfarbenen Band und einer Mündung in Petrol und Dunkel."),
        ("Envelope kept. Hand tube 32 mm at the mouth, where it lies on the ground, and 47 mm from the grip on, tenons 36 and 51 mm, joints 59 and 79 mm, foot 44 mm, bearers widened from 50 to 60 mm, bare grip lengthened to 140 mm and tape to 120 mm, lip of the bell 18 mm; pen 0.1 mm.", "Hüllmass gehalten. Handrohr 32 mm am Mundende, wo es am Boden liegt, und 47 mm ab dem Griff, Zapfen 36 und 51 mm, Verbindungen 59 und 79 mm, Fuss 44 mm, Lagerhölzer von 50 auf 60 mm verbreitert, blanker Griff auf 140 mm und Band auf 120 mm verlängert, Lippe des Bechers 18 mm; Stift 0,1 mm."),
        ("Mouthpiece and hand tube are one cone, grip and tape coloured sleeves on whole tubes, the ring went into the swollen neck of the bell, the two small notches run into one zigzag.", "Mundstück und Handrohr sind ein Kegel, Griff und Band farbige Hülsen auf ganzen Rohren, der Ring ging im verdickten Hals des Bechers auf, die zwei kleinen Kerben laufen in einem Zickzack zusammen."),
        ("Whippings, paint dots, ring and the bores of the joints.", "Wickelringe, Farbtupfen, Ring und die Bohrungen der Verbindungen."))
    modelled = decisions(
        ("Three cones, their joints and the open bell in the round on two sawtooth blocks.", "Drei Kegel, ihre Verbindungen und der offene Becher als Körper auf zwei Klötzen mit Sägezahn."),
        ("Lathe work with two to six stations, the bend a loft of five stations, bearers 60 mm thick.", "Drehteile mit zwei bis sechs Stationen, der Bogen ein Loft mit fünf Stationen, Lagerhölzer 60 mm dick."),
        ("The bell stays a hollow shell with a teal skin and a dark funnel, the sockets are open rings 60 mm deep closed by the tube behind them, the tenons are solid.", "Der Becher bleibt eine hohle Schale mit petrolfarbener Haut und dunklem Trichter, die Buchsen sind offene, 60 mm tiefe Ringe, vom Rohr dahinter geschlossen, die Zapfen sind massiv."),
        ("Whippings, dots, ring and bores have no solid.", "Wickelringe, Tupfen, Ring und Bohrungen haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    batten(f, "bearer-a", BA, [(0, -.01), (0, .39), (.09, .39), (.09, -.01)], -.04, .04, MU, (5.0, .1, .1))
    batten(f, "bearer-b", BB_, [(0, -.01), (0, .39), (.09, .39), (.09, -.01)], -.04, .04, MU, (5.0, .2, .2))
    f.limb("hand-tube", H, [(-.055, .023, .036, .036, 2), (1.23, 0, .039, .039, 2)], OR, RATTAN, 1.1)
    f.turned("middle-socket", M, [(0, 0), (0, .042), (.11, .042), (.11, 0)], MU, BRASS, 2.2)
    f.turned("middle-tube", M, [(.1, 0), (.1, .037), (1.25, .04), (1.25, 0)], TE, RATTAN, 2.1)
    f.turned("bell-socket", B, [(0, 0), (0, .044), (.11, .044), (.11, 0)], MU, BRASS, 3.2)
    f.path("bell-tube", B, [(-.35, .1, .08, .04), (.186, .1, .08, .049), (.29, .1, .061, .05), (.38, .1, .009, .05), (.4458, .1, -.07, .05)], OR, RATTAN, 3.1)
    f.turned("bell", C, [(-.01, 0), (-.01, .052), (.13, .056), (.225, .1), (.25, .1), (.25, 0)], MU, SPRUCE, 4.1)
    f.turned("bell-throat", C, [(.25, 0), (.25, .072), (.255, .072), (.255, 0)], BB, SPRUCE, 4.5)
    ahead_last(f)
    drawn = decisions(
        ("The pictogram of 3 mm: an orange, a teal and a hooked orange bar on two mustard blocks, the hook ending in a mustard flare with a dark mouth.", "Das Piktogramm von 3 mm: ein oranger, ein petrolfarbener und ein oranger Balken mit Haken auf zwei senfgelben Klötzen, der Haken endet in einem senfgelben Trichter mit dunkler Mündung."),
        ("Envelope kept. Hand and middle tube are widened from 36 to 70 mm to 72 to 80 mm, as in the realistic drawing of this scale, the bearers from 50 to 80 mm, the brass sockets lengthened to 110 mm; the bell keeps its true 200 mm; pen 0.1 mm.", "Hüllmass gehalten. Hand- und Mittelrohr sind wie in der realistischen Zeichnung dieses Massstabs von 36 bis 70 mm auf 72 bis 80 mm verbreitert, die Lagerhölzer von 50 auf 80 mm, die Messingbuchsen auf 110 mm verlängert; der Becher behält seine wahren 200 mm; Stift 0,1 mm."),
        ("Mouthpiece, grip and joint went into the hand bar, tape and joint into the middle bar, bell tube and bend are one bar, the inside of the bell is one dark disc, the bearers are plain blocks.", "Mundstück, Griff und Verbindung gingen im Balken des Handrohrs auf, Band und Verbindung im mittleren Balken, Becherrohr und Bogen sind ein Balken, das Innere des Bechers ist eine dunkle Scheibe, die Lagerhölzer sind schlichte Klötze."),
        ("Foot, notches, paint band and all traces of use, each below the smallest feature of 100 mm.", "Fuss, Kerben, Farbband und alle Gebrauchsspuren, jeweils unter der kleinsten Einzelheit von 100 mm."))
    modelled = decisions(
        ("Nine unlit solids: three bars, two brass sockets, the bell with its dark mouth and two blocks.", "Neun unbeleuchtete Volumen: drei Balken, zwei Messingbuchsen, der Becher mit seiner dunklen Mündung und zwei Klötze."),
        ("Bars, sockets and bell are lathe work, the hooked bar a round loft of five stations, the blocks extruded plates.", "Balken, Buchsen und Becher sind Drehteile, der Balken mit Haken ein rundes Loft mit fünf Stationen, die Klötze extrudierte Platten."),
        ("The bell is a filled flare with a 5 mm dark mouth disc; the bars are solid and sink into the blocks.", "Der Becher ist ein gefüllter Trichter mit einer dunklen Mündungsscheibe von 5 mm; die Balken sind massiv und sinken in die Klötze ein."),
        ("Foot, paint band and traces have no solid, so the played horn ends a few centimetres above the ground.", "Fuss, Farbband und Spuren haben kein Volumen, deshalb endet das gespielte Horn wenige Zentimeter über dem Boden."))
    f.write(drawn, modelled)


for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
    {"50": s50, "100": s100, "200": s200, "500": s500}[scale]()
