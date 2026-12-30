"""🎼️ Retro: used concert zither in its open case on a zither table, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-zither.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-zither", "🪑️objects/used-zither"
TOP, MAPLE, BARE, ROSE, STRING, NICKEL, PLYWOOD, SCUFF, VELVET, SPRUCE, BEECH, PAPER = "spruce-top-aged", "maple-lacquered", "spruce-bare-worn", "rosewood-fretted", "string-steel", "nickel-steel", "covered-plywood", "leathercloth-scuffed", "velvet-lining", "spruce-table", "beech-frame", "sticker-paper"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used concert zither: a mustard table top with cut corners on brown-black legs that taper and splay to the floor, with burnt-orange aprons arched like a boomerang; a brown-black case lined in teal with a burnt-orange handle and cream fittings, its lid standing behind; in it the zither with a burnt-orange body, a mustard soundboard with the bulge on the far side, a brown-black fretboard with cream frets, cream treble and burnt-orange bass strings, a dark sound hole and a cream pin block. Worn lacquer, grooved frets, scuffed corners, the yellowed label and the worn table edge are parts in the other ink.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Konzertzither gezeichnet: eine senfgelbe Tischplatte mit gebrochenen Ecken auf braunschwarzen Beinen, die sich zum Boden verjüngen und spreizen, mit gebranntorangen, wie ein Bumerang gebogenen Zargen; ein braunschwarzer, petrol ausgeschlagener Koffer mit gebranntorangem Griff und cremefarbenen Beschlägen, dessen Deckel dahinter steht; darin die Zither mit gebranntorangem Korpus, senfgelber Decke mit der Ausbuchtung auf der fernen Seite, braunschwarzem Griffbrett mit cremefarbenen Bünden, cremefarbenen Diskant- und gebranntorangen Basssaiten, dunklem Schallloch und cremefarbenem Wirbelstock. Abgegriffener Lack, eingekerbte Bünde, abgestossene Ecken, das vergilbte Etikett und die abgewetzte Tischkante sind Teile in der anderen Farbe."}
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
ZX, ZY, ZZ = -.3, .705, -.078


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def plate(f, id, bone, outline, y0, y1, ink, material, role="body", **kw):
    """🍽️ A level plate: plan outline (x, z) in world rest metres between two heights."""
    o = f.rest[bone]["o"]
    f.board(id, bone, [(x - o[0], z - o[2]) for x, z in outline], y0 - o[1], y1 - o[1], ink, material, order(min(p[1] for p in outline), max(p[0] for p in outline), y1), role=role, **kw)


def on(outline):
    """🎻️ A plan outline given on the zither (metres from its head end, metres from its middle line) as world rest points."""
    return [(ZX + a, ZZ + b) for a, b in outline]


def deep(f, id, bone, stations, ink, material, role="body", **kw):
    """🗄️ A body through sections that face the side elevation: (z, x, y, half width, half height, squareness), front first."""
    sections = [f.section(bone, (x, y, z), a, b, n, X, Y) for z, x, y, a, b, n in stations]
    f._loft(id, bone, sections, ink, material, order(stations[0][0], max(s[1] + s[3] for s in stations), max(s[2] + s[4] for s in stations)), role, kit.VIEWS, True, kw)


def wide(f, id, bone, stations, ink, material, role="body", **kw):
    """📏️ A body through upright sections along the table: (x, y, z, half height, half depth, squareness)."""
    sections = [f.section(bone, (x, y, z), b, c, n, Y, Z) for x, y, z, b, c, n in stations]
    f._loft(id, bone, sections, ink, material, order(min(s[2] - s[4] for s in stations), stations[-1][0], max(s[1] + s[3] for s in stations)), role, kit.VIEWS, True, kw)


def tall(f, id, bone, stations, ink, material, role="body", **kw):
    """🗼️ A body through level sections: (y, x, z, half length, half depth, squareness), lowest first."""
    sections = [f.section(bone, (x, y, z), c, a, n, Z, X) for y, x, z, a, c, n in stations]
    f._loft(id, bone, sections, ink, material, order(min(s[2] - s[4] for s in stations), max(s[1] + s[3] for s in stations), stations[-1][0]), role, kit.VIEWS, True, kw)


def bar(f, id, bone, stations, ink, material, role="body", n=2, **kw):
    """🪈️ A bar through world points (x, y, z, radius)."""
    f.path(id, bone, stations, ink, material, order(min(s[2] - s[3] for s in stations), max(s[0] + s[3] for s in stations), max(s[1] + s[3] for s in stations)), role=role, n=n, **kw)


def bead(f, id, bone, centre, radii, ink, material, role="body", **kw):
    """🔘️ A lens or ball: centre and radii ahead, up and across."""
    f.orb(id, bone, centre, radii, ink, material, order(centre[2] - radii[2], centre[0] + radii[0], centre[1] + radii[1]), role=role, **kw)


def lid(f, id, stations, ink, material, role="body", **kw):
    """🧳️ A part of the lid in its own frame: (along the hinge, up the lid, half height, half thickness, squareness, off the open face)."""
    f.limb(id, "lid", stations, ink, material, order(.142 + .99 * min(s[5] - s[3] for s in stations), -.33 + stations[-1][0], .75 + .99 * max(s[1] + s[2] for s in stations)), role=role, **kw)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    plate(f, "table-top", "table", [(-.4, -.225), (-.375, -.25), (.375, -.25), (.4, -.225), (.4, .225), (.375, .25), (-.375, .25), (-.4, .225)], .658, .68, MU, SPRUCE)
    for i, (sx, sz) in enumerate([(-1, -1), (1, -1), (-1, 1), (1, 1)]):
        tall(f, f"leg-{i + 1}", "table", [(0, sx * .358, sz * .208, .012, .012, 6), (.658, sx * .35, sz * .2, .02, .02, 6)], BB, BEECH)
    arch = [(-.33, .658), (.33, .658), (.33, .578), (.305, .578), (.25, .6), (.15, .614), (-.15, .614), (-.25, .6), (-.305, .578), (-.33, .578)]
    f.slab("apron-front", "table", arch, -.21, -.19, OR, BEECH, order(-.21, .33, .658))
    f.slab("apron-back", "table", arch, .19, .21, OR, BEECH, order(.19, .33, .658))
    deep(f, "apron-left", "table", [(-.18, -.35, .628, .01, .03, 8), (.18, -.35, .628, .01, .03, 8)], OR, BEECH)
    deep(f, "apron-right", "table", [(-.18, .35, .628, .01, .03, 8), (.18, .35, .628, .01, .03, 8)], OR, BEECH)
    plate(f, "table-wear", "table", [(-.31, -.246), (.29, -.246), (.31, -.225), (.27, -.186), (-.05, -.178), (-.29, -.19)], .68, .681, CR, BARE)
    plate(f, "shell-bottom", "case", [(-.33, -.206), (-.318, -.218), (.318, -.218), (.33, -.206), (.33, .13), (.318, .142), (-.318, .142), (-.33, .13)], .68, .685, BB, PLYWOOD)
    wide(f, "shell-wall-front", "case", [(-.33, .7175, -.213, .0325, .005, 10), (.33, .7175, -.213, .0325, .005, 10)], BB, PLYWOOD)
    wide(f, "shell-wall-back", "case", [(-.33, .7175, .137, .0325, .005, 10), (.33, .7175, .137, .0325, .005, 10)], BB, PLYWOOD)
    deep(f, "shell-wall-left", "case", [(-.208, -.325, .7175, .005, .0325, 10), (.132, -.325, .7175, .005, .0325, 10)], BB, PLYWOOD)
    deep(f, "shell-wall-right", "case", [(-.208, .325, .7175, .005, .0325, 10), (.132, .325, .7175, .005, .0325, 10)], BB, PLYWOOD)
    plate(f, "lining-bed", "case", [(-.32, -.208), (.32, -.208), (.32, .132), (-.32, .132)], .685, .693, TE, VELVET)
    deep(f, "divider", "case", [(-.208, .274, .7165, .006, .0235, 8), (.132, .274, .7165, .006, .0235, 8)], TE, VELVET)
    plate(f, "handle", "case", [(-.066, -.218), (-.046, -.25), (.046, -.25), (.066, -.218), (.049, -.218), (.037, -.238), (-.037, -.238), (-.049, -.218)], .705, .725, OR, PLYWOOD)
    for i, x in enumerate([-.19, .19]):
        deep(f, f"latch-{i + 1}", "case", [(-.226, x, .736, .011, .014, 3), (-.218, x, .736, .015, .014, 6)], CR, NICKEL, role="detail")
        deep(f, f"hinge-{i + 1}", "case", [(.142, x * 1.1, .742, .02, .008, 6), (.15, x * 1.1, .742, .02, .008, 6)], CR, NICKEL, role="detail")
    for i, (sx, z, hy, hz) in enumerate([(-1, -.186, .024, .03), (1, -.19, .02, .026), (-1, .11, .018, .028), (1, .106, .025, .032)]):
        stations = [(sx * .33, .706, z, hy, hz, 3), (sx * .332, .706, z, hy * .8, hz * .8, 3)]
        wide(f, f"scuff-{i + 1}", "case", stations if sx > 0 else stations[::-1], MU, SCUFF, slender=True)
    lid(f, "lid-top", [(0, .18, .18, .005, 12, .035), (.66, .18, .18, .005, 12, .035)], BB, PLYWOOD)
    lid(f, "lid-wall-hinge", [(0, .006, .006, .015, 8, .015), (.66, .006, .006, .015, 8, .015)], BB, PLYWOOD)
    lid(f, "lid-wall-edge", [(0, .354, .006, .015, 8, .015), (.66, .354, .006, .015, 8, .015)], BB, PLYWOOD)
    lid(f, "lid-wall-left", [(0, .18, .168, .015, 8, .015), (.012, .18, .168, .015, 8, .015)], BB, PLYWOOD)
    lid(f, "lid-wall-right", [(.648, .18, .168, .015, 8, .015), (.66, .18, .168, .015, 8, .015)], BB, PLYWOOD)
    lid(f, "lid-lining", [(.012, .18, .168, .003, 10, .027), (.648, .18, .168, .003, 10, .027)], TE, VELVET)
    lid(f, "price-label", [(.498, .262, .03, .001, 10, .023), (.584, .27, .03, .001, 10, .023)], MU, PAPER, slender=True)
    for i, u in enumerate([.125, .505]):
        lid(f, f"catch-{i + 1}", [(u, .364, .004, .01, 6, .01), (u + .03, .364, .004, .01, 6, .01)], CR, NICKEL, role="detail")
    outline = [(.012, -.13), (.548, -.13), (.56, -.118), (.56, -.05), (.505, .118), (.49, .13), (.405, .13), (.37, .137), (.335, .153), (.295, .166), (.25, .17), (.205, .166), (.165, .153), (.13, .137), (.095, .13), (.012, .13), (0, .118), (0, -.118)]
    plate(f, "zither-body", "zither", on(outline), ZY, ZY + .039, OR, MAPLE)
    plate(f, "zither-top", "zither", on(outline), ZY + .039, ZY + .043, MU, TOP)
    for i, (a, b) in enumerate([(.045, -.1), (.045, .1), (.515, -.085)]):
        tall(f, f"foot-{i + 1}", "zither", [(ZY - .012, ZX + a, ZZ + b, .006, .006, 2), (ZY, ZX + a, ZZ + b, .008, .008, 2)], CR, NICKEL)
    plate(f, "fretboard", "zither", on([(.028, -.126), (.445, -.126), (.445, -.079), (.028, -.074)]), ZY + .043, ZY + .051, BB, ROSE)
    plate(f, "fret-wear", "zither", on([(.058, -.11), (.09, -.122), (.17, -.122), (.2, -.112), (.17, -.098), (.09, -.096)]), ZY + .051, ZY + .0518, MU, ROSE)
    for i, a in enumerate([.054, .077, .098, .138, .173, .204, .245, .279]):
        wide(f, f"fret-{i + 1}", "zither", [(ZX + a - .002, ZY + .0518, ZZ - .101, .0012, .023, 4), (ZX + a + .002, ZY + .0518, ZZ - .101, .0012, .023, 4)], CR, NICKEL, slender=True)
    plate(f, "tuner-plate", "zither", on([(0, -.126), (.028, -.126), (.028, -.074), (0, -.074)]), ZY + .043, ZY + .051, CR, NICKEL)
    for i, b in enumerate([-.118, -.109, -.1, -.091, -.082]):
        bead(f, f"tuner-button-{i + 1}", "zither", (ZX - .008, ZY + .036, ZZ + b), (.008, .005, .0038), CR, NICKEL, steps=5)
    plate(f, "melody-bridge", "zither", on([(.458, -.126), (.47, -.126), (.47, -.076), (.458, -.076)]), ZY + .043, ZY + .053, BB, ROSE)
    plate(f, "hitch-bridge", "zither", on([(.044, -.068), (.056, -.068), (.056, .123), (.044, .123)]), ZY + .043, ZY + .053, BB, ROSE)
    plate(f, "pin-bridge", "zither", on([(.491, -.066), (.502, -.066), (.44, .121), (.429, .121)]), ZY + .043, ZY + .053, BB, ROSE)
    plate(f, "pin-block", "zither", on([(.488, -.126), (.554, -.126), (.554, -.054), (.498, .118), (.466, .118), (.524, -.066), (.488, -.074)]), ZY + .043, ZY + .058, CR, NICKEL)
    for i, (a, b) in enumerate([(.54, -.1), (.538, -.07), (.53, -.04), (.52, -.01), (.51, .02), (.5, .05), (.49, .08)]):
        bead(f, f"pin-{i + 1}", "zither", (ZX + a, ZY + .058, ZZ + b), (.005, .003, .005), BB, NICKEL, steps=5)
    for i, b in enumerate([-.118, -.1, -.082]):
        bar(f, f"melody-string-{i + 1}", "zither", [(ZX + .014, ZY + .0545, ZZ + b, .0018), (ZX + .49, ZY + .0545, ZZ + b, .0018)], CR, STRING, slender=True)
    for i, (b, a) in enumerate([(-.062, .495), (-.042, .488), (-.022, .481), (-.002, .475), (.018, .468), (.038, .462), (.058, .455), (.078, .448), (.098, .442), (.118, .435)]):
        bar(f, f"free-string-{i + 1}", "zither", [(ZX + .05, ZY + .0545, ZZ + b, .0018), (ZX + a, ZY + .0545, ZZ + b, .0018)], CR if i < 6 else OR, STRING, slender=True)
    bead(f, "sound-hole", "zither", (ZX + .27, ZY + .0435, ZZ + .035), (.035, .0015, .035), BB, TOP)
    bead(f, "worn-top", "zither", (ZX + .42, ZY + .0435, ZZ - .038), (.042, .001, .03), CR, BARE)
    deep(f, "worn-edge", "zither", [(ZZ - .1315, ZX + .42, ZY + .029, .12, .013, 3), (ZZ - .13, ZX + .42, ZY + .029, .12, .013, 3)], CR, BARE, slender=True)
    bead(f, "ring-plectrum", "ring", (.3, .715, -.178), (.004, .012, .012), CR, NICKEL, steps=5)
    bar(f, "ring-spike", "ring", [(.3, .7045, -.178, .004), (.3, .694, -.178, .001)], CR, NICKEL, slender=True)
    drawn = decisions(
        ("A music room in print: a mustard table top with cut corners on brown-black legs that taper and splay, burnt-orange aprons arched like a boomerang; on it the brown-black case lined in teal, with a burnt-orange handle, cream latches and hinges and the lid standing behind as a teal field in a dark frame; in the bed the zither, a burnt-orange body under a mustard soundboard with the bulge on the far side and the oblique pin end, a brown-black fretboard with cream frets, cream treble and burnt-orange bass strings, a dark sound hole, a cream pin block with dark pins; the cream ring plectrum in the side compartment.", "Ein Musikzimmer im Druck: eine senfgelbe Tischplatte mit gebrochenen Ecken auf braunschwarzen Beinen, die sich verjüngen und spreizen, gebranntorange Zargen, gebogen wie ein Bumerang; darauf der braunschwarze, petrol ausgeschlagene Koffer mit gebranntorangem Griff, cremefarbenen Schlössern und Scharnieren und dem dahinter stehenden Deckel als petrolfarbenes Feld im dunklen Rahmen; im Bett die Zither, ein gebranntoranger Korpus unter senfgelber Decke mit der Ausbuchtung auf der fernen Seite und dem schrägen Wirbelende, ein braunschwarzes Griffbrett mit cremefarbenen Bünden, cremefarbene Diskant- und gebranntorange Basssaiten, ein dunkles Schallloch, ein cremefarbener Wirbelstock mit dunklen Wirbeln; der cremefarbene Zitherring im Seitenfach."),
        ("Envelope 0.80 x 0.50 x 1.114 m. Legs taper from 40 mm under the top to 24 mm at the floor and splay 8 mm outwards (realistic 40 mm, straight); front and back aprons are 80 mm at the legs and 44 mm in the middle; the case walls are 10 mm instead of 5 mm; the fretboard narrows from 52 to 47 mm; strings are 3.6 mm bars instead of 0.6 mm wire.", "Hüllmass 0,80 x 0,50 x 1,114 m. Die Beine verjüngen sich von 40 mm unter der Platte auf 24 mm am Boden und spreizen 8 mm nach aussen (realistisch 40 mm, gerade); vordere und hintere Zarge messen 80 mm an den Beinen und 44 mm in der Mitte; die Kofferwände sind 10 mm statt 5 mm stark; das Griffbrett wird von 52 auf 47 mm schmaler; die Saiten sind 3,6 mm starke Stäbe statt 0,6 mm Draht."),
        ("Strings are counted down from 5 + 29 to 3 + 10, the last four as wound bass strings in burnt orange; the 29 frets to 8 cream bars at their true places; the 29 tuning pins to 7 dark dots on a cream block. Traces of use are parts in the other ink: the bare patch under the wrist is a cream lens of 84 x 60 mm, the worn front edge a cream strip, the grooved first frets a mustard lens on the fretboard, the foot marks one cream band along the front of the table, the four scuffed case corners mustard lenses, the yellowed price label a mustard plate in the lid.", "Die Saiten sind von 5 + 29 auf 3 + 10 reduziert, die letzten vier als umsponnene Basssaiten in Gebranntorange; die 29 Bünde auf 8 cremefarbene Stäbe an ihren wahren Stellen; die 29 Wirbel auf 7 dunkle Punkte auf einem cremefarbenen Block. Gebrauchsspuren sind Teile in der anderen Farbe: die blanke Stelle unter dem Handgelenk ist eine cremefarbene Linse von 84 x 60 mm, die abgegriffene Vorderkante ein cremefarbener Streifen, die eingekerbten ersten Bünde eine senfgelbe Linse auf dem Griffbrett, die Fussspuren ein cremefarbenes Band entlang der Tischvorderkante, die vier abgestossenen Kofferecken senfgelbe Linsen, das vergilbte Preisetikett eine senfgelbe Platte im Deckel."),
        ("The rosette of the sound hole, bar bracing, hitch pins, worm gears, screws, the stay of the lid, the stitching of the handle.", "Die Rosette des Schalllochs, Beleistung, Anhängestifte, Schneckengetriebe, Schrauben, der Deckelhalter, die Naht des Griffs."))
    modelled = decisions(
        ("The same cut-out in the round: 85 unlit solids on table, case, lid, zither and ring, so the lid closes, the case is carried and the zither lies on the table to be played.", "Derselbe Scherenschnitt als Körper: 85 unbeleuchtete Volumen an Tisch, Koffer, Deckel, Zither und Ring, so dass der Deckel schliesst, der Koffer getragen wird und die Zither zum Spielen auf dem Tisch liegt."),
        ("Table top, case bottom, bed, handle, zither body, soundboard, fretboard, bridges and pin block are plan outlines pushed upwards; legs, walls, aprons and lid parts are boxy lofts; strings are bars, buttons, pins, sound hole and worn patch lenses.", "Tischplatte, Kofferboden, Bett, Griff, Zitherkorpus, Decke, Griffbrett, Stege und Wirbelstock sind nach oben geschobene Grundrissumrisse; Beine, Wände, Zargen und Deckelteile sind kantige Lofts; die Saiten sind Stäbe, Knöpfe, Wirbel, Schallloch und blanke Stelle Linsen."),
        ("Case and lid are hollow: a bottom or top panel with four walls and a lining; wear marks, label and scuffs stand 1 to 2 mm proud; strings, frets and the ring spike are slender.", "Koffer und Deckel sind hohl: ein Boden oder Deckelblatt mit vier Wänden und einem Futter; Abriebstellen, Etikett und Schürfstellen stehen 1 bis 2 mm vor; Saiten, Bünde und der Ringdorn sind schlank."),
        ("Everything the drawing of this scale omits; hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Hände sind nur Lasten."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    plate(f, "table-top", "table", [(-.4, -.22), (-.37, -.25), (.37, -.25), (.4, -.22), (.4, .22), (.37, .25), (-.37, .25), (-.4, .22)], .658, .68, MU, SPRUCE)
    for i, (sx, sz) in enumerate([(-1, -1), (1, -1), (-1, 1), (1, 1)]):
        tall(f, f"leg-{i + 1}", "table", [(0, sx * .358, sz * .208, .012, .012, 6), (.658, sx * .35, sz * .2, .02, .02, 6)], BB, BEECH)
    arch = [(-.33, .658), (.33, .658), (.33, .578), (.3, .578), (.2, .612), (-.2, .612), (-.3, .578), (-.33, .578)]
    f.slab("apron-front", "table", arch, -.21, -.19, OR, BEECH, order(-.21, .33, .658))
    f.slab("apron-back", "table", arch, .19, .21, OR, BEECH, order(.19, .33, .658))
    deep(f, "apron-left", "table", [(-.18, -.35, .628, .01, .03, 8), (.18, -.35, .628, .01, .03, 8)], OR, BEECH)
    deep(f, "apron-right", "table", [(-.18, .35, .628, .01, .03, 8), (.18, .35, .628, .01, .03, 8)], OR, BEECH)
    plate(f, "table-wear", "table", [(-.31, -.247), (.3, -.247), (.28, -.18), (-.29, -.185)], .68, .682, CR, BARE)
    plate(f, "shell-bottom", "case", [(-.33, -.218), (.33, -.218), (.33, .142), (-.33, .142)], .68, .685, BB, PLYWOOD)
    wide(f, "shell-wall-front", "case", [(-.33, .7175, -.211, .0325, .007, 10), (.33, .7175, -.211, .0325, .007, 10)], BB, PLYWOOD)
    wide(f, "shell-wall-back", "case", [(-.33, .7175, .135, .0325, .007, 10), (.33, .7175, .135, .0325, .007, 10)], BB, PLYWOOD)
    deep(f, "shell-wall-left", "case", [(-.204, -.323, .7175, .007, .0325, 10), (.128, -.323, .7175, .007, .0325, 10)], BB, PLYWOOD)
    deep(f, "shell-wall-right", "case", [(-.204, .323, .7175, .007, .0325, 10), (.128, .323, .7175, .007, .0325, 10)], BB, PLYWOOD)
    plate(f, "lining-bed", "case", [(-.316, -.204), (.316, -.204), (.316, .128), (-.316, .128)], .685, .693, TE, VELVET)
    deep(f, "divider", "case", [(-.204, .274, .7165, .01, .0235, 8), (.128, .274, .7165, .01, .0235, 8)], TE, VELVET)
    plate(f, "handle", "case", [(-.07, -.218), (-.048, -.25), (.048, -.25), (.07, -.218), (.046, -.218), (.034, -.232), (-.034, -.232), (-.046, -.218)], .7, .73, OR, PLYWOOD)
    for i, x in enumerate([-.19, .19]):
        deep(f, f"latch-{i + 1}", "case", [(-.228, x, .732, .018, .018, 6), (-.218, x, .732, .018, .018, 6)], CR, NICKEL, role="detail")
        deep(f, f"hinge-{i + 1}", "case", [(.142, x * 1.1, .738, .025, .012, 6), (.152, x * 1.1, .738, .025, .012, 6)], CR, NICKEL, role="detail")
    wide(f, "scuff-1", "case", [(-.333, .716, -.18, .028, .036, 3), (-.33, .716, -.18, .034, .042, 3)], MU, SCUFF, slender=True)
    wide(f, "scuff-2", "case", [(.33, .716, .1, .034, .042, 3), (.333, .716, .1, .028, .036, 3)], MU, SCUFF, slender=True)
    lid(f, "lid-top", [(0, .18, .18, .005, 12, .035), (.66, .18, .18, .005, 12, .035)], BB, PLYWOOD)
    lid(f, "lid-wall-hinge", [(0, .008, .008, .015, 8, .015), (.66, .008, .008, .015, 8, .015)], BB, PLYWOOD)
    lid(f, "lid-wall-edge", [(0, .352, .008, .015, 8, .015), (.66, .352, .008, .015, 8, .015)], BB, PLYWOOD)
    lid(f, "lid-wall-left", [(0, .18, .164, .015, 8, .015), (.016, .18, .164, .015, 8, .015)], BB, PLYWOOD)
    lid(f, "lid-wall-right", [(.644, .18, .164, .015, 8, .015), (.66, .18, .164, .015, 8, .015)], BB, PLYWOOD)
    lid(f, "lid-lining", [(.016, .18, .164, .003, 10, .027), (.644, .18, .164, .003, 10, .027)], TE, VELVET)
    lid(f, "price-label", [(.48, .265, .04, .0015, 10, .0225), (.6, .265, .04, .0015, 10, .0225)], MU, PAPER, slender=True)
    for i, u in enumerate([.12, .5]):
        lid(f, f"catch-{i + 1}", [(u, .364, .004, .012, 6, .012), (u + .04, .364, .004, .012, 6, .012)], CR, NICKEL, role="detail")
    outline = [(0, -.13), (.56, -.13), (.56, -.05), (.495, .13), (.38, .13), (.33, .155), (.25, .17), (.17, .155), (.12, .13), (0, .13)]
    plate(f, "zither-body", "zither", on(outline), ZY - .012, ZY + .039, OR, MAPLE)
    plate(f, "zither-top", "zither", on(outline), ZY + .039, ZY + .043, MU, TOP)
    plate(f, "fretboard", "zither", on([(.03, -.126), (.445, -.126), (.445, -.078), (.03, -.074)]), ZY + .043, ZY + .051, BB, ROSE)
    plate(f, "fret-wear", "zither", on([(.06, -.11), (.1, -.122), (.2, -.112), (.1, -.096)]), ZY + .051, ZY + .0518, MU, ROSE)
    for i, a in enumerate([.077, .138, .204, .279]):
        wide(f, f"fret-{i + 1}", "zither", [(ZX + a - .005, ZY + .0518, ZZ - .101, .0015, .023, 4), (ZX + a + .005, ZY + .0518, ZZ - .101, .0015, .023, 4)], CR, NICKEL, slender=True)
    plate(f, "tuner-head", "zither", on([(-.016, -.122), (.03, -.126), (.03, -.074), (-.016, -.078)]), ZY + .03, ZY + .051, CR, NICKEL)
    plate(f, "hitch-bridge", "zither", on([(.04, -.068), (.058, -.068), (.058, .123), (.04, .123)]), ZY + .043, ZY + .053, BB, ROSE)
    plate(f, "pin-bridge", "zither", on([(.486, -.066), (.504, -.066), (.442, .121), (.424, .121)]), ZY + .043, ZY + .053, BB, ROSE)
    plate(f, "pin-block", "zither", on([(.486, -.128), (.558, -.128), (.558, -.052), (.494, .126), (.462, .126), (.524, -.066), (.486, -.074)]), ZY + .043, ZY + .058, CR, NICKEL)
    for i, (a, b) in enumerate([(.54, -.09), (.532, -.04), (.515, .01), (.498, .06)]):
        bead(f, f"pin-{i + 1}", "zither", (ZX + a, ZY + .058, ZZ + b), (.008, .004, .008), BB, NICKEL, steps=5)
    for i, b in enumerate([-.112, -.088]):
        bar(f, f"melody-string-{i + 1}", "zither", [(ZX + .03, ZY + .055, ZZ + b, .003), (ZX + .49, ZY + .055, ZZ + b, .003)], CR, STRING, slender=True)
    for i, (b, a) in enumerate([(-.05, .49), (-.01, .477), (.03, .464), (.07, .45), (.11, .437)]):
        bar(f, f"free-string-{i + 1}", "zither", [(ZX + .05, ZY + .055, ZZ + b, .003), (ZX + a, ZY + .055, ZZ + b, .003)], CR if i < 3 else OR, STRING, slender=True)
    bead(f, "sound-hole", "zither", (ZX + .27, ZY + .044, ZZ + .035), (.036, .002, .036), BB, TOP, steps=5)
    bead(f, "worn-top", "zither", (ZX + .42, ZY + .044, ZZ - .04), (.046, .0015, .034), CR, BARE, steps=5)
    deep(f, "worn-edge", "zither", [(ZZ - .132, ZX + .42, ZY + .026, .14, .016, 3), (ZZ - .13, ZX + .42, ZY + .026, .14, .016, 3)], CR, BARE, slender=True)
    bead(f, "ring-plectrum", "ring", (.3, .711, -.178), (.008, .016, .016), CR, NICKEL, steps=5)
    drawn = decisions(
        ("Poster cut: the mustard table on dark tapered legs with arched burnt-orange aprons, the dark case lined in teal with its burnt-orange handle and cream fittings, the lid as a teal field in a dark frame with the mustard label, the zither with mustard soundboard, dark fretboard, seven strings in cream and burnt orange, sound hole and cream pin block.", "Plakatschnitt: der senfgelbe Tisch auf dunklen verjüngten Beinen mit gebogenen gebranntorangen Zargen, der dunkle, petrol ausgeschlagene Koffer mit gebranntorangem Griff und cremefarbenen Beschlägen, der Deckel als petrolfarbenes Feld im dunklen Rahmen mit dem senfgelben Etikett, die Zither mit senfgelber Decke, dunklem Griffbrett, sieben Saiten in Creme und Gebranntorange, Schallloch und cremefarbenem Wirbelstock."),
        ("Envelope 0.80 x 0.50 x 1.114 m. Legs taper from 40 to 24 mm, the least that prints; case and lid walls are 14 and 16 mm instead of 5 mm, the divider 20 mm; strings are 6 mm bars, frets 10 mm bars, pins dots of 16 mm; latches are 36 mm wide, hinges 50 mm, catches 40 mm; the handle is 30 mm thick; the label measures 120 x 80 mm, the ring 32 mm.", "Hüllmass 0,80 x 0,50 x 1,114 m. Die Beine verjüngen sich von 40 auf 24 mm, das Mindestmass für den Druck; Koffer- und Deckelwände sind 14 und 16 mm statt 5 mm stark, die Trennwand 20 mm; die Saiten sind 6 mm starke Stäbe, die Bünde 10 mm breite Stäbe, die Wirbel Punkte von 16 mm; die Schlösser sind 36 mm breit, die Scharniere 50 mm, die Deckelschliessen 40 mm; der Griff ist 30 mm stark; das Etikett misst 120 x 80 mm, der Ring 32 mm."),
        ("Against 1:50: strings are counted down from 13 to 7 (two on the fretboard, three treble, two bass), frets from 8 to 4, pins from 7 to 4, scuffed corners from 4 to 2 enlarged to 84 x 68 mm; the three feet go into the body, the five buttons and the head plate are one cream block, the melody bridge goes into the pin block, the ring loses its spike; the zither is cut with ten corners, the table and the case bottom lose a cut each.", "Gegenüber 1:50: die Saiten sind von 13 auf 7 reduziert (zwei auf dem Griffbrett, drei Diskant, zwei Bass), die Bünde von 8 auf 4, die Wirbel von 7 auf 4, die abgestossenen Ecken von 4 auf 2 und auf 84 x 68 mm vergrössert; die drei Füsse gehen im Korpus auf, die fünf Knöpfe und die Kopfplatte sind ein cremefarbener Block, der Melodiesteg geht im Wirbelstock auf, der Ring verliert seinen Dorn; die Zither ist mit zehn Ecken geschnitten, Tisch und Kofferboden verlieren je einen Schnitt."),
        ("Feet, single tuner buttons, melody bridge, ring spike, two scuffs.", "Füsse, einzelne Stimmknöpfe, Melodiesteg, Ringdorn, zwei Schürfstellen."))
    modelled = decisions(
        ("The poster cut in the round: 60 unlit solids on table, case, lid, zither and ring.", "Der Plakatschnitt als Körper: 60 unbeleuchtete Volumen an Tisch, Koffer, Deckel, Zither und Ring."),
        ("Plan outlines pushed upwards for plates, boxy lofts for legs, walls, aprons and lid parts, bars for strings, lenses for pins, sound hole, worn patch and ring.", "Nach oben geschobene Grundrissumrisse für Platten, kantige Lofts für Beine, Wände, Zargen und Deckelteile, Stäbe für Saiten, Linsen für Wirbel, Schallloch, blanke Stelle und Ring."),
        ("Case and lid stay hollow; wear marks, label and scuffs stand 2 to 3 mm proud; strings and frets are slender.", "Koffer und Deckel bleiben hohl; Abriebstellen, Etikett und Schürfstellen stehen 2 bis 3 mm vor; Saiten und Bünde sind schlank."),
        ("Everything the drawing of this scale omits; hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Hände sind nur Lasten."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    plate(f, "table-top", "table", [(-.4, -.21), (-.36, -.25), (.36, -.25), (.4, -.21), (.4, .21), (.36, .25), (-.36, .25), (-.4, .21)], .658, .68, MU, SPRUCE)
    for i, (sx, sz) in enumerate([(-1, -1), (1, -1), (-1, 1), (1, 1)]):
        tall(f, f"leg-{i + 1}", "table", [(0, sx * .352, sz * .202, .018, .018, 6), (.658, sx * .35, sz * .2, .02, .02, 6)], BB, BEECH)
    arch = [(-.33, .658), (.33, .658), (.33, .578), (.29, .578), (.19, .61), (-.19, .61), (-.29, .578), (-.33, .578)]
    f.slab("apron-front", "table", arch, -.218, -.182, BB, BEECH, order(-.218, .33, .658))
    f.slab("apron-back", "table", arch, .182, .218, BB, BEECH, order(.182, .33, .658))
    plate(f, "table-wear", "table", [(-.31, -.248), (.3, -.248), (.28, -.17), (-.29, -.18)], .68, .684, CR, BARE)
    wide(f, "shell-wall-front", "case", [(-.33, .715, -.208, .035, .01, 10), (.33, .715, -.208, .035, .01, 10)], BB, PLYWOOD)
    wide(f, "shell-wall-back", "case", [(-.33, .715, .132, .035, .01, 10), (.33, .715, .132, .035, .01, 10)], BB, PLYWOOD)
    deep(f, "shell-wall-left", "case", [(-.198, -.32, .715, .01, .035, 10), (.122, -.32, .715, .01, .035, 10)], BB, PLYWOOD)
    deep(f, "shell-wall-right", "case", [(-.198, .32, .715, .01, .035, 10), (.122, .32, .715, .01, .035, 10)], BB, PLYWOOD)
    plate(f, "lining-bed", "case", [(-.31, -.198), (.31, -.198), (.31, .122), (-.31, .122)], .68, .693, TE, VELVET)
    plate(f, "handle", "case", [(-.075, -.218), (-.05, -.25), (.05, -.25), (.075, -.218)], .695, .731, MU, PLYWOOD)
    deep(f, "latches", "case", [(-.228, 0, .735, .2, .015, 8), (-.218, 0, .735, .2, .015, 8)], CR, NICKEL, role="detail")
    lid(f, "lid-shell", [(0, .18, .18, .02, 40, .02), (.66, .18, .18, .02, 40, .02)], BB, PLYWOOD)
    lid(f, "lid-lining", [(.025, .18, .155, .003, 10, -.003), (.635, .18, .155, .003, 10, -.003)], TE, VELVET)
    lid(f, "price-label", [(.47, .26, .05, .002, 10, -.008), (.61, .26, .05, .002, 10, -.008)], MU, PAPER, slender=True)
    outline = [(0, -.13), (.56, -.13), (.56, -.04), (.5, .13), (.36, .13), (.3, .17), (.2, .17), (.14, .13), (0, .13)]
    plate(f, "zither-body", "zither", on(outline), ZY - .012, ZY + .039, BB, MAPLE)
    plate(f, "zither-top", "zither", on(outline), ZY + .039, ZY + .044, MU, TOP)
    plate(f, "fretboard", "zither", on([(.03, -.128), (.46, -.128), (.46, -.078), (.03, -.078)]), ZY + .044, ZY + .052, BB, ROSE)
    plate(f, "tuner-head", "zither", on([(-.016, -.124), (.03, -.128), (.03, -.078), (-.016, -.082)]), ZY + .03, ZY + .052, CR, NICKEL)
    for i, (b, a) in enumerate([(-.04, .47), (.03, .447), (.1, .424)]):
        plate(f, f"string-{i + 1}", "zither", on([(.04, b - .01), (a, b - .01), (a - .007, b + .01), (.04, b + .01)]), ZY + .044, ZY + .05, CR, STRING)
    plate(f, "pin-block", "zither", on([(.47, -.128), (.558, -.128), (.558, -.04), (.5, .128), (.425, .128), (.482, -.06)]), ZY + .044, ZY + .058, CR, NICKEL)
    bead(f, "sound-hole", "zither", (ZX + .27, ZY + .045, ZZ - .005), (.03, .003, .022), BB, TOP, steps=5)
    drawn = decisions(
        ("Stencil in three inks: the mustard table on a dark frame of legs and arched aprons, the dark case lined in teal with a mustard handle and one cream bar of fittings, the lid as a dark slab with a teal field and the mustard label, the zither as a mustard soundboard with dark fretboard, cream pin end, three cream string bands and the dark sound hole.", "Schablone in drei Farben: der senfgelbe Tisch auf dunklem Gestell aus Beinen und gebogenen Zargen, der dunkle, petrol ausgeschlagene Koffer mit senfgelbem Griff und einem cremefarbenen Beschlagbalken, der Deckel als dunkle Platte mit petrolfarbenem Feld und dem senfgelben Etikett, die Zither als senfgelbe Decke mit dunklem Griffbrett, cremefarbenem Wirbelende, drei cremefarbenen Saitenbändern und dem dunklen Schallloch."),
        ("Envelope 0.80 x 0.50 x 1.107 m. Legs 40 to 36 mm, the least that prints; aprons 36 mm thick; case walls 20 mm instead of 5 mm, so the front wall covers 10 mm of the zither edge; the lid is one slab of 40 mm with the lining 6 mm proud of its open face; the handle is a wedge of 36 mm; the strings are three bands of 20 mm, the sound hole an oval of 60 x 44 mm between two of them; the label 140 x 100 mm.", "Hüllmass 0,80 x 0,50 x 1,107 m. Die Beine messen 40 bis 36 mm, das Mindestmass für den Druck; die Zargen sind 36 mm stark; die Kofferwände 20 mm statt 5 mm, die Vorderwand deckt so 10 mm der Zitherkante; der Deckel ist eine Platte von 40 mm, das Futter steht 6 mm vor seiner offenen Fläche; der Griff ist ein Keil von 36 mm; die Saiten sind drei Bänder von 20 mm, das Schallloch ein Oval von 60 x 44 mm zwischen zweien davon; das Etikett 140 x 100 mm."),
        ("Against 1:100: burnt orange is given up, aprons and zither body turn brown-black, the handle mustard; the strings are counted down from seven to three cream bands that end on the oblique line, frets, pins, bridges, the worn patches and the scuffs go; side aprons, divider, hinges, catches and the case bottom go into their neighbours; the two latches are one cream bar; the zither is cut with nine corners.", "Gegenüber 1:100: Gebranntorange entfällt, Zargen und Zitherkorpus werden braunschwarz, der Griff senfgelb; die Saiten sind von sieben auf drei cremefarbene Bänder reduziert, die an der schrägen Linie enden, Bünde, Wirbel, Stege, die blanken Stellen und die Schürfstellen entfallen; seitliche Zargen, Trennwand, Scharniere, Schliessen und der Kofferboden gehen in ihren Nachbarn auf; die beiden Schlösser sind ein cremefarbener Balken; die Zither ist mit neun Ecken geschnitten."),
        ("Ring plectrum, frets, fret wear, pins, worn lacquer, scuffed corners, divider, hinges, catches, side aprons.", "Zitherring, Bünde, Bundabrieb, Wirbel, abgegriffener Lack, abgestossene Ecken, Trennwand, Scharniere, Deckelschliessen, seitliche Zargen."))
    modelled = decisions(
        ("The stencil in the round: 27 unlit solids; lid, case and zither stay on their own bones.", "Die Schablone als Körper: 27 unbeleuchtete Volumen; Deckel, Koffer und Zither bleiben an ihren eigenen Knochen."),
        ("Plan outlines pushed upwards for plates, boxy lofts for legs, walls and lid, side outlines for the two aprons, one lens for the sound hole.", "Nach oben geschobene Grundrissumrisse für Platten, kantige Lofts für Beine, Wände und Deckel, Seitenumrisse für die zwei Zargen, eine Linse für das Schallloch."),
        ("The case stays hollow so that the zither shows in it; string bands and sound hole lie 6 and 4 mm on the soundboard.", "Der Koffer bleibt hohl, damit die Zither darin sichtbar ist; Saitenbänder und Schallloch liegen 6 und 4 mm auf der Decke."),
        ("Everything the drawing of this scale omits; hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Hände sind nur Lasten."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    plate(f, "table-top", "table", [(-.4, -.25), (.4, -.25), (.4, .25), (-.4, .25)], .605, .68, MU, SPRUCE)
    for i, (sx, sz) in enumerate([(-1, -1), (1, -1), (-1, 1), (1, 1)]):
        tall(f, f"leg-{i + 1}", "table", [(0, sx * .342, sz * .202, .0375, .0375, 6), (.605, sx * .34, sz * .2, .04, .04, 6)], BB, BEECH)
    plate(f, "shell", "case", [(-.33, -.218), (.33, -.218), (.33, .142), (-.33, .142)], .68, .75, BB, PLYWOOD)
    plate(f, "lining-bed", "case", [(-.3, -.213), (.3, -.213), (.3, .112), (-.3, .112)], .75, .753, TE, VELVET)
    lid(f, "lid-slab", [(0, .18, .18, .0375, 40, .0275), (.66, .18, .18, .0375, 40, .0275)], BB, PLYWOOD)
    lid(f, "lid-lining", [(.04, .18, .14, .003, 10, -.013), (.62, .18, .14, .003, 10, -.013)], TE, VELVET)
    plate(f, "zither-body", "zither", on([(0, -.13), (.56, -.13), (.5, .13), (.35, .13), (.3, .17), (.2, .17), (.15, .13), (0, .13)]), ZY, ZY + .051, MU, TOP)
    plate(f, "fretboard", "zither", on([(0, -.13), (.5, -.13), (.5, -.055), (0, -.055)]), ZY + .051, ZY + .054, BB, ROSE)
    plate(f, "strings", "zither", on([(.07, -.02), (.49, -.02), (.44, .115), (.07, .115)]), ZY + .051, ZY + .054, CR, STRING)
    drawn = decisions(
        ("Pictogram in three inks: a mustard slab on four dark legs, a dark case with a teal rim of lining, the lid as a dark slab with a teal field, the zither as a mustard plate with the bulge, a dark fretboard band and a cream field of strings.", "Piktogramm in drei Farben: eine senfgelbe Platte auf vier dunklen Beinen, ein dunkler Koffer mit petrolfarbenem Futterrand, der Deckel als dunkle Platte mit petrolfarbenem Feld, die Zither als senfgelbe Platte mit der Ausbuchtung, einem dunklen Griffbrettband und einem cremefarbenen Saitenfeld."),
        ("Envelope 0.80 x 0.507 x 1.108 m, widened as the realistic drawing of this scale: top and apron are one slab of 75 mm; legs are 80 to 75 mm instead of 40 mm, set 10 mm inwards; the lid is a slab of 75 mm instead of 40 mm; the case is a closed block of 70 mm with the zither plate standing 6 mm above its rim; the fretboard band is 75 mm instead of 50 mm.", "Hüllmass 0,80 x 0,507 x 1,108 m, verbreitert wie die realistische Zeichnung dieses Massstabs: Platte und Zarge sind eine Platte von 75 mm; die Beine messen 80 bis 75 mm statt 40 mm und sitzen 10 mm weiter innen; der Deckel ist eine Platte von 75 mm statt 40 mm; der Koffer ist ein geschlossener Block von 70 mm, über dessen Rand die Zitherplatte 6 mm vorsteht; das Griffbrettband ist 75 mm statt 50 mm breit."),
        ("Against 1:200: the case walls and the bed are one block with the lining as a rim, the aprons go into the table slab, body and soundboard of the zither are one mustard plate with eight corners, pin end, head, hitch rail and sound hole go into fretboard band and string field.", "Gegenüber 1:200: Kofferwände und Bett sind ein Block mit dem Futter als Rand, die Zargen gehen in der Tischplatte auf, Korpus und Decke der Zither sind eine senfgelbe Platte mit acht Ecken, Wirbelende, Kopf, Anhängeleiste und Schallloch gehen in Griffbrettband und Saitenfeld auf."),
        ("Handle, fittings, label, table wear, sound hole, pin block.", "Griff, Beschläge, Etikett, Tischabrieb, Schallloch, Wirbelstock."))
    modelled = decisions(
        ("The pictogram in the round: 12 unlit solids; lid, case and zither stay on their own bones.", "Das Piktogramm als Körper: 12 unbeleuchtete Volumen; Deckel, Koffer und Zither bleiben an ihren eigenen Knochen."),
        ("Six plates as plan outlines pushed upwards, four leg lofts, two lid lofts.", "Sechs Platten als nach oben geschobene Grundrissumrisse, vier Bein-Lofts, zwei Deckel-Lofts."),
        ("The zither plate reaches from the bed through the closed case block to 6 mm above its rim; lining, fretboard band and string field are 3 mm plates.", "Die Zitherplatte reicht vom Bett durch den geschlossenen Kofferblock bis 6 mm über dessen Rand; Futter, Griffbrettband und Saitenfeld sind 3 mm starke Platten."),
        ("Everything the drawing of this scale omits; hands are loads only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Hände sind nur Lasten."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
