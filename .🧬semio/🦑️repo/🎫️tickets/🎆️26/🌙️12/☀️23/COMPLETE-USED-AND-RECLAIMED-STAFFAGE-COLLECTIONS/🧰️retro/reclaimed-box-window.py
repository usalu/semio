"""🪟️ Retro: reclaimed Gründerzeit box window, two casement pairs behind each other in one deep box, leaning in its A-frame rack, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-box-window.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, X, Y, Z
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "reclaimed-box-window", "🧱️components/reclaimed-box-window"
PINE, GLASS, PUTTY, IRON, MORTAR, RACK, TIMBER = "painted-pine", "window-glass", "linseed-putty", "wrought-iron", "lime-mortar", "rack-steel", "bearer-softwood"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed box window: a teal box ring with a teal lining, the inner casement pair and its transom lights as mustard frames around cream glass on the room side, the outer pair as burnt-orange frames around teal glass on the street side, where the empty bay of the outer casement a opens on the cream back of the inner pane; cream cover strip, brown-black espagnolette with hanging lever, burnt-orange fishtail lugs with cream mortar, cream paint flakes; the rack as burnt-orange legs tapering to the ridge, mustard rails and ties on brown-black sled runners, the box on two mustard wedges.", "de": "Retro-Fassung, für jeden Maßstab von Hand auf dem Rig des gebrauchten Kastenfensters gezeichnet: ein petrolfarbener Kastenring mit petrolfarbenem Futter, das innere Flügelpaar und seine Oberlichter als senfgelbe Rahmen um cremefarbenes Glas auf der Raumseite, das äußere Paar als gebranntorange Rahmen um petrolfarbenes Glas auf der Straßenseite, wo sich das leere Feld des Außenflügels a auf die cremefarbene Rückseite der inneren Scheibe öffnet; cremefarbene Schlagleiste, braunschwarzes Baskül mit hängendem Hebel, gebranntorange Schwalbenschwanz-Bankeisen mit cremefarbenem Mörtel, cremefarbene Farbschuppen; der Bock als gebranntorange, zum First verjüngte Beine, senfgelbe Riegel auf braunschwarzen Schlittenkufen, der Kasten auf zwei senfgelben Keilen."}
def rank(x, y, z, e=0.0):
    """🎴️ Paint order of a part from its nearest point: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - z + e, 10 + x + e, 10 + y + e)


def cut(x0, x1, y0, y1, c=0.0, corners=""):
    """✂️ A rectangle (ahead, up) with the named corners cut by c: a low left, b low right, c top right, d top left."""
    out = []
    out += [(x0, y0 + c), (x0 + c, y0)] if "a" in corners else [(x0, y0)]
    out += [(x1 - c, y0), (x1, y0 + c)] if "b" in corners else [(x1, y0)]
    out += [(x1, y1 - c), (x1 - c, y1)] if "c" in corners else [(x1, y1)]
    out += [(x0 + c, y1), (x0, y1 - c)] if "d" in corners else [(x0, y1)]
    return out


def ring(x0, x1, y0, y1, w):
    """🧲️ The outline of two uprights joined by their bottom member, open at the top."""
    return [(x0, y0), (x1, y0), (x1, y1), (x1 - w, y1), (x1 - w, y0 + w), (x0 + w, y0 + w), (x0 + w, y1), (x0, y1)]


def plate(f, id, bone, outline, z0, z1, ink, material, e=0.0, role=None, **more):
    """🧱️ A plate standing in the plane of the window between two depths, painted in the order of its nearest point."""
    order = rank(max(p[0] for p in outline), max(p[1] for p in outline), min(z0, z1), e)
    f.slab(id, bone, outline, z0, z1, ink, material, order, role=role or ("detail" if ink == CR else "body"), **more)


def skid(f, id, x, half, stations):
    """🛷️ A sled runner under one trestle through stations (depth, underside, top)."""
    sections = [f.section("rack", (x, (low + top) / 2, z), half, (top - low) / 2, 8, X, Y) for z, low, top in stations]
    f._loft(id, "rack", sections, BB if f.scale < 500 else OR, RACK, rank(x + half, stations[1][2], stations[0][0]), "body", kit.VIEWS, True, {})


def leg(f, id, x, rear, levels):
    """📐️ A leg of the A: its outer face stays on the 5 degree line of the rack, it thins inwards; levels (height, depth, half width)."""
    sections, near = [], 9
    for y, deep, half in levels:
        face = .5312 - .0877 * (y - .06) if rear else .1115 + .0877 * (y - .06)
        centre = face - deep / 2 if rear else face + deep / 2
        near = min(near, centre - deep / 2)
        sections.append(f.section("rack", (x, y, centre), deep / 2, half, 10, Z, X))
    f._loft(id, "rack", sections, OR, RACK, rank(x + levels[0][2], levels[-1][0], near), "body", kit.VIEWS, True, {})


def wedge(f, tag, x, half, ink=MU):
    """🧀️ A softwood wedge whose top follows the leaning sill."""
    sections = [f.section(f"bearer-{tag}", (x, (.06 + top) / 2, z), half, (top - .06) / 2, 6, X, Y) for z, top in ((-.114, .12), (.115, .1))]
    f._loft(f"bearer-{tag}", f"bearer-{tag}", sections, ink, TIMBER, rank(x + half, .12, -.114), "body", kit.VIEWS, True, {})


def knuckle(f, id, bone, x, y0, y1, zc, r):
    """🔩️ A hinge knuckle turned with two beads."""
    f.stack(id, bone, [(y0, x, r * .7, r * .7, 2), (y0 + .01, x, r, r, 2), (y1 - .01, x, r, r, 2), (y1, x, r * .7, r * .7, 2)], BB, IRON, rank(x + r, y1, zc - r, .002), zc=zc)


def fishtail(side, x0, y, reach, half, tail, notch):
    """🐟️ The outline of a wall lug on the jamb a (-1) or b (1): half height at the jamb, half height of the split tail, depth of its notch."""
    return [(x0, y - half), (x0 + side * reach, y - tail), (x0 + side * (reach - notch), y), (x0 + side * reach, y + tail), (x0, y + half)]


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.18)
    for tag, x in (("a", .035), ("b", 1.065)):
        skid(f, f"runner-{tag}", x, .03, [(-.25, .034, .06), (-.19, 0, .06), (.56, 0, .06), (.62, .034, .06)])
        leg(f, f"leg-front-{tag}", x, False, [(.06, .05, .025), (1., .042, .022), (1.885, .034, .018)])
        leg(f, f"leg-rear-{tag}", x, True, [(.06, .05, .025), (1., .042, .022), (1.885, .034, .018)])
        plate(f, f"cross-bar-{tag}", "rack", cut(x - .02, x + .02, .8, .85, .006, "abcd"), .216, .427, MU, RACK)
        wedge(f, tag, x + (.015 if tag == "a" else -.015), .05)
    plate(f, "ridge-rail", "rack", cut(.053, 1.047, 1.835, 1.885, .008, "cd"), .296, .346, MU, RACK)
    plate(f, "base-tie-front", "rack", cut(.065, 1.035, 0, .05), -.175, -.125, MU, RACK)
    plate(f, "base-tie-rear", "rack", cut(.065, 1.035, 0, .05), .495, .545, MU, RACK)
    plate(f, "outer-jamb-a", "window", cut(0, .09, .1, 1.9, .008, "ad"), .07, .115, TE, PINE)
    plate(f, "outer-jamb-b", "window", cut(1.01, 1.1, .1, 1.9, .008, "bc"), .07, .115, TE, PINE)
    plate(f, "outer-sill", "window", cut(.09, 1.01, .1, .19), .07, .115, TE, PINE)
    plate(f, "outer-head", "window", cut(.09, 1.01, 1.81, 1.9), .07, .115, TE, PINE)
    plate(f, "outer-transom", "window", cut(.09, 1.01, 1.3, 1.39), .07, .115, TE, PINE)
    plate(f, "lining-jamb-a", "window", cut(0, .02, .1, 1.9), -.07, .07, TE, PINE)
    plate(f, "lining-jamb-b", "window", cut(1.08, 1.1, .1, 1.9), -.07, .07, TE, PINE)
    plate(f, "lining-sill", "window", cut(.02, 1.08, .1, .12), -.07, .07, TE, PINE)
    plate(f, "lining-head", "window", cut(.02, 1.08, 1.88, 1.9), -.07, .07, TE, PINE)
    plate(f, "inner-jamb-a", "window", cut(0, .045, .1, 1.9, .008, "ad"), -.115, -.07, TE, PINE)
    plate(f, "inner-jamb-b", "window", cut(1.055, 1.1, .1, 1.9, .008, "bc"), -.115, -.07, TE, PINE)
    plate(f, "inner-sill", "window", cut(.045, 1.055, .1, .145), -.115, -.07, TE, PINE)
    plate(f, "inner-head", "window", cut(.045, 1.055, 1.855, 1.9), -.115, -.07, TE, PINE)
    plate(f, "inner-transom", "window", cut(.045, 1.055, 1.323, 1.367), -.115, -.07, TE, PINE)
    plate(f, "outer-top-rail-bottom", "window", cut(.075, 1.025, 1.375, 1.43), .052, .09, OR, PINE)
    plate(f, "outer-top-rail-top", "window", cut(.075, 1.025, 1.77, 1.825), .052, .09, OR, PINE)
    for tag, x0, x1 in (("a", .075, .13), ("mid", .495, .605), ("b", .97, 1.025)):
        plate(f, f"outer-top-stile-{tag}", "window", cut(x0, x1, 1.43, 1.77), .052, .09, OR, PINE)
    plate(f, "inner-top-rail-bottom", "window", cut(.033, 1.067, 1.355, 1.411), -.133, -.095, MU, PINE)
    plate(f, "inner-top-rail-top", "window", cut(.033, 1.067, 1.812, 1.867, .006, "cd"), -.133, -.095, MU, PINE)
    for tag, x0, x1 in (("a", .033, .088), ("mid", .495, .605), ("b", 1.012, 1.067)):
        plate(f, f"inner-top-stile-{tag}", "window", cut(x0, x1, 1.411, 1.812), -.133, -.095, MU, PINE)
    for tag, x0 in (("a", 0), ("b", .475)):
        plate(f, f"outer-top-{tag}-pane", "window", cut(.122 + x0, .503 + x0, 1.422, 1.778), .066, .076, TE, GLASS)
        plate(f, f"outer-top-{tag}-pane-putty-bottom", "window", cut(.13 + x0, .495 + x0, 1.43, 1.442), .076, .088, MU, PUTTY, e=.001)
    plate(f, "inner-top-a-pane", "window", cut(.08, .503, 1.403, 1.82), -.119, -.109, CR, GLASS)
    plate(f, "inner-top-b-pane", "window", cut(.597, 1.02, 1.403, 1.82), -.119, -.109, CR, GLASS)
    plate(f, "lug-a-1", "window", [(0, .497), (-.025, .499), (-.025, .531), (0, .533)], .045, .057, OR, IRON, e=.001)
    plate(f, "lug-sawn-edge", "window", cut(-.035, -.025, .498, .532), .045, .057, CR, IRON, e=.002)
    plate(f, "lug-a-2", "window", fishtail(-1, 0, 1.515, .08, .012, .02, .016), .045, .057, OR, IRON, e=.001)
    plate(f, "lug-b-1", "window", fishtail(1, 1.1, .515, .08, .012, .02, .016), .045, .057, OR, IRON, e=.001)
    plate(f, "lug-b-2", "window", fishtail(1, 1.1, 1.515, .08, .012, .02, .016), .045, .057, OR, IRON, e=.001)
    plate(f, "mortar-crust-a-2", "window", [(-.076, 1.497), (-.05, 1.489), (-.031, 1.5), (-.034, 1.53), (-.055, 1.541), (-.074, 1.53)], .039, .063, CR, MORTAR, e=.003)
    plate(f, "mortar-crust-b-1", "window", [(1.124, .497), (1.15, .489), (1.175, .5), (1.172, .53), (1.148, .539), (1.126, .529)], .039, .063, CR, MORTAR, e=.003)
    plate(f, "mortar-crust-b-2", "window", [(1.139, 1.499), (1.158, 1.491), (1.176, 1.503), (1.174, 1.531), (1.156, 1.541), (1.14, 1.53)], .039, .063, CR, MORTAR, e=.003)
    for i, y in enumerate((.3, 1., 1.7), 1):
        for tag, z in (("inner", -.05), ("outer", .05)):
            f.flat("front", f"lining-nail-{i}-{tag}", "window", [(z - .007, y - .007), (z + .007, y - .007), (z + .007, y + .007), (z - .007, y + .007)], BB, 11.104)
    f.flat("front", "lining-smear-1", "window", [(-.034, .7), (.012, .672), (.036, .742), (.02, .85), (-.026, .822)], CR, 11.103)
    f.flat("front", "lining-smear-2", "window", [(.03, 1.19), (-.014, 1.214), (-.036, 1.3), (-.008, 1.372), (.028, 1.318)], CR, 11.103)
    f.flat("plan", "head-smear", "window", [(.34, -.022), (.41, -.03), (.44, .004), (.4, .026), (.35, .014)], CR, 11.903)
    plate(f, "frame-flake-1", "window", [(.003, .207), (.03, .214), (.012, .24)], -.117, -.072, CR, PINE, e=.003)
    plate(f, "frame-flake-2", "window", [(.646, 1.87), (.676, 1.875), (.66, 1.898)], -.117, -.072, CR, PINE, e=.003)
    for tag, x0, x1, hinge in (("a", .075, .55, .068), ("b", .55, 1.025, 1.032)):
        b = f"outer-{tag}"
        plate(f, f"{b}-stile-a", b, cut(x0, x0 + .055, .175, 1.315, .006, "ad" if tag == "a" else ""), .052, .09, OR, PINE)
        plate(f, f"{b}-stile-b", b, cut(x1 - .055, x1, .175, 1.315, .006, "bc" if tag == "b" else ""), .052, .09, OR, PINE)
        plate(f, f"{b}-rail-bottom", b, cut(x0 + .055, x1 - .055, .175, .23), .052, .09, OR, PINE)
        plate(f, f"{b}-rail-top", b, cut(x0 + .055, x1 - .055, 1.26, 1.315), .052, .09, OR, PINE)
        plate(f, f"{b}-glazing-bar", b, cut(x0 + .055, x1 - .055, .885, .915), .052, .09, OR, PINE)
        plate(f, f"{b}-pane-1", b, cut(x0 + .047, x1 - .047, .222, .891), .066, .076, TE, GLASS)
        plate(f, f"{b}-pane-1-putty-bottom", b, cut(x0 + .055, x1 - .055, .23, .242), .076, .088, MU, PUTTY, e=.001)
        knuckle(f, f"{b}-hinge-1", b, hinge, .325, .395, .063, .008)
        knuckle(f, f"{b}-hinge-2", b, hinge, 1.095, 1.165, .063, .008)
    plate(f, "outer-b-pane-2", "outer-b", cut(.597, .978, .909, 1.268), .066, .076, TE, GLASS)
    plate(f, "empty-bay-shard-1", "outer-a", [(.13, .915), (.25, .915), (.13, 1.02)], .066, .076, TE, GLASS, e=.001)
    plate(f, "empty-bay-shard-2", "outer-a", [(.495, 1.26), (.405, 1.26), (.495, 1.12)], .066, .076, TE, GLASS, e=.001)
    f.run("outer-a-drip", "outer-a", [(.095, .215, .02, .0175, 3), (.545, .215, .02, .0175, 3)], MU, PINE, rank(.545, .235, .09), zc=.1075)
    plate(f, "outer-cover-strip", "outer-b", cut(.527, .573, .175, 1.315), .04, .052, CR, PINE)
    f.path("outer-espagnolette-rod", "outer-b", [(.55, .161, .034, .006), (.55, 1.329, .034, .006)], BB, IRON, rank(.556, 1.329, .028), slender=True)
    plate(f, "outer-gear-case", "outer-b", cut(.535, .565, .68, .76, .008, "cd"), .024, .04, BB, IRON)
    plate(f, "outer-handle-lever", "handle-outer", [(.541, .73), (.559, .73), (.555, .6), (.545, .6)], .012, .024, BB, IRON)
    f.orb("outer-handle-knob", "handle-outer", (.55, .6, .018), (.012, .012, .012), OR, IRON, rank(.562, .612, .006))
    for tag, x0, x1, hinge in (("a", .033, .55, .026), ("b", .55, 1.067, 1.074)):
        b = f"inner-{tag}"
        plate(f, f"{b}-stile-a", b, cut(x0, x0 + .055, .133, 1.335, .006, "ad" if tag == "a" else ""), -.133, -.095, MU, PINE)
        plate(f, f"{b}-stile-b", b, cut(x1 - .055, x1, .133, 1.335, .006, "bc" if tag == "b" else ""), -.133, -.095, MU, PINE)
        plate(f, f"{b}-rail-bottom", b, cut(x0 + .055, x1 - .055, .133, .188), -.133, -.095, MU, PINE)
        plate(f, f"{b}-rail-top", b, cut(x0 + .055, x1 - .055, 1.28, 1.335), -.133, -.095, MU, PINE)
        plate(f, f"{b}-pane", b, cut(x0 + .047, x1 - .047, .18, 1.288), -.119, -.109, CR, GLASS)
        knuckle(f, f"{b}-hinge-1", b, hinge, .283, .353, -.126, .008)
        knuckle(f, f"{b}-hinge-2", b, hinge, 1.115, 1.185, -.126, .008)
    plate(f, "paint-flake-1", "inner-a", [(.28, .137), (.322, .146), (.296, .176)], -.135, -.093, CR, PINE, e=.003)
    plate(f, "paint-flake-2", "inner-a", [(.035, .553), (.072, .563), (.05, .6)], -.135, -.093, CR, PINE, e=.003)
    plate(f, "paint-flake-3", "inner-b", [(.72, .138), (.762, .148), (.737, .178)], -.135, -.093, CR, PINE, e=.003)
    f.path("pane-crack", "inner-b", [(.607, .9, -.12, .004), (.7, .8, -.12, .005), (.77, .62, -.12, .004), (.88, .5, -.12, .004), (1.01, .29, -.12, .004)], BB, GLASS, rank(1.01, .9, -.124), role="texture", slender=True)
    f.path("pane-crack-branch", "inner-b", [(.7, .8, -.12, .004), (.725, .66, -.12, .004), (.68, .53, -.12, .004)], BB, GLASS, rank(.725, .8, -.124), role="texture", slender=True)
    plate(f, "inner-cover-strip", "inner-b", cut(.527, .573, .133, 1.335), -.145, -.133, CR, PINE)
    f.path("inner-espagnolette-rod", "inner-b", [(.55, .119, -.151, .006), (.55, 1.349, -.151, .006)], BB, IRON, rank(.556, 1.349, -.157), slender=True)
    plate(f, "inner-gear-case", "inner-b", cut(.535, .565, .68, .76, .008, "cd"), -.161, -.145, BB, IRON)
    plate(f, "inner-handle-lever", "handle-inner", [(.541, .73), (.559, .73), (.555, .6), (.545, .6)], -.173, -.161, BB, IRON)
    f.orb("inner-handle-knob", "handle-inner", (.55, .6, -.167), (.012, .012, .012), OR, IRON, rank(.562, .612, -.179))
    drawn = decisions(
        ("Two windows behind each other in one teal box: mustard inner casements with cream glass in front, which cover the room side, burnt-orange outer casements with teal glass behind them on the street side, the lost pane of the outer casement a an open bay with two teal shards, a cream cover strip with a brown-black bolt and hanging lever down the middle, the box leaning on a burnt-orange A on brown-black sled runners.", "Zwei Fenster hintereinander in einem petrolfarbenen Kasten: senfgelbe Innenflügel mit cremefarbenem Glas vorn, die die Raumseite decken, gebranntorange Außenflügel mit petrolfarbenem Glas dahinter auf der Straßenseite, die verlorene Scheibe des Außenflügels a ein offenes Feld mit zwei petrolfarbenen Scherben, in der Mitte eine cremefarbene Schlagleiste mit braunschwarzem Baskül und hängendem Hebel, der Kasten an ein gebranntoranges A auf braunschwarzen Schlittenkufen gelehnt."),
        ("True sizes: box 1.10 x 1.80 m and 230 mm deep, casement members 55 mm, frames 45 and 90 mm. The legs of the rack thin inwards from 50 to 34 mm, the runners turn up 34 mm at both ends, panes are 10 mm thick, lugs 12 mm, hinge knuckles 16 mm.", "Wahre Maße: Kasten 1,10 x 1,80 m und 230 mm tief, Flügelhölzer 55 mm, Rahmen 45 und 90 mm. Die Bockbeine verjüngen sich nach innen von 50 auf 34 mm, die Kufen sind an beiden Enden 34 mm aufgebogen, Scheiben sind 10 mm dick, Bankeisen 12 mm, Bandrollen 16 mm."),
        ("The rails of each pair of transom lights run through over three stiles; the putty is one mustard bead at the foot of each outer pane; eleven paint flakes on the casements are counted down to three cream wedges of 40 mm that cut through the member, eight on the frame to two; the lugs are fishtails, the crack a branched brown-black bar of 8 mm; ten nail heads on the raw back of the lining are counted down to six brown-black squares of 14 mm on jamb b, the mortar smears to two cream patches there and one on the head, drawn in the front view and the plan only.", "Die Schenkel jedes Oberlichtpaars laufen über drei aufrechte Hölzer durch; der Kitt ist eine senfgelbe Wulst am Fuß jeder äußeren Scheibe; elf Farbschuppen an den Flügeln sind auf drei cremefarbene Keile von 40 mm heruntergezählt, die das Holz durchschneiden, acht am Rahmen auf zwei; die Bankeisen sind Schwalbenschwänze, der Sprung ein verzweigter braunschwarzer Stab von 8 mm; zehn Nagelköpfe auf der rohen Futterrückseite sind auf sechs braunschwarze Quadrate von 14 mm am Pfosten b heruntergezählt, die Mörtelschlieren auf zwei cremefarbene Flecken dort und einen auf dem Kopfstück, nur in Vorderansicht und Grundriss gezeichnet."),
        ("Side and top putty, the putty of the inner panes, keeps of the bolts, turn buttons of the transom lights, the nail heads and smears of jamb a, screws.", "Seitlicher und oberer Kitt, der Kitt der inneren Scheiben, Schließbleche der Stangen, Vorreiber der Oberlichter, Nagelköpfe und Schlieren des Pfostens a, Schrauben."))
    modelled = decisions(
        ("The drawing in the round, one solid per drawn part in flat inks: a hollow box of three rings, four hinged casement frames with their panes inside the depth of the wood, the open A of the rack.", "Die Zeichnung im Raum, ein Körper je gezeichnetem Teil in flachen Farben: ein hohler Kasten aus drei Ringen, vier angeschlagene Flügelrahmen mit ihren Scheiben in der Holztiefe, das offene A des Bocks."),
        ("As drawn; every pane lies at least 9 mm behind both faces of its frame.", "Wie gezeichnet; jede Scheibe liegt mindestens 9 mm hinter beiden Flächen ihres Rahmens."),
        ("Members are extruded plates with cut corners, legs and runners boxy lofts, knuckles turned stacks, the drip a rounded bar, the knobs ellipsoids; flakes, shards and crack are real solids, the cracked pane itself is whole.", "Hölzer sind extrudierte Platten mit gebrochenen Ecken, Beine und Kufen kantige Lofts, Bandrollen gedrehte Stapel, der Wetterschenkel ein gerundeter Stab, die Knäufe Ellipsoide; Schuppen, Scherben und Sprung sind echte Körper, die gesprungene Scheibe selbst ist ganz."),
        ("Everything the drawing of this scale omits, and the nail heads and mortar smears of the lining, which are marks of the drawing; the inner panes are opaque cream in the drawing and in the round, the outer pair shows from the street side.", "Alles, was die Zeichnung dieses Maßstabs weglässt, sowie Nagelköpfe und Mörtelschlieren des Futters, die Zeichen der Zeichnung sind; die inneren Scheiben sind in Zeichnung und Körper deckend cremefarben, das äußere Paar zeigt sich von der Straßenseite."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for tag, x in (("a", .035), ("b", 1.065)):
        skid(f, f"runner-{tag}", x, .03, [(-.25, .03, .06), (-.2, 0, .06), (.57, 0, .06), (.62, .03, .06)])
        leg(f, f"leg-front-{tag}", x, False, [(.06, .05, .025), (1.885, .036, .02)])
        leg(f, f"leg-rear-{tag}", x, True, [(.06, .05, .025), (1.885, .036, .02)])
        plate(f, f"cross-bar-{tag}", "rack", cut(x - .02, x + .02, .795, .855), .214, .43, MU, RACK)
        wedge(f, tag, x + (.015 if tag == "a" else -.015), .05)
    plate(f, "ridge-rail", "rack", cut(.055, 1.045, 1.825, 1.885), .291, .351, MU, RACK)
    plate(f, "base-tie-front", "rack", cut(.065, 1.035, 0, .05), -.18, -.12, MU, RACK)
    plate(f, "base-tie-rear", "rack", cut(.065, 1.035, 0, .05), .49, .55, MU, RACK)
    plate(f, "outer-jamb-a", "window", cut(0, .08, .1, 1.9, .012, "ad"), .07, .115, TE, PINE)
    plate(f, "outer-jamb-b", "window", cut(1.02, 1.1, .1, 1.9, .012, "bc"), .07, .115, TE, PINE)
    plate(f, "outer-sill", "window", cut(.08, 1.02, .1, .18), .07, .115, TE, PINE)
    plate(f, "outer-head", "window", cut(.08, 1.02, 1.82, 1.9), .07, .115, TE, PINE)
    plate(f, "outer-transom", "window", cut(.08, 1.02, 1.31, 1.38), .07, .115, TE, PINE)
    plate(f, "lining", "window", ring(0, 1.1, .1, 1.9, .03), -.07, .07, TE, PINE)
    plate(f, "lining-head", "window", cut(.03, 1.07, 1.87, 1.9), -.07, .07, TE, PINE)
    plate(f, "inner-jamb-a", "window", cut(0, .04, .1, 1.9, .012, "ad"), -.115, -.07, TE, PINE)
    plate(f, "inner-jamb-b", "window", cut(1.06, 1.1, .1, 1.9, .012, "bc"), -.115, -.07, TE, PINE)
    plate(f, "inner-sill", "window", cut(.04, 1.06, .1, .14), -.115, -.07, TE, PINE)
    plate(f, "inner-head", "window", cut(.04, 1.06, 1.86, 1.9), -.115, -.07, TE, PINE)
    plate(f, "inner-transom", "window", cut(.04, 1.06, 1.325, 1.365), -.115, -.07, TE, PINE)
    comb = lambda x0, x1, y0, y1, w, m: [(x0, y0), (x1, y0), (x1, y1), (x1 - w, y1), (x1 - w, y0 + w), (.55 + m, y0 + w), (.55 + m, y1), (.55 - m, y1), (.55 - m, y0 + w), (x0 + w, y0 + w), (x0 + w, y1), (x0, y1)]
    plate(f, "outer-top-frame", "window", comb(.08, 1.02, 1.38, 1.76, .06, .06), .052, .09, OR, PINE)
    plate(f, "outer-top-rail-top", "window", cut(.08, 1.02, 1.76, 1.82), .052, .09, OR, PINE)
    plate(f, "inner-top-frame", "window", comb(.04, 1.06, 1.365, 1.8, .06, .06), -.133, -.095, MU, PINE)
    plate(f, "inner-top-rail-top", "window", cut(.04, 1.06, 1.8, 1.86), -.133, -.095, MU, PINE)
    plate(f, "outer-top-a-pane", "window", cut(.13, .5, 1.43, 1.77), .064, .076, TE, GLASS)
    plate(f, "outer-top-b-pane", "window", cut(.6, .97, 1.43, 1.77), .064, .076, TE, GLASS)
    plate(f, "inner-top-a-pane", "window", cut(.09, .5, 1.415, 1.81), -.12, -.108, CR, GLASS)
    plate(f, "inner-top-b-pane", "window", cut(.6, 1.01, 1.415, 1.81), -.12, -.108, CR, GLASS)
    plate(f, "lug-a-1", "window", cut(-.03, 0, .497, .533), .04, .06, OR, IRON, e=.001)
    plate(f, "lug-a-2", "window", fishtail(-1, 0, 1.515, .08, .015, .024, .02), .04, .06, OR, IRON, e=.001)
    plate(f, "lug-b-1", "window", fishtail(1, 1.1, .515, .08, .015, .024, .02), .04, .06, OR, IRON, e=.001)
    plate(f, "lug-b-2", "window", fishtail(1, 1.1, 1.515, .08, .015, .024, .02), .04, .06, OR, IRON, e=.001)
    plate(f, "mortar-crust-a-2", "window", [(-.078, 1.49), (-.04, 1.487), (-.03, 1.515), (-.045, 1.543), (-.076, 1.54)], .032, .068, CR, MORTAR, e=.003)
    plate(f, "mortar-crust-b-2", "window", [(1.135, 1.49), (1.172, 1.487), (1.178, 1.515), (1.17, 1.543), (1.138, 1.54)], .032, .068, CR, MORTAR, e=.003)
    for tag, x0, x1 in (("a", .08, .55), ("b", .55, 1.02)):
        b = f"outer-{tag}"
        plate(f, f"{b}-stile-a", b, cut(x0, x0 + .06, .18, 1.31), .052, .09, OR, PINE)
        plate(f, f"{b}-stile-b", b, cut(x1 - .06, x1, .18, 1.31), .052, .09, OR, PINE)
        plate(f, f"{b}-rail-bottom", b, cut(x0 + .06, x1 - .06, .18, .24), .052, .09, OR, PINE)
        plate(f, f"{b}-rail-top", b, cut(x0 + .06, x1 - .06, 1.25, 1.31), .052, .09, OR, PINE)
        plate(f, f"{b}-glazing-bar", b, cut(x0 + .06, x1 - .06, .88, .92), .052, .09, OR, PINE)
    plate(f, "outer-a-pane", "outer-a", cut(.13, .5, .23, .89), .064, .076, TE, GLASS)
    plate(f, "outer-b-pane", "outer-b", cut(.6, .97, .23, 1.26), .064, .076, TE, GLASS)
    plate(f, "empty-bay-shard", "outer-a", [(.14, .92), (.3, .92), (.14, 1.07)], .064, .076, TE, GLASS, e=.001)
    f.run("outer-a-drip", "outer-a", [(.095, .215, .022, .0175, 3), (.545, .215, .022, .0175, 3)], MU, PINE, rank(.545, .237, .09), zc=.1075)
    plate(f, "outer-cover-strip", "outer-b", cut(.525, .575, .18, 1.31), .037, .052, CR, PINE)
    plate(f, "outer-handle-lever", "handle-outer", [(.538, .73), (.562, .73), (.558, .64), (.566, .6), (.534, .6), (.542, .64)], .009, .029, BB, IRON)
    for tag, x0, x1 in (("a", .04, .55), ("b", .55, 1.06)):
        b = f"inner-{tag}"
        plate(f, f"{b}-stile-a", b, cut(x0, x0 + .06, .14, 1.325), -.133, -.095, MU, PINE)
        plate(f, f"{b}-stile-b", b, cut(x1 - .06, x1, .14, 1.325), -.133, -.095, MU, PINE)
        plate(f, f"{b}-rail-bottom", b, cut(x0 + .06, x1 - .06, .14, .2), -.133, -.095, MU, PINE)
        plate(f, f"{b}-rail-top", b, cut(x0 + .06, x1 - .06, 1.265, 1.325), -.133, -.095, MU, PINE)
        plate(f, f"{b}-pane", b, cut(x0 + .05, x1 - .05, .19, 1.275), -.12, -.108, CR, GLASS)
    plate(f, "paint-flake-1", "inner-a", [(.27, .138), (.34, .148), (.3, .202)], -.136, -.092, CR, PINE, e=.003)
    plate(f, "paint-flake-2", "inner-b", [(1.004, .39), (1.058, .405), (1.03, .46)], -.136, -.092, CR, PINE, e=.003)
    f.path("pane-crack", "inner-b", [(.612, .9, -.121, .006), (.71, .79, -.121, .006), (.86, .52, -.121, .006), (1., .3, -.121, .006)], BB, GLASS, rank(1., .9, -.127), role="texture", slender=True)
    plate(f, "inner-cover-strip", "inner-b", cut(.525, .575, .14, 1.325), -.148, -.133, CR, PINE)
    f.path("inner-espagnolette-rod", "inner-b", [(.55, .12, -.158, .01), (.55, 1.345, -.158, .01)], BB, IRON, rank(.56, 1.345, -.168), slender=True)
    plate(f, "inner-gear-case", "inner-b", cut(.53, .57, .675, .765, .012, "cd"), -.17, -.148, BB, IRON)
    plate(f, "inner-handle-lever", "handle-inner", [(.538, .73), (.562, .73), (.558, .64), (.566, .6), (.534, .6), (.542, .64)], -.19, -.17, BB, IRON)
    drawn = decisions(
        ("The same picture at 11 x 18 mm: teal box, mustard inner frames on cream glass in front, burnt-orange outer frames and teal glass behind them on the street side, the empty bay open with one shard, cream cover strip with bolt and lever, the burnt-orange A on its runners.", "Dasselbe Bild mit 11 x 18 mm: petrolfarbener Kasten, senfgelbe Innenrahmen auf cremefarbenem Glas vorn, gebranntorange Außenrahmen und petrolfarbenes Glas dahinter auf der Straßenseite, das leere Feld offen mit einer Scherbe, cremefarbene Schlagleiste mit Stange und Hebel, das gebranntorange A auf seinen Kufen."),
        ("Casement members are drawn 60 mm instead of 55, the glazing bar 40 instead of 30, the bolt rod 20 instead of 12, gear case 40 x 90, the lever 24 mm with a foot of 32, lugs 30 to 48 mm high and 20 thick, the lining 30 instead of 20, ridge rail and ties 60 mm; the outer frame is 80 and the inner 40 mm so that both casement layers keep their place.", "Flügelhölzer sind 60 statt 55 mm gezeichnet, die Sprosse 40 statt 30, die Baskülstange 20 statt 12, Getriebekasten 40 x 90, der Hebel 24 mm mit einem Fuß von 32, Bankeisen 30 bis 48 mm hoch und 20 dick, das Futter 30 statt 20, Firstriegel und Fußriegel 60 mm; der Außenrahmen ist 80 und der Innenrahmen 40 mm, damit beide Flügelebenen ihren Platz behalten."),
        ("Against 1:50: each pair of transom lights is one comb with a top rail, the lining one U with its head, the two panes of the outer casement b one sheet behind the bar, the knob the foot of the lever; three flakes become two of 60 mm, two shards one of 160 mm, three mortar crusts two, the crack one line of 12 mm without its branch.", "Gegenüber 1:50: jedes Oberlichtpaar ist ein Kamm mit Oberschenkel, das Futter ein U mit Kopfstück, die zwei Scheiben des Außenflügels b eine Tafel hinter der Sprosse, der Knauf der Fuß des Hebels; aus drei Schuppen werden zwei von 60 mm, aus zwei Scherben eine von 160 mm, aus drei Mörtelkrusten zwei, der Sprung eine Linie von 12 mm ohne Ast."),
        ("Hinge knuckles, putty, the flakes of the frame, rod and gear case of the outer pair, the sawn face of the short lug and what 1:50 already omits.", "Bandrollen, Kitt, die Schuppen des Rahmens, Stange und Getriebekasten des äußeren Paars, die Sägefläche des kurzen Bankeisens und was schon 1:50 weglässt."))
    modelled = decisions(
        ("One solid per drawn part: the hollow box of an outer ring, a lining U and an inner ring, two comb frames above the transoms, four hinged casement frames.", "Ein Körper je gezeichnetem Teil: der hohle Kasten aus Außenring, Futter-U und Innenring, zwei Kammrahmen über den Kämpfern, vier angeschlagene Flügelrahmen."),
        ("The widened sizes of the drawing; panes are 12 mm thick and lie 12 mm behind the faces of their frames.", "Die verbreiterten Maße der Zeichnung; Scheiben sind 12 mm dick und liegen 12 mm hinter den Flächen ihrer Rahmen."),
        ("Extruded plates, boxy lofts for legs and runners, the drip a rounded bar, the bolt rod and the crack slender bars.", "Extrudierte Platten, kantige Lofts für Beine und Kufen, der Wetterschenkel ein gerundeter Stab, Baskülstange und Sprung schlanke Stäbe."),
        ("Everything the drawing of this scale omits; the inner panes are opaque.", "Alles, was die Zeichnung dieses Maßstabs weglässt; die inneren Scheiben sind deckend."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for tag, x in (("a", .035), ("b", 1.065)):
        skid(f, f"runner-{tag}", x, .03, [(-.25, .03, .06), (-.18, 0, .06), (.55, 0, .06), (.62, .03, .06)])
        leg(f, f"leg-front-{tag}", x, False, [(.06, .054, .027), (1.885, .04, .022)])
        leg(f, f"leg-rear-{tag}", x, True, [(.06, .054, .027), (1.885, .04, .022)])
        plate(f, f"cross-bar-{tag}", "rack", cut(x - .022, x + .022, .79, .86), .21, .434, MU, RACK)
        wedge(f, tag, x + (.015 if tag == "a" else -.015), .05)
    plate(f, "ridge-rail", "rack", cut(.057, 1.043, 1.815, 1.885), .286, .356, MU, RACK)
    plate(f, "base-tie-front", "rack", cut(.065, 1.035, 0, .06), -.185, -.115, MU, RACK)
    plate(f, "base-tie-rear", "rack", cut(.065, 1.035, 0, .06), .485, .555, MU, RACK)
    plate(f, "box", "window", ring(0, 1.1, .1, 1.9, .06), -.115, .115, TE, PINE)
    plate(f, "box-head", "window", cut(.06, 1.04, 1.84, 1.9), -.115, .115, TE, PINE)
    plate(f, "outer-transom", "window", cut(.06, 1.04, 1.315, 1.385), .07, .115, TE, PINE)
    plate(f, "inner-transom", "window", cut(.06, 1.04, 1.32, 1.37), -.115, -.07, TE, PINE)
    plate(f, "outer-top-pane", "window", cut(.06, 1.04, 1.385, 1.84), .062, .078, TE, GLASS)
    plate(f, "outer-top-frame", "window", cut(.51, .59, 1.385, 1.84), .052, .09, OR, PINE)
    plate(f, "inner-top-pane", "window", cut(.06, 1.04, 1.37, 1.84), -.122, -.106, CR, GLASS, role="body")
    plate(f, "inner-top-frame", "window", cut(.51, .59, 1.37, 1.84), -.133, -.095, MU, PINE)
    plate(f, "lug-a-1", "window", cut(-.03, 0, .49, .54), .025, .055, OR, IRON, e=.001)
    plate(f, "lug-a-2", "window", [(0, 1.485), (-.08, 1.495), (-.08, 1.535), (0, 1.545)], .025, .055, OR, IRON, e=.001)
    plate(f, "lug-b-1", "window", [(1.1, .485), (1.18, .495), (1.18, .535), (1.1, .545)], .025, .055, OR, IRON, e=.001)
    plate(f, "lug-b-2", "window", [(1.1, 1.485), (1.18, 1.495), (1.18, 1.535), (1.1, 1.545)], .025, .055, OR, IRON, e=.001)
    plate(f, "mortar-crust-b-2", "window", [(1.125, 1.48), (1.18, 1.484), (1.18, 1.548), (1.128, 1.55)], .015, .065, CR, MORTAR, e=.003)
    plate(f, "outer-a-frame", "outer-a", ring(.075, .55, .175, 1.315, .07), .052, .09, OR, PINE)
    plate(f, "outer-a-rail-top", "outer-a", cut(.145, .48, 1.245, 1.315), .052, .09, OR, PINE)
    plate(f, "outer-a-glazing-bar", "outer-a", cut(.145, .48, .87, .93), .052, .09, OR, PINE)
    plate(f, "outer-a-pane", "outer-a", cut(.135, .49, .235, .88), .062, .078, TE, GLASS)
    f.run("outer-a-drip", "outer-a", [(.095, .215, .025, .0175, 4), (.545, .215, .025, .0175, 4)], MU, PINE, rank(.545, .24, .09), zc=.1075)
    plate(f, "outer-b-frame", "outer-b", ring(.55, 1.025, .175, 1.315, .07), .052, .09, OR, PINE)
    plate(f, "outer-b-rail-top", "outer-b", cut(.62, .955, 1.245, 1.315), .052, .09, OR, PINE)
    plate(f, "outer-b-glazing-bar", "outer-b", cut(.62, .955, .87, .93), .052, .09, OR, PINE)
    plate(f, "outer-b-pane", "outer-b", cut(.61, .965, .235, 1.255), .062, .078, TE, GLASS)
    plate(f, "inner-a-frame", "inner-a", ring(.06, .55, .16, 1.32, .07), -.133, -.095, MU, PINE)
    plate(f, "inner-a-rail-top", "inner-a", cut(.13, .48, 1.25, 1.32), -.133, -.095, MU, PINE)
    plate(f, "inner-a-pane", "inner-a", cut(.12, .49, .22, 1.26), -.122, -.106, CR, GLASS)
    plate(f, "paint-flake", "inner-a", [(.24, .157), (.34, .17), (.28, .236)], -.137, -.091, CR, PINE, e=.003)
    plate(f, "inner-b-frame", "inner-b", ring(.55, 1.04, .16, 1.32, .07), -.133, -.095, MU, PINE)
    plate(f, "inner-b-rail-top", "inner-b", cut(.62, .97, 1.25, 1.32), -.133, -.095, MU, PINE)
    plate(f, "inner-b-pane", "inner-b", cut(.61, .98, .22, 1.26), -.122, -.106, CR, GLASS)
    plate(f, "inner-espagnolette-rod", "inner-b", cut(.525, .575, .16, 1.32), -.163, -.133, BB, IRON)
    drawn = decisions(
        ("5.5 x 9 mm on paper: a teal ring with its transom, two mustard casement frames on cream glass with a brown-black bolt between them, teal glass and burnt-orange bars of the outer pair behind on the street side, one open bay where the pane is lost, the burnt-orange A with a mustard bar.", "5,5 x 9 mm auf dem Papier: ein petrolfarbener Ring mit Kämpfer, zwei senfgelbe Flügelrahmen auf cremefarbenem Glas mit einem braunschwarzen Baskül dazwischen, dahinter auf der Straßenseite petrolfarbenes Glas und gebranntorange Sprossen des äußeren Paars, ein offenes Feld, wo die Scheibe fehlt, das gebranntorange A mit senfgelbem Riegel."),
        ("The box ring is 60 mm wide through its whole depth, casement members 70 mm (real 55), glazing bars 60 (real 30), the bolt 50 x 30 (real 12), lugs 60 mm high and 30 thick (real 30 x 8), panes 16 mm; the legs are 54 to 44 mm wide, cross bars, ridge rail and ties 60 to 70 mm. The inner casements start 27 mm inside their true edge to clear the ring.", "Der Kastenring ist über seine ganze Tiefe 60 mm breit, Flügelhölzer 70 mm (wahr 55), Sprossen 60 (wahr 30), das Baskül 50 x 30 (wahr 12), Bankeisen 60 mm hoch und 30 dick (wahr 30 x 8), Scheiben 16 mm; die Beine sind 54 bis 44 mm breit, Querstäbe, Firstriegel und Fußriegel 60 bis 70 mm. Die Innenflügel beginnen 27 mm innerhalb ihrer wahren Kante, um den Ring freizulassen."),
        ("Against 1:100: outer frame, lining and inner frame are one ring of a U and a head, each casement frame a U with a top rail, each pair of transom lights one sheet with a centre stile, cover strip and rod one bolt; two flakes become one of 100 mm, two mortar crusts one of 60 mm, the short lug stays 30 mm against 80.", "Gegenüber 1:100: Außenrahmen, Futter und Innenrahmen sind ein Ring aus einem U und einem Kopfstück, jeder Flügelrahmen ein U mit Oberschenkel, jedes Oberlichtpaar eine Tafel mit Mittelholz, Schlagleiste und Stange ein Baskül; aus zwei Schuppen wird eine von 100 mm, aus zwei Mörtelkrusten eine von 60 mm, das kurze Bankeisen bleibt 30 mm gegen 80."),
        ("The mustard lining, the frames of the transom lights, the crack, the shard, gear case and levers, the outer cover strip and what 1:100 already omits.", "Das senfgelbe Futter, die Rahmen der Oberlichter, der Sprung, die Scherbe, Getriebekasten und Hebel, die äußere Schlagleiste und was schon 1:100 weglässt."))
    modelled = decisions(
        ("A hollow ring 230 mm deep with two transoms, two layers of glass and four hinged frames inside it, in front of the open A of four legs.", "Ein hohler, 230 mm tiefer Ring mit zwei Kämpfern, darin zwei Glasebenen und vier angeschlagene Rahmen, vor dem offenen A aus vier Beinen."),
        ("The widened sizes of the drawing.", "Die verbreiterten Maße der Zeichnung."),
        ("Ring and frames are extruded U plates closed by a head or rail, so the openings stay open; legs and runners are boxy lofts.", "Ring und Rahmen sind extrudierte U-Platten, von Kopfstück oder Schenkel geschlossen, sodass die Öffnungen offen bleiben; Beine und Kufen sind kantige Lofts."),
        ("Everything the drawing of this scale omits; the inner panes are opaque.", "Alles, was die Zeichnung dieses Maßstabs weglässt; die inneren Scheiben sind deckend."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for tag, x in (("a", .035), ("b", 1.065)):
        skid(f, f"runner-{tag}", x, .0375, [(-.25, .04, .08), (-.17, 0, .08), (.54, 0, .08), (.62, .04, .08)])
        leg(f, f"leg-front-{tag}", x, False, [(.08, .09, .0375), (1.885, .075, .0375)])
        leg(f, f"leg-rear-{tag}", x, True, [(.08, .09, .0375), (1.885, .075, .0375)])
    plate(f, "ridge-rail", "rack", cut(.0725, 1.0275, 1.825, 1.885), .279, .364, MU, RACK)
    plate(f, "box", "window", ring(0, 1.1, .1, 1.9, .09), -.115, .115, TE, PINE)
    plate(f, "box-head", "window", cut(.09, 1.01, 1.81, 1.9), -.115, .115, TE, PINE)
    plate(f, "box-transom", "window", cut(.09, 1.01, 1.3, 1.39), -.115, .115, TE, PINE)
    plate(f, "outer-top-pane", "window", cut(.09, 1.01, 1.39, 1.81), .05, .066, TE, GLASS)
    plate(f, "inner-top-pane", "window", cut(.09, 1.01, 1.39, 1.81), -.072, -.056, CR, GLASS, role="body")
    plate(f, "lug-a-1", "window", [(0, .475), (-.09, .49), (-.09, .545), (0, .56)], -.02, .055, OR, IRON, e=.001)
    plate(f, "lug-a-2", "window", [(0, 1.475), (-.09, 1.49), (-.09, 1.545), (0, 1.56)], -.02, .055, OR, IRON, e=.001)
    plate(f, "lug-b-1", "window", [(1.1, .475), (1.19, .49), (1.19, .545), (1.1, .56)], -.02, .055, OR, IRON, e=.001)
    plate(f, "lug-b-2", "window", [(1.1, 1.475), (1.19, 1.49), (1.19, 1.545), (1.1, 1.56)], -.02, .055, OR, IRON, e=.001)
    plate(f, "outer-a-pane", "outer-a", cut(.1, .54, .2, .9), .05, .066, TE, GLASS)
    plate(f, "outer-b-pane", "outer-b", cut(.56, 1., .2, 1.29), .05, .066, TE, GLASS)
    plate(f, "inner-a-frame", "inner-a", ring(.09, .55, .19, 1.3, .08), -.13, -.055, MU, PINE)
    plate(f, "inner-a-rail-top", "inner-a", cut(.17, .47, 1.22, 1.3), -.13, -.055, MU, PINE)
    plate(f, "inner-a-pane", "inner-a", cut(.16, .48, .26, 1.23), -.1, -.084, CR, GLASS)
    plate(f, "inner-b-frame", "inner-b", ring(.55, 1.01, .19, 1.3, .08), -.13, -.055, MU, PINE)
    plate(f, "inner-b-rail-top", "inner-b", cut(.63, .93, 1.22, 1.3), -.13, -.055, MU, PINE)
    plate(f, "inner-b-pane", "inner-b", cut(.64, .94, .26, 1.23), -.1, -.084, CR, GLASS)
    drawn = decisions(
        ("A pictogram of 2.2 x 3.6 mm: a teal ring with a transom, two mustard casement frames on cream glass, teal glass behind them on the street side with one open bay, four burnt-orange lugs and the burnt-orange A of the rack.", "Ein Piktogramm von 2,2 x 3,6 mm: ein petrolfarbener Ring mit Kämpfer, zwei senfgelbe Flügelrahmen auf cremefarbenem Glas, dahinter auf der Straßenseite petrolfarbenes Glas mit einem offenen Feld, vier gebranntorange Bankeisen und das gebranntorange A des Bocks."),
        ("The box ring and its transom are 90 mm, the inner casement frames 80 mm wide and 75 mm deep, standing 15 mm proud of the box; lugs are 90 mm long and 85 to 55 mm high, legs 75 mm wide and 90 to 75 deep, runners 75 x 80, the ridge rail 60 x 85 mm; the widening is the one of the realistic drawing of this scale.", "Der Kastenring und sein Kämpfer sind 90 mm, die inneren Flügelrahmen 80 mm breit und 75 mm tief, 15 mm vor dem Kasten stehend; Bankeisen sind 90 mm lang und 85 bis 55 mm hoch, Beine 75 mm breit und 90 bis 75 tief, Kufen 75 x 80, der Firstriegel 60 x 85 mm; die Verbreiterung ist die der realistischen Zeichnung dieses Maßstabs."),
        ("Against 1:200: the two transoms are one, the transom lights one cream sheet in front of one teal sheet, each outer casement only its teal sheet, the one of casement a ending below the lost pane; the short lug is as long as the others; the runners take the ink of the legs.", "Gegenüber 1:200: die zwei Kämpfer sind einer, die Oberlichter eine cremefarbene Tafel vor einer petrolfarbenen, jeder Außenflügel nur seine petrolfarbene Tafel, die des Flügels a endet unter der verlorenen Scheibe; das kurze Bankeisen ist so lang wie die anderen; die Kufen erhalten die Farbe der Beine."),
        ("Wedges, cross bars and ties of the rack, the frames and bars of the outer pair, the drip, the bolt, flake and mortar and what 1:200 already omits.", "Keile, Querstäbe und Fußriegel des Bocks, Rahmen und Sprossen des äußeren Paars, der Wetterschenkel, das Baskül, Schuppe und Mörtel und was schon 1:200 weglässt."))
    modelled = decisions(
        ("The pictogram in the round: a ring with a transom, two sheets of glass above it, two framed leaves and two sheets on their own hinges, four lugs, two A trestles joined at the ridge.", "Das Piktogramm im Raum: ein Ring mit Kämpfer, darüber zwei Glastafeln, zwei gerahmte Flügel und zwei Tafeln an eigenen Bändern, vier Bankeisen, zwei A-Böcke, am First verbunden."),
        ("The widened sizes of the drawing; the box stands 20 mm above the runners where the wedges were.", "Die verbreiterten Maße der Zeichnung; der Kasten steht 20 mm über den Kufen, wo die Keile waren."),
        ("Extruded U plates with head and rails, wedge-shaped lugs, boxy lofts for legs and runners.", "Extrudierte U-Platten mit Kopfstück und Schenkeln, keilförmige Bankeisen, kantige Lofts für Beine und Kufen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Maßstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
