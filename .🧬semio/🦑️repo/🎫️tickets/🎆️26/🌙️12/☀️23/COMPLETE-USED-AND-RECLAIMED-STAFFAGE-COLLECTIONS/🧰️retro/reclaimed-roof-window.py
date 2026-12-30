"""🪟️ Retro: reclaimed centre-pivot roof window leaning in an A-shaped rest on a pallet, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-roof-window.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "reclaimed-roof-window", "🧱️components/reclaimed-roof-window"
P, R, F, S = "pallet", "rest", "frame", "sash"
FO, SO = (0.52, 0.144), (0.46189, 0.73483)
PINE, ALU, GLASS, ZINC, ANOD, SOFT = "pine-lacquered", "aluminium-coated", "glass", "steel-galvanised", "aluminium-anodised", "softwood-weathered"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed roof window: teal aluminium covers around a cream pane, orange pine, mustard fittings, a two-ink pallet and rest.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Dachfensters gezeichnet: petrolfarbene Aluminiumabdeckungen um eine cremefarbene Scheibe, orangefarbene Kiefer, senfgelbe Beschläge, Palette und Lehnbock in zwei Farben."}


def top(o, u, v):
    """🔝️ The rest height of a point (u, v) of a leaning bone: the plan order of a part."""
    return o[1] + 0.97815 * u - 0.20791 * v


def lean(z, rank, o, u, v):
    """🧭️ Paint order of a part on a leaning bone: elevation by its near side (seen from -z), front by its hand-set layer, plan by its top."""
    return (2 - z, rank, top(o, u, v))


def flat(z, x, y):
    """🧭️ Paint order of a level part: its near lateral face (the elevation is seen from -z), forward and upper face."""
    return (2 - z, x, y)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for i, (a, b) in enumerate([(0, .1), (.3275, .4725), (.7, .8)]):
        f.board(f"bottom-board-{i + 1}", P, [(a + .008, -.6), (b - .008, -.6), (b, -.592), (b, .592), (b - .008, .6), (a + .008, .6), (a, .592), (a, -.592)], 0, .022, MU, SOFT, flat(-.6, b, .022))
        for j, (zc, hw) in enumerate([(-.5275, .0725), (0, .0725), (.5275, .0725)]):
            f.stack(f"block-{i + 1}-{j + 1}", P, [(.022, (a + b) / 2, (b - a) / 2 - .007, hw - .007, 7), (.1, (a + b) / 2, (b - a) / 2, hw, 7)], OR, SOFT, flat(zc - hw, b, .1), zc=zc)
    for j, (a, b) in enumerate([(-.6, -.455), (-.0725, .0725), (.455, .6)]):
        f.slab(f"stringer-{j + 1}", P, [(.012, .1), (.788, .1), (.8, .122), (0, .122)], a, b, BB, SOFT, flat(a, .8, .122))
    for i, (a, b, ink) in enumerate([(0, .145, OR), (.1863, .2863, MU), (.3275, .4725, OR), (.5138, .6138, MU)]):
        f.board(f"deck-board-{i + 1}", P, [(a, -.592), (a + .008, -.6), (b - .008, -.6), (b, -.592), (b, .592), (b - .008, .6), (a + .008, .6), (a, .592)], .122, .144, ink, SOFT, flat(-.6, b, .144))
    f.board("deck-board-5", P, [(.655, -.592), (.663, -.6), (.792, -.6), (.8, -.592), (.8, .5), (.762, .522), (.738, .56), (.724, .6), (.663, .6), (.655, .592)], .122, .144, OR, SOFT, flat(-.6, .8, .144))
    f.board("deck-break-raw", P, [(.8, .5), (.8, .52), (.772, .538), (.752, .57), (.74, .6), (.724, .6), (.738, .56), (.762, .522)], .122, .144, CR, SOFT, flat(.45, .8, .1441), role="detail")
    for tag, m in [("left", 1), ("right", -1)]:
        z0, z1 = sorted((m * .2275, m * .2725))
        f.slab(f"rest-post-{tag}", R, [(.448, .144), (.52, .144), (.2734, 1.304), (.2274, 1.304)], z0, z1, MU, SOFT, flat(z0, .52, 1.304))
        y0, y1 = sorted((m * .232, m * .268))
        f.slab(f"rest-brace-{tag}", R, [(.0368, .144), (.085, .144), (.2957, 1.014), (.264, 1.014)], y0, y1, OR, SOFT, flat(y0, .2957, 1.014))
        b0, b1 = sorted((m * .222, m * .278))
        f.slab(f"rest-base-{tag}", R, [(.02, .144), (.452, .144), (.442, .189), (.028, .189)], b0, b1, BB, SOFT, flat(b0, .452, .189))
    f.slab("rest-rail-upper", R, [(.2742, 1.058), (.256, 1.154), (.2345, 1.15), (.2527, 1.054)], -.2725, .2725, OR, SOFT, flat(-.2725, .2742, 1.154))
    f.slab("rest-rail-lower", R, [(.4046, .3716), (.3864, .4676), (.3648, .4634), (.383, .3674)], -.2725, .2725, OR, SOFT, flat(-.2725, .4046, .4676))
    f.slab("rest-cleat", R, [(.64, .144), (.685, .144), (.681, .184), (.644, .184)], -.45, .45, BB, SOFT, flat(-.45, .685, .184))
    for tag, m in [("left", 1), ("right", -1)]:
        z0, z1 = sorted((m * .358, m * .39))
        f.slab(f"frame-jamb-{tag}", F, [(0, -.105), (1.18, -.105), (1.18, -.012), (1.168, 0), (.012, 0), (0, -.012)], z0, z1, OR, PINE, lean(z0, .6, FO, 1.18, -.105), world=False)
        c0, c1 = sorted((m * .346, m * .39))
        f.slab(f"frame-cover-{tag}", F, [(0, -.105), (1.07, -.105), (1.07, -.117), (0, -.117)], c0, c1, TE, ALU, lean(c0, .634, FO, 1.07, -.117), world=False)
        f.wheel(f"pivot-hinge-{tag}", S, .036, 0, *sorted((m * .346, m * .4)), MU, ZINC, lean(min(m * .346, m * .4), .6, SO, .036, 0), n=16)
        for where, a, b in [("bottom", .09, .18), ("top", 1.0, 1.09)]:
            f.board(f"bracket-{where}-{tag}-foot", F, [(a, m * .39), (b, m * .39), (b - .012, m * .455), (a + .012, m * .455)], -.054, -.044, MU, ZINC, lean(min(m * .39, m * .455), .62, FO, b, -.054))
            g0, g1 = sorted((m * .39, m * .4))
            f.slab(f"bracket-{where}-{tag}-leg", F, [(a + .002, -.054), (b - .002, -.054), ((a + b) / 2, -.104)], g0, g1, MU, ZINC, lean(g0, .622, FO, b, -.104), world=False)
    f.slab("frame-head", F, [(1.148, -.105), (1.18, -.105), (1.18, -.012), (1.168, 0), (1.148, 0)], -.358, .358, OR, PINE, lean(-.358, .6, FO, 1.18, -.105), world=False)
    f.slab("frame-sill", F, [(0, -.086), (.032, -.086), (.032, 0), (.012, 0), (0, -.012)], -.358, .358, OR, PINE, lean(-.358, .6, FO, .032, -.086), world=False)
    f.slab("frame-sill-cover", F, [(0, -.086), (.05, -.086), (.044, -.098), (0, -.098)], -.346, .346, TE, ALU, lean(-.346, .632, FO, .05, -.098), world=False)
    f.slab("hood", F, [(1.07, -.105), (1.18, -.105), (1.18, -.13), (1.105, -.13)], -.39, .264, TE, ALU, lean(-.39, .64, FO, 1.18, -.13), world=False)
    f.slab("hood-dent-crease", F, [(1.07, -.105), (1.18, -.105), (1.18, -.124), (1.105, -.126)], .264, .274, BB, ALU, lean(.264, .639, FO, 1.18, -.124), world=False)
    f.slab("hood-dented-end", F, [(1.07, -.105), (1.155, -.105), (1.148, -.118), (1.1, -.12)], .274, .39, TE, ALU, lean(.274, .638, FO, 1.155, -.118), world=False)
    f.board("flashing-right", F, [(.262, -.39), (.972, -.39), (.972, -.47), (.3, -.47)], -.061, -.051, CR, ALU, lean(-.47, .621, FO, .972, -.061), role="detail")
    f.board("flashing-left", F, [(.74, .39), (.972, .39), (.972, .47), (.8, .47)], -.061, -.051, CR, ALU, lean(.39, .621, FO, .972, -.061), role="detail")
    for i, u in enumerate([.31, .59, .89]):
        f.slab(f"collar-staple-{i + 1}", F, [(u - .012, -.041), (u + .012, -.041), (u + .012, -.031), (u - .012, -.031)], -.394, -.39, BB, ZINC, lean(-.394, .601, FO, u, -.041), world=False, role="detail")
    f.slab("collar-shred", F, [(.6, -.008), (.7, -.014), (.675, -.045), (.622, -.036)], -.393, -.39, CR, ALU, lean(-.393, .601, FO, .7, -.045), world=False, role="detail")
    for tag, m in [("left", 1), ("right", -1)]:
        z0, z1 = sorted((m * .3, m * .35))
        f.slab(f"sash-stile-{tag}", S, [(-.55, -.028), (.55, -.028), (.55, .028), (-.55, .028)], z0, z1, MU, PINE, lean(z0, .604, SO, .55, -.028), world=False)
        c0, c1 = sorted((m * .296, m * .346))
        f.slab(f"sash-cover-{tag}", S, [(-.578, -.04), (.55, -.04), (.55, -.028), (-.578, -.028)], c0, c1, BB, ALU, lean(c0, .62, SO, .55, -.04), world=False)
    f.slab("sash-rail-top", S, [(.49, -.028), (.55, -.028), (.55, .028), (.49, .028)], -.3, .3, MU, PINE, lean(-.3, .604, SO, .55, -.028), world=False)
    f.slab("sash-rail-bottom", S, [(-.55, -.028), (-.49, -.028), (-.49, .028), (-.55, .028)], -.3, .3, MU, PINE, lean(-.3, .604, SO, -.49, -.028), world=False)
    f.slab("sash-cover-top", S, [(.49, -.04), (.55, -.04), (.55, -.028), (.49, -.028)], -.296, .296, BB, ALU, lean(-.296, .62, SO, .55, -.04), world=False)
    f.slab("sash-cover-bottom", S, [(-.578, -.04), (-.49, -.04), (-.49, -.028), (-.578, -.028)], -.296, .296, BB, ALU, lean(-.296, .62, SO, -.49, -.04), world=False)
    f.board("glass-unit", S, [(-.494, -.3), (.494, -.3), (.494, .3), (-.494, .3)], -.022, .002, CR, GLASS, lean(-.3, .59, SO, .494, -.022), role="detail")
    f.board("glass-reflection-1", S, [(.165, -.2), (.205, -.2), (.405, -.04), (.365, -.04)], -.026, -.022, TE, GLASS, lean(-.2, .595, SO, .405, -.026), role="detail")
    f.board("glass-reflection-2", S, [(.085, -.14), (.111, -.14), (.245, -.035), (.219, -.035)], -.026, -.022, TE, GLASS, lean(-.14, .595, SO, .245, -.026), role="detail")
    f.board("dirt-run-1", S, [(-.47, .115), (-.29, .118), (-.29, .128), (-.47, .129)], -.025, -.022, OR, GLASS, lean(.115, .595, SO, -.29, -.025), role="detail")
    f.board("dirt-run-2", S, [(-.475, .183), (-.36, .185), (-.36, .195), (-.475, .196)], -.025, -.022, OR, GLASS, lean(.183, .595, SO, -.36, -.025), role="detail")
    f.slab("control-bar-flap", S, [(.49, .028), (.535, .028), (.528, .04), (.497, .04)], -.26, .26, TE, ANOD, lean(-.26, .34, SO, .535, .028), world=False)
    f.path("control-bar", S, [(.3075, 1.2255, -.29, .01), (.3075, 1.2255, -.2, .014), (.3075, 1.2255, .2, .014), (.3075, 1.2255, .29, .01)], CR, ANOD, flat(-.29, .3215, 1.2395), role="detail", n=4)
    drawn = decisions(
        ("A thin window slab leaning 12 degrees in an A-shaped rest on a pallet, cut from four inks: teal aluminium covers and hood around a cream pane, orange pine frame, mustard sash and fittings.", "Eine dünne Fensterscheibe, 12 Grad geneigt in einem A-förmigen Lehnbock auf einer Palette, aus vier Farben geschnitten: petrolfarbene Aluminiumabdeckungen und Haube um eine cremefarbene Scheibe, orangefarbener Kiefernrahmen, senfgelber Flügel und Beschläge."),
        ("Envelope kept at 0.8 x 1.2 x 1.325 m. The posts taper from 72 mm at the deck to 46 mm at the head and the braces from 48 to 32 mm, both thinned towards the inside; the hood is a trapezoid; boards and blocks have 8 mm cut corners and splayed block feet.", "Hüllmass 0,8 x 1,2 x 1,325 m gehalten. Die Pfosten verjüngen sich von 72 mm am Deck auf 46 mm am Kopf, die Streben von 48 auf 32 mm, beide nach innen; die Haube ist ein Trapez; Bretter und Klötze haben 8 mm gebrochene Ecken und ausgestellte Klotzfüsse."),
        ("Glass unit is one cream pane with two teal reflection bars and two orange dirt runs; brackets are a mustard foot wedge and a triangular gusset 10 mm thick instead of 3 mm sheet; flashing remnants are 10 mm cream strips with slant cuts; the pivot hinges show as mustard caps of 72 mm on the jamb sides; the dent is a pressed-in hood end 25 mm short with a dark crease; three staples enlarged to 24 x 10 mm and one cream shred of the collar.", "Die Isolierglaseinheit ist eine cremefarbene Scheibe mit zwei petrolfarbenen Spiegelungen und zwei orangefarbenen Schmutzläufen; die Winkel sind ein senfgelber Fusskeil und ein dreieckiges Knotenblech von 10 mm statt 3 mm Blech; die Eindeckreste sind 10 mm starke cremefarbene Streifen mit Schrägschnitt; die Schwinglager zeigen sich als senfgelbe Kappen von 72 mm an den Rahmenseiten; die Delle ist ein eingedrücktes, 25 mm kürzeres Haubenende mit dunkler Knickkante; drei Klammern auf 24 x 10 mm vergrössert und ein cremefarbener Fetzen der Manschette."),
        ("Spacer ring and second pane, flashing legs on the jamb sides, grain lines, deck nails, the nail row of the rest, gaskets and screws.", "Abstandhalter und zweite Scheibe, Eindeckschenkel an den Rahmenseiten, Maserung, Decknägel, die Nagelreihe des Lehnbocks, Dichtungen und Schrauben."))
    modelled = decisions(
        ("The same cut-out in the round: 71 unlit solids, one per drawn part, on pallet, rest, frame and sash, so the sash pivots through the frame.", "Derselbe Scherenschnitt als Körper: 71 unbeleuchtete Volumen, eines je gezeichnetem Teil, an Palette, Lehnbock, Rahmen und Flügel, sodass der Flügel durch den Rahmen schwingt."),
        ("Extruded wedges for posts, braces, hood and brackets with the same tapers as the drawing; blocks are boxy lofts splayed by 7 mm; hinge caps are short turned discs.", "Extrudierte Keile für Pfosten, Streben, Haube und Winkel mit denselben Verjüngungen wie die Zeichnung; Klötze sind kantige, um 7 mm ausgestellte Lofts; die Lagerkappen sind kurze gedrehte Scheiben."),
        ("Covers are closed 12 mm plates, the glass one 24 mm plate, reflections and dirt runs 3 to 4 mm plates proud of the pane, the control bar a squared bar tapering from 28 to 20 mm at the grips.", "Abdeckungen sind geschlossene 12-mm-Platten, das Glas eine 24-mm-Platte, Spiegelungen und Schmutzläufe 3 bis 4 mm starke Platten vor der Scheibe, die Griffleiste ein kantiger Stab, der sich an den Griffen von 28 auf 20 mm verjüngt."),
        ("Spacer, cavity, flashing legs, nails, gaskets and screws have no solid.", "Abstandhalter, Scheibenzwischenraum, Eindeckschenkel, Nägel, Dichtungen und Schrauben haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)
    for i, (a, b) in enumerate([(0, .1), (.33, .47), (.7, .8)]):
        f.board(f"bottom-board-{i + 1}", P, [(a, -.6), (b, -.6), (b, .6), (a, .6)], 0, .022, MU, SOFT, flat(-.6, b, .022))
    for j, (a, b) in enumerate([(-.6, -.455), (-.07, .07), (.455, .6)]):
        f.slab(f"runner-{j + 1}", P, [(0, .122), (0, .022), (.1, .022), (.1, .1), (.33, .1), (.33, .022), (.47, .022), (.47, .1), (.7, .1), (.7, .022), (.8, .022), (.8, .122)], a, b, BB, SOFT, flat(a, .8, .122))
    for i, (a, b, ink) in enumerate([(0, .145, OR), (.186, .286, MU), (.33, .47, OR), (.514, .614, MU)]):
        f.board(f"deck-board-{i + 1}", P, [(a, -.6), (b, -.6), (b, .6), (a, .6)], .122, .144, ink, SOFT, flat(-.6, b, .144))
    f.board("deck-board-5", P, [(.655, -.6), (.8, -.6), (.8, .48), (.75, .53), (.715, .6), (.655, .6)], .122, .144, OR, SOFT, flat(-.6, .8, .144))
    f.board("deck-break-raw", P, [(.8, .48), (.8, .51), (.772, .545), (.745, .6), (.715, .6), (.75, .53)], .122, .144, CR, SOFT, flat(.45, .8, .1441), role="detail")
    for tag, m in [("left", 1), ("right", -1)]:
        z0, z1 = sorted((m * .2275, m * .2725))
        f.slab(f"rest-post-{tag}", R, [(.446, .144), (.52, .144), (.2734, 1.304), (.2254, 1.304)], z0, z1, MU, SOFT, flat(z0, .52, 1.304))
        y0, y1 = sorted((m * .232, m * .268))
        f.slab(f"rest-brace-{tag}", R, [(.037, .144), (.085, .144), (.2957, 1.014), (.262, 1.014)], y0, y1, OR, SOFT, flat(y0, .2957, 1.014))
        b0, b1 = sorted((m * .222, m * .278))
        f.slab(f"rest-base-{tag}", R, [(.02, .144), (.45, .144), (.44, .189), (.03, .189)], b0, b1, BB, SOFT, flat(b0, .45, .189))
    f.slab("rest-rail-upper", R, [(.275, 1.056), (.2565, 1.156), (.2275, 1.151), (.246, 1.051)], -.2725, .2725, OR, SOFT, flat(-.2725, .275, 1.156))
    f.slab("rest-rail-lower", R, [(.405, .37), (.3865, .47), (.3575, .465), (.376, .365)], -.2725, .2725, OR, SOFT, flat(-.2725, .405, .47))
    f.slab("rest-cleat", R, [(.64, .144), (.685, .144), (.68, .184), (.645, .184)], -.45, .45, BB, SOFT, flat(-.45, .685, .184))
    for tag, m in [("left", 1), ("right", -1)]:
        z0, z1 = sorted((m * .358, m * .39))
        f.slab(f"frame-jamb-{tag}", F, [(0, -.097), (1.18, -.097), (1.18, 0), (0, 0)], z0, z1, OR, PINE, lean(z0, .6, FO, 1.18, -.097), world=False)
        c0, c1 = sorted((m * .344, m * .39))
        f.slab(f"frame-cover-{tag}", F, [(0, -.097), (1.07, -.097), (1.07, -.117), (0, -.117)], c0, c1, TE, ALU, lean(c0, .634, FO, 1.07, -.117), world=False)
        f.wheel(f"pivot-hinge-{tag}", S, .04, 0, *sorted((m * .344, m * .41)), MU, ZINC, lean(min(m * .344, m * .41), .6, SO, .04, 0), n=12)
        for where, a, b in [("bottom", .085, .185), ("top", .995, 1.095)]:
            f.board(f"bracket-{where}-{tag}", F, [(a, m * .39), (b, m * .39), (b - .016, m * .455), (a + .016, m * .455)], -.064, -.044, MU, ZINC, lean(min(m * .39, m * .455), .62, FO, b, -.064))
    f.slab("frame-head", F, [(1.148, -.097), (1.18, -.097), (1.18, 0), (1.148, 0)], -.358, .358, OR, PINE, lean(-.358, .6, FO, 1.18, -.097), world=False)
    f.slab("frame-sill", F, [(0, -.097), (.04, -.097), (.032, 0), (0, 0)], -.358, .358, OR, PINE, lean(-.358, .6, FO, .04, -.097), world=False)
    f.slab("hood", F, [(1.07, -.097), (1.18, -.097), (1.18, -.13), (1.11, -.13)], -.39, .27, TE, ALU, lean(-.39, .64, FO, 1.18, -.13), world=False)
    f.slab("hood-dented-end", F, [(1.07, -.097), (1.15, -.097), (1.14, -.117), (1.1, -.117)], .27, .39, TE, ALU, lean(.27, .638, FO, 1.15, -.117), world=False)
    f.board("flashing-right", F, [(.26, -.39), (.97, -.39), (.97, -.47), (.31, -.47)], -.071, -.051, CR, ALU, lean(-.47, .621, FO, .97, -.071), role="detail")
    f.board("flashing-left", F, [(.73, .39), (.97, .39), (.97, .47), (.81, .47)], -.071, -.051, CR, ALU, lean(.39, .621, FO, .97, -.071), role="detail")
    for i, u in enumerate([.36, .76]):
        f.slab(f"collar-staple-{i + 1}", F, [(u - .016, -.05), (u + .016, -.05), (u + .016, -.03), (u - .016, -.03)], -.396, -.39, BB, ZINC, lean(-.396, .601, FO, u, -.05), world=False, role="detail")
    for tag, m in [("left", 1), ("right", -1)]:
        z0, z1 = sorted((m * .3, m * .35))
        f.slab(f"sash-stile-{tag}", S, [(-.55, -.028), (.55, -.028), (.55, .028), (-.55, .028)], z0, z1, MU, PINE, lean(z0, .604, SO, .55, -.028), world=False)
        c0, c1 = sorted((m * .294, m * .344))
        f.slab(f"sash-cover-{tag}", S, [(-.578, -.048), (.55, -.048), (.55, -.028), (-.578, -.028)], c0, c1, BB, ALU, lean(c0, .62, SO, .55, -.048), world=False)
    f.slab("sash-rail-top", S, [(.49, -.028), (.55, -.028), (.55, .028), (.49, .028)], -.3, .3, MU, PINE, lean(-.3, .604, SO, .55, -.028), world=False)
    f.slab("sash-rail-bottom", S, [(-.55, -.028), (-.49, -.028), (-.49, .028), (-.55, .028)], -.3, .3, MU, PINE, lean(-.3, .604, SO, -.49, -.028), world=False)
    f.slab("sash-cover-top", S, [(.49, -.048), (.55, -.048), (.55, -.028), (.49, -.028)], -.294, .294, BB, ALU, lean(-.294, .62, SO, .55, -.048), world=False)
    f.slab("sash-cover-bottom", S, [(-.578, -.048), (-.49, -.048), (-.49, -.028), (-.578, -.028)], -.294, .294, BB, ALU, lean(-.294, .62, SO, -.49, -.048), world=False)
    f.board("glass-unit", S, [(-.494, -.3), (.494, -.3), (.494, .3), (-.494, .3)], -.024, .006, CR, GLASS, lean(-.3, .59, SO, .494, -.024), role="detail")
    f.board("glass-reflection", S, [(.13, -.21), (.19, -.21), (.41, -.04), (.35, -.04)], -.03, -.024, TE, GLASS, lean(-.21, .595, SO, .41, -.03), role="detail")
    f.board("dirt-run", S, [(-.47, .11), (-.27, .115), (-.27, .135), (-.47, .14)], -.03, -.024, OR, GLASS, lean(.11, .595, SO, -.27, -.03), role="detail")
    f.path("control-bar", S, [(.308, 1.224, -.29, .015), (.308, 1.224, .29, .015)], CR, ANOD, flat(-.29, .323, 1.239), role="detail", n=4)
    drawn = decisions(
        ("Poster cut of the leaning roof window: teal covers and hood, cream pane, orange frame and mustard sash in an A-rest on a pallet with dark runners.", "Plakatschnitt des lehnenden Dachfensters: petrolfarbene Abdeckungen und Haube, cremefarbene Scheibe, orangefarbener Rahmen und senfgelber Flügel im A-Bock auf einer Palette mit dunklen Kufen."),
        ("Envelope 0.8 x 1.2 x 1.325 m. Posts taper from 74 to 48 mm, braces from 48 to 34 mm, thinned inwards; covers of frame and sash are drawn 20 mm instead of 12 mm, taken out of the timber behind them.", "Hüllmass 0,8 x 1,2 x 1,325 m. Pfosten verjüngen sich von 74 auf 48 mm, Streben von 48 auf 34 mm, nach innen; die Abdeckungen von Rahmen und Flügel sind 20 mm statt 12 mm stark, aus dem Holz dahinter genommen."),
        ("Against 1:50: each stringer and its three blocks are one comb-shaped runner; the sill cover is part of the sill; bracket foot and gusset are one 20 mm wedge; reflections counted down from two to one bar of 60 mm, dirt runs from two to one of 20 to 30 mm, staples from three to two of 32 x 20 mm; the control bar is one 30 mm bar; flashing strips are 20 mm thick; board corners are square.", "Gegenüber 1:50: jedes Querbrett und seine drei Klötze sind eine kammförmige Kufe; die Brüstungsabdeckung gehört zur Schwelle; Winkelfuss und Knotenblech sind ein 20-mm-Keil; Spiegelungen von zwei auf einen 60-mm-Balken reduziert, Schmutzläufe von zwei auf einen von 20 bis 30 mm, Klammern von drei auf zwei mit 32 x 20 mm; die Griffleiste ist ein 30-mm-Stab; die Eindeckstreifen sind 20 mm stark; Brettecken sind rechtwinklig."),
        ("The dent crease, the collar shred, the flap of the control bar, block feet and all chamfers.", "Die Knickkante der Delle, der Manschettenfetzen, die Klappe der Griffleiste, Klotzfüsse und alle Fasen."))
    modelled = decisions(
        ("The poster cut in the round: 51 unlit solids on pallet, rest, frame and sash.", "Der Plakatschnitt als Körper: 51 unbeleuchtete Volumen an Palette, Lehnbock, Rahmen und Flügel."),
        ("Same tapers as the drawing; runners are one extruded comb each; hinge caps are 80 mm discs.", "Dieselben Verjüngungen wie die Zeichnung; die Kufen sind je ein extrudierter Kamm; die Lagerkappen sind 80-mm-Scheiben."),
        ("Covers, brackets and flashing strips are 20 mm plates; the glass is one 30 mm plate with a 6 mm reflection plate and a 6 mm dirt plate.", "Abdeckungen, Winkel und Eindeckstreifen sind 20-mm-Platten; das Glas ist eine 30-mm-Platte mit einer 6 mm starken Spiegelungs- und einer Schmutzplatte."),
        ("Crease, shred, flap and chamfers have no solid.", "Knickkante, Fetzen, Klappe und Fasen haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, (a, b) in enumerate([(0, .1), (.325, .475), (.7, .8)]):
        f.slab(f"pallet-skid-{i + 1}", P, [(a, 0), (b, 0), (b, .1), (a, .1)], -.6, .6, MU, SOFT, flat(-.6, b, .1))
    f.board("pallet-deck", P, [(0, -.6), (.8, -.6), (.8, .45), (.73, .51), (.69, .6), (0, .6)], .1, .144, OR, SOFT, flat(-.6, .8, .144))
    f.board("deck-break-raw", P, [(.8, .45), (.8, .5), (.76, .54), (.74, .6), (.69, .6), (.73, .51)], .1, .144, CR, SOFT, flat(.45, .8, .1441), role="detail")
    for tag, m in [("left", 1), ("right", -1)]:
        z0, z1 = sorted((m * .225, m * .275))
        f.slab(f"rest-post-{tag}", R, [(.444, .144), (.52, .144), (.2734, 1.304), (.2214, 1.304)], z0, z1, MU, SOFT, flat(z0, .52, 1.304))
        y0, y1 = sorted((m * .23, m * .27))
        f.slab(f"rest-brace-{tag}", R, [(.037, .144), (.089, .144), (.2957, 1.014), (.2577, 1.014)], y0, y1, OR, SOFT, flat(y0, .2957, 1.014))
        b0, b1 = sorted((m * .22, m * .28))
        f.slab(f"rest-base-{tag}", R, [(.02, .144), (.45, .144), (.45, .194), (.02, .194)], b0, b1, BB, SOFT, flat(b0, .45, .194))
        j0, j1 = sorted((m * .34, m * .39))
        f.slab(f"frame-jamb-{tag}", F, [(0, -.081), (1.18, -.081), (1.18, 0), (0, 0)], j0, j1, OR, PINE, lean(j0, .6, FO, 1.18, -.081), world=False)
        f.slab(f"frame-cover-{tag}", F, [(0, -.081), (1.07, -.081), (1.07, -.117), (0, -.117)], j0, j1, TE, ALU, lean(j0, .634, FO, 1.07, -.117), world=False)
        f.wheel(f"pivot-hinge-{tag}", S, .045, 0, *sorted((m * .34, m * .4)), MU, ZINC, lean(min(m * .34, m * .4), .6, SO, .045, 0), n=8)
        s0, s1 = sorted((m * .29, m * .34))
        f.slab(f"sash-stile-{tag}", S, [(-.578, -.04), (.55, -.04), (.55, .028), (-.578, .028)], s0, s1, BB, ALU, lean(s0, .62, SO, .55, -.04), world=False)
    f.slab("rest-cleat", R, [(.635, .144), (.685, .144), (.685, .194), (.635, .194)], -.45, .45, BB, SOFT, flat(-.45, .685, .194))
    f.slab("frame-head", F, [(1.13, -.081), (1.18, -.081), (1.18, 0), (1.13, 0)], -.34, .34, OR, PINE, lean(-.34, .6, FO, 1.18, -.081), world=False)
    f.slab("frame-sill", F, [(0, -.081), (.05, -.081), (.05, 0), (0, 0)], -.34, .34, OR, PINE, lean(-.34, .6, FO, .05, -.081), world=False)
    f.slab("hood", F, [(1.07, -.081), (1.18, -.081), (1.18, -.13), (1.12, -.13)], -.39, .39, TE, ALU, lean(-.39, .64, FO, 1.18, -.13), world=False)
    f.board("flashing-right", F, [(.26, -.39), (.97, -.39), (.97, -.47), (.34, -.47)], -.081, -.045, CR, ALU, lean(-.47, .621, FO, .97, -.081), role="detail")
    f.slab("sash-rail-top", S, [(.49, -.04), (.55, -.04), (.55, .028), (.49, .028)], -.29, .29, BB, ALU, lean(-.29, .62, SO, .55, -.04), world=False)
    f.slab("sash-rail-bottom", S, [(-.578, -.04), (-.49, -.04), (-.49, .028), (-.578, .028)], -.29, .29, BB, ALU, lean(-.29, .62, SO, -.49, -.04), world=False)
    f.board("glass-unit", S, [(-.495, -.29), (.495, -.29), (.495, .29), (-.495, .29)], -.03, .02, CR, GLASS, lean(-.29, .59, SO, .495, -.03), role="detail")
    f.path("control-bar", S, [(.3, 1.222, -.29, .025), (.3, 1.222, .29, .025)], CR, ANOD, flat(-.29, .325, 1.247), role="detail", n=4)
    drawn = decisions(
        ("Stencil of the leaning window: a teal frame face with hood around a dark sash and a cream pane, orange timber behind, two mustard posts on an orange deck with mustard skids.", "Schablone des lehnenden Fensters: eine petrolfarbene Rahmenfläche mit Haube um einen dunklen Flügel und eine cremefarbene Scheibe, dahinter orangefarbenes Holz, zwei senfgelbe Pfosten auf einem orangefarbenen Deck mit senfgelben Kufen."),
        ("Envelope 0.8 x 1.2 x 1.325 m. Frame members widened inwards from 32 to 50 mm and covers thickened from 12 to 36 mm out of the timber; posts 50 mm wide tapering from 76 to 52 mm; braces 40 mm wide tapering from 52 to 38 mm; base battens and cleat 50 mm high.", "Hüllmass 0,8 x 1,2 x 1,325 m. Rahmenhölzer nach innen von 32 auf 50 mm verbreitert, Abdeckungen von 12 auf 36 mm aus dem Holz verstärkt; Pfosten 50 mm breit, von 76 auf 52 mm verjüngt; Streben 40 mm breit, von 52 auf 38 mm verjüngt; Fusslatten und Anschlagleiste 50 mm hoch."),
        ("Against 1:100: deck boards and runner tops are one 44 mm deck plate with the broken corner enlarged to 110 x 150 mm and a 50 mm cream break, bottom boards and blocks three skids; sash covers and timbers are one dark member each; hood without the dent; the long flashing strip stays as one 36 mm cream strip; hinge caps grow to 90 mm as the mustard accent; control bar 50 mm.", "Gegenüber 1:100: Deckbretter und Kufenoberseiten sind eine 44-mm-Deckplatte mit der auf 110 x 150 mm vergrösserten abgebrochenen Ecke und einem 50 mm breiten cremefarbenen Bruch, Bodenbretter und Klötze drei Kufen; Flügelabdeckungen und -hölzer sind je ein dunkles Glied; Haube ohne Delle; der lange Eindeckstreifen bleibt als ein 36 mm starker cremefarbener Streifen; die Lagerkappen wachsen als senfgelber Akzent auf 90 mm; Griffleiste 50 mm."),
        ("Brackets, the short flashing strip, both rails of the rest, staples, reflection and dirt run.", "Winkel, der kurze Eindeckstreifen, beide Riegel des Lehnbocks, Klammern, Spiegelung und Schmutzlauf."))
    modelled = decisions(
        ("The stencil in the round: 28 unlit solids, the sash still on its own bone.", "Die Schablone als Körper: 28 unbeleuchtete Volumen, der Flügel weiterhin an seinem eigenen Knochen."),
        ("Members of 50 mm and covers of 36 mm as in the drawing, tapered post and brace wedges, hinge caps as eight-sided 90 mm discs.", "Glieder von 50 mm und Abdeckungen von 36 mm wie in der Zeichnung, verjüngte Pfosten- und Strebenkeile, Lagerkappen als achteckige 90-mm-Scheiben."),
        ("Deck is one plate, the glass one 50 mm plate, the control bar a 50 mm squared bar.", "Das Deck ist eine Platte, das Glas eine 50-mm-Platte, die Griffleiste ein 50 mm starker Kantstab."),
        ("Brackets, short flashing strip, rails, staples and print marks have no solid.", "Winkel, kurzer Eindeckstreifen, Riegel, Klammern und Druckzeichen haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.slab("pallet", P, [(.02, 0), (.78, 0), (.8, .04), (.8, .144), (0, .144), (0, .04)], -.6, .6, MU, SOFT, flat(-.6, .8, .144))
    for tag, m in [("left", 1), ("right", -1)]:
        z0, z1 = sorted((m * .21, m * .29))
        f.slab(f"rest-post-{tag}", R, [(.42, .144), (.52, .144), (.2734, 1.304), (.1934, 1.304)], z0, z1, BB, SOFT, flat(z0, .52, 1.304))
        y0, y1 = sorted((m * .211, m * .289))
        f.slab(f"rest-brace-{tag}", R, [(.022, .144), (.122, .144), (.31, 1.014), (.23, 1.014)], y0, y1, BB, SOFT, flat(y0, .31, 1.014))
        j0, j1 = sorted((m * .31, m * .39))
        f.slab(f"frame-jamb-{tag}", F, [(0, -.117), (1.18, -.117), (1.18, 0), (0, 0)], j0, j1, TE, ALU, lean(j0, .634, FO, 1.18, -.117), world=False)
    f.slab("frame-head", F, [(1.08, -.117), (1.18, -.13), (1.18, 0), (1.08, 0)], -.31, .31, TE, ALU, lean(-.31, .634, FO, 1.18, -.13), world=False)
    f.slab("frame-sill", F, [(0, -.117), (.1, -.117), (.1, 0), (0, 0)], -.31, .31, TE, ALU, lean(-.31, .634, FO, .1, -.117), world=False)
    f.board("sash-panel", S, [(-.5, -.32), (.5, -.32), (.5, .32), (-.5, .32)], -.04, .04, CR, GLASS, lean(-.32, .59, SO, .5, -.04), role="detail", pen=.1)
    drawn = decisions(
        ("Pictogram: a teal frame around a cream panel, leaning on two dark A-trestles on a mustard pallet block.", "Piktogramm: ein petrolfarbener Rahmen um ein cremefarbenes Feld, an zwei dunkle A-Böcke gelehnt, auf einem senfgelben Palettenblock."),
        ("Envelope 0.8 x 1.2 x 1.325 m. Jambs widened inwards from 32 to 80 mm, head and sill to 100 mm, posts and braces to 80 x 80 mm with a 100 mm foot, all inside the widening the realistic 1:500 states.", "Hüllmass 0,8 x 1,2 x 1,325 m. Rahmenseiten nach innen von 32 auf 80 mm verbreitert, Kopf und Schwelle auf 100 mm, Pfosten und Streben auf 80 x 80 mm mit 100-mm-Fuss, alles innerhalb der Verbreiterung des realistischen 1:500."),
        ("Against 1:200: timber, covers and hood of the frame are one teal member each; sash, glass and control bar are one 80 mm cream panel on the sash bone; deck and skids are one block with cut lower corners; three inks and cream.", "Gegenüber 1:200: Holz, Abdeckungen und Haube des Rahmens sind je ein petrolfarbenes Glied; Flügel, Glas und Griffleiste sind ein 80 mm starkes cremefarbenes Feld am Flügelknochen; Deck und Kufen sind ein Block mit gebrochenen unteren Ecken; drei Farben und Creme."),
        ("Base battens, cleat, hinge caps (below 100 mm), flashing strip, the broken deck corner.", "Fusslatten, Anschlagleiste, Lagerkappen (unter 100 mm), Eindeckstreifen, die abgebrochene Deckecke."))
    modelled = decisions(
        ("The pictogram in the round: 10 unlit solids.", "Das Piktogramm als Körper: 10 unbeleuchtete Volumen."),
        ("Four 80 to 100 mm frame bars, one 80 mm panel that still pivots, four 80 mm trestle wedges, one pallet block.", "Vier Rahmenstäbe von 80 bis 100 mm, ein 80-mm-Feld, das weiterhin schwingt, vier 80 mm starke Bockkeile, ein Palettenblock."),
        ("Every part is one extruded plate.", "Jedes Teil ist eine extrudierte Platte."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
