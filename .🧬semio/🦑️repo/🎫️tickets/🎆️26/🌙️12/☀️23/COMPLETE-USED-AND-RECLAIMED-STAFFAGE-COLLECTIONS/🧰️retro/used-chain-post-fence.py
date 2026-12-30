"""⛓️ Retro: used cast-iron chain post fence with three sagging chains, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-chain-post-fence.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"

SLUG, FOLDER = "used-chain-post-fence", "🧱️components/used-chain-post-fence"
IRON, OLD, GALV, CONCRETE = "cast-iron", "chain-old", "chain-galv", "concrete"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
POSTS = [-2.55, -.85, .85, 2.55]
G = .5
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used chain post fence: four lathe-turned posts in teal on brown-black plinths with mustard beads and ball finials (the first ball broken off above a cream break), rusty orange eye rings, two old chains of orange and brown-black links and the replacement chain in mustard and teal.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Kettenabsperrung gezeichnet: vier gedrechselte Pfosten in Petrol auf braunschwarzen Sockeln mit senfgelben Wulsten und Kugelknäufen (die erste Kugel über einem cremefarbenen Bruch abgebrochen), rostorange Ösenringe, zwei alte Ketten aus orangen und braunschwarzen Gliedern und die Ersatzkette in Senfgelb und Petrol."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def at(f, n, h, v, z=0.0):
    """📍️ The world rest point of post n at height h above its ground mark, v towards -x of its (leaning) axis."""
    rows, o = f.basis(f"post-{n}")
    return (o[0] + rows[0][0] * (h + G) + rows[1][0] * v, o[1] + rows[0][1] * (h + G) + rows[1][1] * v, z)


def lathe(f, id, n, profile, ink, top, material=IRON, role="body"):
    """🏺️ One turning of post n: half profile (height above ground, radius)."""
    r = max(p[1] for p in profile)
    f.turned(id, f"post-{n}", [(h + G, q) for h, q in profile], ink, material, order(-r, POSTS[n - 1] + r, top), role=role)


def bead(f, id, n, h, v, z, radii, ink, material, role="body"):
    """🫧️ A chip, flake or cushion on post n."""
    c = at(f, n, h, v, z)
    f.orb(id, f"post-{n}", c, radii, ink, material, order(z - radii[2], c[0] + radii[0], c[1] + radii[1]), role=role)


def piece(f, id, bone, sections, ink, material, near, reach, rise):
    """🔗️ One chain part in the frame of its bone: (along, normal, half height, half width, squareness)."""
    o = f.rest[bone]["o"]
    f.limb(id, bone, sections, ink, material, order(near, o[0] + reach, o[1] + rise), slender=True)


def s50():
    f = Fig(SLUG, FOLDER, 50)

    def ring(id, n, v):
        bone, z = f"post-{n}", order(-.007, POSTS[n - 1] + .09, .728)
        outer, inner = arc(1.2, v, .028, .028, n=20), arc(1.2, v, .014, .014, n=14)
        d = lambda points: "M" + " L".join(f"{kit.r4(a)} {kit.r4(b)}" for a, b in points) + " Z"
        hint = {"kind": "extruded", "sweep": "w", "z0": -.007, "z1": .007}
        f.shape(("elevation",), {**f.base(id, bone, OR, z), "kind": "path", "d": d(outer) + " " + d(list(reversed(inner))), "solid": hint})
        f.shape(("front", "plan"), {**f.base(id, bone, OR, z), "kind": "poly", "points": kit.pts(outer, kit.r4), "closed": True, "solid": hint})
        f.solid(id, "revolve", bone, OR, OLD, "body", {"profile": kit.pts([(-.007, .014), (-.007, .028), (.007, .028), (.007, .014), (-.007, .014)]), "axis": [0, 0, 1], "origin": [1.2, v, 0]})

    for n, x in enumerate(POSTS, 1):
        bone = f"post-{n}"
        f.slab(f"footing-{n}", bone, [(.02, -.15), (0, -.13), (0, .13), (.02, .15), (.5, .15), (.5, -.15)], -.15, .15, CR, CONCRETE, order(-.15, x + .15, 0), role="detail", world=False)
        lathe(f, f"root-{n}", n, [(-.35, 0), (-.35, .05), (-.33, .05), (-.33, .035), (0, .035), (0, 0)], BB, 0)
        lathe(f, f"plinth-{n}", n, [(0, 0), (0, .075), (.028, .075), (.034, .066), (.104, .066), (.104, 0)], BB, .104)
        lathe(f, f"bead-{n}", n, [(.104, 0), (.104, .068), (.109, .074), (.119, .074), (.124, .068), (.124, 0)], MU, .124)
        lathe(f, f"cove-{n}", n, [(.124, 0), (.124, .062), (.134, .053), (.16, .045), (.16, 0)], BB, .16)
        lathe(f, f"shaft-{n}", n, [(.16, 0), (.16, .043), (.62, .029), (.62, 0)], TE, .62)
        lathe(f, f"astragal-{n}", n, [(.62, 0), (.62, .038), (.626, .046), (.636, .046), (.642, .038), (.642, 0)], MU, .642)
        lathe(f, f"eye-band-{n}", n, [(.642, 0), (.642, .036), (.756, .041), (.766, .033), (.766, 0)], TE, .766)
        ring(f"eye-{n}-a", n, .063)
        ring(f"eye-{n}-b", n, -.063)
    lathe(f, "neck-1", 1, [(.766, 0), (.766, .033), (.776, .028), (.798, .027), (.798, 0)], BB, .798)
    f.slab("break-1", "post-1", [(1.298, -.027), (1.306, -.027), (1.3, -.013), (1.309, -.003), (1.301, .01), (1.307, .027), (1.298, .027)], -.02, .02, CR, IRON, order(-.02, POSTS[0] + .027, .809), role="detail", world=False)
    for n in (2, 3, 4):
        lathe(f, f"neck-{n}", n, [(.766, 0), (.766, .033), (.776, .028), (.8, .027), (.8, 0)], BB, .8)
        lathe(f, f"ball-{n}", n, [(.8, 0), (.803, .027), (.812, .038), (.826, .046), (.845, .05), (.864, .046), (.878, .037), (.888, .024), (.894, .012), (.9, .008), (.9, 0)], MU, .9)
    bead(f, "flaking-1", 1, .062, .022, -.063, (.016, .011, .005), OR, IRON)
    bead(f, "flaking-2", 2, .075, -.03, -.06, (.012, .016, .005), OR, IRON)
    bead(f, "flaking-3", 3, .05, .005, -.066, (.02, .009, .005), OR, IRON)
    bead(f, "flaking-4", 4, .07, -.012, -.065, (.014, .013, .005), OR, IRON)
    bead(f, "mower-scuff-2", 2, .014, -.015, -.0745, (.03, .006, .005), CR, IRON, role="detail")
    bead(f, "mower-scuff-3", 3, .012, .02, -.0725, (.024, .007, .005), CR, IRON, role="detail")
    bead(f, "lichen-2", 2, .876, -.012, -.035, (.014, .009, .006), TE, IRON)
    bead(f, "lichen-3", 3, .881, .016, -.03, (.011, .012, .006), TE, IRON)
    bead(f, "lichen-4", 4, .87, .004, -.04, (.016, .008, .006), TE, IRON)
    bead(f, "moss-1", 1, 0, .105, -.1, (.04, .008, .045), TE, CONCRETE)
    bead(f, "moss-2", 2, 0, -.1, .09, (.045, .007, .05), TE, CONCRETE)
    bead(f, "moss-3", 3, 0, .11, -.11, (.035, .007, .03), TE, CONCRETE)
    bead(f, "moss-4", 4, 0, .02, -.12, (.06, .008, .025), TE, CONCRETE)
    for id, n, v, w, a, b in [("rust-run-1", 1, .026, -.019, 1.03, 1.12), ("rust-run-2a", 2, .027, -.018, 1.0, 1.118), ("rust-run-2b", 2, -.025, -.021, 1.05, 1.12), ("rust-run-3", 3, -.026, -.019, 1.01, 1.118), ("rust-run-4", 4, .025, -.02, 1.04, 1.12)]:
        f.limb(id, f"post-{n}", [(a, v + .001, .003, .003, 2, w + .001), ((a + b) / 2, v, .005, .004, 2, w), (b, v - .001, .006, .004, 2, w - .001)], OR, IRON, order(w - .004, POSTS[n - 1] + .03, b - G), slender=True)
    for k, face, edge, material in [(1, OR, BB, OLD), (2, MU, TE, GALV), (3, OR, BB, OLD)]:
        for j in range(1, 14):
            bone = f"chain-{k}-{j:02d}"
            start, joint, end = (-.006, .059, .124) if j == 1 else (-.01, .065, .059 if j == 13 else .13)
            close = end + .006 if j == 13 else joint + .01
            piece(f, f"link-{k}-{2 * j - 1:02d}", bone, [(start, 0, .004, .012, 2), (start + .012, 0, .006, .019, 3), (close - .012, 0, .006, .019, 3), (close, 0, .004, .012, 2)], edge, material, -.019, close, .006)
            if j < 13:
                piece(f, f"link-{k}-{2 * j:02d}", bone, [(joint - .01, 0, .008, .004, 2), (joint + .008, 0, .018, .006, 2), ((joint + end) / 2, 0, .022, .006, 2), (end - .008, 0, .018, .006, 2), (end + .01, 0, .008, .004, 2)], face, material, -.006, end + .01, .022)
    drawn = decisions(
        ("Four posts as lathe work: brown-black stepped plinth, mustard bead, teal shaft tapering to the mustard astragal, teal eye band, dark neck and mustard ball; three swags of 25 links each, face-on links as ovals and edge-on links as bars in two inks, the replacement chain in mustard and teal between two rusty ones.", "Vier Pfosten als Drechselarbeit: braunschwarzer gestufter Sockel, senfgelber Wulst, petrolfarbener, zum senfgelben Halsring verjüngter Schaft, petrolfarbenes Ösenband, dunkler Hals und senfgelbe Kugel; drei Girlanden aus je 25 Gliedern, die von vorn gesehenen Glieder als Ovale, die von der Kante gesehenen als Stäbe in zwei Farben, die Ersatzkette in Senfgelb und Petrol zwischen zwei rostigen."),
        ("Envelope 5.40 x 0.30 x 1.41 m with 0.50 m of footing below the ground. The shaft tapers from 86 mm to 58 mm instead of 84 to 68 mm, thinned inwards; face-on links are drawn 44 mm high instead of 38 mm and edge-on links 12 mm instead of 10 mm; eye rings have a 14 mm bar instead of 12 mm.", "Hüllmass 5,40 x 0,30 x 1,41 m mit 0,50 m Fundament unter dem Boden. Der Schaft verjüngt sich von 86 mm auf 58 mm statt von 84 auf 68 mm, nach innen; die von vorn gesehenen Glieder sind 44 mm statt 38 mm hoch, die von der Kante gesehenen 12 mm statt 10 mm; die Ösenringe haben einen 14-mm-Stab statt 12 mm."),
        ("The links are filled ovals and bars without the 18 mm opening; the broken neck of post 1 is a jagged cream cut; flaking paint is one orange chip of 24 to 40 mm per plinth, rust runs are five orange drips of 70 to 118 mm under the eyes, mower scuffs two cream chips, moss four teal cushions on the footings, lichen one teal patch on each ball.", "Die Glieder sind gefüllte Ovale und Stäbe ohne die 18-mm-Öffnung; der abgebrochene Hals von Pfosten 1 ist ein gezackter cremefarbener Schnitt; abblätternder Lack ist ein oranger Splitter von 24 bis 40 mm je Sockel, Rostläufe sind fünf orange Tropfen von 70 bis 118 mm unter den Ösen, Mäherschrammen zwei cremefarbene Splitter, Moos vier petrolfarbene Polster auf den Fundamenten, Flechten ein petrolfarbener Fleck je Kugel."),
        ("The hollow of the castings, the foot flange chamfer, link welds, the second flaking line, concrete stipple.", "Der Hohlraum der Gussteile, die Fase des Fussflanschs, Schweissnähte der Glieder, die zweite Abblätterungslinie, Betonpunktierung."))
    modelled = decisions(
        ("The same cut-out in the round: 141 unlit solids, every post turned about its own leaning axis, every link its own bead on the bone of its chain piece.", "Derselbe Scherenschnitt als Körper: 141 unbeleuchtete Volumen, jeder Pfosten um seine eigene geneigte Achse gedreht, jedes Glied eine eigene Perle am Knochen seines Kettenstücks."),
        ("Posts are stacks of turned solids with the drawn profiles, footings are blocks of 300 x 300 x 500 mm with cut lower corners; links are lofts of 85 mm, 12 x 38 mm lying and 44 x 12 mm standing.", "Die Pfosten sind Stapel gedrehter Körper mit den gezeichneten Profilen, die Fundamente Blöcke von 300 x 300 x 500 mm mit gebrochenen unteren Ecken; die Glieder sind Lofts von 85 mm, liegend 12 x 38 mm, stehend 44 x 12 mm."),
        ("Eye rings are turned rings of 56 mm with a 28 mm opening; chips, scuffs, lichen and moss are flat ellipsoids half sunk into their surface, rust runs are drips of 6 to 12 mm on the shaft.", "Die Ösenringe sind gedrehte Ringe von 56 mm mit 28 mm Öffnung; Splitter, Schrammen, Flechten und Moos sind flache, halb in ihre Fläche eingelassene Ellipsoide, Rostläufe sind Tropfen von 6 bis 12 mm auf dem Schaft."),
        ("The castings are solid; link openings have no hole.", "Die Gussteile sind massiv; die Gliederöffnungen haben kein Loch."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for n, x in enumerate(POSTS, 1):
        bone = f"post-{n}"
        f.slab(f"footing-{n}", bone, [(0, -.15), (0, .15), (.5, .15), (.5, -.15)], -.15, .15, CR, CONCRETE, order(-.15, x + .15, 0), role="detail", world=False)
        lathe(f, f"plinth-{n}", n, [(0, 0), (0, .075), (.03, .075), (.03, .066), (.1, .066), (.1, 0)], BB, .1)
        lathe(f, f"bead-{n}", n, [(.1, 0), (.1, .07), (.112, .075), (.13, .064), (.13, 0)], MU, .13)
        lathe(f, f"shaft-{n}", n, [(.13, 0), (.13, .056), (.165, .044), (.62, .03), (.62, 0)], TE, .62)
        lathe(f, f"collar-{n}", n, [(.62, 0), (.62, .042), (.628, .046), (.65, .046), (.65, 0)], MU, .65)
        for tag, side in [("a", 1), ("b", -1)]:
            f.slab(f"eye-{n}-{tag}", bone, [(1.173, side * .038), (1.18, side * .08), (1.2, side * .091), (1.22, side * .08), (1.227, side * .038)], -.01, .01, OR, OLD, order(-.01, x + .091, .727), world=False)
    lathe(f, "eye-band-1", 1, [(.65, 0), (.65, .036), (.756, .041), (.776, .03), (.776, 0)], TE, .776)
    lathe(f, "break-1", 1, [(.776, 0), (.776, .03), (.806, .022), (.806, 0)], CR, .806, role="detail")
    for n in (2, 3, 4):
        lathe(f, f"eye-band-{n}", n, [(.65, 0), (.65, .036), (.756, .041), (.79, .028), (.79, 0)], TE, .79)
        lathe(f, f"ball-{n}", n, [(.79, 0), (.796, .028), (.812, .042), (.845, .05), (.878, .042), (.894, .022), (.9, 0)], MU, .9)
    bead(f, "flaking-1", 1, .06, .02, -.062, (.022, .016, .008), OR, IRON)
    bead(f, "flaking-4", 4, .068, -.014, -.064, (.018, .02, .008), OR, IRON)
    bead(f, "lichen-3", 3, .876, .012, -.034, (.018, .015, .012), TE, IRON)
    bead(f, "moss-1", 1, 0, .1, -.095, (.05, .012, .055), TE, CONCRETE)
    bead(f, "moss-3", 3, 0, .105, -.105, (.045, .012, .045), TE, CONCRETE)
    for id, n, v, w in [("rust-run-2", 2, .022, -.018), ("rust-run-3", 3, -.021, -.019)]:
        f.limb(id, f"post-{n}", [(1.0, v, .008, .008, 2, w), (1.07, v, .012, .01, 2, w), (1.12, v, .012, .01, 2, w)], OR, IRON, order(w - .01, POSTS[n - 1] + .034, .62), slender=True)
    for k, inks, material in [(1, (OR, BB), OLD), (2, (MU, TE), GALV), (3, (OR, BB), OLD)]:
        for j in range(1, 14):
            length = .124 if j == 1 else .059 if j == 13 else .13
            sections = [(-.008, 0, .01, .01, 2), (.02, 0, .018, .015, 2), (length - .02, 0, .018, .015, 2), (length + .008, 0, .01, .01, 2)]
            piece(f, f"chain-{k}-{j:02d}", f"chain-{k}-{j:02d}", sections, inks[j % 2], material, -.015, length, .018)
    drawn = decisions(
        ("Poster cut: four turned posts with dark plinth, mustard bead and collar, teal shaft and eye band and mustard ball, orange eye lugs, and three swags as strings of 13 beads each in two alternating inks, the replacement chain in mustard and teal.", "Plakatschnitt: vier gedrehte Pfosten mit dunklem Sockel, senfgelbem Wulst und Halsring, petrolfarbenem Schaft und Ösenband und senfgelber Kugel, orange Ösenlaschen, und drei Girlanden als Schnüre aus je 13 Perlen in zwei wechselnden Farben, die Ersatzkette in Senfgelb und Petrol."),
        ("Envelope 5.40 x 0.30 x 1.41 m. Beads are 36 mm thick with 20 mm ends (chain 38 mm wide, bar 10 mm); bead and collar of the post are 30 mm high instead of 20 mm; the shaft stands on a flared foot of 112 mm and tapers to 60 mm; eye lugs are 20 mm thick.", "Hüllmass 5,40 x 0,30 x 1,41 m. Die Perlen sind 36 mm stark mit 20-mm-Enden (Kette 38 mm breit, Stab 10 mm); Wulst und Halsring des Pfostens sind 30 mm statt 20 mm hoch; der Schaft steht auf einem ausgestellten Fuss von 112 mm und verjüngt sich auf 60 mm; die Ösenlaschen sind 20 mm stark."),
        ("Against 1:50: the two links of a chain piece are one bead, 39 instead of 75 chain parts; cove and neck are merged into shaft and eye band, the eye rings are closed lugs, the root is dropped; the break of post 1 is a cream stub of 30 mm; flaking chips counted down from four to two of 40 mm, rust runs from five to two of 24 x 120 mm, moss from four to two cushions of 100 mm, lichen from three to one patch of 36 mm.", "Gegenüber 1:50: die zwei Glieder eines Kettenstücks sind eine Perle, 39 statt 75 Kettenteile; Kehle und Hals sind in Schaft und Ösenband aufgegangen, die Ösenringe sind geschlossene Laschen, der Pfostenfuss im Fundament entfällt; der Bruch von Pfosten 1 ist ein cremefarbener Stumpf von 30 mm; Lacksplitter von vier auf zwei mit 40 mm reduziert, Rostläufe von fünf auf zwei mit 24 x 120 mm, Moos von vier auf zwei Polster mit 100 mm, Flechten von drei auf einen Fleck mit 36 mm."),
        ("Single links, mower scuffs, footing chamfers, the tip of the ball.", "Einzelne Glieder, Mäherschrammen, Fasen der Fundamente, die Spitze der Kugel."))
    modelled = decisions(
        ("The poster cut in the round: 82 unlit solids, one bead per chain bone so that every pose still hangs link by link.", "Der Plakatschnitt als Körper: 82 unbeleuchtete Volumen, eine Perle je Kettenknochen, damit jede Pose weiterhin Stück für Stück hängt."),
        ("Turned posts with the drawn profiles, footing blocks of 300 x 300 x 500 mm, beads as lofts of 36 x 30 mm.", "Gedrehte Pfosten mit den gezeichneten Profilen, Fundamentblöcke von 300 x 300 x 500 mm, Perlen als Lofts von 36 x 30 mm."),
        ("Eye lugs are 20 mm plates; chips, lichen and moss are flat ellipsoids, rust runs drips of 20 to 24 mm.", "Die Ösenlaschen sind 20-mm-Platten; Splitter, Flechte und Moos sind flache Ellipsoide, Rostläufe Tropfen von 20 bis 24 mm."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for n, x in enumerate(POSTS, 1):
        bone = f"post-{n}"
        f.slab(f"footing-{n}", bone, [(0, -.15), (0, .15), (.5, .15), (.5, -.15)], -.15, .15, CR, CONCRETE, order(-.15, x + .15, 0), role="detail", world=False)
        for tag, side in [("a", 1), ("b", -1)]:
            f.slab(f"eye-{n}-{tag}", bone, [(1.165, side * .036), (1.18, side * .09), (1.22, side * .09), (1.235, side * .036)], -.018, .018, OR, OLD, order(-.018, x + .09, .735), world=False)
    lathe(f, "post-1", 1, [(0, 0), (0, .075), (.05, .075), (.12, .066), (.17, .044), (.63, .03), (.65, .041), (.77, .041), (.806, .024), (.806, 0)], TE, .806)
    for n in (2, 3, 4):
        lathe(f, f"post-{n}", n, [(0, 0), (0, .075), (.05, .075), (.12, .066), (.17, .044), (.63, .03), (.65, .041), (.77, .041), (.79, .03), (.79, 0)], TE, .79)
        lathe(f, f"ball-{n}", n, [(.79, 0), (.795, .03), (.82, .05), (.87, .05), (.893, .03), (.9, 0)], MU, .9)
    for k, inks, material in [(1, (OR, TE), OLD), (2, (MU, TE), GALV), (3, (OR, TE), OLD)]:
        for j in range(1, 14):
            length = .124 if j == 1 else .059 if j == 13 else .13
            sections = [(-.01, .005, .018, .018, 2), (length / 2, .005, .025, .022, 2), (length + .01, .005, .018, .018, 2)]
            piece(f, f"chain-{k}-{j:02d}", f"chain-{k}-{j:02d}", sections, inks[j % 2], material, -.022, length, .025)
    drawn = decisions(
        ("Stencil: four teal posts turned in one piece with a mustard ball (post 1 cut off slanted without it), orange eye lugs and three swags as dashed lines of 13 pieces, the old chains in orange and teal, the replacement in mustard and teal.", "Schablone: vier petrolfarbene, in einem Stück gedrehte Pfosten mit senfgelber Kugel (Pfosten 1 ohne sie schräg gekappt), orange Ösenlaschen und drei Girlanden als gestrichelte Linien aus 13 Stücken, die alten Ketten in Orange und Petrol, der Ersatz in Senfgelb und Petrol."),
        ("Envelope 5.40 x 0.30 x 1.41 m. Chain pieces are 50 mm thick in the middle and 36 mm at the ends instead of 38 mm; the eye lugs are trapezoids of 70 x 54 mm, 36 mm thick; the shaft keeps its taper from 88 to 60 mm.", "Hüllmass 5,40 x 0,30 x 1,41 m. Die Kettenstücke sind in der Mitte 50 mm und an den Enden 36 mm stark statt 38 mm; die Ösenlaschen sind Trapeze von 70 x 54 mm, 36 mm stark; der Schaft behält seine Verjüngung von 88 auf 60 mm."),
        ("Against 1:100: plinth, bead, shaft, collar and eye band are one teal turning of ten stations, the ball is a faceted mustard knob of six; brown-black is given up, the dark chain pieces take the teal of the posts, so three inks and cream remain; the break of post 1 is only the slanted cut.", "Gegenüber 1:100: Sockel, Wulst, Schaft, Halsring und Ösenband sind ein petrolfarbenes Drehteil aus zehn Stationen, die Kugel ein facettierter senfgelber Knauf aus sechs; Braunschwarz entfällt, die dunklen Kettenstücke übernehmen das Petrol der Pfosten, es bleiben drei Farben und Creme; der Bruch von Pfosten 1 ist nur noch der Schrägschnitt."),
        ("Flaking chips, rust runs, moss, lichen, the cream break stub.", "Lacksplitter, Rostläufe, Moos, Flechte, der cremefarbene Bruchstumpf."))
    modelled = decisions(
        ("The stencil in the round: 58 unlit solids, the chains still one piece per bone.", "Die Schablone als Körper: 58 unbeleuchtete Volumen, die Ketten weiterhin ein Stück je Knochen."),
        ("One turned body per post, faceted ball, footing blocks, chain pieces as lofts of 50 x 44 mm.", "Ein Drehkörper je Pfosten, facettierte Kugel, Fundamentblöcke, Kettenstücke als Lofts von 50 x 44 mm."),
        ("Eye lugs are 36 mm plates through the eye band.", "Die Ösenlaschen sind 36-mm-Platten durch das Ösenband."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for n, x in enumerate(POSTS, 1):
        f.slab(f"footing-{n}", f"post-{n}", [(0, -.15), (0, .15), (.5, .15), (.5, -.15)], -.15, .15, CR, CONCRETE, order(-.15, x + .15, 0), role="detail", world=False)
    lathe(f, "post-1", 1, [(0, 0), (0, .075), (.15, .075), (.15, .05), (.806, .04), (.806, 0)], TE, .806)
    for n in (2, 3, 4):
        lathe(f, f"post-{n}", n, [(0, 0), (0, .075), (.15, .075), (.15, .05), (.78, .04), (.78, 0)], TE, .78)
        lathe(f, f"ball-{n}", n, [(.78, 0), (.78, .045), (.81, .06), (.87, .06), (.9, .03), (.9, 0)], MU, .9)
    for k, ink, material in [(1, OR, OLD), (2, MU, GALV), (3, OR, OLD)]:
        for j in range(1, 14):
            length = .124 if j == 1 else .059 if j == 13 else .13
            piece(f, f"chain-{k}-{j:02d}", f"chain-{k}-{j:02d}", [(-.02, .025, .04, .04, 2), (length + .02, .025, .04, .04, 2)], ink, material, -.04, length, .04)
    drawn = decisions(
        ("Pictogram: four teal needle posts on a drum plinth, three of them with a mustard knob, and three swags as plain lines, orange, mustard, orange.", "Piktogramm: vier petrolfarbene Nadelpfosten auf einem Trommelsockel, drei davon mit senfgelbem Knauf, und drei Girlanden als einfache Linien, Orange, Senfgelb, Orange."),
        ("Envelope 5.40 x 0.30 x 1.41 m. Widened as the realistic 1:500 states: shaft 100 mm tapering to 80 mm (true 84 to 68 mm), knob 120 mm (true 100 mm), plinth 150 mm high, chains 80 mm thick (true 38 mm).", "Hüllmass 5,40 x 0,30 x 1,41 m. Verbreitert wie im realistischen 1:500: Schaft 100 mm, auf 80 mm verjüngt (wahr 84 bis 68 mm), Knauf 120 mm (wahr 100 mm), Sockel 150 mm hoch, Ketten 80 mm stark (wahr 38 mm)."),
        ("Against 1:200: the eye lugs are dropped and the chain pieces are plain rods of one ink per chain; the post is a drum and a needle of six stations; the missing ball of post 1 remains as the post without knob.", "Gegenüber 1:200: die Ösenlaschen entfallen, die Kettenstücke sind einfache Stäbe in einer Farbe je Kette; der Pfosten ist eine Trommel und eine Nadel aus sechs Stationen; die fehlende Kugel von Pfosten 1 bleibt als Pfosten ohne Knauf."),
        ("Eyes, the alternation of the links, the slanted cut of the break.", "Ösen, der Wechsel der Glieder, der Schrägschnitt des Bruchs."))
    modelled = decisions(
        ("The pictogram in the round: 50 unlit solids; the chain keeps one rod per bone because the rig moves every piece.", "Das Piktogramm als Körper: 50 unbeleuchtete Volumen; die Kette behält einen Stab je Knochen, weil das Rig jedes Stück bewegt."),
        ("Turned posts and knobs, footing blocks, chain rods of 80 mm that overlap by 20 mm at each joint.", "Gedrehte Pfosten und Knäufe, Fundamentblöcke, Kettenstäbe von 80 mm, die sich an jedem Gelenk um 20 mm überlappen."),
        ("The chain ends reach into the posts instead of into eyes.", "Die Kettenenden reichen in die Pfosten statt in Ösen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
