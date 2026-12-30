"""🥬️ Retro: used community raised bed of larch planks with lettuce, kale, chives, thyme and nasturtium, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-raised-garden-bed.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, X, Y, Z
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "used-raised-garden-bed", "🪑️objects/used-raised-garden-bed"
GREY, FRESH, SOIL, WOODY, LEAF = "larch-weathered", "larch-fresh", "soil-moist", "woody-fill", "leaf-green"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used raised bed: a plank box in courses alternating burnt orange and mustard between brown-black corner posts that taper to the ground, the one fresh top board cream, a cap of two brown-black and two mustard boards with an opened mitre and a cream polished stretch, burnt-orange earth, and the planting as teal lettuce discs with mustard hearts, two kale lollipops on brown-black stems beside a mustard stake, chive fins, a thyme kidney and nasturtium pads.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Hochbeets gezeichnet: ein Bohlenkasten in Lagen abwechselnd gebranntorange und senfgelb zwischen braunschwarzen Eckpfosten, die sich zum Boden verjüngen, das eine frische oberste Brett cremefarben, eine Abdeckung aus zwei braunschwarzen und zwei senfgelben Brettern mit einer offenen Gehrung und einer cremefarben polierten Stelle, gebranntorange Erde und die Bepflanzung als petrolfarbene Salatscheiben mit senfgelben Herzen, zwei Grünkohl-Lutscher auf braunschwarzen Strünken neben einem senfgelben Stab, Schnittlauch-Flossen, eine Thymian-Niere und Kapuzinerkresse-Teller."}


def rank(x, y, z, e=0.0):
    """🎴️ Paint order of a part from its nearest point: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - z + e, 10 + x + e, 10 + y + e)


def long_plank(f, id, faces, inner, y0, y1, ink, material, role="body"):
    """🪵️ A plank of a long wall through stations (ahead, outer face): it bows between the posts, the inner face stays straight."""
    sections = [f.section("frame", (x, (y0 + y1) / 2, (face + inner) / 2), (y1 - y0) / 2, abs(face - inner) / 2, 12, Y, Z) for x, face in faces]
    f._loft(id, "frame", sections, ink, material, rank(faces[-1][0], y1, min(min(face for _, face in faces), inner)), role, kit.VIEWS, True, {})


def end_plank(f, id, x0, x1, z0, z1, y0, y1, ink, material):
    """🪚️ A plank of an end wall between two posts."""
    sections = [f.section("frame", ((x0 + x1) / 2, (y0 + y1) / 2, z), (y1 - y0) / 2, (x1 - x0) / 2, 12, Y, X) for z in (z0, z1)]
    f._loft(id, "frame", sections, ink, material, rank(x1, y1, z0), "body", kit.VIEWS, True, {})


def post(f, id, x, z, levels, ink=BB):
    """📍️ A corner post with its outer faces on the corner (x, z): levels (height, size), tapering inwards."""
    sx, sz = (1 if x < 1 else -1), (1 if z < 0 else -1)
    sections = [f.section("frame", (x + sx * size / 2, y, z + sz * size / 2), size / 2, size / 2, 12, Z, X) for y, size in levels]
    f._loft(id, "frame", sections, ink, GREY, rank(x + (levels[-1][1] if sx > 0 else 0), levels[-1][0], z if sz > 0 else z - levels[-1][1], -.005), "body", kit.VIEWS, True, {})


def disc(f, id, centre, radii, ink=TE, steps=5, role="body", e=0.0):
    """🥏️ A leaf disc or bead on the plants: semi-axes ahead, up and across."""
    f.orb(id, "plants", centre, radii, ink, LEAF, rank(centre[0] + radii[0], centre[1] + radii[1], centre[2] - radii[2], e), role=role, steps=steps)


def stalk(f, id, stations, ink, e=0.0):
    """🌱️ A stem, blade or vine through hand-set stations (x, y, z, radius)."""
    f.path(id, "plants", stations, ink, LEAF, rank(max(s[0] + s[3] for s in stations), max(s[1] for s in stations), min(s[2] - s[3] for s in stations), e), slender=True)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    f.slab("fill", "fill", [(.04, 0), (1.96, 0), (1.96, .3), (.04, .3)], -.458, .458, MU, WOODY, rank(1.96, .3, -.458))
    f.slab("soil", "soil", [(.04, .3), (1.96, .3), (1.96, .73), (.04, .73)], -.46, .46, OR, SOIL, rank(1.96, .73, -.46))
    for x, z, tag in ((0, -.5, "south-west"), (2, -.5, "south-east"), (0, .5, "north-west"), (2, .5, "north-east")):
        post(f, f"post-{tag}", x, z, [(0, .062), (.5, .084), (.75, .09)])
    for k, (south, north, e) in enumerate([(-.512, .506, .065), (-.521, .516, .072), (-.53, .516, .078), (-.518, .514, .085), (-.508, .502, .088)], 1):
        y0, y1, ink = .15 * k - .15, .15 * k, MU if k % 2 == 0 else OR
        long_plank(f, f"board-south-{k}", [(e, -.5), (.5, south + .004), (1.0, south), (1.5, south + .003), (2 - e, -.5)], -.46, y0, y1, CR if k == 5 else ink, FRESH if k == 5 else GREY, role="detail" if k == 5 else "body")
        long_plank(f, f"board-north-{k}", [(e, .5), (.55, north - .003), (1.0, north), (1.45, north - .004), (2 - e, .5)], .46, y0, y1, ink, GREY)
        end_plank(f, f"board-west-{k}", 0, .04, e - .5, .5 - e, y0, y1, ink, GREY)
        end_plank(f, f"board-east-{k}", 1.96, 2, e - .5, .5 - e, y0, y1, ink, GREY)
    f.board("cap-south", "frame", [(-.02, -.52), (2.02, -.52), (1.87, -.37), (.13, -.37)], .75, .79, BB, GREY, rank(2.02, .79, -.52))
    f.board("cap-north", "frame", [(-.02, .52), (.13, .37), (1.87, .37), (2.02, .52)], .75, .79, BB, GREY, rank(2.02, .79, .37))
    f.board("cap-west", "frame", [(-.02, -.52), (.13, -.37), (.13, .37), (-.02, .52)], .75, .79, MU, GREY, rank(.13, .79, -.52, -.001))
    f.board("cap-east", "frame", [(2.02, -.502), (2.02, .52), (1.87, .37), (1.87, -.352)], .75, .79, MU, GREY, rank(2.02, .79, -.502, -.001))
    f.board("cap-polish", "frame", [(.76, -.52), (1.24, -.52), (1.2, -.4), (.81, -.4)], .78, .8, CR, GREY, rank(1.24, .8, -.52, .001), role="detail")
    f._loft("splash-zone", "frame", [f.section("frame", (x, h / 2, face - .001), h / 2, .006, 4, Y, Z) for x, h, face in ((.1, .05, -.5), (.4, .1, -.507), (.75, .062, -.511), (1.1, .112, -.512), (1.45, .07, -.51), (1.7, .096, -.505), (1.9, .04, -.5))], BB, GREY, rank(1.9, .112, -.518, .01), "texture", kit.VIEWS, True, {})
    f.path("check-2", "frame", [(.42, .21, -.522, .004), (.7, .225, -.5245, .005), (1.02, .215, -.5255, .004)], BB, GREY, rank(1.02, .225, -.53, .02), role="texture", slender=True)
    f.path("check-3", "frame", [(.95, .39, -.526, .004), (1.2, .375, -.525, .005), (1.45, .385, -.5225, .004)], BB, GREY, rank(1.72, .39, -.537, .02), role="texture", slender=True)
    f.path("check-4", "frame", [(.25, .52, -.508, .004), (.52, .535, -.5175, .005), (.8, .525, -.521, .004)], BB, GREY, rank(.8, .535, -.526, .02), role="texture", slender=True)
    for side, z in (("south", -.5), ("north", .5)):
        for k in range(1, 6):
            for end, x in (("west", .045), ("east", 1.955)):
                f.orb(f"screw-{side}-{end}-{k}", "frame", (x, .15 * k - .075, z * 1.008), (.011, .011, .006), MU, GREY, rank(x + .011, .15 * k - .06, min(z * 1.008 - .006, z), .001 if z < 0 else -.1), steps=5)
    for tag, x, z, r in (("a1", .3, -.2, .14), ("a2", .31, .01, .135), ("b1", .66, -.21, .13), ("b2", .65, 0, .15), ("b3", .67, .21, .125)):
        disc(f, f"lettuce-{tag}", (x, .765, z), (r, .035, r), steps=7)
        disc(f, f"lettuce-{tag}-heart", (x, .806, z), (.052, .042, .052), MU, e=.01)
    disc(f, "lettuce-stump", (.3, .742, .22), (.03, .02, .03), CR, role="detail")
    stalk(f, "kale-1-stem", [(1.108, .7, -.156, .022), (1.11, .98, -.156, .014)], BB)
    for i, (centre, radii, ink) in enumerate([((1.12, .86, -.16), (.22, .05, .2), TE), ((1.1, .96, -.17), (.16, .05, .15), MU), ((1.13, 1.06, -.15), (.1, .075, .09), TE)], 1):
        disc(f, f"kale-1-leaf-{i}", centre, radii, ink, steps=7, e=.01)
    stalk(f, "kale-2-stem", [(1.23, .7, .185, .02), (1.225, .9, .185, .013)], BB)
    for i, (centre, radii, ink) in enumerate([((1.235, .84, .2), (.19, .045, .175), TE), ((1.22, .93, .19), (.13, .045, .12), MU), ((1.2, .995, .18), (.08, .05, .075), TE)], 1):
        disc(f, f"kale-2-leaf-{i}", centre, radii, ink, steps=7, e=.01)
    stalk(f, "stake", [(1.138, .55, -.127, .012), (1.138, 1.15, -.127, .008)], MU, .02)
    for tag, (x, z), tips in (("1", (1.62, .24), [(1.648, .96, .25), (1.632, 1.03, .272), (1.6, 1.01, .276), (1.574, .99, .24)]), ("2", (1.75, .05), [(1.772, .93, .057), (1.762, .988, .08), (1.735, .975, .082), (1.714, .965, .055)])):
        disc(f, f"chives-{tag}-base", (x, .75, z), (.035, .025, .035))
        for i, (tx, ty, tz) in enumerate(tips, 1):
            stalk(f, f"chives-{tag}-blade-{i}", [(x, .75, z, .008), ((x + tx) / 2 + (tx - x) * .12, .75 + (ty - .75) * .55, (z + tz) / 2, .007), (tx, ty, tz, .005)], TE)
    disc(f, "thyme", (1.7, .755, -.245), (.135, .05, .105), steps=7)
    for i, centre in enumerate([(1.66, .8, -.27), (1.72, .806, -.22), (1.76, .796, -.275)], 1):
        disc(f, f"thyme-flower-{i}", centre, (.018, .014, .018), MU, e=.01)
    stalk(f, "vine-1", [(1.8, .74, -.1, .006), (1.9, .775, -.06, .006), (1.96, .8, -.18, .005)], TE)
    stalk(f, "vine-2", [(1.86, .74, -.03, .006), (1.94, .79, .06, .006), (1.985, .8, .13, .005)], TE)
    for i, (centre, r) in enumerate([((1.985, .808, -.2), .045), ((1.955, .803, -.15), .04), ((1.988, .808, .14), .042), ((1.955, .803, .09), .036), ((1.9, .782, -.07), .04)], 1):
        disc(f, f"nasturtium-leaf-{i}", centre, (r, .012, r), e=.01)
    disc(f, "nasturtium-flower", (1.93, .805, 0), (.026, .02, .026), OR, e=.02)
    drawn = decisions(
        ("A plank box as a mid-century print: courses alternating burnt orange and mustard between brown-black posts, the fresh top board cream, a dark and mustard cap; on burnt-orange earth teal lettuce discs with mustard hearts, two kale lollipops, chive fins, a thyme kidney and nasturtium pads.", "Ein Bohlenkasten als Druck der Fünfzigerjahre: Lagen abwechselnd gebranntorange und senfgelb zwischen braunschwarzen Pfosten, das frische oberste Brett cremefarben, eine dunkle und senfgelbe Abdeckung; auf gebranntoranger Erde petrolfarbene Salatscheiben mit senfgelben Herzen, zwei Grünkohl-Lutscher, Schnittlauch-Flossen, eine Thymian-Niere und Kapuzinerkresse-Teller."),
        ("Posts taper inwards from 90 mm under the cap to 62 mm at the ground; every long plank bows on its own, the third south plank 30 mm; kale crowns are three discs of 0.44, 0.32 and 0.2 m on a stem tapering from 44 to 28 mm.", "Pfosten verjüngen sich nach innen von 90 mm unter der Abdeckung auf 62 mm am Boden; jede lange Bohle baucht für sich aus, die dritte Südbohle 30 mm; Grünkohlkronen sind drei Scheiben von 0,44, 0,32 und 0,2 m auf einem Strunk, der sich von 44 auf 28 mm verjüngt."),
        ("Each lettuce is one disc with a heart, each kale three discs, each chive tuft four blades of 10 to 16 mm, the nasturtium two vines, five pads and one bloom; the splash zone is a brown-black band with a jagged top 12 mm thick, the polished stretch a cream plate, the opened mitre an 18 mm gap, checks three strokes, screws one mustard head per plank end.", "Jeder Salat ist eine Scheibe mit Herz, jeder Grünkohl drei Scheiben, jeder Schnittlauchhorst vier Halme von 10 bis 16 mm, die Kapuzinerkresse zwei Ranken, fünf Teller und eine Blüte; die Spritzzone ist ein braunschwarzes Band mit gezacktem Rand, 12 mm dick, die polierte Stelle eine cremefarbene Platte, die offene Gehrung ein Spalt von 18 mm, Risse drei Striche, Schrauben ein senfgelber Kopf je Bohlenende."),
        ("Grain lines, soil stipple, leaf midribs, the second screw of each plank end, membrane and vole mesh.", "Maserung, Erdpunktierung, Blattrippen, die zweite Schraube je Bohlenende, Noppenbahn und Wühlmausgitter."))
    modelled = decisions(
        ("The cut-out in the round: unlit spot colours, every drawn part one solid.", "Der Scherenschnitt im Raum: unbeleuchtete Schmuckfarben, jedes gezeichnete Teil ein Körper."),
        ("Planks and posts are boxy lofts with the bow and taper of the drawing, cap boards mitred plates.", "Bohlen und Pfosten sind kantige Lofts mit Ausbauchung und Verjüngung der Zeichnung, Abdeckbretter Platten auf Gehrung."),
        ("Leaves, hearts and blooms are ellipsoids, stems, blades and vines round lofts; the woody fill is a hidden mustard block under the earth.", "Blätter, Herzen und Blüten sind Ellipsoide, Strünke, Halme und Ranken runde Lofts; die holzige Füllung ist ein verdeckter senfgelber Block unter der Erde."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)
    f.slab("fill", "fill", [(.04, 0), (1.96, 0), (1.96, .3), (.04, .3)], -.458, .458, MU, WOODY, rank(1.96, .3, -.458))
    f.slab("soil", "soil", [(.04, .3), (1.96, .3), (1.96, .73), (.04, .73)], -.46, .46, OR, SOIL, rank(1.96, .73, -.46))
    for x, z, tag in ((0, -.5, "south-west"), (2, -.5, "south-east"), (0, .5, "north-west"), (2, .5, "north-east")):
        post(f, f"post-{tag}", x, z, [(0, .06), (.75, .09)])
    for k, (south, north, e) in enumerate([(-.512, .506, .063), (-.521, .516, .069), (-.53, .516, .075), (-.518, .514, .081), (-.508, .502, .087)], 1):
        y0, y1, ink = .15 * k - .15, .15 * k, MU if k % 2 == 0 else OR
        long_plank(f, f"board-south-{k}", [(e, -.5), (1.0, south), (2 - e, -.5)], -.46, y0, y1, CR if k == 5 else ink, FRESH if k == 5 else GREY, role="detail" if k == 5 else "body")
        long_plank(f, f"board-north-{k}", [(e, .5), (1.0, north), (2 - e, .5)], .46, y0, y1, ink, GREY)
        end_plank(f, f"board-west-{k}", 0, .04, e - .5, .5 - e, y0, y1, ink, GREY)
        end_plank(f, f"board-east-{k}", 1.96, 2, e - .5, .5 - e, y0, y1, ink, GREY)
    f.board("cap-south", "frame", [(-.02, -.52), (2.02, -.52), (1.87, -.37), (.13, -.37)], .75, .79, BB, GREY, rank(2.02, .79, -.52))
    f.board("cap-north", "frame", [(-.02, .52), (.13, .37), (1.87, .37), (2.02, .52)], .75, .79, BB, GREY, rank(2.02, .79, .37))
    f.board("cap-west", "frame", [(-.02, -.52), (.13, -.37), (.13, .37), (-.02, .52)], .75, .79, MU, GREY, rank(.13, .79, -.52, -.001))
    f.board("cap-east", "frame", [(2.02, -.49), (2.02, .52), (1.87, .37), (1.87, -.34)], .75, .79, MU, GREY, rank(2.02, .79, -.49, -.001))
    f.board("cap-polish", "frame", [(.72, -.52), (1.28, -.52), (1.23, -.4), (.78, -.4)], .765, .8, CR, GREY, rank(1.28, .8, -.52, .001), role="detail")
    f._loft("splash-zone", "frame", [f.section("frame", (x, h / 2, face - .001), h / 2, .015, 4, Y, Z) for x, h, face in ((.1, .06, -.5), (.6, .11, -.507), (1.1, .07, -.511), (1.6, .12, -.505), (1.9, .05, -.5))], BB, GREY, rank(1.9, .12, -.527, .01), "texture", kit.VIEWS, True, {})
    f.path("check-3", "frame", [(.7, .375, -.518, .01), (1.25, .39, -.52, .01)], BB, GREY, rank(1.3, .39, -.541, .02), role="texture", slender=True)
    for tag, x, z, r in (("a1", .3, -.2, .15), ("a2", .31, .02, .145), ("b1", .66, -.22, .14), ("b2", .65, 0, .16), ("b3", .67, .22, .135)):
        disc(f, f"lettuce-{tag}", (x, .77, z), (r, .04, r))
        disc(f, f"lettuce-{tag}-heart", (x, .815, z), (.058, .045, .058), MU, e=.01)
    stalk(f, "kale-1-stem", [(1.108, .7, -.156, .024), (1.11, .98, -.156, .016)], BB)
    disc(f, "kale-1-leaf-1", (1.12, .88, -.16), (.22, .06, .2), e=.01)
    disc(f, "kale-1-leaf-2", (1.12, 1.03, -.155), (.13, .1, .12), MU, e=.01)
    stalk(f, "kale-2-stem", [(1.23, .7, .185, .022), (1.225, .9, .185, .015)], BB)
    disc(f, "kale-2-leaf-1", (1.235, .86, .2), (.19, .055, .175), e=.01)
    disc(f, "kale-2-leaf-2", (1.21, .97, .185), (.105, .075, .1), MU, e=.01)
    stalk(f, "stake", [(1.138, .55, -.127, .014), (1.138, 1.15, -.127, .011)], MU, .02)
    for tag, (x, z), tips in (("1", (1.62, .24), [(1.652, .97, .25), (1.618, 1.03, .272), (1.578, .99, .24)]), ("2", (1.75, .05), [(1.778, .94, .057), (1.752, .988, .08), (1.716, .965, .055)])):
        for i, (tx, ty, tz) in enumerate(tips, 1):
            stalk(f, f"chives-{tag}-blade-{i}", [(x, .73, z, .016), (tx, ty, tz, .011)], TE)
    disc(f, "thyme", (1.7, .76, -.245), (.14, .055, .11))
    stalk(f, "vine", [(1.82, .74, -.08, .011), (1.92, .79, -.04, .011), (1.975, .805, .1, .011)], TE)
    for i, (centre, r) in enumerate([((1.98, .812, -.18), .06), ((1.985, .812, .13), .055), ((1.9, .79, -.06), .05)], 1):
        disc(f, f"nasturtium-leaf-{i}", centre, (r, .016, r), e=.01)
    drawn = decisions(
        ("The raised bed as a poster: five courses in two inks between dark posts, the cream fresh board, the two-ink cap, and on the earth five lettuce discs with hearts, two kale lollipops with a stake, chive fins, thyme and nasturtium.", "Das Hochbeet als Plakat: fünf Lagen in zwei Farben zwischen dunklen Pfosten, das cremefarbene frische Brett, die zweifarbige Abdeckung und auf der Erde fünf Salatscheiben mit Herzen, zwei Grünkohl-Lutscher mit Stab, Schnittlauch-Flossen, Thymian und Kapuzinerkresse."),
        ("Posts taper from 90 to 60 mm in one cut; planks bow through one middle station; stake 22 to 28 mm, stems 30 to 48 mm, chive blades 22 to 32 mm so they print.", "Pfosten verjüngen sich in einem Schnitt von 90 auf 60 mm; Bohlen bauchen über eine Mittelstation aus; Stab 22 bis 28 mm, Strünke 30 bis 48 mm, Schnittlauchhalme 22 bis 32 mm, damit sie drucken."),
        ("Against 1:50: each kale is two discs instead of three, each chive tuft three thick blades without a base, the nasturtium one vine with three pads of 100 to 120 mm; the splash zone has five stations and is 30 mm thick, three checks are one stroke of 20 mm, the opened mitre is a 30 mm gap, the polished plate 35 mm thick.", "Gegenüber 1:50: jeder Grünkohl hat zwei statt drei Scheiben, jeder Schnittlauchhorst drei dicke Halme ohne Fuss, die Kapuzinerkresse eine Ranke mit drei Tellern von 100 bis 120 mm; die Spritzzone hat fünf Stationen und ist 30 mm dick, aus drei Rissen wird ein Strich von 20 mm, die offene Gehrung ist ein Spalt von 30 mm, die polierte Platte 35 mm dick."),
        ("Screw heads, the lettuce stump, thyme flowers, the nasturtium bloom and what 1:50 already omits.", "Schraubenköpfe, der Salatstrunk, Thymianblüten, die Kapuzinerkresseblüte und was schon 1:50 weglässt."))
    modelled = decisions(
        ("The poster cut-out in the round, one solid per drawn part.", "Der Plakat-Scherenschnitt im Raum, ein Körper je gezeichnetem Teil."),
        ("Bow, taper and thickenings are the numbers of the drawing.", "Ausbauchung, Verjüngung und Verdickungen sind die Zahlen der Zeichnung."),
        ("Leaves and hearts are ellipsoids, stems, blades, stake and vine round lofts of 22 to 48 mm.", "Blätter und Herzen sind Ellipsoide, Strünke, Halme, Stab und Ranke runde Lofts von 22 bis 48 mm."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200)
    f.slab("soil", "soil", [(.04, 0), (1.96, 0), (1.96, .73), (.04, .73)], -.46, .46, OR, SOIL, rank(1.96, .73, -.46))
    for x, z, tag in ((0, -.5, "south-west"), (2, -.5, "south-east"), (0, .5, "north-west"), (2, .5, "north-east")):
        post(f, f"post-{tag}", x, z, [(0, .064), (.75, .09)])
    for k, (y0, y1, ink, e) in enumerate([(0, .3, OR, .069), (.3, .6, MU, .08), (.6, .75, OR, .087)], 1):
        long_plank(f, f"course-south-{k}", [(e, -.5), (1.0, -.52), (2 - e, -.5)], -.46, y0, y1, CR if k == 3 else ink, FRESH if k == 3 else GREY, role="detail" if k == 3 else "body")
        long_plank(f, f"course-north-{k}", [(e, .5), (1.0, .52), (2 - e, .5)], .46, y0, y1, ink, GREY)
        end_plank(f, f"course-west-{k}", 0, .05, e - .5, .5 - e, y0, y1, ink, GREY)
        end_plank(f, f"course-east-{k}", 1.95, 2, e - .5, .5 - e, y0, y1, ink, GREY)
    f.board("cap-south", "frame", [(-.02, -.52), (2.02, -.52), (1.87, -.37), (.13, -.37)], .74, .79, BB, GREY, rank(2.02, .79, -.52))
    f.board("cap-north", "frame", [(-.02, .52), (.13, .37), (1.87, .37), (2.02, .52)], .74, .79, BB, GREY, rank(2.02, .79, .37))
    f.board("cap-west", "frame", [(-.02, -.52), (.13, -.37), (.13, .37), (-.02, .52)], .74, .79, MU, GREY, rank(.13, .79, -.52, -.001))
    f.board("cap-east", "frame", [(2.02, -.52), (2.02, .52), (1.87, .37), (1.87, -.37)], .74, .79, MU, GREY, rank(2.02, .79, -.52, -.001))
    for tag, x, z, r in (("a1", .3, -.2, .16), ("a2", .31, .03, .155), ("b1", .67, -.23, .15), ("b2", .66, 0, .165), ("b3", .68, .23, .145)):
        disc(f, f"lettuce-{tag}", (x, .78, z), (r, .05, r))
    stalk(f, "kale-1-stem", [(1.11, .7, -.156, .026), (1.11, .95, -.156, .018)], BB)
    disc(f, "kale-1-crown", (1.12, .96, -.16), (.22, .13, .2), e=.01)
    stalk(f, "kale-2-stem", [(1.23, .7, .185, .025), (1.225, .88, .185, .018)], BB)
    disc(f, "kale-2-crown", (1.235, .89, .2), (.19, .11, .175), e=.01)
    stalk(f, "stake", [(1.14, .6, -.13, .02), (1.14, 1.15, -.13, .018)], MU, .02)
    stalk(f, "chives-1", [(1.62, .72, .24, .05), (1.62, 1.03, .25, .018)], TE)
    stalk(f, "chives-2", [(1.75, .72, .05, .045), (1.75, .99, .06, .018)], TE)
    disc(f, "thyme", (1.7, .765, -.245), (.14, .06, .11))
    disc(f, "nasturtium", (1.935, .8, -.02), (.085, .03, .19), e=.01)
    drawn = decisions(
        ("The raised bed as a stencil: three courses in two inks between dark posts, the top south course cream, the two-ink cap, five lettuce discs, two kale lollipops with the stake, two chive fins, thyme and one nasturtium pad on the east cap.", "Das Hochbeet als Schablone: drei Lagen in zwei Farben zwischen dunklen Pfosten, die oberste Südlage cremefarben, die zweifarbige Abdeckung, fünf Salatscheiben, zwei Grünkohl-Lutscher mit dem Stab, zwei Schnittlauch-Flossen, Thymian und ein Kapuzinerkresse-Teller auf der östlichen Abdeckung."),
        ("Posts taper from 90 to 64 mm; the long walls bow 20 mm as a whole; cap 50 mm and end planks 50 mm thick, stake 36 to 40 mm, stems 36 to 52 mm, chive fins from 100 down to 36 mm so they print.", "Pfosten verjüngen sich von 90 auf 64 mm; die Längswände bauchen als Ganzes 20 mm aus; Abdeckung 50 mm und Stirnbohlen 50 mm dick, Stab 36 bis 40 mm, Strünke 36 bis 52 mm, Schnittlauch-Flossen von 100 auf 36 mm, damit sie drucken."),
        ("Against 1:100: five planks are counted down to three courses of 300, 300 and 150 mm, lettuces lose their hearts and grow to 0.29 to 0.33 m, each kale is one disc on its stem, each chive tuft one fin, the nasturtium one pad of 0.38 m.", "Gegenüber 1:100: fünf Bohlen sind auf drei Lagen von 300, 300 und 150 mm heruntergezählt, Salate verlieren ihre Herzen und wachsen auf 0,29 bis 0,33 m, jeder Grünkohl ist eine Scheibe auf seinem Strunk, jeder Schnittlauchhorst eine Flosse, die Kapuzinerkresse ein Teller von 0,38 m."),
        ("The woody fill, splash zone, check, polished stretch, opened mitre, vine and what 1:100 already omits.", "Die holzige Füllung, Spritzzone, Riss, polierte Stelle, offene Gehrung, Ranke und was schon 1:100 weglässt."))
    modelled = decisions(
        ("The stencil in the round, one solid per drawn part.", "Die Schablone im Raum, ein Körper je gezeichnetem Teil."),
        ("Courses, taper and thickenings are the numbers of the drawing.", "Lagen, Verjüngung und Verdickungen sind die Zahlen der Zeichnung."),
        ("Leaf discs are ellipsoids, stems, stake and fins round lofts; the earth is one block down to the ground.", "Laubscheiben sind Ellipsoide, Strünke, Stab und Flossen runde Lofts; die Erde ist ein Block bis zum Boden."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    f.slab("box", "frame", [(0, 0), (2, 0), (2, .69), (0, .69)], -.5, .5, OR, GREY, rank(2, .69, -.5))
    f.slab("fresh-course", "frame", [(-.02, .45), (2.02, .45), (2.02, .69), (-.02, .69)], -.52, -.42, CR, FRESH, rank(2.02, .69, -.52, .001), role="detail")
    f.slab("soil", "soil", [(.13, .3), (1.87, .3), (1.87, .73), (.13, .73)], -.37, .37, OR, SOIL, rank(1.87, .73, -.37))
    f.board("cap-south", "frame", [(-.02, -.52), (2.02, -.52), (1.87, -.37), (.13, -.37)], .69, .79, BB, GREY, rank(2.02, .79, -.52))
    f.board("cap-north", "frame", [(-.02, .52), (.13, .37), (1.87, .37), (2.02, .52)], .69, .79, BB, GREY, rank(2.02, .79, .37))
    f.board("cap-west", "frame", [(-.02, -.52), (.13, -.37), (.13, .37), (-.02, .52)], .69, .79, BB, GREY, rank(.13, .79, -.52, -.001))
    f.board("cap-east", "frame", [(2.02, -.52), (2.02, .52), (1.87, .37), (1.87, -.37)], .69, .79, BB, GREY, rank(2.02, .79, -.52, -.001))
    disc(f, "lettuce-a", (.32, .84, -.09), (.17, .12, .28))
    disc(f, "lettuce-b", (.68, .85, 0), (.17, .13, .34))
    stalk(f, "kale-stem", [(1.16, .7, -.02, .05), (1.16, .95, -.02, .04)], BB)
    disc(f, "kale-crown", (1.17, .97, -.02), (.24, .18, .33), e=.01)
    disc(f, "herbs", (1.72, .85, 0), (.15, .14, .3))
    drawn = decisions(
        ("The raised bed as a pictogram: a burnt-orange box under a brown-black cap with the cream fresh course on the south side, two lettuce discs, one kale lollipop and one herb disc in teal.", "Das Hochbeet als Piktogramm: ein gebranntoranger Kasten unter einer braunschwarzen Abdeckung mit der cremefarbenen frischen Lage an der Südseite, zwei Salatscheiben, ein Grünkohl-Lutscher und eine Kräuterscheibe in Petrol."),
        ("The cap is drawn 100 mm thick, the fresh course 240 mm high, 100 mm deep and 20 mm proud of the box, the kale stem 80 to 100 mm; lettuces stand 0.2 m over the cap, twice their real height, as the realistic drawing of this scale widens them.", "Die Abdeckung ist 100 mm dick gezeichnet, die frische Lage 240 mm hoch, 100 mm tief und 20 mm vor dem Kasten, der Grünkohlstrunk 80 bis 100 mm; Salate stehen 0,2 m über der Abdeckung, doppelt so hoch wie in Wirklichkeit, wie die realistische Zeichnung dieses Massstabs sie verbreitert."),
        ("Against 1:200: courses and posts are one box, five lettuces two discs along their rows, two kale plants one lollipop reaching 1.15 m, chives, thyme and nasturtium one herb disc; the cap takes one ink.", "Gegenüber 1:200: Lagen und Pfosten sind ein Kasten, fünf Salate zwei Scheiben längs ihrer Reihen, zwei Grünkohlpflanzen ein Lutscher bis 1,15 m, Schnittlauch, Thymian und Kapuzinerkresse eine Kräuterscheibe; die Abdeckung erhält eine Farbe."),
        ("The bow, the mustard ink, the stake and what 1:200 already omits.", "Die Ausbauchung, die senfgelbe Farbe, der Stab und was schon 1:200 weglässt."))
    modelled = decisions(
        ("The pictogram in the round, one solid per drawn part.", "Das Piktogramm im Raum, ein Körper je gezeichnetem Teil."),
        ("The widened sizes of the drawing.", "Die verbreiterten Masse der Zeichnung."),
        ("Box, course and earth are plates, the cap four mitred plates, plants four ellipsoids and one turned stem.", "Kasten, Lage und Erde sind Platten, die Abdeckung vier Platten auf Gehrung, Pflanzen vier Ellipsoide und ein Strunk."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
