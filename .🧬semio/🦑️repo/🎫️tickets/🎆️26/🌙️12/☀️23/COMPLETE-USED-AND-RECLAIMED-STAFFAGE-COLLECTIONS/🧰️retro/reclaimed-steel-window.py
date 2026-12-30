"""🏭️ Retro: reclaimed industrial steel window of 4 x 5 panes with a centre-pivot vent, leaning in its rack, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-steel-window.md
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

SLUG, FOLDER = "reclaimed-steel-window", "🧱️components/reclaimed-steel-window"
GLASS, STEEL, PUTTY, RACK, TIMBER = "sheet-glass", "rusted-window-steel", "linseed-putty", "rack-steel", "bearer-softwood"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed steel window: a burnt-orange frame with a grid of thin brown-black glazing bars over cream panes, the cracked pane mustard, one bay empty, the vent as a mustard leaf with teal glass and a brown-black cross, brown-black fishtail lugs with cream mortar, mustard putty remnants; the rack as teal posts tapering upwards, mustard struts and rail on brown-black sled runners, the window on two mustard bearers.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Stahlfensters gezeichnet: ein gebranntoranger Rahmen mit einem Gitter dünner braunschwarzer Sprossen über cremefarbenen Scheiben, die gesprungene Scheibe senfgelb, ein Feld leer, der Lüftungsflügel als senfgelbes Blatt mit petrolfarbenem Glas und braunschwarzem Kreuz, braunschwarze Schwalbenschwanz-Maueranker mit cremefarbenem Mörtel, senfgelbe Kittreste; das Gestell als petrolfarbene, nach oben verjüngte Pfosten, senfgelbe Streben und Riegel auf braunschwarzen Schlittenkufen, das Fenster auf zwei senfgelben Kanthölzern."}


def rank(x, y, z, e=0.0):
    """🎴️ Paint order of a part from its nearest point: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - z + e, 10 + x + e, 10 + y + e)


def level(f, id, bone, x0, x1, y, half, deep, ink, material, zc=-.002, e=0.0, n=12):
    """➖️ A level bar from x0 to x1 at height y: half its height, half its depth."""
    f.run(id, bone, [(x0, y, half, deep, n), (x1, y, half, deep, n)], ink, material, rank(x1, y + half, zc - deep, e), zc=zc)


def upright(f, id, bone, x, y0, y1, half, deep, ink, material, zc=-.002, e=0.0, n=12):
    """❘ An upright bar at x from y0 to y1: half its width, half its depth."""
    f.stack(id, bone, [(y0, x, half, deep, n), (y1, x, half, deep, n)], ink, material, rank(x + half, y1, zc - deep, e), zc=zc)


def pane(f, id, bone, x0, x1, y0, y1, ink, z0=.003, z1=.013, e=0.0):
    """🪟️ A pane between two lateral faces."""
    f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, GLASS, behind(rank(x1, y1, z0, e)), role="detail" if ink == CR else "body")


def behind(order, plan=10.0):
    """🔙️ The same paint order with the plan order of glass: under the bars, which lie on it when the window leans."""
    return (order[0], order[1], plan)


def skid(f, id, x, stations, half):
    """🛷️ A sled runner across the rack through stations (lateral, underside, top)."""
    sections = [f.section("rack", (x, (low + top) / 2, z), half, (top - low) / 2, 8, X, Y) for z, low, top in stations]
    f._loft(id, "rack", sections, BB, RACK, rank(x + half, .08, stations[0][0]), "body", kit.VIEWS, True, {})


def lean(f, id, x, levels):
    """📐️ A leaning rack post: its front face stays on the 5 degree line the window leans on, levels (height, depth, half width)."""
    sections = [f.section("rack", (x, y, .011 + .0875 * (y - .08) + deep / 2), deep / 2, half, 10, Z, X) for y, deep, half in levels]
    f._loft(id, "rack", sections, TE, RACK, rank(x + levels[0][2], levels[-1][0], .011), "body", kit.VIEWS, True, {})


def timber(f, id, bone, x, z0, z1, y0, y1, half, ink):
    """🪵️ A squared bearer lying across the runners."""
    sections = [f.section(bone, (x, (y0 + y1) / 2, z), half, (y1 - y0) / 2, 6, X, Y) for z in (z0, z1)]
    f._loft(id, bone, sections, ink, TIMBER, rank(x + half, y1, z0), "body", kit.VIEWS, True, {})


def lug(f, id, outline, z0, z1, e=.001):
    """🐟️ A wall lug as a plate with a fishtail outline (ahead, up)."""
    f.slab(id, "window", outline, z0, z1, BB, STEEL, rank(max(p[0] for p in outline), max(p[1] for p in outline), z0, e))


def fishtail(side, y, reach, half, tail, notch):
    """✂️ The outline of a lug on the left (-1) or right (1) jamb: reach from the jamb, half height at the jamb, half height of the tail, depth of the notch."""
    x0 = 0 if side < 0 else 2
    return [(x0, y - half), (x0 + side * reach, y - tail), (x0 + side * (reach - notch), y), (x0 + side * reach, y + tail), (x0, y + half)]


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for tag, x in (("a", .45), ("b", 1.55)):
        skid(f, f"runner-{tag}", x, [(-.2, .045, .08), (-.11, 0, .08), (.7, 0, .08), (.8, .045, .08)], .04)
        lean(f, f"post-{tag}", x, [(.08, .075, .03), (1.5, .052, .024), (2.15, .04, .02)])
        f.path(f"strut-{tag}", "rack", [(x, .1, .725, .028), (x, .8, .46, .023), (x, 1.5, .2, .018)], MU, RACK, rank(x + .028, 1.5, .18), n=6)
        timber(f, f"bearer-{tag}", f"bearer-{tag}", x, -.19, .011, .08, .16, .05, MU)
    f.path("top-rail", "rack", [(.47, 1.575, .168, .025), (1.53, 1.575, .168, .025)], MU, RACK, rank(1.53, 1.6, .143), n=6)
    f.path("base-tie-front", "rack", [(.49, .025, -.1, .025), (1.51, .025, -.1, .025)], TE, RACK, rank(1.51, .05, -.125), n=6)
    f.path("base-tie-rear", "rack", [(.49, .025, .65, .025), (1.51, .025, .65, .025)], TE, RACK, rank(1.51, .05, .625), n=6)
    level(f, "frame-sill", "window", 0, 2, .18, .02, .02, OR, STEEL, e=.004)
    level(f, "frame-head", "window", 0, 2, 2.64, .02, .02, OR, STEEL, e=.004)
    upright(f, "frame-jamb-left", "window", .02, .2, 2.62, .02, .02, OR, STEEL, e=.004)
    upright(f, "frame-jamb-right", "window", 1.98, .2, 2.62, .02, .02, OR, STEEL, e=.004)
    upright(f, "bar-v05", "window", .5, .2, 2.62, .0175, .018, BB, STEEL)
    upright(f, "bar-v15", "window", 1.5, .2, 2.62, .0175, .018, BB, STEEL)
    upright(f, "bar-v10-lower", "window", 1, .2, 1.1425, .0175, .018, BB, STEEL)
    upright(f, "bar-v10-upper", "window", 1, 2.1775, 2.62, .0175, .018, BB, STEEL)
    for tag, y in (("h05", .66), ("h10", 1.16), ("h20", 2.16)):
        level(f, f"bar-{tag}", "window", .04, 1.96, y, .0175, .018, BB, STEEL, e=.001)
    level(f, "bar-h15-left", "window", .04, .4825, 1.66, .0175, .018, BB, STEEL, e=.001)
    level(f, "bar-h15-right", "window", 1.5175, 1.96, 1.66, .0175, .018, BB, STEEL, e=.001)
    columns, rows = [(.034, .488), (.512, .988), (1.012, 1.488), (1.512, 1.966)], [(.194, .648), (.672, 1.148), (1.172, 1.648), (1.672, 2.148), (2.172, 2.626)]
    for r, (y0, y1) in enumerate(rows, 1):
        for c, (x0, x1) in enumerate(columns, 1):
            if (r, c) != (1, 4) and not (r in (3, 4) and c in (2, 3)):
                pane(f, f"pane-{r}-{c}", "window", x0, x1, y0, y1, MU if (r, c) == (5, 1) else CR)
    f.slab("shard-low", "window", [(1.512, .194), (1.64, .194), (1.512, .31)], .003, .013, CR, GLASS, rank(1.64, .31, .003), role="detail")
    f.slab("shard-high", "window", [(1.966, .648), (1.83, .648), (1.966, .55)], .003, .013, CR, GLASS, rank(1.966, .648, .003), role="detail")
    f.path("crack-main", "window", [(.06, 2.56, .001, .004), (.2, 2.43, .001, .005), (.3, 2.37, .001, .004), (.47, 2.2, .001, .004)], BB, GLASS, rank(.47, 2.56, -.004, .002), role="texture", slender=True)
    f.path("crack-branch", "window", [(.2, 2.43, .001, .004), (.23, 2.3, .001, .004), (.19, 2.2, .001, .004)], BB, GLASS, rank(.23, 2.43, -.004, .002), role="texture", slender=True)
    for i, (x0, x1, y) in enumerate([(.05, .44, .205), (.56, .97, .205), (.05, .9, .6825), (1.1, 1.95, .6825), (.05, .47, 1.1375), (.05, .9, 2.6175)], 1):
        f.slab(f"putty-h-{i}", "window", [(x0, y - .005), (x1, y - .005), (x1, y + .005), (x0, y + .005)], -.007, .003, MU, PUTTY, rank(x1, y + .005, -.007, .002))
    for i, (x, y0, y1) in enumerate([(.045, .22, .62), (.045, 2.2, 2.6), (1.5225, 1.2, 1.62), (1.955, .7, 1.12)], 1):
        f.slab(f"putty-v-{i}", "window", [(x - .005, y0), (x + .005, y0), (x + .005, y1), (x - .005, y1)], -.007, .003, MU, PUTTY, rank(x + .005, y1, -.007, .002))
    lug(f, "lug-left-1", [(0, .49), (-.05, .494), (-.044, .512), (-.052, .53), (0, .53)], -.012, -.002)
    lug(f, "lug-left-2", fishtail(-1, 1.41, .09, .02, .03, .022), -.012, -.002)
    lug(f, "lug-left-3", fishtail(-1, 2.31, .09, .02, .03, .022), -.012, -.002)
    for k, y in ((1, .51), (2, 1.41), (3, 2.31)):
        lug(f, f"lug-right-{k}", fishtail(1, y, .09, .02, .03, .022), -.012, -.002)
    for tag, centre in (("left-2", (-.058, 1.412, -.007)), ("right-1", (2.055, .512, -.007)), ("right-3", (2.06, 2.308, -.007))):
        f.orb(f"mortar-{tag}", "window", centre, (.02, .016, .012), CR, STEEL, rank(centre[0] + .02, centre[1] + .016, -.019, .003), role="detail", steps=5)
    upright(f, "stop-left", "window", .508, 1.66, 2.145, .01, .005, BB, STEEL, zc=-.027, e=.003)
    upright(f, "stop-right", "window", 1.492, 1.66, 2.145, .01, .005, BB, STEEL, zc=-.027, e=.003)
    level(f, "stop-top", "window", .498, 1.502, 2.155, .01, .005, BB, STEEL, zc=-.027, e=.003)
    level(f, "vent-rail-bottom", "vent", .52, 1.48, 1.195, .015, .015, MU, STEEL, e=.002)
    level(f, "vent-rail-top", "vent", .52, 1.48, 2.125, .015, .015, MU, STEEL, e=.002)
    upright(f, "vent-stile-left", "vent", .535, 1.21, 2.11, .015, .015, MU, STEEL, e=.002)
    upright(f, "vent-stile-right", "vent", 1.465, 1.21, 2.11, .015, .015, MU, STEEL, e=.002)
    upright(f, "vent-bar-upright", "vent", 1, 1.21, 2.11, .014, .014, BB, STEEL, e=.003)
    level(f, "vent-bar-pivot", "vent", .55, 1.45, 1.66, .014, .014, BB, STEEL, e=.003)
    for tag, x0, x1, y0, y1 in (("lower-left", .546, .99, 1.206, 1.65), ("lower-right", 1.01, 1.454, 1.206, 1.65), ("upper-left", .546, .99, 1.67, 2.114), ("upper-right", 1.01, 1.454, 1.67, 2.114)):
        pane(f, f"vent-glass-{tag}", "vent", x0, x1, y0, y1, TE, -.003, .007)
    for tag, x in (("left", .5), ("right", 1.5)):
        f.orb(f"pivot-pin-{tag}", "vent", (x, 1.66, -.022), (.014, .014, .008), MU, STEEL, rank(x + .014, 1.674, -.03, .005), steps=5)
    f.stack("latch-lever", "latch", [(1.105, 1, .006, .005, 6), (1.2, 1, .01, .005, 6)], OR, STEEL, rank(1.01, 1.2, .017), zc=.022)
    f.orb("latch-knob", "latch", (1, 1.112, .036), (.011, .011, .009), MU, STEEL, rank(1.011, 1.123, .027), steps=5)
    drawn = decisions(
        ("A factory window as a mid-century print: a burnt-orange frame, a grid of thin brown-black bars over cream panes, the vent as a mustard leaf with teal glass in the middle, leaning in a teal and mustard rack on brown-black sled runners.", "Ein Fabrikfenster als Druck der Fünfzigerjahre: ein gebranntoranger Rahmen, ein Gitter dünner braunschwarzer Sprossen über cremefarbenen Scheiben, der Lüftungsflügel als senfgelbes Blatt mit petrolfarbenem Glas in der Mitte, angelehnt in einem petrol- und senfgelben Gestell auf braunschwarzen Schlittenkufen."),
        ("Rack posts taper from 75 x 60 mm at the runner to 40 x 40 mm at the top, their front face on the 5 degree line; struts taper from 56 to 36 mm; runner tips rise 45 mm over 90 to 100 mm; lugs end in fishtails 60 mm high with a 22 mm notch.", "Gestellpfosten verjüngen sich von 75 x 60 mm an der Kufe auf 40 x 40 mm oben, ihre Vorderfläche auf der 5-Grad-Linie; Streben verjüngen sich von 56 auf 36 mm; Kufenspitzen steigen 45 mm auf 90 bis 100 mm; Maueranker enden in Schwalbenschwänzen von 60 mm Höhe mit 22-mm-Kerbe."),
        ("Bars are plain 35 mm bars without web and flange, the vent bars run through behind the leaf; panes are 10 mm plates, one per bay, the cracked one mustard with a crack of two strokes; the 54 putty strokes are ten mustard strips of 10 mm with gaps, two cream shards stand in the empty bay, three lugs carry a cream mortar bead, the lower left lug is cut short at 50 mm.", "Sprossen sind schlichte 35-mm-Stäbe ohne Steg und Flansch, die Sprossen laufen hinter dem Flügel durch; Scheiben sind 10-mm-Platten, eine je Feld, die gesprungene senfgelb mit einem Riss aus zwei Strichen; die 54 Kittstriche sind zehn senfgelbe Streifen von 10 mm mit Lücken, zwei cremefarbene Scherben stehen im leeren Feld, drei Maueranker tragen eine cremefarbene Mörtelperle, der untere linke Anker ist bei 50 mm gekappt."),
        ("Web lines, the latch stud, weld seams, the notched flange, rust as a pattern.", "Steglinien, der Bolzen des Riegels, Schweissnähte, der ausgeklinkte Flansch, Rost als Muster."))
    modelled = decisions(
        ("The cut-out in the round: unlit spot colours, every drawn part one solid.", "Der Scherenschnitt im Raum: unbeleuchtete Schmuckfarben, jedes gezeichnete Teil ein Körper."),
        ("Frame, bars and vent members are boxy lofts, posts and runners boxy lofts with the tapers of the drawing, lugs and panes plates.", "Rahmen, Sprossen und Flügelprofile sind kantige Lofts, Pfosten und Kufen kantige Lofts mit den Verjüngungen der Zeichnung, Maueranker und Scheiben Platten."),
        ("Panes are 10 mm thick instead of 4 mm, lugs and putty 10 mm; crack strokes stand 3 mm proud of the glass.", "Scheiben sind 10 mm dick statt 4 mm, Maueranker und Kitt 10 mm; die Rissstriche stehen 3 mm vor dem Glas."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)
    for tag, x in (("a", .45), ("b", 1.55)):
        skid(f, f"runner-{tag}", x, [(-.2, .05, .08), (-.1, 0, .08), (.7, 0, .08), (.8, .05, .08)], .04)
        lean(f, f"post-{tag}", x, [(.08, .075, .03), (2.15, .04, .02)])
        f.path(f"strut-{tag}", "rack", [(x, .1, .725, .028), (x, 1.5, .2, .019)], MU, RACK, rank(x + .028, 1.5, .18), n=6)
        timber(f, f"bearer-{tag}", f"bearer-{tag}", x, -.19, .011, .08, .16, .05, MU)
    f.path("top-rail", "rack", [(.47, 1.575, .168, .025), (1.53, 1.575, .168, .025)], MU, RACK, rank(1.53, 1.6, .143), n=6)
    f.path("base-tie-front", "rack", [(.49, .025, -.1, .025), (1.51, .025, -.1, .025)], TE, RACK, rank(1.51, .05, -.125), n=6)
    f.path("base-tie-rear", "rack", [(.49, .025, .65, .025), (1.51, .025, .65, .025)], TE, RACK, rank(1.51, .05, .625), n=6)
    level(f, "frame-sill", "window", 0, 2, .18, .02, .02, OR, STEEL, e=.004)
    level(f, "frame-head", "window", 0, 2, 2.64, .02, .02, OR, STEEL, e=.004)
    upright(f, "frame-jamb-left", "window", .02, .2, 2.62, .02, .02, OR, STEEL, e=.004)
    upright(f, "frame-jamb-right", "window", 1.98, .2, 2.62, .02, .02, OR, STEEL, e=.004)
    upright(f, "bar-v05", "window", .5, .2, 2.62, .018, .018, BB, STEEL)
    upright(f, "bar-v15", "window", 1.5, .2, 2.62, .018, .018, BB, STEEL)
    upright(f, "bar-v10-lower", "window", 1, .2, 1.142, .018, .018, BB, STEEL)
    upright(f, "bar-v10-upper", "window", 1, 2.178, 2.62, .018, .018, BB, STEEL)
    for tag, y in (("h05", .66), ("h10", 1.16), ("h20", 2.16)):
        level(f, f"bar-{tag}", "window", .04, 1.96, y, .018, .018, BB, STEEL, e=.001)
    level(f, "bar-h15-left", "window", .04, .482, 1.66, .018, .018, BB, STEEL, e=.001)
    level(f, "bar-h15-right", "window", 1.518, 1.96, 1.66, .018, .018, BB, STEEL, e=.001)
    for tag, x0, x1, y0, y1, ink in (("row-1", .034, 1.488, .194, .648, CR), ("row-2", .034, 1.966, .672, 1.148, CR), ("row-3-left", .034, .488, 1.172, 1.648, CR), ("row-3-right", 1.512, 1.966, 1.172, 1.648, CR), ("row-4-left", .034, .488, 1.672, 2.148, CR), ("row-4-right", 1.512, 1.966, 1.672, 2.148, CR), ("row-5", .512, 1.966, 2.172, 2.626, CR), ("cracked", .034, .488, 2.172, 2.626, MU)):
        pane(f, f"pane-{tag}", "window", x0, x1, y0, y1, ink, -.006, .008)
    f.slab("shard", "window", [(1.512, .194), (1.68, .194), (1.512, .34)], .0, .02, CR, GLASS, rank(1.68, .34, 0), role="detail")
    f.path("crack", "window", [(.07, 2.56, -.002, .01), (.25, 2.4, -.002, .01), (.45, 2.21, -.002, .01)], BB, GLASS, rank(.45, 2.56, -.012, .002), role="texture", slender=True)
    for i, (x0, x1, y) in enumerate([(.06, .9, .212), (1.1, 1.94, .692), (.06, .9, 2.608)], 1):
        f.slab(f"putty-h-{i}", "window", [(x0, y - .015), (x1, y - .015), (x1, y + .015), (x0, y + .015)], -.016, .004, MU, PUTTY, rank(x1, y + .015, -.016, .002))
    for i, (x, y0, y1) in enumerate([(.055, 1.2, 2.1), (1.945, .7, 1.12)], 1):
        f.slab(f"putty-v-{i}", "window", [(x - .015, y0), (x + .015, y0), (x + .015, y1), (x - .015, y1)], -.016, .004, MU, PUTTY, rank(x + .015, y1, -.016, .002))
    lug(f, "lug-left-1", [(0, .49), (-.05, .49), (-.05, .53), (0, .53)], -.02, 0)
    lug(f, "lug-left-2", fishtail(-1, 1.41, .09, .02, .035, .03), -.02, 0)
    lug(f, "lug-left-3", fishtail(-1, 2.31, .09, .02, .035, .03), -.02, 0)
    for k, y in ((1, .51), (2, 1.41), (3, 2.31)):
        lug(f, f"lug-right-{k}", fishtail(1, y, .09, .02, .035, .03), -.02, 0)
    for tag, centre in (("left-2", (-.065, 1.412, -.012)), ("right-3", (2.065, 2.308, -.012))):
        f.orb(f"mortar-{tag}", "window", centre, (.025, .02, .015), CR, STEEL, rank(centre[0] + .025, centre[1] + .02, -.027, .003), role="detail", steps=5)
    level(f, "vent-rail-bottom", "vent", .52, 1.48, 1.198, .018, .015, MU, STEEL, e=.002)
    level(f, "vent-rail-top", "vent", .52, 1.48, 2.122, .018, .015, MU, STEEL, e=.002)
    upright(f, "vent-stile-left", "vent", .538, 1.216, 2.104, .018, .015, MU, STEEL, e=.002)
    upright(f, "vent-stile-right", "vent", 1.462, 1.216, 2.104, .018, .015, MU, STEEL, e=.002)
    upright(f, "vent-bar-upright", "vent", 1, 1.216, 2.104, .015, .014, BB, STEEL, e=.003)
    level(f, "vent-bar-pivot", "vent", .556, 1.444, 1.66, .015, .014, BB, STEEL, e=.003)
    pane(f, "vent-glass", "vent", .55, 1.45, 1.21, 2.11, TE, -.008, .008)
    f.stack("latch", "latch", [(1.1, 1, .015, .01, 6), (1.2, 1, .015, .01, 6)], OR, STEEL, rank(1.015, 1.2, .016), zc=.026)
    drawn = decisions(
        ("The window as a poster: burnt-orange frame, brown-black grid over cream glass, the mustard pane with its crack, the empty bay, the mustard vent with teal glass, in the teal and mustard rack on sled runners.", "Das Fenster als Plakat: gebranntoranger Rahmen, braunschwarzes Gitter über cremefarbenem Glas, die senfgelbe Scheibe mit ihrem Riss, das leere Feld, der senfgelbe Flügel mit petrolfarbenem Glas, im petrol- und senfgelben Gestell auf Schlittenkufen."),
        ("Rack posts taper in one cut from 75 x 60 to 40 x 40 mm, struts from 56 to 38 mm; runner tips rise 50 mm over 100 mm; bars 36 mm, vent members 36 mm; lugs 20 mm thick with fishtails of 70 mm.", "Gestellpfosten verjüngen sich in einem Schnitt von 75 x 60 auf 40 x 40 mm, Streben von 56 auf 38 mm; Kufenspitzen steigen 50 mm auf 100 mm; Sprossen 36 mm, Flügelprofile 36 mm; Maueranker 20 mm dick mit Schwalbenschwänzen von 70 mm."),
        ("Against 1:50: panes of one ink are merged into eight plates of 20 mm behind the bars, the four vent panes into one; ten putty strips become five of 30 mm, two shards one, the crack one stroke of 20 mm, three mortar beads two of 50 mm; the latch is one lever of 30 mm; the short lug is a plain stub.", "Gegenüber 1:50: Scheiben einer Farbe sind zu acht Platten von 20 mm hinter den Sprossen zusammengefasst, die vier Flügelscheiben zu einer; aus zehn Kittstreifen werden fünf von 30 mm, aus zwei Scherben eine, der Riss ist ein Strich von 20 mm, aus drei Mörtelperlen werden zwei von 50 mm; der Riegel ist ein Hebel von 30 mm; der kurze Anker ist ein schlichter Stummel."),
        ("Weather stops, pivot pins, the latch knob, the crack branch and what 1:50 already omits.", "Wetterleisten, Drehzapfen, der Riegelknauf, der Nebenriss und was schon 1:50 weglässt."))
    modelled = decisions(
        ("The poster cut-out in the round, one solid per drawn part.", "Der Plakat-Scherenschnitt im Raum, ein Körper je gezeichnetem Teil."),
        ("Tapers and thickenings are the numbers of the drawing.", "Verjüngungen und Verdickungen sind die Zahlen der Zeichnung."),
        ("Panes are plates of 14 mm inside the depth of the bars, putty strips and lugs 20 mm.", "Scheiben sind Platten von 14 mm in der Tiefe der Sprossen, Kittstreifen und Maueranker 20 mm."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200)
    for tag, x in (("a", .45), ("b", 1.55)):
        skid(f, f"runner-{tag}", x, [(-.2, .05, .08), (-.08, 0, .08), (.68, 0, .08), (.8, .05, .08)], .04)
        lean(f, f"post-{tag}", x, [(.08, .08, .032), (2.15, .044, .022)])
        f.path(f"strut-{tag}", "rack", [(x, .1, .72, .03), (x, 1.5, .2, .02)], MU, RACK, rank(x + .03, 1.5, .18), n=6)
        timber(f, f"bearer-{tag}", f"bearer-{tag}", x, -.19, .011, .08, .16, .05, MU)
    f.path("top-rail", "rack", [(.47, 1.57, .17, .028), (1.53, 1.57, .17, .028)], MU, RACK, rank(1.53, 1.6, .142), n=6)
    f.path("base-ties", "rack", [(.49, .028, .65, .028), (1.51, .028, .65, .028)], TE, RACK, rank(1.51, .056, .622), n=6)
    level(f, "frame-sill", "window", 0, 2, .185, .025, .02, OR, STEEL, e=.004)
    level(f, "frame-head", "window", 0, 2, 2.635, .025, .02, OR, STEEL, e=.004)
    upright(f, "frame-jamb-left", "window", .025, .21, 2.61, .025, .02, OR, STEEL, e=.004)
    upright(f, "frame-jamb-right", "window", 1.975, .21, 2.61, .025, .02, OR, STEEL, e=.004)
    upright(f, "bar-v05", "window", .5, .21, 2.61, .025, .018, BB, STEEL)
    upright(f, "bar-v15", "window", 1.5, .21, 2.61, .025, .018, BB, STEEL)
    upright(f, "bar-v10-lower", "window", 1, .21, 1.135, .025, .018, BB, STEEL)
    upright(f, "bar-v10-upper", "window", 1, 2.185, 2.61, .025, .018, BB, STEEL)
    for tag, y in (("h05", .66), ("h10", 1.16), ("h20", 2.16)):
        level(f, f"bar-{tag}", "window", .05, 1.95, y, .025, .018, BB, STEEL, e=.001)
    level(f, "bar-h15-left", "window", .05, .475, 1.66, .025, .018, BB, STEEL, e=.001)
    level(f, "bar-h15-right", "window", 1.525, 1.95, 1.66, .025, .018, BB, STEEL, e=.001)
    f.slab("glass-field", "window", [(.04, .2), (1.5, .2), (1.5, .66), (1.96, .66), (1.96, 2.62), (.5, 2.62), (.5, 2.16), (.04, 2.16)], -.01, .008, CR, GLASS, behind(rank(1.96, 2.62, -.01)), role="detail")
    pane(f, "pane-cracked", "window", .04, .5, 2.16, 2.62, MU, -.01, .008)
    f.slab("vent-leaf", "vent", [(.53, 1.19), (1.47, 1.19), (1.47, 2.13), (.53, 2.13)], -.016, .014, MU, STEEL, behind(rank(1.47, 2.13, -.016, .002), 10.01))
    f.slab("vent-glass", "vent", [(.575, 1.235), (1.425, 1.235), (1.425, 2.085), (.575, 2.085)], -.022, .018, TE, GLASS, behind(rank(1.425, 2.085, -.022, .003), 10.02))
    upright(f, "vent-bar-upright", "vent", 1, 1.235, 2.085, .025, .014, BB, STEEL, zc=-.012, e=.005)
    level(f, "vent-bar-pivot", "vent", .575, 1.425, 1.66, .025, .014, BB, STEEL, zc=-.012, e=.005)
    for side, tag in ((-1, "left"), (1, "right")):
        for k, y in ((1, .51), (2, 1.41), (3, 2.31)):
            x0 = 0 if side < 0 else 2
            reach = .05 if (tag, k) == ("left", 1) else .09
            lug(f, f"lug-{tag}-{k}", [(x0, y - .025), (x0 + side * reach, y - .035), (x0 + side * reach, y + .035), (x0, y + .025)], -.022, .014)
    drawn = decisions(
        ("The window as a stencil: burnt-orange frame, brown-black grid of 50 mm bars on one cream glass field with the mustard pane at the top left and the open bay at the bottom right, the mustard vent with teal glass and a dark cross, in the rack.", "Das Fenster als Schablone: gebranntoranger Rahmen, braunschwarzes Gitter aus 50-mm-Sprossen auf einem cremefarbenen Glasfeld mit der senfgelben Scheibe oben links und dem offenen Feld unten rechts, der senfgelbe Flügel mit petrolfarbenem Glas und dunklem Kreuz, im Gestell."),
        ("Frame members and bars are widened from 35 to 40 mm to 50 mm, rack rail and tie to 56 mm, lugs are wedges 50 to 70 mm high and 36 mm thick so they print; posts taper from 80 x 64 to 44 x 44 mm.", "Rahmenprofile und Sprossen sind von 35 bis 40 mm auf 50 mm verbreitert, Gestellriegel und Fussriegel auf 56 mm, Maueranker sind Keile von 50 bis 70 mm Höhe und 36 mm Dicke, damit sie drucken; Pfosten verjüngen sich von 80 x 64 auf 44 x 44 mm."),
        ("Against 1:100: eight panes become one glass field with a notch for the empty bay and the mustard pane, the vent frame one mustard plate with one teal pane and its cross, two base ties one; lugs lose their fishtails.", "Gegenüber 1:100: aus acht Scheiben wird ein Glasfeld mit einer Aussparung für das leere Feld und die senfgelbe Scheibe, der Flügelrahmen ist eine senfgelbe Platte mit einer petrolfarbenen Scheibe und ihrem Kreuz, aus zwei Fussriegeln wird einer; Maueranker verlieren ihre Schwalbenschwänze."),
        ("Putty, crack, shard, mortar, latch, the front base tie and what 1:100 already omits.", "Kitt, Riss, Scherbe, Mörtel, Riegel, der vordere Fussriegel und was schon 1:100 weglässt."))
    modelled = decisions(
        ("The stencil in the round, one solid per drawn part.", "Die Schablone im Raum, ein Körper je gezeichnetem Teil."),
        ("The widened sizes of the drawing.", "Die verbreiterten Masse der Zeichnung."),
        ("Glass field, cracked pane and vent leaf are plates of 18 to 30 mm inside the depth of the frame; the vent glass stands 6 mm proud of its leaf in front and 4 mm behind.", "Glasfeld, gesprungene Scheibe und Flügelblatt sind Platten von 18 bis 30 mm in der Tiefe des Rahmens; das Flügelglas steht vorn 6 mm und hinten 4 mm über sein Blatt vor."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for tag, x in (("a", .45), ("b", 1.55)):
        skid(f, f"runner-{tag}", x, [(-.2, .04, .1), (-.05, 0, .1), (.65, 0, .1), (.8, .04, .1)], .05)
        lean(f, f"post-{tag}", x, [(.1, .1, .05), (2.15, .08, .04)])
        f.path(f"strut-{tag}", "rack", [(x, .12, .7, .045), (x, 1.5, .23, .04)], TE, RACK, rank(x + .045, 1.5, .19), n=6)
        timber(f, f"bearer-{tag}", f"bearer-{tag}", x, -.19, .011, .1, .16, .05, OR)
    level(f, "frame-sill", "window", 0, 2, .2, .04, .02, OR, STEEL, e=.004)
    level(f, "frame-head", "window", 0, 2, 2.62, .04, .02, OR, STEEL, e=.004)
    upright(f, "frame-jamb-left", "window", .04, .24, 2.58, .04, .02, OR, STEEL, e=.004)
    upright(f, "frame-jamb-right", "window", 1.96, .24, 2.58, .04, .02, OR, STEEL, e=.004)
    f.slab("glass-field", "window", [(.08, .24), (1.5, .24), (1.5, .66), (1.92, .66), (1.92, 2.58), (.08, 2.58)], -.012, .004, CR, GLASS, behind(rank(1.92, 2.58, -.012, .001)), role="detail")
    for tag, x in (("v05", .5), ("v10", 1), ("v15", 1.5)):
        upright(f, f"bar-{tag}", "window", x, .24, 2.58, .04, .016, BB, STEEL, zc=-.006, e=.002)
    for tag, y in (("h05", .66), ("h10", 1.16), ("h15", 1.66), ("h20", 2.16)):
        level(f, f"bar-{tag}", "window", .08, 1.92, y, .04, .016, BB, STEEL, zc=-.006, e=.003)
    f.slab("vent-leaf", "vent", [(.54, 1.2), (1.46, 1.2), (1.46, 2.12), (.54, 2.12)], -.03, .014, TE, STEEL, behind(rank(1.46, 2.12, -.03, .004), 12.7))
    lug(f, "lug-left", [(0, 1.36), (-.09, 1.36), (-.09, 1.46), (0, 1.46)], -.022, .018)
    lug(f, "lug-right", [(2, 1.36), (2.09, 1.36), (2.09, 1.46), (2, 1.46)], -.022, .018)
    drawn = decisions(
        ("The window as a pictogram: a burnt-orange frame around a cream field with a brown-black grid, the open bay at the bottom right and a teal vent in the middle, leaning on two teal trestles on sled runners.", "Das Fenster als Piktogramm: ein gebranntoranger Rahmen um ein cremefarbenes Feld mit braunschwarzem Gitter, das offene Feld unten rechts und ein petrolfarbener Flügel in der Mitte, angelehnt an zwei petrolfarbene Böcke auf Schlittenkufen."),
        ("The frame is drawn 80 mm wide, bars 80 mm, rack posts 100 to 80 mm, struts 90 to 80 mm, runners 100 mm so they print; the widening lies inside the envelope.", "Der Rahmen ist 80 mm breit gezeichnet, Sprossen 80 mm, Gestellpfosten 100 bis 80 mm, Streben 90 bis 80 mm, Kufen 100 mm, damit sie drucken; die Verbreiterung liegt innerhalb der Hülle."),
        ("Against 1:200: the glass is one field with a notch for the open bay, the split bars run through as three uprights and four level bars, the vent is one teal plate, six lugs are counted down to one of 100 mm on each jamb, struts take the ink of the posts, bearers the ink of the frame.", "Gegenüber 1:200: das Glas ist ein Feld mit einer Aussparung für das offene Feld, die geteilten Sprossen laufen als drei stehende und vier liegende Stäbe durch, der Flügel ist eine petrolfarbene Platte, sechs Maueranker sind auf je einen von 100 mm je Seite heruntergezählt, Streben erhalten die Farbe der Pfosten, Kanthölzer die Farbe des Rahmens."),
        ("The mustard ink, the cracked pane, the vent cross, rail and tie of the rack and what 1:200 already omits.", "Die senfgelbe Farbe, die gesprungene Scheibe, das Flügelkreuz, Riegel und Fussriegel des Gestells und was schon 1:200 weglässt."))
    modelled = decisions(
        ("The pictogram in the round, one solid per drawn part.", "Das Piktogramm im Raum, ein Körper je gezeichnetem Teil."),
        ("The widened sizes of the drawing.", "Die verbreiterten Masse der Zeichnung."),
        ("Frame members and bars are boxy lofts, the glass field a plate of 16 mm inside the depth of the bars, the vent a plate standing 8 mm proud of them.", "Rahmenprofile und Sprossen sind kantige Lofts, das Glasfeld eine Platte von 16 mm in der Tiefe der Sprossen, der Flügel eine Platte, die 8 mm vor ihnen steht."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
