"""🌀️ Retro: used wall-hung heat recovery unit on a Euro pallet, open teal cabinet with a cream hexagonal exchanger on black foam, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-mvhr-wall-unit.md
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

SLUG, FOLDER = "used-mvhr-wall-unit", "🧱️components/used-mvhr-wall-unit"
PAL, UNIT, RAIL, FILTER, COVER = "pallet", "unit", "bracket", "filter", "cover"
WOOD, BEAM, STEEL, FOAM, CORE, FLEECE, BLACK, TRAP, HOSE, DUCT, GALV, EPDM, GLASS, PAPER = "pallet-pine", "spruce", "painted-steel-aged", "epp-foam", "ps-plate", "filter-media-dusty", "pp-black", "pp-white", "pe-hose", "galv-duct", "galv", "epdm", "display-glass", "paper-label"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used heat recovery unit: an open teal cabinet with a cream fascia, the cream hexagonal exchanger with mustard and burnt-orange plates on brown-black foam, burnt-orange fan covers, four hollow sawn duct stubs in mustard and burnt orange, a zebra-pleated filter half pulled, and the mustard front cover leaning behind, on a pallet of orange and mustard boards.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Wohnraumlüftungsgeräts gezeichnet: ein offener petrolfarbener Schrank mit cremefarbener Blende, der cremefarbene Sechseck-Übertrager mit senfgelben und gebranntorangen Platten auf braunschwarzem Schaum, gebranntorange Ventilatordeckel, vier hohle abgesägte Rohrstutzen in Senfgelb und Gebranntorange, ein halb gezogener Filter mit Zebrafalten und die senfgelbe Frontabdeckung, die hinten lehnt, auf einer Palette aus orangen und senfgelben Brettern."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, c=0.0, **kw):
    """📦️ A box between two lateral positions whose side outline has corners cut by c."""
    outline = [(x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c), (x0, y0 + c)] if c else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, x1, y1), **kw)


def face(f, id, x0, x1, outline, ink, material, role="body"):
    """🪟️ A plate on the open front with a front outline (across, up), one flat per view."""
    zs, ys = [p[0] for p in outline], [p[1] for p in outline]
    f.plate(id, UNIT, "yz", [(y, z) for z, y in outline], x0, x1, ink, material)
    f.flat("elevation", id, UNIT, [(x0, min(ys)), (x1, min(ys)), (x1, max(ys)), (x0, max(ys))], ink, 2 - min(zs), role=role)
    f.flat("front", id, UNIT, outline, ink, x1, role=role)
    f.flat("plan", id, UNIT, [(x0, min(zs)), (x1, min(zs)), (x1, max(zs)), (x0, max(zs))], ink, max(ys), role=role)


def disc(f, id, cy, cz, profile, ink, material, n):
    """🔘️ A lathe disc about an axis pointing ahead: half profile (ahead, radius) in world metres."""
    o, at = f.rest[UNIT]["o"], f.loc(UNIT, (0, cy, cz))
    f.solid(id, "revolve", UNIT, ink, material, "body", {"profile": [[round(x - o[0], 5), r] for x, r in profile], "axis": [1, 0, 0], "origin": [0, at[1], at[2]]})
    x0, x1, r = profile[0][0], profile[-1][0], max(p[1] for p in profile)
    f.flat("elevation", id, UNIT, [(x0, cy - r), (x1, cy - r), (x1, cy + r), (x0, cy + r)], ink, 2 - cz + r, role="body")
    f.flat("front", id, UNIT, arc(cz, cy, r, r, n=n), ink, x1, role="body")
    f.flat("plan", id, UNIT, [(x0, cz - r), (x1, cz - r), (x1, cz + r), (x0, cz + r)], ink, cy + r, role="body")


def tube(f, id, cx, cz, bore, wall, ink, material, n, lift=0.0, views=("elevation", "front", "plan")):
    """🛢️ An upright lathe tube: outer half profile (up, radius) in world metres round a bore; bore 0 closes it to a disc."""
    o = f.rest[UNIT]["o"]
    at = f.loc(UNIT, (cx, 0, cz))
    foot, head, r = wall[0][0], wall[-1][0], max(p[1] for p in wall)
    loop = [(foot, bore)] + list(wall) + [(head, bore)] + ([(foot, bore)] if bore else [])
    f.solid(id, "revolve", UNIT, ink, material, "body", {"profile": [[round(y - o[1], 5), q] for y, q in loop], "axis": [0, 1, 0], "origin": [at[0], 0, at[2]]})
    if "elevation" in views:
        f.flat("elevation", id, UNIT, [(cx - q, y) for y, q in wall] + [(cx + q, y) for y, q in reversed(wall)], ink, 2 - cz + r + lift, role="body")
    if "front" in views:
        f.flat("front", id, UNIT, [(cz - q, y) for y, q in wall] + [(cz + q, y) for y, q in reversed(wall)], ink, cx + r + lift, role="body")
    if "plan" in views:
        f.flat("plan", id, UNIT, arc(cx, cz, r, r, n=n), ink, head + lift, role="body")


def fascia(f, x0, x1, y0, y1, c, slot, piers):
    """🎚️ The cream band over the open front: five solids round the two filter slots, one drawn shape per view."""
    f.slab("fascia-lower", UNIT, [(x0, y0), (x1 - c, y0), (x1, y0 + c), (x1, slot[0]), (x0, slot[0])], -.375, .375, CR, STEEL, 0, views=())
    f.slab("fascia-upper", UNIT, [(x0, slot[1]), (x1, slot[1]), (x1, y1 - c), (x1 - c, y1), (x0, y1)], -.375, .375, CR, STEEL, 0, views=())
    for i, (z0, z1) in enumerate(piers, 1):
        f.slab(f"fascia-pier-{i}", UNIT, [(x0, slot[0]), (x1, slot[0]), (x1, slot[1]), (x0, slot[1])], z0, z1, CR, STEEL, 0, views=())
    f.flat("elevation", "fascia", UNIT, [(x0, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0, y1)], CR, 2.3755)
    f.flat("front", "fascia", UNIT, [(-.375, y0), (.375, y0), (.375, y1), (-.375, y1)], CR, x1)
    f.flat("plan", "fascia", UNIT, [(x0, -.375), (x1, -.375), (x1, .375), (x0, .375)], CR, y1 + .0005)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    box(f, "bottom-board-1", PAL, -.6, .6, 0, .022, -.4, -.3, OR, WOOD)
    box(f, "bottom-board-2", PAL, -.6, .6, 0, .022, -.0725, .0725, OR, WOOD)
    box(f, "bottom-board-3", PAL, -.6, .6, 0, .022, .3, .4, OR, WOOD)
    for i, (x0, x1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)], 1):
        for j, (z0, z1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
            box(f, f"block-{i}-{j}", PAL, x0, x1, .022, .1, z0, z1, MU, WOOD, .008)
    box(f, "stringer-1", PAL, -.6, -.455, .1, .122, -.4, .4, BB, WOOD)
    box(f, "stringer-2", PAL, -.0725, .0725, .1, .122, -.4, .4, BB, WOOD)
    box(f, "stringer-3", PAL, .455, .6, .1, .122, -.4, .4, BB, WOOD)
    box(f, "deck-board-1", PAL, -.6, .6, .122, .144, -.4, -.255, OR, WOOD)
    box(f, "deck-board-2", PAL, -.6, .6, .122, .144, -.21375, -.11375, MU, WOOD)
    box(f, "deck-board-3", PAL, -.6, .6, .122, .144, -.0725, .0725, OR, WOOD)
    box(f, "deck-board-4", PAL, -.6, .6, .122, .144, .11375, .21375, MU, WOOD)
    box(f, "deck-board-5", PAL, -.6, .6, .122, .144, .255, .4, OR, WOOD)
    box(f, "stamp-1", PAL, -.045, -.02, .045, .078, -.402, -.4, BB, WOOD)
    box(f, "stamp-2", PAL, -.008, .045, .055, .068, -.402, -.4, BB, WOOD)
    box(f, "bearer-back", PAL, -.25, -.19, .144, .224, -.38, .38, CR, BEAM, .006, role="detail")
    box(f, "bearer-front", PAL, .16, .22, .144, .224, -.38, .38, CR, BEAM, .006, role="detail")

    f.board("cover-skin", COVER, [(0, -.367), (.008, -.375), (.692, -.375), (.7, -.367), (.7, .367), (.692, .375), (.008, .375), (0, .367)], 0, .026, MU, STEEL, (2.375, -.28, .82))
    f.board("cover-lining", COVER, [(.03, -.345), (.67, -.345), (.67, .345), (.03, .345)], .026, .028, BB, FOAM, (2.345, -.29, .834), views=("front", "plan"))
    f.board("cover-scuff-1", COVER, [(.21, -.27), (.225, -.262), (.35, -.13), (.338, -.128), (.29, -.17)], -.0015, 0, CR, STEEL, (2.27, -.279, .5), role="texture")
    f.board("cover-scuff-2", COVER, [(.1, .13), (.112, .13), (.125, .27), (.112, .29)], -.0015, 0, CR, STEEL, (1.87, -.279, .27), role="texture")
    box(f, "rail", RAIL, -.296, -.28, 1.0, 1.045, -.3, .3, MU, GALV)
    box(f, "spacer-1", UNIT, -.296, -.28, .254, .294, -.29, -.25, BB, EPDM)
    box(f, "spacer-2", UNIT, -.296, -.28, .254, .294, .25, .29, BB, EPDM)

    box(f, "casing-back", UNIT, -.28, -.265, .224, 1.074, -.375, .375, TE, STEEL)
    box(f, "casing-bottom", UNIT, -.265, .25, .224, .239, -.375, .375, TE, STEEL)
    box(f, "casing-top", UNIT, -.265, .25, 1.059, 1.074, -.375, .375, TE, STEEL)
    box(f, "casing-left", UNIT, -.265, .25, .239, 1.059, .36, .375, TE, STEEL)
    box(f, "casing-right", UNIT, -.265, .25, .239, 1.059, -.375, -.36, TE, STEEL)
    box(f, "foam-body", UNIT, -.265, .195, .239, .976, -.36, .36, BB, FOAM)
    box(f, "foam-lid", UNIT, -.265, .235, 1.034, 1.059, -.36, .36, BB, FOAM, views=())
    box(f, "foam-back", UNIT, -.265, -.085, .976, 1.034, -.36, .36, BB, FOAM, views=())
    face(f, "channel-outdoor", .195, .203, [(-.17, .64), (-.252, .77), (-.252, .924), (-.278, .924), (-.278, .762), (-.17, .592)], TE, FOAM)
    face(f, "channel-exhaust", .195, .203, [(.17, .64), (.252, .77), (.252, .924), (.278, .924), (.278, .762), (.17, .592)], TE, FOAM)
    face(f, "channel-supply", .195, .203, [(-.17, .528), (-.17, .48), (-.258, .335), (-.278, .35)], TE, FOAM)
    face(f, "channel-extract", .195, .203, [(.17, .528), (.17, .48), (.258, .335), (.278, .35)], TE, FOAM)
    face(f, "exchanger", .195, .242, [(0, .77), (.17, .665), (.17, .455), (0, .35), (-.17, .455), (-.17, .665)], CR, CORE, role="detail")
    for i, (y, half, ink) in enumerate([(.705, .085, OR), (.657, .152, OR), (.609, .152, MU), (.56, .152, MU), (.511, .152, MU), (.463, .152, MU), (.415, .085, MU)], 1):
        face(f, f"exchanger-plate-{i}", .242, .2465, [(-half, y - .008), (half, y - .008), (half, y + .008), (-half, y + .008)], ink, CORE)
    for tag, z in (("supply", -.265), ("extract", .265)):
        disc(f, f"fan-cover-{tag}", .335, z, [(.195, 0), (.195, .075), (.228, .075), (.236, .064), (.236, 0)], OR, BLACK, 28)
        disc(f, f"fan-hub-{tag}", .335, z, [(.236, 0), (.236, .026), (.243, .018), (.243, 0)], BB, BLACK, 16)
    face(f, "limescale-run", .195, .199, [(.128, .245), (.15, .245), (.156, .33), (.149, .412), (.137, .418), (.139, .34)], CR, FOAM)

    fascia(f, .25, .27, .924, 1.074, .008, (.9805, 1.0325), [(-.375, -.315), (-.065, .065), (.315, .375)])
    box(f, "display", UNIT, .27, .273, .985, 1.023, -.044, .044, TE, GLASS)
    box(f, "display-light", UNIT, .273, .275, .998, 1.01, .018, .032, OR, GLASS)
    box(f, "filter-fixed-media", UNIT, -.07, .27, .9815, 1.0265, -.31, -.07, CR, FLEECE, views=())
    box(f, "filter-fixed-cap", UNIT, .27, .281, .974, 1.034, -.32, -.06, BB, BLACK, .004)
    box(f, "filter-fixed-grip", UNIT, .281, .285, .997, 1.011, -.235, -.145, MU, BLACK)
    box(f, "filter-media", FILTER, .08, .42, .9815, 1.0265, .07, .31, CR, FLEECE, role="detail", views=("elevation", "plan"))
    for i, x in enumerate([.292, .316, .34, .364, .388], 1):
        box(f, f"filter-pleat-{i}", FILTER, x, x + .01, .98, 1.028, .0685, .3115, BB, FLEECE, views=("elevation", "plan"))
    box(f, "filter-cap", FILTER, .42, .431, .974, 1.034, .06, .32, BB, BLACK, .004)
    box(f, "filter-grip", FILTER, .431, .435, .997, 1.011, .145, .235, MU, BLACK)

    for tag, x, z, top, seam, ink, other in (("outdoor", -.145, -.19, 1.214, 1.15, MU, OR), ("exhaust", -.145, .19, 1.264, 1.176, MU, OR), ("supply", .115, -.19, 1.194, 1.14, OR, MU), ("extract", .115, .19, 1.234, 1.161, OR, MU)):
        tube(f, f"collar-{tag}", x, z, .074, [(1.074, .094), (1.08, .094), (1.096, .084)], BB, BLACK, 28)
        tube(f, f"stub-{tag}", x, z, .0765, [(1.096, .08), (top, .0815)], ink, DUCT, 28)
        tube(f, f"seam-{tag}", x, z, .078, [(seam - .006, .0815), (seam, .086), (seam + .006, .0815)], other, DUCT, 28, lift=.001, views=("elevation", "front"))
        tube(f, f"bore-{tag}", x, z, .073, [(1.076, .0765), (top - .006, .0765)], BB, DUCT, 28, views=())
        tube(f, f"well-{tag}", x, z, 0, [(1.0745, .073), (1.0775, .073)], BB, FOAM, 28, views=())
        f.flat("plan", f"bore-{tag}", UNIT, arc(x, z, .0755, .0755, n=28), BB, top + .0005, role="body")

    f.stack("trap", UNIT, [(.176, .1, .016, .016, 2), (.186, .1, .022, .022, 2), (.224, .1, .022, .022, 2)], OR, TRAP, order(.128, .122, .224), zc=.15)
    f.stack("drain-hose", UNIT, [(.15, .1, .0125, .0125, 2), (.176, .1, .0125, .0125, 2)], BB, HOSE, order(.1375, .1125, .176), zc=.15)
    f.slab("ghost-label", UNIT, [(-.215, .292), (-.112, .298), (-.115, .372), (-.218, .366)], -.3765, -.375, MU, PAPER, order(-.3765, -.112, .372))
    box(f, "type-plate", UNIT, -.2, -.1, .3, .36, -.378, -.3765, CR, PAPER, .006, role="detail")
    f.slab("scratch", UNIT, [(-.135, .7), (-.122, .706), (-.09, .77), (.012, .846), (.004, .856), (-.102, .782)], -.377, -.375, CR, STEEL, order(-.377, .012, .856), role="texture")
    f.slab("handling-scuff", UNIT, [(.07, .29), (.19, .325), (.188, .338), (.13, .33), (.066, .303)], -.377, -.375, CR, STEEL, order(-.377, .19, .338), role="texture")
    f.plate("dust-edge", UNIT, "zx", [(-.36, -.262), (.36, -.262), (.36, -.24), (.21, -.247), (.06, -.232), (-.12, -.246), (-.36, -.236)], 1.074, 1.076, CR, STEEL)
    f.flat("plan", "dust-edge", UNIT, [(-.262, -.36), (-.262, .36), (-.24, .36), (-.247, .21), (-.232, .06), (-.246, -.12), (-.236, -.36)], CR, 1.076, role="texture")
    drawn = decisions(
        ("An open teal cabinet seen like a poster of a machine: the cream hexagon with mustard plates in the middle of the black foam, four teal air channels running from it to the corners, two burnt-orange fan covers, a cream fascia with two black filter caps, four hollow duct stubs of unequal height, the zebra-pleated filter half pulled and the mustard cover leaning behind.", "Ein offener petrolfarbener Schrank wie auf einem Maschinenplakat: das cremefarbene Sechseck mit senfgelben Platten mitten im schwarzen Schaum, vier petrolfarbene Luftkanäle von ihm in die Ecken, zwei gebranntorange Ventilatordeckel, eine cremefarbene Blende mit zwei schwarzen Filterkappen, vier hohle Rohrstutzen ungleicher Höhe, der halb gezogene Filter mit Zebrafalten und die senfgelbe Abdeckung, die hinten lehnt."),
        ("Envelope 1.2 x 0.8 x 1.264 m. Casing walls 15 mm; the foam lies 55 mm behind the front edge instead of 10 mm, so the cabinet reads as open; duct stubs stand 120, 170, 100 and 140 mm above their collars, which flare to 188 mm; channels 26 mm wide; the cover is one closed mustard tray 26 mm deep with 8 mm cut corners, its black lining 2 mm proud on the inside.", "Hüllmass 1,2 x 0,8 x 1,264 m. Gehäusewände 15 mm; der Schaum liegt 55 mm statt 10 mm hinter der Vorderkante, damit der Schrank offen wirkt; die Rohrstutzen stehen 120, 170, 100 und 140 mm über ihren Kragen, die sich auf 188 mm weiten; Kanäle 26 mm breit; die Abdeckung ist eine geschlossene senfgelbe Wanne von 26 mm Tiefe mit 8 mm gebrochenen Ecken, ihr schwarzes Futter steht innen 2 mm vor."),
        ("The some two hundred exchanger plates are seven bars of 16 mm, the two soiled inlet bars burnt orange; the filter has five black pleats; ducts of the outdoor side are mustard, of the room side burnt orange, each with one seam ring in the other ink; traces: sawn stubs, cream limescale run, scratch, handling scuff, dust edge, a mustard ghost label under the type plate, two scuffs on the cover, black cut hose under the burnt-orange trap, pallet stamp.", "Die rund zweihundert Übertragerplatten sind sieben Stäbe von 16 mm, die zwei verschmutzten am Eintritt gebranntorange; der Filter hat fünf schwarze Falten; die Rohre der Aussenseite sind senfgelb, die der Raumseite gebranntorange, je mit einem Falzring in der anderen Farbe; Spuren: abgesägte Stutzen, cremefarbene Kalkspur, Kratzer, Transportschramme, Staubrand, ein senfgelber Geisteraufkleber unter dem Typenschild, zwei Schrammen auf der Abdeckung, schwarzer abgeschnittener Schlauch unter dem gebranntorangen Siphon, Palettenstempel."),
        ("Foam texture, screws, folds, spiral seams, pallet nails and grain.", "Schaumstruktur, Schrauben, Falze, Wickelfalze, Palettennägel und Maserung."))
    modelled = decisions(
        ("The same cut-out in the round and hollow: five casing walls round a recessed foam body, a fascia with two real filter slots and four open tubes with dark bores.", "Derselbe Scherenschnitt als hohler Körper: fünf Gehäusewände um einen zurückgesetzten Schaumkörper, eine Blende mit zwei echten Filterschlitzen und vier offene Rohre mit dunklem Innerem."),
        ("Extruded plates for boards, walls, channels and exchanger, lathe tubes for collars, stubs, seams and bores, lathe discs for the fan covers, round lofts for trap and hose.", "Extrudierte Platten für Bretter, Wände, Kanäle und Übertrager, gedrehte Rohre für Kragen, Stutzen, Falze und Innenseiten, gedrehte Scheiben für die Ventilatordeckel, runde Lofts für Siphon und Schlauch."),
        ("Surface marks are 1.5 to 4 mm plates on the face they mark; the bores are brown-black sleeves ending 6 mm below the cut edge.", "Oberflächenspuren sind 1,5 bis 4 mm starke Platten auf ihrer Fläche; das Rohrinnere sind braunschwarze Hülsen, die 6 mm unter der Schnittkante enden."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    box(f, "bottom-board-1", PAL, -.6, .6, 0, .03, -.4, -.3, OR, WOOD)
    box(f, "bottom-board-2", PAL, -.6, .6, 0, .03, -.0725, .0725, OR, WOOD)
    box(f, "bottom-board-3", PAL, -.6, .6, 0, .03, .3, .4, OR, WOOD)
    for i, (x0, x1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)], 1):
        for j, (z0, z1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
            box(f, f"block-{i}-{j}", PAL, x0, x1, .03, .1, z0, z1, MU, WOOD)
    box(f, "deck-board-1", PAL, -.6, .6, .1, .144, -.4, -.255, OR, WOOD)
    box(f, "deck-board-2", PAL, -.6, .6, .1, .144, -.214, -.114, MU, WOOD)
    box(f, "deck-board-3", PAL, -.6, .6, .1, .144, -.0725, .0725, OR, WOOD)
    box(f, "deck-board-4", PAL, -.6, .6, .1, .144, .114, .214, MU, WOOD)
    box(f, "deck-board-5", PAL, -.6, .6, .1, .144, .255, .4, OR, WOOD)
    box(f, "bearer-back", PAL, -.25, -.19, .144, .224, -.38, .38, CR, BEAM, role="detail")
    box(f, "bearer-front", PAL, .16, .22, .144, .224, -.38, .38, CR, BEAM, role="detail")

    f.board("cover-skin", COVER, [(0, -.375), (.7, -.375), (.7, .375), (0, .375)], 0, .025, MU, STEEL, (2.375, -.28, .82))
    f.board("cover-lining", COVER, [(.04, -.335), (.66, -.335), (.66, .335), (.04, .335)], .025, .028, BB, FOAM, (2.335, -.29, .834), views=("front", "plan"))
    f.board("cover-scuff", COVER, [(.2, -.28), (.235, -.27), (.36, -.12), (.33, -.11)], -.003, 0, CR, STEEL, (2.28, -.279, .5), role="texture")
    box(f, "rail", RAIL, -.3, -.28, 1.0, 1.045, -.3, .3, MU, GALV)
    box(f, "spacers", UNIT, -.296, -.28, .25, .29, -.29, .29, BB, EPDM)

    box(f, "casing-back", UNIT, -.28, -.26, .224, 1.074, -.375, .375, TE, STEEL)
    box(f, "casing-bottom", UNIT, -.26, .25, .224, .246, -.375, .375, TE, STEEL)
    box(f, "casing-top", UNIT, -.26, .25, 1.052, 1.074, -.375, .375, TE, STEEL)
    box(f, "casing-left", UNIT, -.26, .25, .246, 1.052, .353, .375, TE, STEEL)
    box(f, "casing-right", UNIT, -.26, .25, .246, 1.052, -.375, -.353, TE, STEEL)
    box(f, "foam-body", UNIT, -.26, .185, .246, .97, -.353, .353, BB, FOAM)
    box(f, "foam-back", UNIT, -.26, -.095, .97, 1.052, -.353, .353, BB, FOAM, views=())
    face(f, "channel-outdoor", .185, .196, [(-.17, .65), (-.245, .77), (-.245, .924), (-.285, .924), (-.285, .76), (-.17, .58)], TE, FOAM)
    face(f, "channel-exhaust", .185, .196, [(.17, .65), (.245, .77), (.245, .924), (.285, .924), (.285, .76), (.17, .58)], TE, FOAM)
    face(f, "exchanger", .185, .238, [(0, .77), (.17, .665), (.17, .455), (0, .35), (-.17, .455), (-.17, .665)], CR, CORE, role="detail")
    face(f, "exchanger-plate-1", .238, .246, [(-.135, .637), (.135, .637), (.135, .669), (-.135, .669)], OR, CORE)
    face(f, "exchanger-plate-2", .238, .246, [(-.135, .544), (.135, .544), (.135, .576), (-.135, .576)], MU, CORE)
    face(f, "exchanger-plate-3", .238, .246, [(-.135, .451), (.135, .451), (.135, .483), (-.135, .483)], MU, CORE)
    disc(f, "fan-cover-supply", .335, -.262, [(.185, 0), (.185, .078), (.236, .078), (.236, 0)], OR, BLACK, 22)
    disc(f, "fan-cover-extract", .335, .262, [(.185, 0), (.185, .078), (.236, .078), (.236, 0)], OR, BLACK, 22)
    disc(f, "fan-hub-supply", .335, -.262, [(.236, 0), (.236, .03), (.244, .03), (.244, 0)], BB, BLACK, 12)
    disc(f, "fan-hub-extract", .335, .262, [(.236, 0), (.236, .03), (.244, .03), (.244, 0)], BB, BLACK, 12)
    face(f, "limescale-run", .185, .191, [(.118, .25), (.15, .25), (.153, .36), (.122, .39)], CR, FOAM)

    fascia(f, .25, .27, .924, 1.074, .01, (.974, 1.034), [(-.375, -.32), (-.06, .06), (.32, .375)])
    box(f, "display", UNIT, .27, .275, .984, 1.024, -.04, .04, TE, GLASS)
    box(f, "filter-fixed", UNIT, -.07, .27, .974, 1.034, -.32, -.06, CR, FLEECE, views=())
    box(f, "filter-fixed-cap", UNIT, .27, .285, .974, 1.034, -.32, -.06, BB, BLACK)
    box(f, "filter-media", FILTER, .08, .415, .974, 1.034, .06, .32, CR, FLEECE, role="detail", views=("elevation", "plan"))
    box(f, "filter-pleat-1", FILTER, .295, .315, .972, 1.036, .058, .322, BB, FLEECE, views=("elevation", "plan"))
    box(f, "filter-pleat-2", FILTER, .335, .355, .972, 1.036, .058, .322, BB, FLEECE, views=("elevation", "plan"))
    box(f, "filter-pleat-3", FILTER, .375, .395, .972, 1.036, .058, .322, BB, FLEECE, views=("elevation", "plan"))
    box(f, "filter-cap", FILTER, .415, .435, .974, 1.034, .06, .32, BB, BLACK)

    for tag, x, z, top, ink in (("outdoor", -.145, -.19, 1.214, MU), ("exhaust", -.145, .19, 1.264, MU), ("supply", .115, -.19, 1.194, OR), ("extract", .115, .19, 1.234, OR)):
        tube(f, f"collar-{tag}", x, z, .066, [(1.074, .096), (1.104, .086)], BB, BLACK, 22)
        tube(f, f"stub-{tag}", x, z, .071, [(1.104, .0815), (top, .0815)], ink, DUCT, 22)
        tube(f, f"bore-{tag}", x, z, .064, [(1.106, .071), (top - .012, .071)], BB, DUCT, 22, views=())
        tube(f, f"well-{tag}", x, z, 0, [(1.0745, .064), (1.09, .064)], BB, FOAM, 22, views=())
        f.flat("plan", f"bore-{tag}", UNIT, arc(x, z, .069, .069, n=22), BB, top + .0005, role="body")

    f.stack("trap", UNIT, [(.18, .1, .022, .022, 2), (.224, .1, .026, .026, 2)], OR, TRAP, order(.124, .126, .224), zc=.15)
    f.stack("drain-hose", UNIT, [(.15, .1, .015, .015, 2), (.18, .1, .015, .015, 2)], BB, HOSE, order(.135, .115, .18), zc=.15)
    box(f, "type-plate", UNIT, -.21, -.1, .295, .365, -.379, -.375, CR, PAPER, role="detail")
    f.slab("scratch", UNIT, [(-.14, .7), (-.11, .69), (.02, .84), (-.005, .862)], -.378, -.375, CR, STEEL, order(-.378, .02, .862), role="texture")
    drawn = decisions(
        ("Poster cut: the open teal cabinet with the striped cream hexagon on black foam, two teal channels rising from it, two burnt-orange fan covers with black hubs, the cream fascia, four hollow stubs in two inks, the striped filter half out and the mustard cover behind.", "Plakatschnitt: der offene petrolfarbene Schrank mit dem gestreiften cremefarbenen Sechseck auf schwarzem Schaum, zwei petrolfarbene Kanäle, die von ihm aufsteigen, zwei gebranntorange Ventilatordeckel mit schwarzer Nabe, die cremefarbene Blende, vier hohle Stutzen in zwei Farben, der gestreifte Filter halb draussen und die senfgelbe Abdeckung dahinter."),
        ("Envelope 1.2 x 0.8 x 1.264 m. Casing walls 22 mm and rail 20 mm, thickened; foam 65 mm behind the front edge; channels 40 mm wide; tube walls 10 mm with a black sleeve ending 12 mm below the cut edge; bottom boards 30 mm, deck boards 44 mm; filter pleats 20 mm; trap 52 mm and hose 30 mm wide.", "Hüllmass 1,2 x 0,8 x 1,264 m. Gehäusewände 22 mm und Schiene 20 mm, verdickt; Schaum 65 mm hinter der Vorderkante; Kanäle 40 mm breit; Rohrwände 10 mm mit schwarzer Hülse, die 12 mm unter der Schnittkante endet; Bodenbretter 30 mm, Deckbretter 44 mm; Filterfalten 20 mm; Siphon 52 mm und Schlauch 30 mm breit."),
        ("Against 1:50: stringers and deck boards merged into five boards; exchanger plates counted down from seven to three of 32 mm; pleats from five to three; the two lower channels, seam rings and filter grips dropped; the trap one burnt-orange cone; traces kept: unequal stubs, cut hose, limescale run widened to 32 mm, one scratch 35 mm wide, one scuff on the cover.", "Gegenüber 1:50: Querbretter und Deckbretter zu fünf Brettern verschmolzen; Übertragerplatten von sieben auf drei von 32 mm reduziert; Falten von fünf auf drei; die zwei unteren Kanäle, Falzringe und Filtergriffe entfallen; der Siphon ist ein gebranntoranger Kegel; erhaltene Spuren: ungleiche Stutzen, abgeschnittener Schlauch, Kalkspur auf 32 mm verbreitert, ein Kratzer 35 mm breit, eine Schramme auf der Abdeckung."),
        ("Ghost label, handling scuff, dust edge, pallet stamp, display light, seam rings, grips, cut corners.", "Geisteraufkleber, Transportschramme, Staubrand, Palettenstempel, Displayleuchte, Falzringe, Griffe, gebrochene Ecken."))
    modelled = decisions(
        ("The poster cut in the round and hollow: five walls round the recessed foam, slots in the fascia, four open tubes.", "Der Plakatschnitt als hohler Körper: fünf Wände um den zurückgesetzten Schaum, Schlitze in der Blende, vier offene Rohre."),
        ("Extruded plates, lathe tubes and discs, two round lofts for trap and hose.", "Extrudierte Platten, gedrehte Rohre und Scheiben, zwei runde Lofts für Siphon und Schlauch."),
        ("Marks are 3 to 6 mm plates on their face; the dark of a tube is a black sleeve over a black floor.", "Spuren sind 3 bis 6 mm starke Platten auf ihrer Fläche; das Dunkel eines Rohrs ist eine schwarze Hülse über einem schwarzen Boden."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    box(f, "skid-1", PAL, -.6, .6, 0, .036, -.4, -.3, OR, WOOD)
    box(f, "skid-2", PAL, -.6, .6, 0, .036, -.0725, .0725, OR, WOOD)
    box(f, "skid-3", PAL, -.6, .6, 0, .036, .3, .4, OR, WOOD)
    for i, (x0, x1) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)], 1):
        for j, (z0, z1) in enumerate([(-.4, -.3), (-.0725, .0725), (.3, .4)], 1):
            box(f, f"block-{i}-{j}", PAL, x0, x1, .036, .1, z0, z1, MU, WOOD)
    box(f, "deck", PAL, -.6, .6, .1, .144, -.4, .4, OR, WOOD)
    box(f, "bearer-back", PAL, -.25, -.19, .144, .224, -.36, .36, BB, BEAM)
    box(f, "bearer-front", PAL, .16, .22, .144, .224, -.36, .36, BB, BEAM)

    f.board("cover-plate", COVER, [(0, -.375), (.7, -.375), (.7, .375), (0, .375)], 0, .03, MU, STEEL, (2.375, -.28, .834))
    box(f, "rail", RAIL, -.31, -.28, .995, 1.045, -.3, .3, MU, GALV)

    box(f, "casing-rear", UNIT, -.28, .15, .224, 1.074, -.375, .375, TE, STEEL)
    box(f, "casing-sill", UNIT, .15, .25, .224, .264, -.375, .375, TE, STEEL)
    box(f, "casing-cheek-left", UNIT, .15, .25, .264, .924, .335, .375, TE, STEEL)
    box(f, "casing-cheek-right", UNIT, .15, .25, .264, .924, -.375, -.335, TE, STEEL)
    face(f, "foam-face", .15, .17, [(-.335, .264), (.335, .264), (.335, .924), (-.335, .924)], BB, FOAM)
    face(f, "exchanger", .17, .235, [(0, .79), (.18, .68), (.18, .47), (0, .36), (-.18, .47), (-.18, .68)], CR, CORE, role="detail")
    face(f, "exchanger-band", .235, .246, [(-.18, .545), (.18, .545), (.18, .605), (-.18, .605)], MU, CORE)
    disc(f, "fan-cover-supply", .35, -.245, [(.17, 0), (.17, .075), (.236, .075), (.236, 0)], OR, BLACK, 14)
    disc(f, "fan-cover-extract", .35, .245, [(.17, 0), (.17, .075), (.236, .075), (.236, 0)], OR, BLACK, 14)
    box(f, "casing-lintel", UNIT, .15, .21, .924, 1.074, -.375, .375, TE, STEEL)
    box(f, "fascia", UNIT, .21, .27, .924, 1.074, -.375, .375, CR, STEEL, role="detail")
    box(f, "filter-fixed-cap", UNIT, .27, .3, .969, 1.029, -.32, -.06, BB, BLACK)
    box(f, "filter-media", FILTER, .08, .41, .974, 1.034, .06, .32, CR, FLEECE, role="detail", views=("elevation", "plan"))
    box(f, "filter-pleat", FILTER, .32, .36, .972, 1.036, .058, .322, BB, FLEECE, views=("elevation", "plan"))
    box(f, "filter-cap", FILTER, .41, .45, .969, 1.039, .06, .32, BB, BLACK)

    for tag, x, z, top, ink in (("outdoor", -.145, -.19, 1.214, MU), ("exhaust", -.145, .19, 1.264, MU), ("supply", .115, -.19, 1.194, OR), ("extract", .115, .19, 1.234, OR)):
        tube(f, f"stub-{tag}", x, z, .068, [(1.074, .084), (top, .084)], ink, DUCT, 14)
        tube(f, f"bore-{tag}", x, z, .056, [(1.076, .068), (top - .015, .068)], BB, DUCT, 14, views=())
        tube(f, f"well-{tag}", x, z, 0, [(1.0745, .056), (1.09, .056)], BB, FOAM, 14, views=())
        f.flat("plan", f"bore-{tag}", UNIT, arc(x, z, .066, .066, n=14), BB, top + .0005, role="body")
    f.stack("trap", UNIT, [(.17, .1, .025, .025, 2), (.224, .1, .025, .025, 2)], OR, TRAP, order(.125, .125, .224), zc=.15)
    drawn = decisions(
        ("Stencil: a teal frame round black foam, the cream hexagon with one mustard band, two burnt-orange discs, a cream fascia, four rings on top, the filter with one black pleat and the mustard cover leaning behind.", "Schablone: ein petrolfarbener Rahmen um schwarzen Schaum, das cremefarbene Sechseck mit einem senfgelben Band, zwei gebranntorange Scheiben, eine cremefarbene Blende, vier Ringe obenauf, der Filter mit einer schwarzen Falte und die senfgelbe Abdeckung dahinter."),
        ("Envelope 1.2 x 0.8 x 1.264 m. Cheeks and sill 40 mm instead of 15 mm, thickened inwards; foam 80 mm behind the front edge; exchanger 360 mm wide and 430 mm high; tubes 168 mm wide with a 16 mm coloured wall and a 12 mm black sleeve; cover and rail 30 mm; filter caps 30 and 40 mm; skids 36 mm, deck 44 mm; trap 50 mm wide.", "Hüllmass 1,2 x 0,8 x 1,264 m. Wangen und Schwelle 40 mm statt 15 mm, nach innen verdickt; Schaum 80 mm hinter der Vorderkante; Übertrager 360 mm breit und 430 mm hoch; Rohre 168 mm breit mit 16 mm farbiger Wand und 12 mm schwarzer Hülse; Abdeckung und Schiene 30 mm; Filterkappen 30 und 40 mm; Kufen 36 mm, Deck 44 mm; Siphon 50 mm breit."),
        ("Against 1:100: the deck is one orange slab on mustard blocks; rear walls and foam are one teal block; the three plates are one band of 60 mm; collars merged into the stubs; three pleats counted down to one of 40 mm; bearers in black; the hose dropped, the trap one short burnt-orange stub; the unequal stubs and the removed cover remain as traces.", "Gegenüber 1:100: das Deck ist eine orange Platte auf senfgelben Klötzen; Rückwände und Schaum sind ein petrolfarbener Block; die drei Platten sind ein Band von 60 mm; Kragen mit den Stutzen verschmolzen; drei Falten auf eine von 40 mm reduziert; Kanthölzer in Schwarz; der Schlauch entfällt, der Siphon ist ein kurzer gebranntoranger Stummel; die ungleichen Stutzen und die abgenommene Abdeckung bleiben als Spuren."),
        ("Air channels, fan hubs, display, type plate, limescale, scratches, spacers, cover lining, collars.", "Luftkanäle, Ventilatornaben, Display, Typenschild, Kalkspur, Kratzer, Abstandshalter, Futter der Abdeckung, Kragen."))
    modelled = decisions(
        ("The stencil in the round: an 80 mm deep open front with the exchanger standing in it and four open tubes.", "Die Schablone als Körper: eine 80 mm tiefe offene Front mit dem Übertrager darin und vier offene Rohre."),
        ("Extruded boxes and plates, lathe tubes and discs, one round loft for the trap.", "Extrudierte Kästen und Platten, gedrehte Rohre und Scheiben, ein runder Loft für den Siphon."),
        ("The filter slides into a solid fascia; the slots are not cut at this scale.", "Der Filter gleitet in eine massive Blende; die Schlitze sind in diesem Massstab nicht ausgeschnitten."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    box(f, "pallet-block", PAL, -.6, .6, 0, .144, -.4, .4, OR, WOOD)
    box(f, "bearer-block", PAL, -.25, .22, .144, .224, -.36, .36, BB, BEAM)
    f.board("cover-plate", COVER, [(0, -.375), (.7, -.375), (.7, .375), (0, .375)], 0, .075, MU, STEEL, (2.375, -.28, .834))
    box(f, "casing-block", UNIT, -.28, .23, .224, 1.074, -.375, .375, TE, STEEL)
    face(f, "foam-face", .17, .255, [(-.295, .304), (.295, .304), (.295, .834), (-.295, .834)], BB, FOAM)
    face(f, "exchanger", .2, .268, [(0, .784), (.2, .674), (.2, .454), (0, .344), (-.2, .454), (-.2, .674)], CR, CORE)
    box(f, "filter-bar", FILTER, .1, .435, .954, 1.054, .06, .32, BB, FLEECE)
    for tag, x, z, ink in (("outdoor", -.145, -.19, MU), ("exhaust", -.145, .19, MU), ("supply", .115, -.19, OR), ("extract", .115, .19, OR)):
        tube(f, f"duct-{tag}", x, z, 0, [(1.074, .085), (1.264, .085)], ink, DUCT, 10)
    drawn = decisions(
        ("A sign: a teal block with a black face and a cream hexagon, four ducts in two inks on top, a black filter bar sticking out and the mustard cover leaning behind, on an orange pallet.", "Ein Zeichen: ein petrolfarbener Block mit schwarzem Gesicht und cremefarbenem Sechseck, vier Rohre in zwei Farben obenauf, ein schwarzer Filterriegel, der herausragt, und die senfgelbe Abdeckung dahinter, auf einer orangen Palette."),
        ("Envelope 1.2 x 0.8 x 1.264 m. The hexagon is 400 x 440 mm instead of 340 x 420 mm; the teal frame 80 mm at the sides and foot; the cover 75 mm thick instead of 28 mm; the filter bar 100 mm high instead of 60 mm; all ducts 190 mm high and 170 mm wide.", "Hüllmass 1,2 x 0,8 x 1,264 m. Das Sechseck misst 400 x 440 mm statt 340 x 420 mm; der petrolfarbene Rahmen seitlich und unten 80 mm; die Abdeckung ist 75 mm statt 28 mm stark; der Filterriegel 100 mm statt 60 mm hoch; alle Rohre 190 mm hoch und 170 mm breit."),
        ("Against 1:200: pallet and bearers are two blocks; casing, fascia and rail are one block; filter, pleat and cap are one bar; the stubs have one length and are closed.", "Gegenüber 1:200: Palette und Kanthölzer sind zwei Blöcke; Gehäuse, Blende und Schiene sind ein Block; Filter, Falte und Kappe sind ein Riegel; die Stutzen haben eine Länge und sind geschlossen."),
        ("Fan covers, fascia, fixed filter cap, exchanger band, trap, rail, bores, unequal cuts.", "Ventilatordeckel, Blende, feste Filterkappe, Band des Übertragers, Siphon, Schiene, Rohröffnungen, ungleiche Schnitte."))
    modelled = decisions(
        ("The sign in the round: eleven unlit solids.", "Das Zeichen als Körper: elf unbeleuchtete Volumen."),
        ("Extruded blocks and plates and four lathe cylinders.", "Extrudierte Blöcke und Platten und vier gedrehte Zylinder."),
        ("The cabinet is closed at this scale; the black face stands for its open front.", "Der Schrank ist in diesem Massstab geschlossen; das schwarze Gesicht steht für die offene Front."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
