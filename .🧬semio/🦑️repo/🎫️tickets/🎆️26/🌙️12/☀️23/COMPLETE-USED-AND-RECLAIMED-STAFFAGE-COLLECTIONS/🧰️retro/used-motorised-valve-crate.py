"""🎛️ Retro: used motorised valves bedded in a slatted crate on a pallet, cream actuator hoods over teal and orange T-bodies on a mustard bed, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-motorised-valve-crate.md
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

SLUG = "used-motorised-valve-crate"
FOLDER = next(kit.CATALOG.glob("*/" + SLUG)).relative_to(kit.CATALOG).as_posix()
PA, CT, TH, FL, HE, HS = "pallet", "crate", "valves-threaded", "valves-flanged", "hero", "hero-stem"
PINE, SPRUCE, WOOL, BRONZE, CAST, PLATED, ABS, PVC, PIPE, FOIL = "pallet-timber", "crate-timber", "wood-wool", "valve-bronze", "grey-cast-iron", "plated-steel", "actuator-abs", "pvc-cable", "pipe-steel", "mineral-wool-shell"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used motorised valves in their crate: burnt-orange and mustard timber in alternating boards, brown-black posts, a mustard wood-wool bed, burnt-orange bronze and teal cast-iron T-bodies, cream actuator hoods with brown-black levers and cut cables, cream foil shells on rusty orange pipe ends.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Motorregelventile in ihrer Kiste gezeichnet: gebranntoranges und senfgelbes Holz Brett um Brett im Wechsel, braunschwarze Pfosten, ein senfgelbes Holzwollebett, gebranntorange Bronze- und petrolfarbene Grauguss-T-Körper, cremefarbene Antriebshauben mit braunschwarzen Hebeln und gekappten Kabeln, cremefarbene Folienschalen auf rostorangen Rohrenden."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (round(2 - near, 4), round(ahead, 4), round(up, 4))


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, **kw):
    """📦️ A square-edged timber or casing between hand-set faces."""
    f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, order(z0, x1, y1), **kw)


def prism(f, id, bone, outline, z0, z1, ink, material, **kw):
    """🔶️ A hand-set side outline swept across the crate."""
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, max(p[0] for p in outline), max(p[1] for p in outline)), **kw)


def lying(f, id, bone, stations, zc, ink, material, **kw):
    """🥖️ A turned part lying along the crate: stations (ahead, centre height, radius)."""
    f.run(id, bone, [(x, y, r, r, 2) for x, y, r in stations], ink, material, order(zc - max(s[2] for s in stations), stations[-1][0], max(s[1] + s[2] for s in stations)), zc=zc, **kw)


def standing(f, id, bone, stations, xc, zc, ink, material, **kw):
    """🗼️ A turned part standing upright: stations (height, radius)."""
    f.stack(id, bone, [(y, xc, r, r, 2) for y, r in stations], ink, material, order(zc - max(s[1] for s in stations), xc + max(s[1] for s in stations), stations[-1][0]), zc=zc, **kw)


def wire(f, id, bone, stations, ink, material, **kw):
    """🪢️ A cable, seam or chalk stroke through hand-set points (x, y, z, radius)."""
    f.path(id, bone, stations, ink, material, order(min(s[2] - s[3] for s in stations), max(s[0] + s[3] for s in stations), max(s[1] + s[3] for s in stations)), **kw)


def bare(f):
    """🧽️ Cream on the mustard bed needs no key line from above; it keeps the one it has against the paper in the upright views."""
    for shape in f.views["plan"]:
        if shape["id"].endswith(("-housing", "-actuators", "-shell")):
            shape["role"] = "body"


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    for side, z0, z1 in [("right", -.4, -.3), ("centre", -.0725, .0725), ("left", .3, .4)]:
        box(f, f"bottom-board-{side}", PA, 0, 1.2, 0, .022, z0, z1, MU, PINE)
        for row, x0, x1 in [("rear", 0, .145), ("mid", .5275, .6725), ("front", 1.055, 1.2)]:
            prism(f, f"block-{row}-{side}", PA, [(x0 + .008, .022), (x1 - .008, .022), (x1, .1), (x0, .1)], z0, z1, OR, PINE)
    for row, x0, x1 in [("rear", 0, .145), ("mid", .5275, .6725), ("front", 1.055, 1.2)]:
        box(f, f"cross-board-{row}", PA, x0, x1, .1, .122, -.4, .4, OR, PINE)
    for i, (z0, z1) in enumerate([(-.4, -.255), (-.214, -.114), (-.0725, .0725), (.114, .214), (.255, .4)], 1):
        box(f, f"deck-board-{i}", PA, 0, 1.2, .122, .144, z0, z1, MU if i % 2 else OR, PINE)
    box(f, "crate-floor", CT, .02, 1.18, .144, .164, -.38, .38, OR, SPRUCE)
    for side, z0, z1 in [("right", -.38, -.335), ("left", .335, .38)]:
        prism(f, f"post-rear-{side}", CT, [(.02, .164), (.065, .164), (.052, .444), (.02, .444)], z0, z1, BB, SPRUCE)
        prism(f, f"post-front-{side}", CT, [(1.135, .164), (1.18, .164), (1.18, .444), (1.148, .444)], z0, z1, BB, SPRUCE)
    box(f, "wood-wool", CT, .02, 1.18, .164, .214, -.38, .38, MU, WOOL)
    for i, (y0, y1) in enumerate([(.144, .214), (.259, .329), (.374, .444)], 1):
        ink = OR if i % 2 else MU
        if i == 3:
            prism(f, "slat-right-3", CT, [(0, .374), (1.2, .374), (1.2, .399), (1.092, .408), (1.2, .417), (1.2, .444), (0, .444)], -.4, -.38, ink, SPRUCE)
        else:
            box(f, f"slat-right-{i}", CT, 0, 1.2, y0, y1, -.4, -.38, ink, SPRUCE)
        box(f, f"slat-left-{i}", CT, 0, 1.2, y0, y1, .38, .4, ink, SPRUCE)
        box(f, f"slat-rear-{i}", CT, 0, .02, y0, y1, -.38, .38, ink, SPRUCE)
        box(f, f"slat-front-{i}", CT, 1.18, 1.2, y0, y1, -.38, .38, ink, SPRUCE)
    prism(f, "slat-right-3-splinter", CT, [(1.104, .408), (1.2, .402), (1.2, .414)], -.397, -.384, CR, SPRUCE)
    wire(f, "chalk-lot-1", CT, [(.3, .392, -.3985, .003), (.316, .43, -.3985, .003)], CR, SPRUCE, slender=True)
    wire(f, "chalk-lot-2", CT, [(.342, .43, -.3985, .003), (.374, .428, -.3985, .003), (.35, .392, -.3985, .003)], CR, SPRUCE, slender=True)
    wire(f, "chalk-lot-3", CT, [(.41, .431, -.3985, .003), (.398, .409, -.3985, .003), (.428, .392, -.3985, .003)], CR, SPRUCE, slender=True)

    def valve(tag, bone, material, ink, cx, cz, L, r, yc, rc, yb, yt, hx, hz, yh, side):
        if r > .06:
            lying(f, f"{tag}-run", bone, [(cx - L, yc, r), (cx - L + .018, yc, r), (cx - L + .021, yc, .044), (cx - .04, yc, .057), (cx + .04, yc, .057), (cx + L - .021, yc, .044), (cx + L - .018, yc, r), (cx + L, yc, r)], cz, ink, material)
        else:
            lying(f, f"{tag}-run", bone, [(cx - L, yc, r), (cx - L + .018, yc, r), (cx - L + .021, yc, .8 * r), (cx + L - .021, yc, .8 * r), (cx + L - .018, yc, r), (cx + L, yc, r)], cz, ink, material)
        standing(f, f"{tag}-chest", bone, [(yb, .85 * rc), (yb + .025, rc), (yt - .034, rc), (yt - .022, .7 * rc), (yt - .012, rc), (yt, rc)], cx, cz, ink, material)
        box(f, f"{tag}-post-rear", bone, cx - .038, cx - .026, yt, yt + .05, cz - .006, cz + .006, BB, PLATED)
        box(f, f"{tag}-post-front", bone, cx + .026, cx + .038, yt, yt + .05, cz - .006, cz + .006, BB, PLATED)
        if tag == "hero":
            standing(f, "hero-stem", HS, [(yt - .02, .012), (yt + .018, .012), (yt + .02, .016), (yt + .034, .016), (yt + .036, .01), (yt + .05, .01)], cx, cz, MU, PLATED)
        else:
            standing(f, f"{tag}-stem", bone, [(yt, .012), (yt + .018, .012), (yt + .02, .016), (yt + .034, .016), (yt + .036, .01), (yt + .05, .01)], cx, cz, MU, PLATED)
        y0 = yt + .05
        box(f, f"{tag}-housing-skirt", bone, cx - hx, cx + hx, y0, y0 + .016, cz - hz, cz + hz, MU, ABS)
        prism(f, f"{tag}-housing", bone, [(cx - hx, y0 + .016), (cx + hx, y0 + .016), (cx + hx, yh - .012), (cx + hx - .012, yh), (cx - hx + .012, yh), (cx - hx, yh - .012)], cz - hz, cz + hz, CR, ABS, role="detail")
        top = min(yh + .012, .5785)
        prism(f, f"{tag}-lever", bone, [(cx - .012, yh), (cx + .058, yh), (cx + .058, yh + .007), (cx + .01, top), (cx - .012, top)], cz + .012, cz + .028, BB, PLATED)
        if side:
            wire(f, f"{tag}-cable", bone, [(cx + .025, y0 + .022, cz + side * (hz - .006), .009), (cx + .025, y0 + .016, cz + side * (hz + .04), .009), (cx + .025, y0 - .008, cz + side * (hz + .078), .008)], BB, PVC)
        else:
            wire(f, f"{tag}-cable", bone, [(cx + hx - .006, y0 + .03, -.025, .009), (cx + hx + .045, y0 + .024, -.025, .009), (cx + hx + .085, y0 + .002, -.025, .008)], BB, PVC)

    valve("a1", TH, BRONZE, OR, .14, .24, .053, .0275, .2365, .04, .184, .306, .05, .04, .452, 1)
    valve("a2", TH, BRONZE, OR, .34, .24, .053, .0275, .2365, .04, .184, .306, .05, .04, .452, 1)
    valve("a3", TH, BRONZE, OR, .54, .24, .06, .033, .244, .04, .184, .322, .05, .04, .467, 1)
    valve("hero", HE, BRONZE, OR, .74, .24, .06, .033, .244, .04, .184, .322, .05, .04, .467, 1)
    valve("c1", TH, CAST, TE, .15, -.24, .065, .036, .249, .04, .184, .333, .062, .05, .503, -1)
    valve("c2", TH, CAST, TE, .38, -.24, .065, .036, .249, .04, .184, .333, .062, .05, .503, -1)
    valve("c3", TH, CAST, TE, .62, -.24, .075, .044, .259, .048, .184, .355, .062, .05, .525, -1)
    valve("c4", TH, CAST, TE, .87, -.24, .075, .044, .259, .048, .184, .355, .062, .05, .525, -1)
    valve("f1", FL, CAST, TE, .16, 0, .115, .082, .286, .058, .216, .397, .062, .05, .567, 0)
    valve("f2", FL, CAST, TE, .46, 0, .115, .082, .286, .058, .216, .397, .062, .05, .567, 0)
    for tag, a, b, c in [("f1-rear", .045, .042, .04), ("f1-front", .275, .278, .28), ("f2-front", .575, .578, .58)]:
        lying(f, f"{tag}-rust", FL, sorted([(a, .286, .062), (b, .286, .06)]), 0, OR, CAST)
        lying(f, f"{tag}-bore", FL, sorted([(b, .286, .034), (c, .286, .034)]), 0, BB, CAST)
    lying(f, "f2-rear-bore", FL, [(.342, .286, .034), (.345, .286, .034)], 0, BB, CAST)
    for tag, x, y, r in [("c1", .215, .249, .022), ("c2", .445, .249, .022), ("c3", .695, .259, .028), ("c4", .945, .259, .028)]:
        lying(f, f"{tag}-bore", TH, [(x, y, r), (x + .002, y, r)], -.24, BB, CAST)
    lying(f, "a1-hemp", TH, [(.108, .2365, .0265), (.117, .2365, .025)], .24, CR, BRONZE)
    lying(f, "a3-hemp", TH, [(.57, .244, .0305), (.579, .244, .032)], .24, CR, BRONZE)
    lying(f, "c2-hemp", TH, [(.336, .249, .0335), (.346, .249, .0345)], -.24, CR, CAST)
    lying(f, "stub-hot-pipe", "stub-hot", [(.66, .265, .021), (.96, .265, .021)], .06, OR, PIPE)
    f.run("stub-hot-shell", "stub-hot", [(.69, .265, .051, .051, 2), (.775, .265, .051, .051, 2), (.81, .2625, .0485, .051, 2), (.845, .265, .051, .051, 2), (.93, .265, .051, .051, 2)], CR, FOIL, order(.009, .93, .316), zc=.06, role="detail")
    wire(f, "stub-hot-seam", "stub-hot", [(.696, .3155, .06, .003), (.775, .3155, .063, .003), (.81, .3105, .066, .003), (.845, .3155, .063, .003), (.924, .3155, .06, .003)], BB, FOIL, slender=True)
    lying(f, "stub-mixed-pipe", "stub-mixed", [(.66, .265, .021), (.96, .265, .021)], -.06, OR, PIPE)
    f.run("stub-mixed-shell", "stub-mixed", [(.69, .265, .051, .051, 2), (.735, .265, .051, .051, 2), (.765, .2625, .0485, .051, 2), (.8, .265, .051, .051, 2), (.93, .265, .051, .051, 2)], CR, FOIL, order(-.111, .93, .316), zc=-.06, role="detail")
    wire(f, "stub-mixed-seam", "stub-mixed", [(.696, .3155, -.06, .003), (.735, .3155, -.057, .003), (.765, .3105, -.054, .003), (.8, .3155, -.057, .003), (.924, .3155, -.06, .003)], BB, FOIL, slender=True)
    standing(f, "stub-cool-pipe", "stub-cool", [(.194, .021), (.494, .021)], 1.06, 0, OR, PIPE)
    f.stack("stub-cool-shell", "stub-cool", [(.224, 1.06, .051, .051, 2), (.33, 1.06, .051, .051, 2), (.365, 1.06, .051, .0485, 2), (.4, 1.06, .051, .051, 2), (.464, 1.06, .051, .051, 2)], CR, FOIL, order(-.051, 1.111, .464), role="detail")
    wire(f, "stub-cool-seam", "stub-cool", [(1.06, .23, -.0505, .003), (1.063, .33, -.0505, .003), (1.066, .365, -.048, .003), (1.063, .4, -.0505, .003), (1.06, .458, -.0505, .003)], BB, FOIL, slender=True)
    drawn = decisions(
        ("A low slatted crate in burnt orange and mustard on its pallet, overtopped by ten cream actuator hoods of two sizes, each on a mustard skirt with a brown-black lever and a cut cable; through the 45 mm gaps the teal cast-iron and burnt-orange bronze T-bodies lie on a mustard bed beside three cream foil shells.", "Eine niedrige Lattenkiste in Gebranntorange und Senfgelb auf ihrer Palette, überragt von zehn cremefarbenen Antriebshauben in zwei Grössen, jede auf senfgelbem Sockelband mit braunschwarzem Hebel und gekapptem Kabel; durch die 45 mm breiten Fugen liegen die petrolfarbenen Grauguss- und gebranntorangen Bronze-T-Körper auf senfgelbem Bett neben drei cremefarbenen Folienschalen."),
        ("Envelope 1.2 x 0.8 x 0.5785 m as the asset. Blocks splay from 129 mm at the foot to 145 mm under the cross board, posts taper inwards from 45 to 32 mm, hoods lose 12 mm at both top corners, levers thin from 12 to 7 mm towards the tip; runs are spools with 18 mm collars and a neck at four fifths of the collar radius.", "Hüllmass 1,2 x 0,8 x 0,5785 m wie das Asset. Klötze spreizen sich von 129 mm am Fuss auf 145 mm unter dem Querbrett, Pfosten verjüngen sich nach innen von 45 auf 32 mm, Hauben verlieren 12 mm an beiden oberen Ecken, Hebel werden zur Spitze von 12 auf 7 mm dünner; die Durchgänge sind Spulen mit 18 mm Bund und einem Hals von vier Fünfteln des Bundradius."),
        ("The yellowing is one 16 mm mustard skirt per hood; rust is three orange discs on flange faces, bores are eight brown-black discs (four flange faces, the front ends of row C), hemp is three cream rings (a1, a3, c2), the chalk lot number three cream strokes on the top right slat, its split end a V-notch 108 mm deep with a cream splinter, every foil shell has one 5 mm dent with a kinked brown-black seam.", "Die Vergilbung ist ein 16 mm hohes senfgelbes Sockelband je Haube; Rost sind drei orange Scheiben auf Flanschflächen, Bohrungen acht braunschwarze Scheiben (vier Flanschflächen, die vorderen Enden der Reihe C), Hanf drei cremefarbene Ringe (a1, a3, c2), die Kreide-Losnummer drei cremefarbene Striche auf der obersten rechten Latte, ihr gespaltenes Ende eine 108 mm tiefe V-Kerbe mit cremefarbenem Splitter, jede Folienschale hat eine 5 mm tiefe Delle mit geknickter braunschwarzer Naht."),
        ("Nail heads, grain, type plates, cover screws, indicator windows, lever pivots, flange bolt holes, thread turns, the hemp of the other seven valves.", "Nagelköpfe, Maserung, Typenschilder, Deckelschrauben, Anzeigefenster, Hebeldrehpunkte, Flanschlöcher, Gewindegänge, der Hanf der übrigen sieben Ventile."))
    modelled = decisions(
        ("The same parts in the round, unlit spot colours: an open crate of twelve separate slats, four posts, a floor and a bed, with the valves standing free inside.", "Dieselben Teile als Körper in unbeleuchteten Schmuckfarben: eine offene Kiste aus zwölf einzelnen Latten, vier Pfosten, Boden und Bett, die Ventile stehen frei darin."),
        ("Runs, chests, stems, pipes and shells are round lofts through hand-set stations; timber, hoods, skirts, posts and levers are extruded side outlines.", "Durchgänge, Gehäuse, Spindeln, Rohre und Schalen sind runde Lofts durch handgesetzte Stationen; Holz, Hauben, Sockelbänder, Pfosten und Hebel sind extrudierte Seitenumrisse."),
        ("Rust and bores are 2 to 3 mm discs proud of the faces, hemp rings 9 mm long, chalk and seams 6 mm slender bars; the hero stem alone hangs on its own bone and starts 20 mm inside the chest so that it can rise 15 mm.", "Rost und Bohrungen sind 2 bis 3 mm starke Scheiben vor den Flächen, Hanfringe 9 mm lang, Kreide und Nähte 6 mm starke schlanke Stäbe; nur die Spindel des zehnten Ventils hängt an ihrem eigenen Knochen und beginnt 20 mm im Gehäuse, damit sie 15 mm steigen kann."),
        ("Everything the drawing of this scale omits; unions and clamps are anchors only.", "Alles, was die Zeichnung dieses Massstabs weglässt; Verschraubungen und Schellen sind nur Anker."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for side, z0, z1 in [("right", -.4, -.3), ("centre", -.075, .075), ("left", .3, .4)]:
        box(f, f"bottom-board-{side}", PA, 0, 1.2, 0, .022, z0, z1, MU, PINE)
        for row, x0, x1 in [("rear", 0, .145), ("mid", .53, .67), ("front", 1.055, 1.2)]:
            prism(f, f"block-{row}-{side}", PA, [(x0 + .012, .022), (x1 - .012, .022), (x1, .1), (x0, .1)], z0, z1, OR, PINE)
    box(f, "deck", PA, 0, 1.2, .1, .144, -.4, .4, MU, PINE)
    box(f, "crate-floor", CT, .02, 1.18, .144, .164, -.38, .38, OR, SPRUCE)
    for side, z0, z1 in [("right", -.38, -.335), ("left", .335, .38)]:
        prism(f, f"post-rear-{side}", CT, [(.02, .164), (.065, .164), (.05, .444), (.02, .444)], z0, z1, BB, SPRUCE)
        prism(f, f"post-front-{side}", CT, [(1.135, .164), (1.18, .164), (1.18, .444), (1.15, .444)], z0, z1, BB, SPRUCE)
    box(f, "wood-wool", CT, .02, 1.18, .164, .214, -.38, .38, MU, WOOL)
    for i, (y0, y1) in enumerate([(.144, .214), (.259, .329), (.374, .444)], 1):
        ink = OR if i % 2 else MU
        if i == 3:
            prism(f, "slat-right-3", CT, [(0, .374), (1.2, .374), (1.2, .394), (1.08, .409), (1.2, .424), (1.2, .444), (0, .444)], -.4, -.38, ink, SPRUCE)
        else:
            box(f, f"slat-right-{i}", CT, 0, 1.2, y0, y1, -.4, -.38, ink, SPRUCE)
        box(f, f"slat-left-{i}", CT, 0, 1.2, y0, y1, .38, .4, ink, SPRUCE)
        box(f, f"slat-rear-{i}", CT, 0, .02, y0, y1, -.38, .38, ink, SPRUCE)
        box(f, f"slat-front-{i}", CT, 1.18, 1.2, y0, y1, -.38, .38, ink, SPRUCE)
    wire(f, "chalk-lot-1", CT, [(.3, .39, -.397, .005), (.33, .43, -.397, .005)], CR, SPRUCE, slender=True)
    wire(f, "chalk-lot-2", CT, [(.37, .43, -.397, .005), (.41, .428, -.397, .005), (.38, .39, -.397, .005)], CR, SPRUCE, slender=True)

    def valve(tag, bone, material, ink, cx, cz, L, r, yc, neck, bonnet, yt, hx, hz, yh):
        if r > .06:
            lying(f, f"{tag}-run", bone, [(cx - L, yc, r), (cx - L + .03, yc, r), (cx - L + .033, yc, .05), (cx + L - .033, yc, .05), (cx + L - .03, yc, r), (cx + L, yc, r)], cz, ink, material)
        else:
            lying(f, f"{tag}-run", bone, [(cx - L, yc, r), (cx - L + .03, yc, r), (cx - L + .032, yc, r - .006), (cx + L - .032, yc, r - .006), (cx + L - .03, yc, r), (cx + L, yc, r)], cz, ink, material)
        standing(f, f"{tag}-chest", bone, [(.184 if r < .06 else .216, neck), (yt - .033, neck), (yt - .03, bonnet), (yt, bonnet)], cx, cz, ink, material)
        box(f, f"{tag}-yoke", bone, cx - .038, cx + .038, yt, yt + .05, cz - .01, cz + .01, BB, PLATED)
        prism(f, f"{tag}-housing", bone, [(cx - hx, yt + .05), (cx + hx, yt + .05), (cx + hx, yh - .018), (cx + hx - .018, yh), (cx - hx + .018, yh), (cx - hx, yh - .018)], cz - hz, cz + hz, CR, ABS, role="detail")
        box(f, f"{tag}-lever", bone, cx - .012, cx + .058, yh, min(yh + .015, .5815), cz + .005, cz + .035, BB, PLATED)

    valve("a1", TH, BRONZE, OR, .14, .24, .053, .028, .237, .03, .038, .306, .05, .04, .452)
    valve("a2", TH, BRONZE, OR, .34, .24, .053, .028, .237, .03, .038, .306, .05, .04, .452)
    valve("a3", TH, BRONZE, OR, .54, .24, .06, .033, .244, .032, .039, .322, .05, .04, .467)
    valve("hero", HE, BRONZE, OR, .74, .24, .06, .033, .244, .032, .039, .322, .05, .04, .467)
    valve("c1", TH, CAST, TE, .15, -.24, .065, .036, .249, .034, .04, .333, .062, .05, .503)
    valve("c2", TH, CAST, TE, .38, -.24, .065, .036, .249, .034, .04, .333, .062, .05, .503)
    valve("c3", TH, CAST, TE, .62, -.24, .075, .044, .259, .04, .048, .355, .062, .05, .525)
    valve("c4", TH, CAST, TE, .87, -.24, .075, .044, .259, .04, .048, .355, .062, .05, .525)
    valve("f1", FL, CAST, TE, .16, 0, .115, .082, .286, .046, .056, .397, .062, .05, .567)
    valve("f2", FL, CAST, TE, .46, 0, .115, .082, .286, .046, .056, .397, .062, .05, .567)
    standing(f, "hero-stem", HS, [(.302, .016), (.372, .016)], .74, .24, MU, PLATED)
    wire(f, "a1-cable", TH, [(.165, .38, .272, .015), (.165, .372, .33, .015), (.165, .35, .36, .015)], BB, PVC)
    wire(f, "hero-cable", HE, [(.765, .396, .272, .015), (.765, .388, .33, .015), (.765, .366, .36, .015)], BB, PVC)
    wire(f, "c1-cable", TH, [(.175, .408, -.282, .015), (.175, .4, -.335, .015), (.175, .378, -.362, .015)], BB, PVC)
    wire(f, "c3-cable", TH, [(.645, .43, -.282, .015), (.645, .422, -.335, .015), (.645, .4, -.362, .015)], BB, PVC)
    wire(f, "f2-cable", FL, [(.514, .476, -.025, .015), (.565, .47, -.025, .015), (.6, .448, -.025, .015)], BB, PVC)
    lying(f, "f1-rear-rust", FL, [(.041, .286, .064), (.045, .286, .066)], 0, OR, CAST)
    lying(f, "f1-rear-bore", FL, [(.038, .286, .036), (.041, .286, .036)], 0, BB, CAST)
    lying(f, "f2-front-rust", FL, [(.575, .286, .066), (.579, .286, .064)], 0, OR, CAST)
    lying(f, "f2-front-bore", FL, [(.579, .286, .036), (.582, .286, .036)], 0, BB, CAST)
    lying(f, "c4-bore", TH, [(.945, .259, .03), (.948, .259, .03)], -.24, BB, CAST)
    lying(f, "stub-hot-pipe", "stub-hot", [(.66, .265, .021), (.96, .265, .021)], .06, OR, PIPE)
    f.run("stub-hot-shell", "stub-hot", [(.69, .265, .051, .051, 2), (.76, .265, .051, .051, 2), (.81, .26, .046, .051, 2), (.86, .265, .051, .051, 2), (.93, .265, .051, .051, 2)], CR, FOIL, order(.009, .93, .316), zc=.06, role="detail")
    lying(f, "stub-mixed-pipe", "stub-mixed", [(.66, .265, .021), (.96, .265, .021)], -.06, OR, PIPE)
    lying(f, "stub-mixed-shell", "stub-mixed", [(.69, .265, .051), (.93, .265, .051)], -.06, CR, FOIL, role="detail")
    standing(f, "stub-cool-pipe", "stub-cool", [(.194, .021), (.494, .021)], 1.06, 0, OR, PIPE)
    standing(f, "stub-cool-shell", "stub-cool", [(.224, .051), (.464, .051)], 1.06, 0, CR, FOIL, role="detail")
    drawn = decisions(
        ("The crate still in three rows of slats, burnt orange, mustard, burnt orange, on a pallet with one mustard deck; ten cream hoods with brown-black levers stand above the rim over teal and burnt-orange spools on the mustard bed, three cream shells with orange pipe ends beside them.", "Die Kiste weiterhin in drei Lattenreihen, gebranntorange, senfgelb, gebranntorange, auf einer Palette mit einem senfgelben Deck; zehn cremefarbene Hauben mit braunschwarzen Hebeln stehen über dem Rand, darunter petrolfarbene und gebranntorange Spulen auf dem senfgelben Bett, daneben drei cremefarbene Schalen mit orangen Rohrenden."),
        ("Envelope 1.2 x 0.8 x 0.5815 m as the realistic drawing of this scale. Thickened to the 30 mm feature: collars and flanges 30 mm long, levers 30 mm wide and 15 mm high (true 16 x 12 mm), cables 30 mm thick (true 18 mm), the hero stem 32 mm (true 24 mm), hood corners cut by 18 mm, blocks splay by 12 mm, posts taper from 45 to 30 mm.", "Hüllmass 1,2 x 0,8 x 0,5815 m wie die realistische Zeichnung dieses Massstabs. Auf das 30-mm-Merkmal verstärkt: Bunde und Flansche 30 mm lang, Hebel 30 mm breit und 15 mm hoch (wahr 16 x 12 mm), Kabel 30 mm stark (wahr 18 mm), die Spindel des zehnten Ventils 32 mm (wahr 24 mm), Haubenecken um 18 mm gekappt, Klötze spreizen sich um 12 mm, Pfosten verjüngen sich von 45 auf 30 mm."),
        ("Against 1:50: cross and deck boards are one mustard deck; both posts of a yoke and the stem are one brown-black plate 76 x 20 mm (the hero keeps its mustard stem in front of it); the mustard skirts are gone; cables counted down from ten to five (a1, hero, c1, c3, f2), rust from three to two, bores from eight to three, chalk from three strokes to two of 10 mm, dents from three to one of 10 mm on the hot shell; the split is a notch 120 x 30 mm.", "Gegenüber 1:50: Quer- und Deckbretter sind ein senfgelbes Deck; beide Pfosten eines Jochs und die Spindel sind eine braunschwarze Platte von 76 x 20 mm (das zehnte Ventil behält davor seine senfgelbe Spindel); die senfgelben Sockelbänder entfallen; Kabel von zehn auf fünf gezählt (a1, hero, c1, c3, f2), Rost von drei auf zwei, Bohrungen von acht auf drei, Kreide von drei Strichen auf zwei von 10 mm, Dellen von drei auf eine von 10 mm an der heissen Schale; der Spalt ist eine Kerbe von 120 x 30 mm."),
        ("Hemp, foil seams, the splinter, nail heads, grain, type plates, screws, windows, five cables.", "Hanf, Foliennähte, der Splitter, Nagelköpfe, Maserung, Typenschilder, Schrauben, Fenster, fünf Kabel."))
    modelled = decisions(
        ("The drawing in the round: an open crate with floor, bed, four posts and twelve slats around ten free-standing valves.", "Die Zeichnung als Körper: eine offene Kiste mit Boden, Bett, vier Pfosten und zwölf Latten um zehn frei stehende Ventile."),
        ("Round lofts for runs, chests, pipes, shells and cables; extruded outlines for timber, yokes, hoods and levers.", "Runde Lofts für Durchgänge, Gehäuse, Rohre, Schalen und Kabel; extrudierte Umrisse für Holz, Joche, Hauben und Hebel."),
        ("Rust and bore discs are 3 to 4 mm thick, chalk strokes 10 mm slender bars; the hero stem is a 32 mm cylinder on its own bone through the yoke plate.", "Rost- und Bohrungsscheiben sind 3 bis 4 mm stark, Kreidestriche 10 mm starke schlanke Stäbe; die Spindel des zehnten Ventils ist ein 32-mm-Zylinder an ihrem eigenen Knochen durch die Jochplatte."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for side, z0, z1 in [("right", -.4, -.3), ("centre", -.075, .075), ("left", .3, .4)]:
        for row, x0, x1 in [("rear", 0, .15), ("mid", .525, .675), ("front", 1.05, 1.2)]:
            box(f, f"block-{row}-{side}", PA, x0, x1, 0, .1, z0, z1, OR, PINE)
    box(f, "deck", PA, 0, 1.2, .1, .144, -.4, .4, MU, PINE)
    box(f, "wood-wool", CT, .036, 1.164, .144, .214, -.364, .364, MU, WOOL)
    for side, z0, z1 in [("right", -.364, -.314), ("left", .314, .364)]:
        box(f, f"post-rear-{side}", CT, .036, .086, .214, .444, z0, z1, BB, SPRUCE)
        box(f, f"post-front-{side}", CT, 1.114, 1.164, .214, .444, z0, z1, BB, SPRUCE)
    for band, y0, y1 in [("lower", .144, .264), ("upper", .324, .444)]:
        box(f, f"wall-right-{band}", CT, 0, 1.2 if band == "lower" else 1.11, y0, y1, -.4, -.364, OR, SPRUCE)
        box(f, f"wall-left-{band}", CT, 0, 1.2, y0, y1, .364, .4, OR, SPRUCE)
        box(f, f"wall-rear-{band}", CT, 0, .036, y0, y1, -.364, .364, OR, SPRUCE)
        box(f, f"wall-front-{band}", CT, 1.164, 1.2, y0, y1, -.364, .364, OR, SPRUCE)
    box(f, "wall-right-split", CT, 1.11, 1.164, .349, .419, -.4, -.364, CR, SPRUCE)

    def valve(tag, bone, material, ink, cx, cz, L, r, waist, yc, rc, yb, y0, hx, hz, yh):
        if r > .06:
            lying(f, f"{tag}-run", bone, [(cx - L, yc, r), (cx - L + .05, yc, r), (cx - L + .053, yc, waist), (cx + L - .053, yc, waist), (cx + L - .05, yc, r), (cx + L, yc, r)], cz, ink, material)
        else:
            lying(f, f"{tag}-run", bone, [(cx - L, yc, r), (cx, yc, waist), (cx + L, yc, r)], cz, ink, material)
        standing(f, f"{tag}-chest", bone, [(yb, rc), (y0, rc)], cx, cz, ink, material)
        box(f, f"{tag}-housing", bone, cx - hx, cx + hx, y0 if tag != "hero" else .372, yh, cz - hz, cz + hz, CR, ABS, role="detail")

    valve("a1", TH, BRONZE, OR, .14, .24, .055, .029, .025, .238, .03, .184, .356, .05, .04, .452)
    valve("a2", TH, BRONZE, OR, .34, .24, .055, .029, .025, .238, .03, .184, .356, .05, .04, .452)
    valve("a3", TH, BRONZE, OR, .54, .24, .06, .033, .027, .244, .03, .184, .372, .05, .04, .467)
    valve("hero", HE, BRONZE, OR, .74, .24, .06, .033, .027, .244, .03, .184, .322, .05, .04, .467)
    valve("c1", TH, CAST, TE, .15, -.24, .065, .036, .03, .249, .032, .184, .383, .055, .05, .503)
    valve("c2", TH, CAST, TE, .38, -.24, .065, .036, .03, .249, .032, .184, .383, .055, .05, .503)
    valve("c3", TH, CAST, TE, .62, -.24, .075, .044, .036, .259, .034, .184, .405, .055, .05, .525)
    valve("c4", TH, CAST, TE, .87, -.24, .075, .044, .036, .259, .034, .184, .405, .055, .05, .525)
    valve("f1", FL, CAST, TE, .16, 0, .115, .082, .05, .286, .045, .216, .447, .055, .05, .5665)
    valve("f2", FL, CAST, TE, .46, 0, .115, .082, .05, .286, .045, .216, .447, .055, .05, .5665)
    standing(f, "hero-stem", HS, [(.302, .025), (.372, .025)], .74, .24, MU, PLATED)
    lying(f, "stub-hot-pipe", "stub-hot", [(.66, .265, .025), (.96, .265, .025)], .06, OR, PIPE)
    lying(f, "stub-hot-shell", "stub-hot", [(.71, .265, .051), (.91, .265, .051)], .06, CR, FOIL, role="detail")
    lying(f, "stub-mixed-pipe", "stub-mixed", [(.66, .265, .025), (.96, .265, .025)], -.06, OR, PIPE)
    lying(f, "stub-mixed-shell", "stub-mixed", [(.71, .265, .051), (.91, .265, .051)], -.06, CR, FOIL, role="detail")
    standing(f, "stub-cool-pipe", "stub-cool", [(.194, .025), (.494, .025)], 1.06, 0, OR, PIPE)
    standing(f, "stub-cool-shell", "stub-cool", [(.244, .051), (.444, .051)], 1.06, 0, CR, FOIL, role="detail")
    bare(f)
    drawn = decisions(
        ("A burnt-orange crate of two bands with a 60 mm slit on nine orange blocks under a mustard deck; ten cream boxes stand over the rim, teal and orange spools show in the slit, three cream shells with orange ends lie on the mustard bed.", "Eine gebranntorange Kiste aus zwei Bändern mit 60 mm Schlitz auf neun orangen Klötzen unter einem senfgelben Deck; zehn cremefarbene Kästen stehen über dem Rand, petrolfarbene und orange Spulen zeigen sich im Schlitz, drei cremefarbene Schalen mit orangen Enden liegen auf dem senfgelben Bett."),
        ("Envelope 1.2 x 0.8 x 0.5665 m as the realistic drawing of this scale. Thickened inwards to the 36 mm carrier: crate walls from 20 to 36 mm, posts from 45 to 50 mm; bare pipes from 42 to 50 mm, their free ends from 30 to 50 mm (shells 200 mm instead of 240 mm), the hero stem from 24 to 50 mm, flanges 50 mm long, the smallest run waist 50 mm.", "Hüllmass 1,2 x 0,8 x 0,5665 m wie die realistische Zeichnung dieses Massstabs. Nach innen auf den 36-mm-Träger verstärkt: Kistenwände von 20 auf 36 mm, Pfosten von 45 auf 50 mm; blanke Rohre von 42 auf 50 mm, ihre freien Enden von 30 auf 50 mm (Schalen 200 statt 240 mm), die Spindel des zehnten Ventils von 24 auf 50 mm, Flansche 50 mm lang, die kleinste Taille eines Durchgangs 50 mm."),
        ("Against 1:100: three slat rows are two bands of 120 mm, the floor is the bed itself, bottom boards join the blocks, yoke and chest are one cylinder up to the hood, runs are waisted spools without collars; the split end is the upper right band cut 90 mm short with a cream stump 54 x 70 mm; the hero keeps a mustard stem between chest and hood.", "Gegenüber 1:100: drei Lattenreihen sind zwei Bänder von 120 mm, der Boden ist das Bett selbst, die Bodenbretter gehen in den Klötzen auf, Joch und Gehäuse sind ein Zylinder bis zur Haube, die Durchgänge taillierte Spulen ohne Bund; das gespaltene Ende ist das um 90 mm gekürzte obere rechte Band mit einem cremefarbenen Stumpf von 54 x 70 mm; das zehnte Ventil behält eine senfgelbe Spindel zwischen Gehäuse und Haube."),
        ("Levers, cables, rust, bores, chalk, dents, hood chamfers.", "Hebel, Kabel, Rost, Bohrungen, Kreide, Dellen, Haubenfasen."))
    modelled = decisions(
        ("The drawing in the round: the crate stays hollow, eight wall bands and four posts around the bed, the valves free inside.", "Die Zeichnung als Körper: die Kiste bleibt hohl, acht Wandbänder und vier Pfosten um das Bett, die Ventile frei darin."),
        ("Boxes for timber and hoods, round lofts for spools, chests, pipes and shells.", "Quader für Holz und Hauben, runde Lofts für Spulen, Gehäuse, Rohre und Schalen."),
        ("Walls 36 mm, posts 50 mm, pipes 50 mm as in the drawing; the hero stem is a 50 mm cylinder on its own bone.", "Wände 36 mm, Pfosten 50 mm, Rohre 50 mm wie in der Zeichnung; die Spindel des zehnten Ventils ist ein 50-mm-Zylinder an ihrem eigenen Knochen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for row, x0, x1 in [("rear", 0, .17), ("mid", .515, .685), ("front", 1.03, 1.2)]:
        box(f, f"runner-{row}", PA, x0, x1, 0, .144, -.4, .4, MU, PINE)
    box(f, "wood-wool", CT, .08, 1.12, .144, .224, -.32, .32, MU, WOOL)
    box(f, "wall-right", CT, 0, 1.2, .144, .444, -.4, -.32, OR, SPRUCE)
    box(f, "wall-left", CT, 0, 1.2, .144, .444, .32, .4, OR, SPRUCE)
    box(f, "wall-rear", CT, 0, .08, .144, .444, -.32, .32, OR, SPRUCE)
    box(f, "wall-front", CT, 1.12, 1.2, .144, .444, -.32, .32, OR, SPRUCE)
    box(f, "row-a-bodies", TH, .09, .6, .184, .372, .19, .29, OR, BRONZE)
    box(f, "row-a-actuators", TH, .09, .6, .372, .472, .19, .29, CR, ABS, role="detail")
    box(f, "row-c-bodies", TH, .09, .94, .184, .447, -.29, -.19, TE, CAST)
    box(f, "row-c-actuators", TH, .09, .94, .447, .5665, -.29, -.19, CR, ABS, role="detail")
    box(f, "flanged-bodies", FL, .09, .57, .204, .447, -.08, .08, TE, CAST)
    box(f, "flanged-actuators", FL, .1, .52, .447, .5665, -.05, .05, CR, ABS, role="detail")
    box(f, "hero-body", HE, .69, .79, .184, .372, .19, .29, OR, BRONZE)
    box(f, "hero-housing", HE, .69, .79, .372, .472, .19, .29, CR, ABS, role="detail")
    lying(f, "stub-hot-shell", "stub-hot", [(.66, .265, .051), (.96, .265, .051)], .06, CR, FOIL, role="detail")
    lying(f, "stub-mixed-shell", "stub-mixed", [(.66, .265, .051), (.96, .265, .051)], -.06, CR, FOIL, role="detail")
    standing(f, "stub-cool-shell", "stub-cool", [(.194, .051), (.494, .051)], 1.06, 0, CR, FOIL, role="detail")
    bare(f)
    drawn = decisions(
        ("Pictogram: a burnt-orange box on three mustard runners, two cream bars and a cream block above the rim, from above three cream rows, the middle one on its teal flange block, on a mustard bed with two lying cream shells and one standing.", "Piktogramm: ein gebranntoranger Kasten auf drei senfgelben Kufen, zwei cremefarbene Balken und ein cremefarbener Block über dem Rand, von oben drei cremefarbene Reihen, die mittlere auf ihrem petrolfarbenen Flanschblock, auf senfgelbem Bett mit zwei liegenden cremefarbenen Schalen und einer stehenden."),
        ("Envelope 1.2 x 0.8 x 0.5665 m as the realistic drawing of this scale. Widened to the 80 mm carrier and the 100 mm feature: crate walls from 20 to 80 mm inwards (the realistic 1:500 states 75 mm), runners 170 mm (blocks 145 mm), valve rows and the hero 100 mm wide (true 80 mm), hoods of row A and of the hero 100 mm high (true 95 mm).", "Hüllmass 1,2 x 0,8 x 0,5665 m wie die realistische Zeichnung dieses Massstabs. Auf den 80-mm-Träger und das 100-mm-Merkmal verbreitert: Kistenwände nach innen von 20 auf 80 mm (das realistische 1:500 nennt 75 mm), Kufen 170 mm (Klötze 145 mm), Ventilreihen und das zehnte Ventil 100 mm breit (wahr 80 mm), Hauben der Reihe A und des zehnten Ventils 100 mm hoch (wahr 95 mm)."),
        ("Against 1:200: the wall bands are four closed walls, blocks and deck are three runners across the pallet, the valves of a row are one body bar and one cream hood bar, the hero is one orange block with one cream hood on its own bone, pipes are part of their shells; three inks and cream remain.", "Gegenüber 1:200: die Wandbänder sind vier geschlossene Wände, Klötze und Deck drei Kufen quer zur Palette, die Ventile einer Reihe ein Körperbalken und ein cremefarbener Haubenbalken, das zehnte Ventil ein oranger Block mit einer cremefarbenen Haube an seinem eigenen Knochen, die Rohre gehen in ihren Schalen auf; es bleiben drei Farben und Creme."),
        ("Slits, posts, posts of the yokes, the hero stem, the split end, bare pipe ends.", "Schlitze, Pfosten, Jochpfosten, die Spindel des zehnten Ventils, das gespaltene Ende, blanke Rohrenden."))
    modelled = decisions(
        ("The pictogram in the round: 19 unlit solids, the crate still four walls around a bed.", "Das Piktogramm als Körper: 19 unbeleuchtete Volumen, die Kiste weiterhin vier Wände um ein Bett."),
        ("Boxes of 80 to 170 mm and three round shells of 102 mm.", "Quader von 80 bis 170 mm und drei runde Schalen von 102 mm."),
        ("The hero, its hood and the three shells keep their own bones, so the tenth valve and the offcuts still leave the crate.", "Das zehnte Ventil, seine Haube und die drei Schalen behalten ihre eigenen Knochen, so verlassen das zehnte Ventil und die Rohrstücke weiterhin die Kiste."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
