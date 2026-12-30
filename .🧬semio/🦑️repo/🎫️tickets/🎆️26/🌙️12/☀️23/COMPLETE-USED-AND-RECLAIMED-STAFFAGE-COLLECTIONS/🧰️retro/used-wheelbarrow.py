"""🛒️ Retro: used park maintenance wheelbarrow, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-wheelbarrow.md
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
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "used-wheelbarrow", "🪑️objects/used-wheelbarrow"
AX, CH, TR, WH = "axle", "chassis", "tray", "wheel"
SHEET, FRAME, RUBBER, RIM, GRIP = "steel-tray-weathered", "steel-frame-painted", "tyre-rubber", "steel-rim-painted", "grip-pvc-taped"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used wheelbarrow: an open teal tray wedge with a mustard rim roll and a burnt-orange rusty floor, a brown-black tube frame with nose bow and leg bows, a brown-black tyre on a cream disc, burnt-orange grips with cream tape.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Schubkarre gezeichnet: ein offener petrolfarbener Muldenkeil mit senfgelbem Randwulst und gebranntorangem Rostboden, ein braunschwarzes Rohrgestell mit Nasenbügel und Beinbügeln, ein braunschwarzer Reifen auf cremefarbener Scheibe, gebranntorange Griffe mit cremefarbenem Klebeband."}


def rank(near, ahead, top):
    """🧭️ Paint order of a part: elevation by its near (lowest lateral) face, front by its forward face, plan by its top."""
    return (3 - near, ahead, top)


def mix(p, q, k):
    """🧵️ The point at share k on the way from p to q."""
    return tuple(a + (b - a) * k for a, b in zip(p, q))


def left(p):
    """🪞️ The same point on the left side."""
    return (p[0], p[1], -p[2])


def wall(f, id, low, high, t, ink, z, out=0.0, **kw):
    """🧱️ One sheet panel of the tray between its hand-set lower and upper edge, t thick, moved `out` along its face normal."""
    climb = kit.sub(mix(*high, .5), mix(*low, .5))
    rings = []
    for a, b in (low, high):
        run = kit.sub(b, a)
        across = kit.unit(kit.cross(climb, run))
        rings.append(f.section(TR, kit.add(mix(a, b, .5), kit.mul(across, out)), math.dist(a, b) / 2, t / 2, 8, run, across))
    f._loft(id, TR, rings, ink, SHEET, z, kw.pop("role", "body"), kit.VIEWS, True, kw)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    r0, r1, f1, f0 = (-.108, .470, -.160), (-.053, .452, -.218), (.202, .363, -.218), (.257, .344, -.160)
    rr, rs, fs, ff = (-.210, .659, -.235), (-.118, .660, -.330), (.628, .671, -.330), (.720, .672, -.235)
    b0, b1, b2 = (.015, .428, -.218), (.069, .409, -.218), (.124, .390, -.218)
    d0, d1, d2 = (.080, .664, -.330), (.240, .655, -.296), (.400, .667, -.330)
    fm, rm, lip = (.257, .344, 0), (.722, .672, -.02), (.704, .650, .235)
    f.board("tray-floor", TR, [(0, -.16), (.06, -.218), (.33, -.218), (.392, -.16), (.392, .16), (.33, .218), (.06, .218), (0, .16)], 0, .012, OR, SHEET, (3.212, .3, .48))
    f.board("floor-crust", TR, [(.2, -.1), (.27, -.14), (.35, -.09), (.37, .02), (.31, .1), (.24, .06), (.21, -.02)], .012, .018, CR, SHEET, (3.14, .37, .49), role="detail")
    wall(f, "wall-rear", (r0, left(r0)), (rr, left(rr)), .01, TE, (3.235, .1, .67))
    wall(f, "wall-front-r", (f0, fm), (ff, rm), .01, TE, (3.235, .6, .67))
    wall(f, "wall-front-l", (fm, left(f0)), (rm, lip), .01, TE, (2.9, .6, .67))
    wall(f, "corner-rear-r", (r0, r1), (rr, rs), .01, TE, (3.33, .12, .67))
    wall(f, "corner-rear-l", (left(r0), left(r1)), (left(rr), left(rs)), .01, TE, (2.78, .12, .67))
    wall(f, "corner-front-r", (f1, f0), (fs, ff), .01, TE, (3.33, .6, .67))
    wall(f, "corner-front-l", (left(f1), left(f0)), (left(fs), lip), .01, TE, (2.78, .6, .67))
    wall(f, "wall-side-l", (left(r1), left(f1)), (left(rs), left(fs)), .01, TE, (2.78, .5, .67))
    wall(f, "wall-side-r-rear", (r1, b0), (rs, d0), .01, TE, (3.33, .5, .67))
    wall(f, "wall-dent-rear", (b0, b1), (d0, d1), .01, TE, (3.33, .5, .67))
    wall(f, "wall-dent-front", (b1, b2), (d1, d2), .01, TE, (3.33, .5, .67))
    wall(f, "wall-side-r-front", (b2, f1), (d2, fs), .01, TE, (3.33, .5, .67))
    wall(f, "dent-rust", (mix(b1, d1, .42), mix(b2, d2, .5)), (mix(b1, d1, .9), mix(b2, d2, .86)), .004, OR, (3.345, .52, .5), out=.007)
    for i, (s, h0, h1) in enumerate([(.3, .93, .62), (.62, .94, .5), (.84, .92, .7)]):
        top, foot = mix(mix(b2, f1, s), mix(d2, fs, s), h0), mix(mix(b2, f1, s), mix(d2, fs, s), h1)
        f.path(f"rust-run-{i + 1}", TR, [(top[0], top[1], top[2] - .008, .005), (foot[0], foot[1], foot[2] - .008, .005)], OR, SHEET, (3.35, .52, .5), role="detail")
    f.path("rim-roll", TR, [(*p, .011) for p in [rr, rs, d0, d1, d2, fs, ff, rm, lip, left(fs), left(rs), left(rr), rr]], MU, SHEET, (3.341, .62, .69))
    f.path("handle-r", CH, [(-.6, .566, -.29, .012), (-.33, .53, -.29, .016), (.45, .26, -.085, .016)], BB, FRAME, (3.306, .45, .3))
    f.path("handle-l", CH, [(-.6, .548, .298, .012), (-.33, .53, .29, .016), (.45, .26, .085, .016)], BB, FRAME, (2.9, .45, .3))
    f.path("nose-bow", CH, [(.45, .26, -.085, .016), (.7, .26, -.085, .016), (.718, .26, -.052, .016), (.718, .26, .052, .016), (.7, .26, .085, .016), (.45, .26, .085, .016)], BB, FRAME, rank(-.101, .734, .276))
    f.path("grip-r", CH, [(-.727, .581, -.29, .02), (-.597, .565, -.29, .018)], OR, GRIP, rank(-.31, -.59, .599))
    f.path("grip-l", CH, [(-.727, .557, .305, .02), (-.597, .548, .298, .018)], OR, GRIP, rank(.28, -.59, .576))
    f.path("tape-r-1", CH, [(-.69, .577, -.29, .023), (-.66, .573, -.29, .023)], CR, GRIP, rank(-.313, -.58, .6), role="detail")
    f.path("tape-r-2", CH, [(-.618, .568, -.29, .022), (-.59, .564, -.29, .021)], CR, GRIP, rank(-.312, -.57, .6), role="detail")
    f.path("tape-l-1", CH, [(-.702, .556, .304, .025), (-.652, .552, .301, .025)], CR, GRIP, rank(.279, -.58, .581), role="detail")
    f.path("tape-l-2", CH, [(-.634, .551, .3, .024), (-.582, .547, .297, .022)], CR, GRIP, rank(.276, -.57, .575), role="detail")
    for tag, m in [("r", -1), ("l", 1)]:
        f.path(f"leg-rear-{tag}", CH, [(-.19, .455, m * .245, .016), (-.138, .014, m * .245, .012)], BB, FRAME, rank(m * .245 - .016, -.126, .455))
        f.path(f"leg-front-{tag}", CH, [(.09, .356, m * .175, .016), (-.002, .014, m * .215, .012)], BB, FRAME, rank(m * .195 - .036, .106, .37))
        f.path(f"foot-{tag}", CH, [(-.15, .012, m * .247, .012), (.01, .012, m * .213, .012)], OR, FRAME, rank(m * .23 - .029, .01, .024))
        f.path(f"strut-{tag}", CH, [(.51, .26, m * .085, .014), (.587, .566, m * .12, .011)], BB, FRAME, (3.1 - m * .03, .63, .58))
        f.slab(f"bracket-{tag}", CH, [(.428, .262), (.472, .262), (.464, .18), (.436, .18)], m * .085 - .006, m * .085 + .006, BB, FRAME, rank(m * .085 - .006, .472, .262))
        f.orb(f"leg-bolt-{tag}", CH, (-.19, .482, m * .27), (.01, .01, .006), MU, FRAME, rank(m * .27 - .006, -.18, .492), role="detail", steps=5)
        f.wheel(f"axle-nut-{tag}", AX, .017, 0, m * .097 - .006, m * .097 + .006, MU, FRAME, rank(m * .097 - .006, .467, .217), n=12)
    f.path("brace-rod", CH, [(-.145, .144, -.245, .011), (-.152, .126, .03, .011), (-.145, .144, .245, .011)], MU, FRAME, rank(-.245, -.134, .155))
    f.wheel("axle-rod", AX, .01, 0, -.092, .092, MU, FRAME, rank(-.092, .46, .21), n=12)
    f.wheel("tyre", WH, .2, .112, -.05, .05, BB, RUBBER, rank(-.05, .65, .4))
    f.wheel("rim", WH, .12, 0, -.04, .04, CR, RIM, rank(-.04, .57, .32), role="detail")
    f.wheel("hub", WH, .028, 0, -.047, .047, OR, RIM, rank(-.047, .478, .228), n=14)
    f.orb("rim-rust", WH, (.505, .135, -.041), (.032, .02, .004), OR, RIM, rank(-.045, .537, .155), role="detail", steps=5)
    f.path("valve", WH, [(.45, .288, -.039, .005), (.45, .302, -.049, .005)], BB, RUBBER, rank(-.054, .455, .307), role="detail")
    drawn = decisions(
        ("A wheelbarrow cut from five inks, 29 x 13.7 mm on paper: the open teal wedge of the tray with a mustard rim roll, its burnt-orange rusty floor showing from above, hung over one brown-black tyre on a cream disc; a brown-black tube frame with nose bow, two leg bows on burnt-orange worn feet and burnt-orange grips wound with cream tape.", "Eine Schubkarre aus fünf Farben geschnitten, 29 x 13,7 mm auf dem Papier: der offene petrolfarbene Keil der Mulde mit senfgelbem Randwulst, ihr gebranntoranger Rostboden von oben sichtbar, über einem braunschwarzen Reifen auf cremefarbener Scheibe; ein braunschwarzes Rohrgestell mit Nasenbügel, zwei Beinbügeln auf gebranntorangen abgewetzten Füssen und gebranntorangen Griffen, mit cremefarbenem Band umwickelt."),
        ("Envelope kept at 1.455 x 0.682 x 0.683 m. The tray is twelve flat sheet panels of 10 mm (1 mm real) between a floor of 380 x 424 mm and a rim of 930 x 660 mm, corners cut at 45 degrees. Tubes taper inwards: handles 32 mm at the axle to 24 mm under the grip, legs 32 to 24 mm at the foot, struts 28 to 22 mm.", "Hüllmass 1,455 x 0,682 x 0,683 m gehalten. Die Mulde besteht aus zwölf ebenen Blechtafeln von 10 mm (real 1 mm) zwischen einem Boden von 380 x 424 mm und einem Rand von 930 x 660 mm, die Ecken unter 45 Grad gebrochen. Die Rohre verjüngen sich nach innen: Holme 32 mm an der Achse auf 24 mm unter dem Griff, Beine 32 auf 24 mm am Fuss, Streben 28 auf 22 mm."),
        ("The rim bead is one mustard bar of 22 mm round the rim. Traces of use: the dent as a V of two panels pushed 34 mm into the right wall with a burnt-orange rust plate on it, three rust runs of 10 mm under the right rim, the front lip pushed down 22 mm at its left corner, the left handle bent 18 mm down and out, four cream tape wads (the two left ones thicker), the brace rod bowed 18 mm, a cream crust on the floor, a rust spot on the wheel disc.", "Der Randwulst ist ein senfgelber Stab von 22 mm rund um den Rand. Gebrauchsspuren: die Delle als V aus zwei Tafeln, 34 mm in die rechte Wand gedrückt, mit gebranntoranger Rostplatte, drei Rostläufe von 10 mm unter dem rechten Rand, die Vorderlippe an der linken Ecke 22 mm heruntergedrückt, der linke Holm 18 mm nach unten und aussen gebogen, vier cremefarbene Bandwickel (die zwei linken dicker), die Querstange 18 mm durchgebogen, eine cremefarbene Kruste am Boden, ein Rostfleck auf der Radscheibe."),
        ("Tray bolts, the second leg bolt per side, tyre tread, tube mitres, scrapes and rust stipple.", "Muldenschrauben, die zweite Beinschraube je Seite, Reifenprofil, Rohrgehrungen, Kratzer und Rostpunkte."))
    modelled = decisions(
        ("The same cut-out in the round: 49 unlit solids, one per drawn part, on axle, chassis, tray and wheel, so the wheel turns and the barrow tips about its axle.", "Derselbe Scherenschnitt als Körper: 49 unbeleuchtete Volumen, eines je gezeichnetem Teil, an Achse, Gestell, Mulde und Rad, sodass das Rad dreht und die Karre um ihre Achse kippt."),
        ("The tray is really hollow: a floor plate and twelve flat panel lofts of 10 mm; tubes are round tapered lofts, tyre, disc, hub and nuts turned, brackets extruded wedges.", "Die Mulde ist wirklich hohl: eine Bodenplatte und zwölf ebene Tafel-Lofts von 10 mm; Rohre sind runde verjüngte Lofts, Reifen, Scheibe, Nabe und Muttern gedreht, die Laschen extrudierte Keile."),
        ("The rust plate lies 2 mm proud of the dented panel, the rust runs 3 mm proud of the wall, the crust is a plate of 6 mm on the floor, the tape wads are sleeves 4 to 5 mm proud of the grips.", "Die Rostplatte liegt 2 mm vor der gedellten Tafel, die Rostläufe 3 mm vor der Wand, die Kruste ist eine 6-mm-Platte auf dem Boden, die Bandwickel sind 4 bis 5 mm vorstehende Hülsen auf den Griffen."),
        ("Tray bolts, tread and scrapes have no solid.", "Muldenschrauben, Profil und Kratzer haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    r0, r1, f1, f0 = (-.106, .468, -.156), (-.05, .45, -.212), (.2, .365, -.212), (.253, .347, -.156)
    rr, rs, fs, ff = (-.206, .655, -.232), (-.116, .656, -.326), (.624, .667, -.326), (.716, .668, -.232)
    b1, d1, lip = (.075, .4075, -.212), (.24, .652, -.276), (.698, .64, .232)
    f.board("tray-floor", TR, [(.002, -.154), (.06, -.21), (.33, -.21), (.39, -.154), (.39, .154), (.33, .21), (.06, .21), (.002, .154)], 0, .02, OR, SHEET, (3.202, .3, .49))
    f.board("floor-crust", TR, [(.2, -.11), (.3, -.14), (.37, -.04), (.33, .1), (.23, .05)], .02, .03, CR, SHEET, (3.14, .37, .5), role="detail")
    wall(f, "wall-rear", (r0, left(r0)), (rr, left(rr)), .02, TE, (3.232, .1, .67))
    wall(f, "wall-front", (f0, left(f0)), (ff, lip), .02, TE, (3.232, .6, .67))
    wall(f, "corner-rear-r", (r0, r1), (rr, rs), .02, TE, (3.326, .12, .67))
    wall(f, "corner-rear-l", (left(r0), left(r1)), (left(rr), left(rs)), .02, TE, (2.79, .12, .67))
    wall(f, "corner-front-r", (f1, f0), (fs, ff), .02, TE, (3.326, .6, .67))
    wall(f, "corner-front-l", (left(f1), left(f0)), (left(fs), lip), .02, TE, (2.79, .6, .67))
    wall(f, "wall-side-l", (left(r1), left(f1)), (left(rs), left(fs)), .02, TE, (2.79, .5, .67))
    wall(f, "wall-dent-rear", (r1, b1), (rs, d1), .02, TE, (3.326, .5, .67))
    wall(f, "wall-dent-front", (b1, f1), (d1, fs), .02, TE, (3.326, .5, .67))
    wall(f, "dent-rust", (mix(b1, d1, .35), mix(f1, fs, .4)), (mix(b1, d1, .88), mix(f1, fs, .8)), .006, OR, (3.345, .52, .5), out=.013)
    wall(f, "wall-rust-l", (mix(left(r1), left(rs), .5), mix(left(f1), left(fs), .62)), (mix(left(r1), left(rs), .9), mix(left(f1), left(fs), .86)), .006, OR, (2.78, .52, .5), out=-.013)
    f.path("rim-roll", TR, [(*p, .015) for p in [rr, rs, d1, fs, ff, lip, left(fs), left(rs), left(rr), rr]], MU, SHEET, (3.341, .62, .69))
    f.path("handle-r", CH, [(-.6, .566, -.29, .012), (-.33, .53, -.29, .016), (.45, .26, -.085, .016)], BB, FRAME, (3.306, .45, .3))
    f.path("handle-l", CH, [(-.6, .546, .298, .012), (-.33, .53, .29, .016), (.45, .26, .085, .016)], BB, FRAME, (2.9, .45, .3))
    f.path("nose-bow", CH, [(.45, .26, -.085, .016), (.722, .26, -.07, .016), (.722, .26, .07, .016), (.45, .26, .085, .016)], BB, FRAME, rank(-.101, .734, .276))
    f.path("grip-r", CH, [(-.727, .58, -.29, .021), (-.597, .565, -.29, .019)], OR, GRIP, rank(-.311, -.59, .599))
    f.path("grip-l", CH, [(-.727, .555, .301, .021), (-.597, .547, .298, .019)], OR, GRIP, rank(.279, -.59, .575))
    f.path("tape-l", CH, [(-.7, .554, .3, .026), (-.63, .55, .299, .026)], CR, GRIP, rank(.274, -.58, .58), role="detail")
    for tag, m in [("r", -1), ("l", 1)]:
        f.path(f"leg-rear-{tag}", CH, [(-.19, .455, m * .245, .016), (-.138, .014, m * .245, .012)], BB, FRAME, rank(m * .245 - .016, -.126, .455))
        f.path(f"leg-front-{tag}", CH, [(.09, .356, m * .175, .016), (-.002, .014, m * .215, .012)], BB, FRAME, rank(m * .195 - .036, .106, .37))
        f.path(f"foot-{tag}", CH, [(-.15, .015, m * .247, .015), (.01, .015, m * .213, .015)], OR, FRAME, rank(m * .23 - .032, .01, .03))
        f.path(f"strut-{tag}", CH, [(.51, .26, m * .085, .014), (.587, .56, m * .12, .011)], BB, FRAME, (3.1 - m * .03, .63, .58))
        f.slab(f"bracket-{tag}", CH, [(.426, .262), (.474, .262), (.466, .178), (.434, .178)], m * .084 - .01, m * .084 + .01, BB, FRAME, rank(m * .084 - .01, .474, .262))
    f.wheel("axle-rod", AX, .015, 0, -.1, .1, MU, FRAME, rank(-.1, .465, .215), n=10)
    f.wheel("tyre", WH, .2, .11, -.05, .05, BB, RUBBER, rank(-.05, .65, .4), n=22)
    f.wheel("rim", WH, .118, 0, -.04, .04, CR, RIM, rank(-.04, .568, .318), role="detail", n=22)
    drawn = decisions(
        ("The wheelbarrow as a poster, 14.6 x 6.8 mm: the open teal tray wedge with mustard rim roll and burnt-orange floor over a brown-black tyre on a cream disc, the brown-black frame with nose bow and leg bows, burnt-orange grips, one cream tape wad on the left.", "Die Schubkarre als Plakat, 14,6 x 6,8 mm: der offene petrolfarbene Muldenkeil mit senfgelbem Randwulst und gebranntorangem Boden über einem braunschwarzen Reifen auf cremefarbener Scheibe, das braunschwarze Gestell mit Nasenbügel und Beinbügeln, gebranntorange Griffe, links ein cremefarbener Bandwickel."),
        ("Envelope kept. Thickened inwards so they print: sheet panels from 10 to 20 mm, rim roll from 22 to 30 mm, feet from 24 to 30 mm, brackets from 12 to 20 mm, axle from 20 to 30 mm; tubes keep their tapers of 32 to 22 mm; pen 0.13 mm.", "Hüllmass gehalten. Nach innen verstärkt, damit sie drucken: Blechtafeln von 10 auf 20 mm, Randwulst von 22 auf 30 mm, Füsse von 24 auf 30 mm, Laschen von 12 auf 20 mm, Achse von 20 auf 30 mm; die Rohre behalten ihre Verjüngungen von 32 bis 22 mm; Stift 0,13 mm."),
        ("Merged against 1:50: the right wall from four panels to two, the front wall to one twisted panel, the nose bow to four stations, nuts into the axle rod, hub into the disc. Counted down: tape wads 4 to 1 (52 mm thick, on the left grip), rust 5 marks to 2 plates of at least 30 mm (on the dent and on the left wall). The dent is deepened from 34 to 50 mm, the bent lip corner from 22 to 30 mm; the left handle stays bent down.", "Gegenüber 1:50 verschmolzen: die rechte Wand von vier Tafeln auf zwei, die Vorderwand zu einer verwundenen Tafel, der Nasenbügel auf vier Stationen, die Muttern in die Achse, die Nabe in die Scheibe. Heruntergezählt: Bandwickel 4 auf 1 (52 mm stark, am linken Griff), Rost von 5 Spuren auf 2 Platten von mindestens 30 mm (auf der Delle und an der linken Wand). Die Delle ist von 34 auf 50 mm vertieft, die gebogene Lippenecke von 22 auf 30 mm; der linke Holm bleibt nach unten gebogen."),
        ("Brace rod, leg bolts, valve, rust runs, rust spot on the disc and everything 1:50 already omits.", "Querstange, Beinschrauben, Ventil, Rostläufe, Rostfleck auf der Scheibe und alles, was 1:50 schon weglässt."))
    modelled = decisions(
        ("33 unlit solids, one per drawn part, on the same four bones as the drawing.", "33 unbeleuchtete Volumen, eines je gezeichnetem Teil, an denselben vier Knochen wie die Zeichnung."),
        ("The tray stays hollow: a floor plate of 20 mm and nine flat panel lofts of 20 mm; tubes are round tapered lofts, tyre, disc and axle turned.", "Die Mulde bleibt hohl: eine Bodenplatte von 20 mm und neun ebene Tafel-Lofts von 20 mm; Rohre sind runde verjüngte Lofts, Reifen, Scheibe und Achse gedreht."),
        ("The two rust plates lie 3 mm proud of their walls, the crust is a plate of 10 mm on the floor, the tape wad a sleeve 5 mm proud of the grip.", "Die zwei Rostplatten liegen 3 mm vor ihren Wänden, die Kruste ist eine 10-mm-Platte auf dem Boden, der Bandwickel eine 5 mm vorstehende Hülse auf dem Griff."),
        ("Brace rod, bolts, valve and rust runs have no solid.", "Querstange, Schrauben, Ventil und Rostläufe haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    lr, lf, hr, hf = (-.1, .468, -.2), (.25, .35, -.2), (-.2, .652, -.32), (.71, .665, -.32)
    lm, hm = (.075, .409, -.2), (.24, .648, -.27)
    f.board("tray-floor", TR, [(0, -.2), (.39, -.2), (.39, .2), (0, .2)], 0, .036, OR, SHEET, (3.18, .3, .5))
    wall(f, "wall-rear", (lr, left(lr)), (hr, left(hr)), .036, TE, (3.2, .1, .67))
    wall(f, "wall-front", (lf, left(lf)), (hf, left(hf)), .036, TE, (3.2, .6, .67))
    wall(f, "wall-side-l", (left(lr), left(lf)), (left(hr), left(hf)), .036, TE, (2.8, .5, .67))
    wall(f, "wall-dent-rear", (lr, lm), (hr, hm), .036, TE, (3.32, .5, .67))
    wall(f, "wall-dent-front", (lm, lf), (hm, hf), .036, TE, (3.32, .5, .67))
    f.path("rim-roll", TR, [(*p, .018) for p in [hr, hm, hf, left(hf), left(hr), hr]], MU, SHEET, (3.338, .62, .69))
    f.path("handle-r", CH, [(-.6, .562, -.29, .018), (-.33, .53, -.29, .018), (.45, .26, -.09, .018)], BB, FRAME, (3.308, .45, .3))
    f.path("handle-l", CH, [(-.6, .546, .298, .018), (-.33, .53, .29, .018), (.45, .26, .09, .018)], BB, FRAME, (2.9, .45, .3))
    f.path("nose-bow", CH, [(.45, .26, -.09, .018), (.72, .26, -.09, .018), (.72, .26, .09, .018), (.45, .26, .09, .018)], BB, FRAME, rank(-.108, .734, .278))
    f.path("grip-r", CH, [(-.727, .578, -.29, .025), (-.6, .562, -.29, .025)], OR, GRIP, rank(-.315, -.59, .601))
    f.path("grip-l", CH, [(-.727, .553, .304, .025), (-.6, .546, .298, .025)], CR, GRIP, rank(.273, -.59, .577), role="detail")
    for tag, m in [("r", -1), ("l", 1)]:
        f.path(f"leg-{tag}", CH, [(-.19, .455, m * .245, .018), (-.07, .017, m * .228, .018), (.09, .356, m * .18, .018)], BB, FRAME, rank(m * .21 - .05, .108, .46))
        f.path(f"strut-{tag}", CH, [(.51, .26, m * .09, .018), (.585, .555, m * .125, .018)], BB, FRAME, (3.1 - m * .03, .63, .58))
    f.wheel("axle-bar", AX, .018, 0, -.1, .1, MU, FRAME, rank(-.1, .468, .218), n=8)
    f.wheel("tyre", WH, .2, .11, -.05, .05, BB, RUBBER, rank(-.05, .65, .4), n=14)
    f.wheel("rim", WH, .116, 0, -.04, .04, CR, RIM, rank(-.04, .566, .316), role="detail", n=14)
    drawn = decisions(
        ("The stencil, 7.3 x 3.4 mm: an open teal box wedge with a mustard rim and a burnt-orange floor, a brown-black tyre on a cream disc under its nose, brown-black handles, V legs, struts and nose bow, one burnt-orange and one cream grip.", "Die Schablone, 7,3 x 3,4 mm: ein offener petrolfarbener Kastenkeil mit senfgelbem Rand und gebranntorangem Boden, unter der Nase ein braunschwarzer Reifen auf cremefarbener Scheibe, braunschwarze Holme, V-Beine, Streben und Nasenbügel, ein gebranntoranger und ein cremefarbener Griff."),
        ("Envelope kept. Every carrier is drawn 36 mm thick so it prints, thickened inwards: sheet panels and floor (from 1 mm), rim roll, handles and nose bow (from 32 mm), legs (from 27 mm), struts (from 25 mm), axle (from 20 mm); grips are 50 mm; pen 0.1 mm.", "Hüllmass gehalten. Jeder Träger ist 36 mm stark gezeichnet, damit er druckt, nach innen verstärkt: Blechtafeln und Boden (von 1 mm), Randwulst, Holme und Nasenbügel (von 32 mm), Beine (von 27 mm), Streben (von 25 mm), Achse (von 20 mm); die Griffe sind 50 mm; Stift 0,1 mm."),
        ("Merged against 1:100: the cut corners into four walls meeting at square corners, each leg bow with its foot into one V, the brackets into the handle ends, the nose bow into three straight runs. The dent stays as a V of 50 mm in the right wall and in the rim; the tape stays as the one cream grip on the left, whose handle still hangs 16 mm lower.", "Gegenüber 1:100 verschmolzen: die gebrochenen Ecken zu vier Wänden mit rechtwinkligen Ecken, jeder Beinbügel mit seinem Fuss zu einem V, die Laschen in die Holmenden, der Nasenbügel zu drei geraden Läufen. Die Delle bleibt als V von 50 mm in der rechten Wand und im Rand; das Band bleibt als der eine cremefarbene Griff links, dessen Holm weiterhin 16 mm tiefer hängt."),
        ("Rust plates, crust, bent lip, worn feet, brackets and everything 1:100 already omits.", "Rostplatten, Kruste, gebogene Lippe, abgewetzte Füsse, Laschen und alles, was 1:100 schon weglässt."))
    modelled = decisions(
        ("19 unlit solids, one per drawn part, on axle, chassis, tray and wheel.", "19 unbeleuchtete Volumen, eines je gezeichnetem Teil, an Achse, Gestell, Mulde und Rad."),
        ("The tray is still hollow: a floor plate and five flat panel lofts of 36 mm; handles, legs, struts and bow are round lofts of 36 mm, tyre, disc and axle turned.", "Die Mulde ist weiterhin hohl: eine Bodenplatte und fünf ebene Tafel-Lofts von 36 mm; Holme, Beine, Streben und Bügel sind runde Lofts von 36 mm, Reifen, Scheibe und Achse gedreht."),
        ("Nothing is proud of another surface; the dent is built into the two right panels and the rim roll.", "Nichts steht über eine andere Fläche vor; die Delle ist in die zwei rechten Tafeln und den Randwulst eingebaut."),
        ("Rust, crust, bent lip and brackets have no solid.", "Rost, Kruste, gebogene Lippe und Laschen haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.stack("tray-mass", TR, [(.342, .258, .014, .15, 8), (.47, .165, .277, .262, 8), (.678, .255, .473, .338, 8)], TE, SHEET, (3.338, .6, .678))
    f.stack("tray-hollow", TR, [(.58, .225, .33, .235, 8), (.683, .255, .4, .275, 8)], OR, SHEET, (3.2, .5, .683))
    f.wheel("wheel-disc", WH, .2, 0, -.05, .05, BB, RUBBER, rank(-.05, .65, .4), n=10)
    f.wheel("wheel-centre", WH, .1, 0, -.056, .056, OR, RIM, rank(-.056, .55, .3), n=8)
    for tag, m in [("r", -1), ("l", 1)]:
        f.path(f"handle-{tag}", CH, [(-.5, .505, m * .262, .04), (.45, .24, m * .1, .04)], BB, FRAME, rank(m * .18 - .12, .45, .3))
        f.path(f"grip-{tag}", CH, [(-.7, .555, m * .288, .04), (-.5, .505, m * .262, .04)], OR, GRIP, rank(m * .275 - .053, -.5, .593))
        f.path(f"leg-{tag}", CH, [(-.07, .43, m * .215, .04), (-.07, 0, m * .215, .04)], BB, FRAME, rank(m * .215 - .04, -.03, .43))
    drawn = decisions(
        ("The pictogram, 2.9 x 1.4 mm: a teal tray wedge with a burnt-orange hollow on top, a brown-black wheel disc with a burnt-orange centre under its nose, two brown-black handle bars ending in burnt-orange grips and two brown-black legs.", "Das Piktogramm, 2,9 x 1,4 mm: ein petrolfarbener Muldenkeil mit gebranntoranger Höhlung obenauf, unter der Nase eine braunschwarze Radscheibe mit gebranntoranger Mitte, zwei braunschwarze Holmstäbe mit gebranntorangen Griffen und zwei braunschwarze Beine."),
        ("Envelope kept within 2 %. Widened to 80 mm for print, inside the widening of the realistic 1:500: handles (32 mm tube), grips (40 mm), legs (27 mm); the wheel is a disc 100 mm wide, its centre 200 mm across; pen 0.07 mm.", "Hüllmass auf 2 % gehalten. Für den Druck auf 80 mm verbreitert, innerhalb der Verbreiterung des realistischen 1:500: Holme (32-mm-Rohr), Griffe (40 mm), Beine (27 mm); das Rad ist eine 100 mm breite Scheibe, seine Mitte misst 200 mm; Stift 0,07 mm."),
        ("Merged against 1:200: floor, walls and rim into one closed wedge mass whose hollow is a burnt-orange plate of 800 x 550 mm set into its top, tyre and disc into one wheel disc, V legs into one upright bar, nose bow, struts and axle into the handle bars. Inks reduced to teal, brown-black and burnt orange.", "Gegenüber 1:200 verschmolzen: Boden, Wände und Rand zu einer geschlossenen Keilmasse, deren Höhlung eine oben eingelassene gebranntorange Platte von 800 x 550 mm ist, Reifen und Scheibe zu einer Radscheibe, die V-Beine zu einem aufrechten Stab, Nasenbügel, Streben und Achse in die Holmstäbe. Farben reduziert auf Petrol, Braunschwarz und Gebranntorange."),
        ("Dent, tape, bent handle, rim roll, nose bow, struts, axle, mustard and cream.", "Delle, Band, gebogener Holm, Randwulst, Nasenbügel, Streben, Achse, Senf und Creme."))
    modelled = decisions(
        ("10 unlit solids, one per drawn part: tray mass, hollow plate, wheel disc, wheel centre, two handles, two grips, two legs.", "10 unbeleuchtete Volumen, eines je gezeichnetem Teil: Muldenmasse, Höhlungsplatte, Radscheibe, Radmitte, zwei Holme, zwei Griffe, zwei Beine."),
        ("The tray is a boxy loft of three level sections, the hollow a boxy loft of two; discs are turned, handles, grips and legs round bars of 80 mm.", "Die Mulde ist ein kantiger Loft aus drei waagrechten Schnitten, die Höhlung einer aus zwei; die Scheiben sind gedreht, Holme, Griffe und Beine Rundstäbe von 80 mm."),
        ("The hollow plate stands 5 mm proud of the tray top and the wheel centre 6 mm proud of the disc so their inks stay clean.", "Die Höhlungsplatte steht 5 mm über die Muldenoberkante und die Radmitte 6 mm über die Scheibe vor, damit ihre Farben sauber bleiben."),
        ("Dent, tape, rim roll, nose bow, struts and axle have no solid.", "Delle, Band, Randwulst, Nasenbügel, Streben und Achse haben kein Volumen."))
    f.write(drawn, modelled)


SCALES = {50: s50, 100: s100, 200: s200, 500: s500}
if __name__ == "__main__":
    for scale in SCALES.values():
        scale()
