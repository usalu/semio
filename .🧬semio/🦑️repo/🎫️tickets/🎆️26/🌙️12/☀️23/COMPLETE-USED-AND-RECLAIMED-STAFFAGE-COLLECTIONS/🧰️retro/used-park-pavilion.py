"""🎪️ Retro: used octagonal park pavilion with shingle roof and bench rail, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-park-pavilion.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, cross, unit
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "used-park-pavilion", "🧱️components/used-park-pavilion"
GREY, BROWN, WORN, SHINGLE, FRESH, MOSS, ZINC, STEEL, CONCRETE = "larch-weathered", "larch-sheltered", "larch-worn", "shingle-weathered", "shingle-fresh", "moss", "zinc-weathered", "steel-galvanised", "concrete-weathered"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
T = math.tan(math.radians(22.5))
C = math.cos(math.radians(22.5))
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used park pavilion: a carousel roof of eight shingle sides alternating mustard and burnt orange with a kicked eave, brown-black hips and eave boards, a teal witch-hat cap under a mustard onion finial, teal posts tapering to mustard shoes, burnt-orange boomerang braces, a mustard comb of balusters between brown-black rails, teal moss on the back and one cream patch of fresh shingles.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Parkpavillons gezeichnet: ein Karusselldach aus acht Schindelseiten im Wechsel von Senfgelb und Gebranntorange mit Aufschiebling, braunschwarze Grate und Traufbretter, eine petrolfarbene Hexenhut-Haube unter einer senfgelben Zwiebelspitze, petrolfarbene Pfosten, die sich zu senfgelben Schuhen verjüngen, gebranntorange Bumerang-Kopfbänder, ein senfgelber Kamm aus Stäben zwischen braunschwarzen Riegeln, petrolfarbenes Moos auf der Rückseite und ein cremefarbener Flicken frischer Schindeln."}


def at(deg, a, s, y):
    """🧭️ World point at apothem a along the azimuth (from +x towards +z), tangential offset s and height y."""
    c, sn = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return (a * c - s * sn, y, a * sn + s * c)


def out(deg):
    """➡️ Outward and tangential unit directions of an azimuth."""
    c, sn = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return (c, 0, sn), (-sn, 0, c)


def rank(deg, a, y, e=0.0, both=None):
    """🎴️ Paint order of a part on the ring: the side elevation is seen from -z, the front from +x, the plan from above; a corner part (`both`: its two azimuths) takes the nearer of its sides."""
    ring = [deg] if both is None else both
    return (10 + max(-a * math.sin(math.radians(d)) for d in ring) + e, 10 + max(a * math.cos(math.radians(d)) for d in ring) + e, 10 + y + e)


def pole(f, id, bone, deg, a, s, levels, ink, material, z, n=14, role="body", **kw):
    """🪵️ An upright bar on the ring through levels (height, half across the ring, half along it)."""
    radial, along = out(deg)
    f._loft(id, bone, [f.section(bone, at(deg, a, s, y), ht, hr, n, along, radial) for y, hr, ht in levels], ink, material, z, role, kit.VIEWS, True, kw)


def spoke(f, id, bone, deg, stations, ink, material, z, n=14, role="body", **kw):
    """🛞️ A bar in the vertical plane through the axis: stations (apothem, height, half thickness, half width, tangential offset)."""
    radial, along = out(deg)
    sections = []
    for i, (a, y, h, w, s) in enumerate(stations):
        p, q = stations[max(i - 1, 0)], stations[min(i + 1, len(stations) - 1)]
        run = unit([(q[0] - p[0]) * radial[0], q[1] - p[1], (q[0] - p[0]) * radial[2]])
        sections.append(f.section(bone, at(deg, a, s, y), w, h, n, along, cross(run, along)))
    f._loft(id, bone, sections, ink, material, z, role, kit.VIEWS, True, kw)


def ribbon(f, id, bone, deg, a, stations, depth, ink, material, z, n=14, role="body", **kw):
    """🎗️ A bar in the vertical plane of a side at apothem a: stations (tangential, height, half width), half depth across the ring."""
    radial, along = out(deg)
    sections = []
    for i, (s, y, h) in enumerate(stations):
        p, q = stations[max(i - 1, 0)], stations[min(i + 1, len(stations) - 1)]
        run = unit([(q[0] - p[0]) * along[0], q[1] - p[1], (q[0] - p[0]) * along[2]])
        sections.append(f.section(bone, at(deg, a, s, y), depth, h, n, radial, cross(run, radial)))
    f._loft(id, bone, sections, ink, material, z, role, kit.VIEWS, True, kw)


def deck(f, id, bone, deg, outline, y0, y1, ink, material, z, role="body", **kw):
    """🧇️ A level plate with a plan outline (apothem, tangential) of an azimuth between two heights."""
    o = f.rest[bone]["o"]
    points = [at(deg, a, s, 0) for a, s in outline]
    f.board(id, bone, [(x - o[0], zz - o[2]) for x, _, zz in points], y0 - o[1], y1 - o[1], ink, material, z, role=role, **kw)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    top = lambda a: 2.377 + (2.45 - a) * .7 if a > 2.4 else 2.412 + (2.4 - a) * .576 if a > 1.9 else 2.70 + (1.9 - a) * .7467 if a > 1.0 else 3.372 + (1.0 - a) * .7242
    deck(f, "plinth", "slab", 0, [(2.2 / C * math.cos(math.radians(22.5 + 45 * j)), 2.2 / C * math.sin(math.radians(22.5 + 45 * j))) for j in range(8)], 0, .1, CR, CONCRETE, (5, 5, 10.1), role="detail")
    for j in range(8):
        deg, sides = 22.5 + 45 * j, [45 * j, 45 * j + 45]
        pole(f, f"post-{j}", f"post-{j}", deg, 1.93 / C, 0, [(.15, .048, .048), (1.6, .066, .066), (2.3, .07, .07)], TE, GREY, rank(deg, 1.93, 2.3, .02, sides))
        pole(f, f"shoe-{j}", f"post-{j}", deg, 1.93 / C, 0, [(.1, .1, .1), (.112, .1, .1), (.15, .05, .05)], MU, STEEL, rank(deg, 1.93, .15, .03, sides))
    for k in range(8):
        deg = 45 * k
        deck(f, f"plate-{k}", f"beam-{k}", deg, [(1.86, -1.86 * T), (2.0, -2.0 * T), (2.0, 2.0 * T), (1.86, 1.86 * T)], 2.3, 2.48, BB, GREY, rank(deg, 1.93, 2.48, .01))
        ribbon(f, f"brace-{k}-a", f"beam-{k}", deg, 1.93, [(-.742, 1.6, .062), (-.69, 1.87, .052), (-.54, 2.1, .044), (-.32, 2.235, .038), (-.05, 2.3, .034)], .04, OR, GREY, rank(deg, 1.93, 2.3, .012))
        ribbon(f, f"brace-{k}-b", f"beam-{k}", deg, 1.93, [(.742, 1.6, .062), (.69, 1.87, .052), (.54, 2.1, .044), (.32, 2.235, .038), (.05, 2.3, .034)], .04, OR, GREY, rank(deg, 1.93, 2.3, .012))
        spoke(f, f"rafter-{k}", f"roof-{k}", deg, [(2.4, 2.275, .045, .04, 0), (1.9, 2.545, .075, .04, 0), (1.0, 3.215, .075, .04, 0), (.1, 3.87, .075, .04, 0)], TE, BROWN, rank(deg, 2.2, 3.9))
        spoke(f, f"hip-rafter-{k}", f"roof-{k}", deg + 22.5, [(2.4 / C, 2.27, .045, .04, 0), (1.9 / C, 2.54, .08, .04, 0), (1.0 / C, 3.21, .08, .04, 0), (.1 / C, 3.865, .08, .04, 0)], TE, BROWN, rank(deg, 2.2, 3.9, .005, [deg, deg + 45]))
        spoke(f, f"shingles-{k}", f"roof-{k}", deg, [(2.4 - .017, top(2.4) - .03, .035, 2.4 * T, 0), (1.9 - .019, top(1.9) - .029, .035, 1.9 * T, 0), (1.0 - .021, top(1.0) - .028, .035, 1.0 * T, 0), (.05, top(.05) - .028, .035, .05 * T, 0)], OR if k % 2 else MU, SHINGLE, rank(deg, 2.45, 4.09))
        deck(f, f"eave-board-{k}", f"roof-{k}", deg, [(2.385, -2.385 * T), (2.45, -2.45 * T), (2.45, 2.45 * T), (2.385, 2.385 * T)], 2.33, 2.415, BB, BROWN, rank(deg, 2.45, 2.415, .01))
        spoke(f, f"hip-band-{k}", f"roof-{k}", deg + 22.5, [(2.42 / C, top(2.42) + .012, .02, .055, 0), (1.9 / C, top(1.9) + .012, .02, .055, 0), (1.0 / C, top(1.0) + .012, .02, .05, 0), (.28 / C, top(.28) + .012, .02, .045, 0)], BB, SHINGLE, rank(deg, 2.45, 4.1, .02, [deg, deg + 45]))
    for k, lobe in [(2, [(2.37, .05, -.74), (2.3, .2, -.72), (2.2, .13, -.69), (2.12, .03, -.7)]), (3, [(2.38, .12, .1), (2.24, .42, .02), (2.05, .34, -.08), (1.86, .1, -.02)]), (4, [(2.38, .2, -.2), (2.22, .5, -.1), (2.0, .44, .05), (1.8, .12, .1)]), (5, [(2.38, .1, .3), (2.26, .34, .34), (2.1, .26, .42), (1.96, .06, .4)])]:
        spoke(f, f"moss-{k}", f"roof-{k}", 45 * k, [(a, top(a) + .012, .012, w, s) for a, w, s in lobe], TE, MOSS, tuple(v + .03 for v in rank(45 * k, 2.45, 4.09)), n=2, role="detail")
    spoke(f, "fresh-patch", "roof-7", 315, [(1.94, top(1.94) + .01, .01, .34, .02), (1.32, top(1.32) + .01, .01, .34, .02)], CR, FRESH, tuple(v + .03 for v in rank(315, 2.45, 4.09)), role="detail")
    f.stack("king", "king", [(3.3, 0, .11, .11, 5), (3.95, 0, .085, .085, 5)], TE, BROWN, (10, 10, 13.95))
    f.stack("king-pendant", "king", [(3.14, 0, .014, .014, 2), (3.18, 0, .06, .06, 2), (3.235, 0, .078, .078, 2), (3.3, 0, .05, .05, 2)], MU, BROWN, (10.01, 10.01, 13.3))
    f.stack("apex-cap", "finial", [(3.9, 0, .32, .32, 2), (3.925, 0, .31, .31, 2), (3.99, 0, .2, .2, 2), (4.07, 0, .11, .11, 2), (4.14, 0, .062, .062, 2), (4.172, 0, .05, .05, 2)], TE, ZINC, (13, 13, 14.17))
    f.stack("finial", "finial", [(4.14, 0, .03, .03, 2), (4.21, 0, .034, .034, 2), (4.25, 0, .074, .074, 2), (4.3, 0, .09, .09, 2), (4.35, 0, .078, .078, 2), (4.4, 0, .046, .046, 2), (4.45, 0, .02, .02, 2), (4.5025, 0, .007, .007, 2)], MU, GREY, (13.1, 13.1, 14.5))
    for k in range(1, 8):
        deg = 45 * k
        for i, (a0, a1) in enumerate([(1.4, 1.525), (1.54, 1.665), (1.68, 1.805)]):
            deck(f, f"seat-{k}-{i + 1}", f"bench-{k}", deg, [(a0, -a0 * T + .014), (a1, -a1 * T + .014), (a1, a1 * T - .014), (a0, a0 * T - .014)], .505, .55, MU if i == 1 else OR, WORN, rank(deg, 1.6, .55))
        for tag, s in [("a", -.42), ("b", .42)]:
            pole(f, f"leg-{k}-{tag}", f"bench-{k}", deg, 1.46, s, [(.1, .026, .026), (.405, .04, .04)], TE, GREY, rank(deg, 1.46, .405))
            spoke(f, f"bearer-{k}-{tag}", f"bench-{k}", deg, [(1.4, .475, .03, .03, s), (1.87, .455, .05, .03, s)], BB, GREY, rank(deg, 1.62, .505))
        deck(f, f"ledger-{k}", f"bench-{k}", deg, [(1.86, -1.86 * T + .04), (1.9, -1.9 * T + .04), (1.9, 1.9 * T - .04), (1.86, 1.86 * T - .04)], .405, .505, BB, GREY, rank(deg, 1.88, .505))
        deck(f, f"rail-low-{k}", f"rail-{k}", deg, [(1.905, -.745), (1.955, -.745), (1.955, .745), (1.905, .745)], .62, .69, BB, GREY, rank(deg, 1.93, .69))
        deck(f, f"rail-top-{k}", f"rail-{k}", deg, [(1.87, -.752), (1.99, -.76), (1.99, .76), (1.87, .752)], .98, 1.04, BB, GREY, rank(deg, 1.93, 1.04))
        for i in range(9):
            pole(f, f"baluster-{k}-{i + 1}", f"balusters-{k}", deg, 1.93, -.6 + .15 * i, [(.69, .014, .014), (.98, .023, .023)], MU, GREY, rank(deg, 1.93, .98))
    for j, s in [(4, .02), (7, -.025)]:
        deg = 22.5 + 45 * j
        ribbon(f, f"check-{j}", f"post-{j}", deg, 1.93 / C + .0695, [(s, .5, .004), (s + .006, 1.3, .005)], .003, BB, GREY, rank(deg, 1.93, 2.3, .05, [45 * j, 45 * j + 45]), role="texture", slender=True)
    for id, bars in [("initial-a-left", [(-.042, 1.3, .005), (-.026, 1.38, .005)]), ("initial-a-right", [(-.026, 1.38, .005), (-.01, 1.3, .005)]), ("initial-a-bar", [(-.036, 1.33, .004), (-.016, 1.33, .004)]), ("initial-l-stem", [(.014, 1.38, .005), (.014, 1.3, .005)]), ("initial-l-foot", [(.014, 1.305, .005), (.044, 1.305, .005)])]:
        ribbon(f, id, "post-6", 292.5, 1.93 / C + .066, bars, .003, CR, GREY, rank(292.5, 1.93, 2.3, .05, [270, 315]), role="texture", slender=True)
    for tag, lean, s in [("left", 32, -.014), ("right", -32, .014)]:
        c, sn = math.cos(math.radians(lean)), math.sin(math.radians(lean))
        ribbon(f, f"carved-heart-{tag}", "post-0", 22.5, 1.93 / C + .066, [(s + .022 * sn, 1.37 - .022 * c, .004), (s, 1.37, .02), (s - .016 * sn, 1.37 + .016 * c, .014)], .003, CR, GREY, rank(22.5, 1.93, 2.3, .05, [0, 45]), n=2, role="texture", slender=True)
    ribbon(f, "paint-tag", "post-5", 247.5, 1.93 / C + .066, [(-.04, 1.52, .006), (.03, 1.6, .007), (-.03, 1.66, .007), (.04, 1.75, .006)], .003, OR, GREY, rank(247.5, 1.93, 2.3, .05, [225, 270]), n=2, role="texture", slender=True)
    drawn = decisions(
        ("A carousel in print: eight shingle sides alternating mustard and burnt orange with a kicked eave, brown-black hips and eave boards, a teal witch-hat cap under a mustard onion finial; below it eight teal posts tapering to mustard shoes, burnt-orange boomerang braces that turn every bay into an arch, and a mustard comb of balusters between brown-black rails over the bench line.", "Ein Karussell im Druck: acht Schindelseiten im Wechsel von Senfgelb und Gebranntorange mit Aufschiebling, braunschwarze Grate und Traufbretter, eine petrolfarbene Hexenhut-Haube unter einer senfgelben Zwiebelspitze; darunter acht petrolfarbene Pfosten, die sich zu senfgelben Schuhen verjüngen, gebranntorange Bumerang-Kopfbänder, die jedes Feld zum Bogen machen, und ein senfgelber Kamm aus Stäben zwischen braunschwarzen Riegeln über der Banklinie."),
        ("Envelope 4.9 x 4.9 x 4.5 m. Posts taper inwards from 140 mm under the plate to 96 mm on the shoe, braces from 124 mm at the post to 68 mm at the plate, balusters from 46 mm at the top rail to 28 mm at the lower rail, bench legs from 80 to 52 mm; the roof sags 62 mm below the straight 35 degree line at the plate and 20 mm at mid span, so the eave kicks out; eave and apex stay where they are.", "Hüllmass 4,9 x 4,9 x 4,5 m. Die Pfosten verjüngen sich nach innen von 140 mm unter dem Rähm auf 96 mm am Schuh, die Kopfbänder von 124 mm am Pfosten auf 68 mm am Rähm, die Stäbe von 46 mm am Handlauf auf 28 mm am unteren Riegel, die Bankbeine von 80 auf 52 mm; das Dach hängt am Rähm 62 mm und in Feldmitte 20 mm unter der geraden 35-Grad-Linie durch, so dass die Traufe ausschwingt; Traufe und First bleiben an ihrem Ort."),
        ("Boarding and shingles are one 70 mm slab per side, the hip shingles a 110 mm band; the braces are curved through five stations instead of straight; each side has nine spindles of 46 mm at 150 mm instead of eleven balusters of 35 mm at 120 mm; shoe plate and stem are one splayed foot. Traces: four teal moss lobes on the back sides, the fresh patch as a cream sheet, the initials A L as five cream bars 80 mm high, the heart as two cream lobes, the tag as an orange zigzag, drying checks as one dark bar on two posts.", "Schalung und Schindeln sind je Seite eine 70-mm-Platte, die Gratschindeln ein 110-mm-Band; die Kopfbänder sind über fünf Stationen gebogen statt gerade; jede Seite hat neun Spindeln von 46 mm im Abstand von 150 mm statt elf Stäben von 35 mm im Abstand von 120 mm; Schuhplatte und Steg sind ein gespreizter Fuss. Spuren: vier petrolfarbene Mooslappen auf den Rückseiten, der frische Flicken als cremefarbenes Blatt, die Initialen A L als fünf cremefarbene Stäbe von 80 mm Höhe, das Herz als zwei cremefarbene Lappen, das Tag als orangefarbener Zickzack, Trockenrisse als ein dunkler Stab an zwei Pfosten."),
        ("Shingle courses, the letters M K beside the heart, the second and third check of each post, bolts and screws, the worn hollow in the ground, the ground line.", "Schindelreihen, die Buchstaben M K neben dem Herz, der zweite und dritte Riss je Pfosten, Bolzen und Schrauben, die ausgetretene Mulde im Boden, die Bodenlinie."))
    modelled = decisions(
        ("The same cut-out in the round: 233 unlit solids, every part on the bone of its side, cap and finial on the lifting bone.", "Derselbe Scherenschnitt als Körper: 233 unbeleuchtete Volumen, jedes Teil am Knochen seiner Seite, Haube und Spitze am Hubknochen."),
        ("Level parts (plinth, plates, eave boards, seats, ledgers, rails) are plan outlines pushed upwards with mitred ends; posts, legs, balusters, braces, rafters and roof sides are square lofts through the same stations as the drawing; cap, finial and pendant are round stacks.", "Liegende Teile (Sockel, Rähme, Traufbretter, Sitze, Streichbalken, Riegel) sind nach oben geschobene Grundrissumrisse auf Gehrung; Pfosten, Beine, Stäbe, Kopfbänder, Sparren und Dachseiten sind kantige Lofts durch dieselben Stationen wie die Zeichnung; Haube, Spitze und Zapfen sind runde Stapel."),
        ("Moss lobes are 24 mm lenses and the patch a 20 mm sheet on the shingles; initials, heart, tag and checks are 6 mm proud of their post.", "Die Mooslappen sind 24-mm-Linsen und der Flicken ein 20-mm-Blatt auf den Schindeln; Initialen, Herz, Tag und Risse stehen 6 mm vor ihrem Pfosten."),
        ("Everything the drawing of this scale omits; the zinc cap is a solid cone, not a sheet.", "Alles, was die Zeichnung dieses Massstabs weglässt; die Zinkhaube ist ein voller Kegel, kein Blech."))
    f.write(drawn, modelled, NOTES)



def s100():
    f = Fig(SLUG, FOLDER, 100)
    top = lambda a: 2.377 + (2.45 - a) * .569 if a > 1.9 else 2.69 + (1.9 - a) * .7405
    deck(f, "plinth", "slab", 0, [(2.2 / C * math.cos(math.radians(22.5 + 45 * j)), 2.2 / C * math.sin(math.radians(22.5 + 45 * j))) for j in range(8)], 0, .1, CR, CONCRETE, (5, 5, 10.1), role="detail")
    for j in range(8):
        deg, sides = 22.5 + 45 * j, [45 * j, 45 * j + 45]
        pole(f, f"post-{j}", f"post-{j}", deg, 1.93 / C, 0, [(.16, .05, .05), (2.3, .07, .07)], TE, GREY, rank(deg, 1.93, 2.3, .02, sides))
        pole(f, f"shoe-{j}", f"post-{j}", deg, 1.93 / C, 0, [(.1, .095, .095), (.16, .06, .06)], MU, STEEL, rank(deg, 1.93, .16, .03, sides))
    for k in range(8):
        deg = 45 * k
        deck(f, f"plate-{k}", f"beam-{k}", deg, [(1.86, -1.86 * T), (2.0, -2.0 * T), (2.0, 2.0 * T), (1.86, 1.86 * T)], 2.3, 2.48, BB, GREY, rank(deg, 1.93, 2.48, .01))
        ribbon(f, f"brace-{k}-a", f"beam-{k}", deg, 1.93, [(-.74, 1.62, .06), (-.57, 2.07, .046), (-.06, 2.3, .036)], .04, OR, GREY, rank(deg, 1.93, 2.3, .012))
        ribbon(f, f"brace-{k}-b", f"beam-{k}", deg, 1.93, [(.74, 1.62, .06), (.57, 2.07, .046), (.06, 2.3, .036)], .04, OR, GREY, rank(deg, 1.93, 2.3, .012))
        spoke(f, f"shingles-{k}", f"roof-{k}", deg, [(2.37 - .02, top(2.37) - .035, .04, 2.37 * T, 0), (1.9 - .022, top(1.9) - .033, .04, 1.9 * T, 0), (.06, top(.06) - .032, .04, .06 * T, 0)], OR if k % 2 else MU, SHINGLE, rank(deg, 2.45, 4.09))
        deck(f, f"eave-board-{k}", f"roof-{k}", deg, [(2.36, -2.36 * T), (2.45, -2.45 * T), (2.45, 2.45 * T), (2.36, 2.36 * T)], 2.32, 2.425, BB, BROWN, rank(deg, 2.45, 2.425, .01))
        spoke(f, f"hip-band-{k}", f"roof-{k}", deg + 22.5, [(2.41 / C, top(2.41) + .015, .025, .06, 0), (1.9 / C, top(1.9) + .015, .025, .06, 0), (.28 / C, top(.28) + .015, .025, .05, 0)], BB, SHINGLE, rank(deg, 2.45, 4.1, .02, [deg, deg + 45]))
    for k, lobe in [(3, [(2.36, .14, .1), (2.16, .44, 0), (1.88, .12, -.04)]), (4, [(2.36, .22, -.18), (2.14, .52, -.04), (1.82, .14, .1)]), (5, [(2.36, .12, .32), (2.2, .34, .38), (1.98, .08, .4)])]:
        spoke(f, f"moss-{k}", f"roof-{k}", 45 * k, [(a, top(a) + .015, .016, w, s) for a, w, s in lobe], TE, MOSS, tuple(v + .03 for v in rank(45 * k, 2.45, 4.09)), n=2, role="detail", slender=True)
    spoke(f, "fresh-patch", "roof-7", 315, [(1.94, top(1.94) + .015, .016, .35, .02), (1.3, top(1.3) + .015, .016, .35, .02)], CR, FRESH, tuple(v + .03 for v in rank(315, 2.45, 4.09)), role="detail", slender=True)
    f.stack("king", "king", [(3.2, 0, .11, .11, 5), (3.95, 0, .085, .085, 5)], TE, BROWN, (10, 10, 13.95))
    f.stack("apex-cap", "finial", [(3.9, 0, .32, .32, 2), (3.93, 0, .3, .3, 2), (4.02, 0, .16, .16, 2), (4.172, 0, .055, .055, 2)], TE, ZINC, (13, 13, 14.17))
    f.stack("finial", "finial", [(4.13, 0, .034, .034, 2), (4.22, 0, .04, .04, 2), (4.3, 0, .09, .09, 2), (4.38, 0, .06, .06, 2), (4.5025, 0, .012, .012, 2)], MU, GREY, (13.1, 13.1, 14.5))
    for k in range(1, 8):
        deg = 45 * k
        deck(f, f"seat-{k}", f"bench-{k}", deg, [(1.4, -1.4 * T + .015), (1.805, -1.805 * T + .015), (1.805, 1.805 * T - .015), (1.4, 1.4 * T - .015)], .505, .55, OR, WORN, rank(deg, 1.6, .55))
        for tag, s in [("a", -.42), ("b", .42)]:
            pole(f, f"leg-{k}-{tag}", f"bench-{k}", deg, 1.46, s, [(.1, .028, .028), (.505, .042, .042)], TE, GREY, rank(deg, 1.46, .505))
        deck(f, f"ledger-{k}", f"bench-{k}", deg, [(1.84, -1.84 * T + .04), (1.9, -1.9 * T + .04), (1.9, 1.9 * T - .04), (1.84, 1.84 * T - .04)], .405, .505, BB, GREY, rank(deg, 1.87, .505))
        deck(f, f"rail-low-{k}", f"rail-{k}", deg, [(1.9, -.745), (1.96, -.745), (1.96, .745), (1.9, .745)], .62, .69, BB, GREY, rank(deg, 1.93, .69))
        deck(f, f"rail-top-{k}", f"rail-{k}", deg, [(1.87, -.752), (1.99, -.76), (1.99, .76), (1.87, .752)], .98, 1.04, BB, GREY, rank(deg, 1.93, 1.04))
        for i in range(7):
            pole(f, f"baluster-{k}-{i + 1}", f"balusters-{k}", deg, 1.93, -.588 + .196 * i, [(.69, .017, .017), (.98, .026, .026)], MU, GREY, rank(deg, 1.93, .98))
    ribbon(f, "carved-initials", "post-6", 292.5, 1.93 / C + .066, [(-.04, 1.3, .015), (0, 1.39, .015), (.04, 1.3, .015)], .005, CR, GREY, rank(292.5, 1.93, 2.3, .05, [270, 315]), role="texture", slender=True)
    ribbon(f, "carved-heart", "post-0", 22.5, 1.93 / C + .066, [(0, 1.32, .006), (0, 1.37, .034), (0, 1.4, .02)], .005, CR, GREY, rank(22.5, 1.93, 2.3, .05, [0, 45]), n=2, role="texture", slender=True)
    ribbon(f, "paint-tag", "post-5", 247.5, 1.93 / C + .066, [(-.035, 1.5, .015), (.035, 1.76, .015)], .005, OR, GREY, rank(247.5, 1.93, 2.3, .05, [225, 270]), n=2, role="texture", slender=True)
    drawn = decisions(
        ("Poster cut: the eight-sided roof in mustard and burnt orange with dark hips and eave boards, teal cap and mustard onion, teal tapered posts on mustard feet, burnt-orange braces bent once, seven mustard spindles per bay between dark rails, one burnt-orange seat board per bench.", "Plakatschnitt: das achtseitige Dach in Senfgelb und Gebranntorange mit dunklen Graten und Traufbrettern, petrolfarbener Haube und senfgelber Zwiebel, petrolfarbene verjüngte Pfosten auf senfgelben Füssen, einmal geknickte gebranntorange Kopfbänder, sieben senfgelbe Spindeln je Feld zwischen dunklen Riegeln, ein gebranntoranges Sitzbrett je Bank."),
        ("Envelope 4.9 x 4.9 x 4.5 m. Posts taper from 140 to 100 mm, braces from 120 to 72 mm, spindles from 52 to 34 mm at 196 mm centres, legs from 84 to 56 mm; the roof is an 80 mm slab with one bend at the plate, 72 mm below the straight pitch; the hip bands are 120 mm wide, the eave boards 105 mm high.", "Hüllmass 4,9 x 4,9 x 4,5 m. Die Pfosten verjüngen sich von 140 auf 100 mm, die Kopfbänder von 120 auf 72 mm, die Spindeln von 52 auf 34 mm im Abstand von 196 mm, die Beine von 84 auf 56 mm; das Dach ist eine 80-mm-Platte mit einem Knick am Rähm, 72 mm unter der geraden Neigung; die Gratbänder sind 120 mm breit, die Traufbretter 105 mm hoch."),
        ("Against 1:50: spindles counted down from nine to seven per bay, the three seat boards are one, the bearers are in the ledger and the legs reach the seat; common and hip rafters and the pendant are dropped, roof and braces lose two stations each, the cap two and the finial three; moss counted down from four to three larger lobes of 32 mm, the patch is 32 mm thick; the initials are one cream chevron 90 mm high, the heart one cream drop of 68 mm, the tag one orange slash of 30 mm.", "Gegenüber 1:50: die Spindeln sind von neun auf sieben je Feld reduziert, die drei Sitzbretter sind eines, die Konsolen liegen im Streichbalken und die Beine reichen bis zum Sitz; Sparren, Gratsparren und Zapfen entfallen, Dach und Kopfbänder verlieren je zwei Stationen, die Haube zwei und die Spitze drei; das Moos ist von vier auf drei grössere Lappen von 32 mm reduziert, der Flicken ist 32 mm stark; die Initialen sind ein cremefarbener Winkel von 90 mm Höhe, das Herz ein cremefarbener Tropfen von 68 mm, das Tag ein orangefarbener Strich von 30 mm."),
        ("Rafter tails, drying checks, the moss cushion of side 2, the single letters, the splay of the shoe plate.", "Sparrenköpfe, Trockenrisse, das Moospolster der Seite 2, die einzelnen Buchstaben, die Spreizung der Schuhplatte."))
    modelled = decisions(
        ("The poster cut in the round: 166 unlit solids on the bones of their sides.", "Der Plakatschnitt als Körper: 166 unbeleuchtete Volumen an den Knochen ihrer Seiten."),
        ("Plan outlines pushed upwards for plinth, plates, eave boards, seats, ledgers and rails; square lofts for posts, feet, legs, spindles, braces, roof sides and hip bands; round stacks for cap and finial.", "Nach oben geschobene Grundrissumrisse für Sockel, Rähme, Traufbretter, Sitze, Streichbalken und Riegel; kantige Lofts für Pfosten, Füsse, Beine, Spindeln, Kopfbänder, Dachseiten und Gratbänder; runde Stapel für Haube und Spitze."),
        ("Moss and patch lie 32 mm thick on the shingles; chevron, drop and slash stand 10 mm proud of their post.", "Moos und Flicken liegen 32 mm stark auf den Schindeln; Winkel, Tropfen und Strich stehen 10 mm vor ihrem Pfosten."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200)
    top = lambda a: 2.377 + (2.45 - a) * .56 if a > 1.9 else 2.685 + (1.9 - a) * .7432
    deck(f, "plinth", "slab", 0, [(2.2 / C * math.cos(math.radians(22.5 + 45 * j)), 2.2 / C * math.sin(math.radians(22.5 + 45 * j))) for j in range(8)], 0, .1, CR, CONCRETE, (5, 5, 10.1), role="detail")
    for j in range(8):
        deg = 22.5 + 45 * j
        pole(f, f"post-{j}", f"post-{j}", deg, 1.93 / C, 0, [(.1, .052, .052), (2.3, .07, .07)], TE, GREY, rank(deg, 1.93, 2.3, .02, [45 * j, 45 * j + 45]))
    for k in range(8):
        deg = 45 * k
        deck(f, f"plate-{k}", f"beam-{k}", deg, [(1.86, -1.86 * T), (2.0, -2.0 * T), (2.0, 2.0 * T), (1.86, 1.86 * T)], 2.3, 2.48, BB, GREY, rank(deg, 1.93, 2.48, .01))
        ribbon(f, f"brace-{k}-a", f"beam-{k}", deg, 1.93, [(-.735, 1.64, .06), (-.07, 2.3, .04)], .04, OR, GREY, rank(deg, 1.93, 2.3, .012))
        ribbon(f, f"brace-{k}-b", f"beam-{k}", deg, 1.93, [(.735, 1.64, .06), (.07, 2.3, .04)], .04, OR, GREY, rank(deg, 1.93, 2.3, .012))
        spoke(f, f"roof-{k}", f"roof-{k}", deg, [(2.45 - .022, top(2.45) - .039, .045, 2.43 * T, 0), (1.9 - .025, top(1.9) - .037, .045, 1.9 * T, 0), (.07, top(.07) - .036, .045, .07 * T, 0)], OR if k % 2 else MU, SHINGLE, rank(deg, 2.45, 4.09))
        spoke(f, f"hip-band-{k}", f"roof-{k}", deg + 22.5, [(2.4 / C, top(2.4) + .02, .03, .065, 0), (1.9 / C, top(1.9) + .02, .03, .065, 0), (.28 / C, top(.28) + .02, .03, .055, 0)], BB, SHINGLE, rank(deg, 2.45, 4.1, .02, [deg, deg + 45]))
    spoke(f, "moss-4", "roof-4", 180, [(2.34, top(2.34) + .01, .03, .4, -.1), (2.1, top(2.1) + .01, .03, .78, 0), (1.8, top(1.8) + .01, .03, .3, .12)], TE, MOSS, tuple(v + .03 for v in rank(180, 2.45, 4.09)), n=2, role="detail", slender=True)
    spoke(f, "fresh-patch", "roof-7", 315, [(1.96, top(1.96) + .03, .03, .36, .02), (1.28, top(1.28) + .03, .03, .36, .02)], CR, FRESH, tuple(v + .03 for v in rank(315, 2.45, 4.09)), role="detail", slender=True)
    f.stack("apex-cap", "finial", [(3.9, 0, .32, .32, 2), (3.95, 0, .28, .28, 2), (4.172, 0, .06, .06, 2)], TE, ZINC, (13, 13, 14.17))
    f.stack("finial", "finial", [(4.12, 0, .04, .04, 2), (4.3, 0, .09, .09, 2), (4.5025, 0, .018, .018, 2)], MU, GREY, (13.1, 13.1, 14.5))
    for k in range(1, 8):
        deg = 45 * k
        deck(f, f"seat-{k}", f"bench-{k}", deg, [(1.4, -1.4 * T + .02), (1.86, -1.86 * T + .02), (1.86, 1.86 * T - .02), (1.4, 1.4 * T - .02)], .5, .55, OR, WORN, rank(deg, 1.6, .55))
        for tag, s in [("a", -.42), ("b", .42)]:
            pole(f, f"leg-{k}-{tag}", f"bench-{k}", deg, 1.48, s, [(.1, .036, .036), (.5, .05, .05)], TE, GREY, rank(deg, 1.48, .5))
        deck(f, f"rail-low-{k}", f"rail-{k}", deg, [(1.9, -.745), (1.96, -.745), (1.96, .745), (1.9, .745)], .62, .69, BB, GREY, rank(deg, 1.93, .69))
        deck(f, f"rail-top-{k}", f"rail-{k}", deg, [(1.87, -.752), (1.99, -.76), (1.99, .76), (1.87, .752)], .98, 1.04, BB, GREY, rank(deg, 1.93, 1.04))
        for i, s in enumerate([-.54, -.18, .18, .54]):
            pole(f, f"baluster-{k}-{i + 1}", f"balusters-{k}", deg, 1.93, s, [(.69, .022, .022), (.98, .032, .032)], MU, GREY, rank(deg, 1.93, .98))
    drawn = decisions(
        ("Stencil: the roof in mustard and burnt orange with dark hips, teal cap and mustard finial, teal posts down to the plinth, straight burnt-orange braces, four mustard spindles per bay between dark rails, a burnt-orange seat on two teal legs.", "Schablone: das Dach in Senfgelb und Gebranntorange mit dunklen Graten, petrolfarbener Haube und senfgelber Spitze, petrolfarbene Pfosten bis auf den Sockel, gerade gebranntorange Kopfbänder, vier senfgelbe Spindeln je Feld zwischen dunklen Riegeln, ein gebranntoranger Sitz auf zwei petrolfarbenen Beinen."),
        ("Envelope 4.9 x 4.9 x 4.5 m. Posts taper from 140 to 104 mm, braces from 120 to 80 mm, spindles from 64 to 44 mm at 360 mm centres; the roof is a 90 mm slab bent once at the plate, 77 mm below the straight pitch; hip bands are 130 mm wide and 60 mm thick; the seat is 50 mm thick on two legs tapering from 100 to 72 mm.", "Hüllmass 4,9 x 4,9 x 4,5 m. Die Pfosten verjüngen sich von 140 auf 104 mm, die Kopfbänder von 120 auf 80 mm, die Spindeln von 64 auf 44 mm im Abstand von 360 mm; das Dach ist eine 90-mm-Platte mit einem Knick am Rähm, 77 mm unter der geraden Neigung; die Gratbänder sind 130 mm breit und 60 mm stark; der Sitz ist 50 mm stark auf zwei Beinen, die sich von 100 auf 72 mm verjüngen."),
        ("Against 1:100: spindles counted down from seven to four per bay and widened to 64 mm; the mustard feet are merged into posts that stand on the plinth, the eave boards into the roof slabs, the ledger into the seat; the two legs per bench are thickened from 84 to 100 mm at the top; braces are straight wedges; cap and finial are three stations each; moss counted down from three lobes to one of 1.56 m on the back side, 40 mm proud of the shingles; the patch is 60 mm thick.", "Gegenüber 1:100: die Spindeln sind von sieben auf vier je Feld reduziert und auf 64 mm verbreitert; die senfgelben Füsse sind in den auf dem Sockel stehenden Pfosten aufgegangen, die Traufbretter in den Dachplatten, der Streichbalken im Sitz; die zwei Beine je Bank sind oben von 84 auf 100 mm verdickt; die Kopfbänder sind gerade Keile; Haube und Spitze haben je drei Stationen; das Moos ist von drei Lappen auf einen von 1,56 m auf der Rückseite reduziert, 40 mm über den Schindeln; der Flicken ist 60 mm stark."),
        ("King post, initials, heart, tag, the moss lobes of sides 3 and 5.", "Kaiserstiel, Initialen, Herz, Tag, die Mooslappen der Seiten 3 und 5."))
    modelled = decisions(
        ("The stencil in the round: 116 unlit solids, cap and finial still on the lifting bone.", "Die Schablone als Körper: 116 unbeleuchtete Volumen, Haube und Spitze weiterhin am Hubknochen."),
        ("Plan outlines pushed upwards for plinth, plates, seats and rails; square lofts for posts, legs, spindles, braces, roof sides and hip bands; round stacks for cap and finial.", "Nach oben geschobene Grundrissumrisse für Sockel, Rähme, Sitze und Riegel; kantige Lofts für Pfosten, Beine, Spindeln, Kopfbänder, Dachseiten und Gratbänder; runde Stapel für Haube und Spitze."),
        ("The patch is a 60 mm sheet on the shingles, the moss a lens sunk 20 mm into them; the roof slabs meet under the hip bands and end open at the apex under the cap.", "Der Flicken ist ein 60-mm-Blatt auf den Schindeln, das Moos eine 20 mm eingelassene Linse; die Dachplatten stossen unter den Gratbändern zusammen und enden am First offen unter der Haube."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    deck(f, "plinth", "slab", 0, [(2.2 / C * math.cos(math.radians(22.5 + 45 * j)), 2.2 / C * math.sin(math.radians(22.5 + 45 * j))) for j in range(8)], 0, .1, CR, CONCRETE, (5, 5, 10.1), role="detail")
    for j in range(8):
        deg = 22.5 + 45 * j
        pole(f, f"post-{j}", f"post-{j}", deg, 1.93 / C, 0, [(.1, .055, .055), (2.3, .08, .08)], TE, GREY, rank(deg, 1.93, 2.3, .02, [45 * j, 45 * j + 45]))
    for k in range(8):
        deg = 45 * k
        deck(f, f"plate-{k}", f"beam-{k}", deg, [(1.855, -1.855 * T), (2.005, -2.005 * T), (2.005, 2.005 * T), (1.855, 1.855 * T)], 2.3, 2.48, TE, GREY, rank(deg, 1.93, 2.48, .01))
        spoke(f, f"roof-{k}", f"roof-{k}", deg, [(2.45 - .029, 2.377 - .041, .05, 2.42 * T, 0), (.08, 4.0365 - .041, .05, .08 * T, 0)], OR if k % 2 else MU, SHINGLE, rank(deg, 2.45, 4.09))
    spoke(f, "moss-4", "roof-4", 180, [(2.36, 2.44, .04, .5, 0), (2.1, 2.622, .04, .9, 0), (1.8, 2.832, .04, .4, 0)], TE, MOSS, tuple(v + .03 for v in rank(180, 2.45, 4.09)), n=2, role="detail", slender=True)
    spoke(f, "fresh-patch", "roof-7", 315, [(2.0, 2.692 + .04, .04, .4, .02), (1.22, 3.238 + .04, .04, .4, .02)], CR, FRESH, tuple(v + .03 for v in rank(315, 2.45, 4.09)), role="detail", slender=True)
    f.stack("apex-cap", "finial", [(3.9, 0, .32, .32, 2), (4.0, 0, .2, .2, 2), (4.172, 0, .07, .07, 2)], TE, ZINC, (13, 13, 14.17))
    f.stack("finial", "finial", [(4.1, 0, .05, .05, 2), (4.3, 0, .09, .09, 2), (4.5025, 0, .04, .04, 2)], MU, GREY, (13.1, 13.1, 14.5))
    for k in range(1, 8):
        deg = 45 * k
        deck(f, f"seat-{k}", f"bench-{k}", deg, [(1.4, -1.4 * T + .02), (1.86, -1.86 * T + .02), (1.86, 1.86 * T - .02), (1.4, 1.4 * T - .02)], .475, .55, OR, WORN, rank(deg, 1.6, .55))
        deck(f, f"parapet-{k}", f"rail-{k}", deg, [(1.89, -.72), (1.97, -.72), (1.97, .72), (1.89, .72)], .62, 1.04, MU, GREY, rank(deg, 1.93, 1.04))
    drawn = decisions(
        ("Pictogram: a tent of eight roof wedges in mustard and burnt orange under a teal cap with a mustard knob, on a teal ring of eight posts and plates; a mustard parapet band and a burnt-orange seat ring on seven sides, the eighth left open.", "Piktogramm: ein Zelt aus acht Dachkeilen in Senfgelb und Gebranntorange unter einer petrolfarbenen Haube mit senfgelbem Knauf, auf einem petrolfarbenen Ring aus acht Pfosten und Rähmen; ein senfgelbes Brüstungsband und ein gebranntoranger Sitzring auf sieben Seiten, die achte bleibt offen."),
        ("Envelope 4.9 x 4.9 x 4.5 m. Widened as the realistic 1:500 states: posts 160 mm tapering to 110 mm, plates 150 mm, roof slabs 100 mm, seats 75 mm thick; the parapet is one band 80 mm thick from 0.62 to 1.04 m; the finial knob is 180 mm with a tip of 80 mm.", "Hüllmass 4,9 x 4,9 x 4,5 m. Verbreitert wie im realistischen 1:500: Pfosten 160 mm, auf 110 mm verjüngt, Rähme 150 mm, Dachplatten 100 mm, Sitze 75 mm stark; die Brüstung ist ein 80 mm starkes Band von 0,62 bis 1,04 m; der Knauf der Spitze misst 180 mm mit einer Spitze von 80 mm."),
        ("Against 1:200: rails and spindles are one mustard band per bay, the bench is the seat alone, the roof sides are straight wedges without the bend, the plates take the teal of the posts so three inks and cream remain; moss is one lobe of 1.8 m and the patch is widened to 0.8 m and 80 mm thick.", "Gegenüber 1:200: Riegel und Spindeln sind ein senfgelbes Band je Feld, die Bank ist nur der Sitz, die Dachseiten sind gerade Keile ohne Knick, die Rähme übernehmen das Petrol der Pfosten, es bleiben drei Farben und Creme; das Moos ist ein Lappen von 1,8 m und der Flicken auf 0,8 m verbreitert und 80 mm stark."),
        ("Braces, hip bands, bench legs, the kick of the eave.", "Kopfbänder, Gratbänder, Bankbeine, der Aufschiebling der Traufe."))
    modelled = decisions(
        ("The pictogram in the round: 43 unlit solids.", "Das Piktogramm als Körper: 43 unbeleuchtete Volumen."),
        ("Plan outlines pushed upwards for plinth, plates, seats and parapets; square lofts for posts and roof wedges; round stacks for cap and knob.", "Nach oben geschobene Grundrissumrisse für Sockel, Rähme, Sitze und Brüstungen; kantige Lofts für Pfosten und Dachkeile; runde Stapel für Haube und Knauf."),
        ("The patch is an 80 mm sheet on the shingles, the moss a lens sunk to its middle so 40 mm stand proud.", "Der Flicken ist ein 80-mm-Blatt auf den Schindeln, das Moos eine bis zur Mitte eingelassene Linse, 40 mm stehen vor."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
