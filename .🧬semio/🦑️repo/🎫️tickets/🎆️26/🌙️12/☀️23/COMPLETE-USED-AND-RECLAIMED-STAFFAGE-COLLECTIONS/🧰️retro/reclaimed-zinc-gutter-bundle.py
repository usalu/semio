"""🌧️ Retro: reclaimed zinc gutter bundle on two bearers, four nested half-round troughs in alternating teal and brown-black with two mustard downpipes as open tubes, the lone gutter in its dark brackets beside them, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-zinc-gutter-bundle.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "reclaimed-zinc-gutter-bundle", "🧱️components/reclaimed-zinc-gutter-bundle"
BA, BB_, BU, GU = "bearer-a", "bearer-b", "bundle", "gutter"
ZINC, STEEL, WOOD = "titanium-zinc-patinated", "galvanised-steel", "yard-softwood"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed zinc gutter bundle: four nested half-round troughs in alternating teal and brown-black, the top one sawn short, two mustard downpipes as open tubes, one squeezed by a dent, tied with dark wire; beside them the teal lone gutter with a mustard bead, mustard solder bands and stop end in four brown-black brackets, on two burnt-orange bearers.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Zinkrinnenbündels gezeichnet: vier ineinandergelegte halbrunde Rinnen abwechselnd in Petrol und Braunschwarz, die oberste kürzer gesägt, zwei senfgelbe Fallrohre als offene Rohre, eines von einer Delle gequetscht, mit dunklem Draht gebunden; daneben die petrolfarbene Einzelrinne mit senfgelbem Wulst, senfgelben Lötbändern und Rinnenboden in vier braunschwarzen Rinnenhaltern, auf zwei gebranntorangen Unterlegern."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (2 - near, ahead, up)


def shell(zc, c, radius, wall, a0, a1, rise, n):
    """🥣️ Front outline (left, up) of an open trough wall: an arc below the springing at height c, thickened inwards, with a riser at its back edge."""
    top = [(zc + radius, c + rise), (zc + radius - wall, c + rise)] if rise else []
    return arc(zc, c, radius, radius, a0, a1, n) + top + list(reversed(arc(zc, c, radius - wall, radius - wall, a0, a1, n)))


def sweep(f, id, bone, outline, x0, x1, ink, material, z, role="body"):
    """🛤️ A front outline (left, up) pushed along the asset from x0 to x1: one solid and its three views."""
    lefts, ups = [p[0] for p in outline], [p[1] for p in outline]
    f.plate(id, bone, "yz", [(up, left) for left, up in outline], x0, x1, ink, material)
    f.flat("front", id, bone, outline, ink, z[1], role)
    f.flat("elevation", id, bone, [(x0, min(ups)), (x1, min(ups)), (x1, max(ups)), (x0, max(ups))], ink, z[0], role)
    f.flat("plan", id, bone, [(x0, min(lefts)), (x1, min(lefts)), (x1, max(lefts)), (x0, max(lefts))], ink, z[2], role)


def tube(f, id, bone, yc, zc, radius, hole, x0, x1, ink, material, z, n):
    """🪈️ A lying pipe from x0 to x1, open when `hole` is a radius: one turned solid, a ring in front and two bars."""
    profile = [(x0, hole), (x0, radius), (x1, radius), (x1, hole), (x0, hole)] if hole else [(x0, 0), (x0, radius), (x1, radius), (x1, 0)]
    f.solid(id, "revolve", bone, ink, material, "body", {"profile": kit.pts(profile), "axis": [1, 0, 0], "origin": f.loc(bone, (0, yc, zc))})
    d = lambda points: "M" + " L".join(f"{kit.r4(a)} {kit.r4(b)}" for a, b in points) + " Z"
    ring = arc(zc, yc, radius, radius, n=n)
    if hole:
        f.shape(("front",), {**f.base(id, bone, ink, z[1]), "kind": "path", "d": d(ring) + " " + d(list(reversed(arc(zc, yc, hole, hole, n=n))))})
    else:
        f.flat("front", id, bone, ring, ink, z[1], "body")
    f.flat("elevation", id, bone, [(x0, yc - radius), (x1, yc - radius), (x1, yc + radius), (x0, yc + radius)], ink, z[0], "body")
    f.flat("plan", id, bone, [(x0, zc - radius), (x1, zc - radius), (x1, zc + radius), (x0, zc + radius)], ink, z[2], "body")


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    f.slab("bearer-a", BA, [(.266, 0), (.334, 0), (.34, .006), (.34, .074), (.334, .08), (.266, .08), (.26, .074), (.26, .006)], -.34, .26, OR, WOOD, order(-.34, .34, .08))
    f.slab("bearer-b", BB_, [(2.666, 0), (2.734, 0), (2.74, .006), (2.74, .074), (2.734, .08), (2.666, .08), (2.66, .074), (2.66, .006)], -.34, .26, OR, WOOD, order(-.34, 2.74, .08))
    for k, c, x1, ink, near in [(4, .218, 2.8, BB, -.078), (3, .198, 3.0, TE, -.079), (2, .178, 3.0, BB, -.08), (1, .158, 3.0, TE, -.081)]:
        sweep(f, f"stack-gutter-{k}", BU, shell(0, c, .078, .008, 180, 360, .026, 14), 0, x1, ink, ZINC, order(near, x1, c + .026))
        f.path(f"stack-bead-{k}", BU, [(0, c + .011, -.074, .011), (x1, c + .011, -.074, .011)], ink, ZINC, order(near - .007, x1, c + .022))
    tube(f, "pipe-in-trough-near", BU, .195, 0, .047, .039, .5, 1.52, MU, ZINC, order(-.047, 1.52, .25), 28)
    tube(f, "pipe-in-trough-dent", BU, .186, 0, .038, .03, 1.52, 1.7, MU, ZINC, order(-.038, 1.7, .25), 28)
    tube(f, "pipe-in-trough-far", BU, .195, 0, .047, .039, 1.7, 2.5, MU, ZINC, order(-.047, 2.5, .25), 28)
    tube(f, "pipe-beside", BU, .13, .13, .05, .042, .5, 2.5, MU, ZINC, order(.08, 2.5, .18), 28)
    for tag, x in [("a", .75), ("b", 2.25)]:
        f.path(f"wire-{tag}", BU, [(x, .15, -.089, .003), (x, .105, -.066, .003), (x, .075, 0, .003), (x, .075, .13, .003), (x, .13, .186, .003), (x, .19, .14, .003), (x, .245, 0, .003), (x, .236, -.086, .003), (x, .15, -.089, .003)], BB, STEEL, order(-.095, x, .26), slender=True)
    sweep(f, "gutter", GU, shell(-.195, .162, .078, .008, 180, 360, .026, 14), 0, 2.55, TE, ZINC, order(-.273, 2.55, .188))
    sweep(f, "gutter-outlet-front", GU, shell(-.195, .162, .078, .008, 180, 232, 0, 5), 2.55, 2.65, TE, ZINC, order(-.273, 2.65, .163))
    sweep(f, "gutter-outlet-back", GU, shell(-.195, .162, .078, .008, 308, 360, .026, 5), 2.55, 2.65, TE, ZINC, order(-.243, 2.65, .188))
    sweep(f, "gutter-end", GU, shell(-.195, .162, .078, .008, 180, 360, .026, 14), 2.65, 3.0, TE, ZINC, order(-.273, 3.0, .188))
    f.path("gutter-bead", GU, [(0, .173, -.269, .011), (3.0, .173, -.269, .011)], MU, ZINC, order(-.28, 3.0, .184))
    sweep(f, "stop-end", GU, arc(-.195, .162, .07, .07, 180, 360, 14), 2.992, 3.0, MU, ZINC, order(-.265, 3.01, .163))
    for i, x0, x1 in [(1, .2875, .3125), (2, .3125, .3375), (3, 2.6625, 2.6875), (4, 2.6875, 2.7125)]:
        sweep(f, f"hook-{i}", f"hook-{i}", shell(-.195, .162, .082, .008, 180, 360, .079, 14), x0, x1, BB, STEEL, order(-.277, x1, .241))
    sweep(f, "solder-gutter-near", GU, shell(-.195, .162, .08, .012, 180, 360, .026, 14), .03, .06, MU, ZINC, order(-.275, .06, .19))
    sweep(f, "solder-gutter-stop", GU, shell(-.195, .162, .08, .012, 180, 360, .026, 14), 2.955, 2.992, MU, ZINC, order(-.275, 2.992, .19))
    sweep(f, "solder-stack-top", BU, shell(0, .218, .08, .012, 180, 360, .026, 14), .02, .05, MU, ZINC, order(-.0785, .05, .246))
    f.path("patina-streak-1", GU, [(.7, .13, -.268, .004), (1.1, .128, -.2675, .004), (1.5, .131, -.268, .003)], CR, ZINC, order(-.29, 1.5, .135), slender=True)
    f.path("patina-streak-2", GU, [(1.9, .108, -.254, .003), (2.2, .106, -.2525, .004), (2.45, .109, -.2545, .004)], CR, ZINC, order(-.29, 2.45, .113), slender=True)
    f.path("patina-streak-3", BU, [(.9, .181, .125, .004), (1.3, .181, .133, .004), (1.75, .181, .128, .003)], CR, ZINC, order(.12, 1.75, .185), slender=True)
    drawn = decisions(
        ("Four half-round troughs nested bead on bead, teal and brown-black in turn, so the C-shaped ends read as four separate arcs; a mustard downpipe as an open ring in the top trough and a second beside the stack; beside them the teal lone gutter with a mustard bead and a mustard stop end in four brown-black brackets; two burnt-orange bearers.", "Vier halbrunde Rinnen Wulst auf Wulst ineinandergelegt, abwechselnd petrol und braunschwarz, sodass die C-förmigen Enden als vier getrennte Bögen lesbar sind; ein senfgelbes Fallrohr als offener Ring in der obersten Rinne und ein zweites neben dem Stapel; daneben die petrolfarbene Einzelrinne mit senfgelbem Wulst und senfgelbem Rinnenboden in vier braunschwarzen Rinnenhaltern; zwei gebranntorange Unterleger."),
        ("Envelope 3.0 x 0.6 x 0.248 m. The sheet is drawn 8 mm thick, inwards, on a half round of 78 mm radius; the troughs are stacked at 20 mm, so 12 mm of paper stay between two arcs; beads 22 mm, back edge 26 mm above the springing; the pipe in the trough is drawn 94 mm wide with a 78 mm bore, the pipe beside 100 mm with an 84 mm bore; brackets 25 x 8 mm with a nailing arm 79 mm high; wires 6 mm.", "Hüllmass 3,0 x 0,6 x 0,248 m. Das Blech ist 8 mm stark gezeichnet, nach innen, auf einem Halbrund mit 78 mm Radius; die Rinnen sind im Abstand von 20 mm gestapelt, zwischen zwei Bögen bleiben 12 mm Papier; Wulste 22 mm, Hinterkante 26 mm über dem Kämpfer; das Rohr in der Rinne ist 94 mm breit mit 78 mm Öffnung gezeichnet, das Rohr daneben 100 mm mit 84 mm Öffnung; Rinnenhalter 25 x 8 mm mit 79 mm hohem Nagelarm; Drähte 6 mm."),
        ("The top trough is sawn 200 mm short and shows the teal one below; the dent is one piece of 180 mm of the pipe in the trough squeezed by 18 mm; the solder of the old joints is three mustard bands of 30 and 37 mm standing 2 mm proud; the old outlet is a square opening of 100 mm cut between two wall strips; the patina is three cream streaks of 8 mm; the water fold is merged into the back riser; the stop end is an 8 mm plate set inside the wall, so the teal C reads around it.", "Die oberste Rinne ist 200 mm kürzer gesägt und zeigt die petrolfarbene darunter; die Delle ist ein um 18 mm gequetschtes Stück von 180 mm des Rohrs in der Rinne; das Lot der alten Stösse sind drei senfgelbe Bänder von 30 und 37 mm, 2 mm vorstehend; der alte Ablauf ist eine quadratische Öffnung von 100 mm zwischen zwei Wandstreifen; die Patina sind drei cremefarbene Streifen von 8 mm; der Wasserfalz ist im hinteren Aufbug aufgegangen; der Rinnenboden ist eine 8-mm-Platte in der Wand, sodass das petrolfarbene C darum lesbar bleibt."),
        ("The water fold as its own part, the seam and swage of the pipes, the crank of the brackets and their nail holes, twists of the wire, grain of the bearers.", "Der Wasserfalz als eigenes Teil, Naht und Muffe der Rohre, die Kröpfung der Rinnenhalter und ihre Nagellöcher, Drahtverdrillungen, Maserung der Unterleger."))
    modelled = decisions(
        ("The same cut-out in the round: 32 unlit solids on the bearers, the bundle, the lone gutter and the four bracket bones, so the tied bundle lifts and two brackets slide along the gutter.", "Derselbe Scherenschnitt als Körper: 32 unbeleuchtete Volumen an Unterlegern, Bündel, Einzelrinne und den vier Halterknochen, sodass das gebundene Bündel abhebt und zwei Rinnenhalter die Rinne entlang gleiten."),
        ("Every trough is one extruded C of 8 mm, open above and at both ends; beads are round bars; the pipes are turned tubes with a true bore; brackets are extruded C bands with their arm.", "Jede Rinne ist ein extrudiertes C von 8 mm, oben und an beiden Enden offen; Wulste sind Rundstäbe; die Rohre sind gedrehte Rohre mit echter Bohrung; die Rinnenhalter sind extrudierte C-Bänder mit ihrem Arm."),
        ("The outlet opening is real: the lone gutter is four solids around it; the dent is a narrower tube lying on the trough bottom; solder bands wrap the wall on both faces; patina streaks are 6 to 8 mm bars on the surface.", "Die Ablauföffnung ist echt: die Einzelrinne besteht aus vier Volumen darum; die Delle ist ein schmaleres Rohr auf dem Rinnengrund; Lötbänder umfassen die Wand auf beiden Seiten; Patinastreifen sind 6 bis 8 mm starke Stäbe auf der Fläche."),
        ("Water fold, pipe seam, bracket crank and nail holes have no solid.", "Wasserfalz, Rohrnaht, Halterkröpfung und Nagellöcher haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    f.slab("bearer-a", BA, [(.26, 0), (.34, 0), (.34, .08), (.26, .08)], -.34, .26, OR, WOOD, order(-.34, .34, .08))
    f.slab("bearer-b", BB_, [(2.66, 0), (2.74, 0), (2.74, .08), (2.66, .08)], -.34, .26, OR, WOOD, order(-.34, 2.74, .08))
    for k, c, x1, ink, near in [(4, .218, 2.8, BB, -.078), (3, .198, 3.0, TE, -.079), (2, .178, 3.0, BB, -.08), (1, .158, 3.0, TE, -.081)]:
        sweep(f, f"stack-gutter-{k}", BU, shell(0, c, .078, .02, 180, 360, .03, 10), 0, x1, ink, ZINC, order(near, x1, c + .03))
    tube(f, "pipe-in-trough-near", BU, .202, 0, .042, .022, .5, 1.46, MU, ZINC, order(-.042, 1.46, .25), 20)
    tube(f, "pipe-in-trough-dent", BU, .187, 0, .027, .008, 1.46, 1.7, MU, ZINC, order(-.027, 1.7, .25), 20)
    tube(f, "pipe-in-trough-far", BU, .202, 0, .042, .022, 1.7, 2.5, MU, ZINC, order(-.042, 2.5, .25), 20)
    tube(f, "pipe-beside", BU, .13, .13, .05, .03, .5, 2.5, MU, ZINC, order(.08, 2.5, .18), 20)
    for tag, x in [("a", .75), ("b", 2.25)]:
        f.path(f"wire-{tag}", BU, [(x, .15, -.088, .01), (x, .08, -.03, .01), (x, .08, .13, .01), (x, .13, .18, .01), (x, .19, .12, .01), (x, .238, 0, .01), (x, .225, -.075, .01), (x, .15, -.088, .01)], BB, STEEL, order(-.098, x, .26))
    sweep(f, "gutter", GU, shell(-.195, .162, .078, .02, 180, 360, .03, 10), 0, 2.54, TE, ZINC, order(-.273, 2.54, .192))
    sweep(f, "gutter-outlet-front", GU, shell(-.195, .162, .078, .02, 180, 225, 0, 3), 2.54, 2.66, TE, ZINC, order(-.273, 2.66, .163))
    sweep(f, "gutter-outlet-back", GU, shell(-.195, .162, .078, .02, 315, 360, .03, 3), 2.54, 2.66, TE, ZINC, order(-.25, 2.66, .192))
    sweep(f, "gutter-end", GU, shell(-.195, .162, .078, .02, 180, 360, .03, 10), 2.66, 3.0, TE, ZINC, order(-.273, 3.0, .192))
    sweep(f, "stop-end", GU, arc(-.195, .162, .058, .058, 180, 360, 10), 2.98, 3.0, MU, ZINC, order(-.253, 3.01, .163))
    for i, x0, x1 in [(1, .28, .31), (2, .315, .345), (3, 2.655, 2.685), (4, 2.69, 2.72)]:
        sweep(f, f"hook-{i}", f"hook-{i}", shell(-.195, .162, .082, .02, 180, 360, .079, 10), x0, x1, BB, STEEL, order(-.277, x1, .241))
    sweep(f, "solder-gutter-near", GU, shell(-.195, .162, .081, .026, 180, 360, .03, 10), .04, .08, MU, ZINC, order(-.275, .08, .194))
    sweep(f, "solder-gutter-stop", GU, shell(-.195, .162, .081, .026, 180, 360, .03, 10), 2.94, 2.98, MU, ZINC, order(-.275, 2.98, .194))
    f.path("patina-streak", GU, [(.8, .125, -.262, .015), (1.25, .121, -.26, .015), (1.7, .126, -.262, .013)], CR, ZINC, order(-.29, 1.7, .14), slender=True)
    drawn = decisions(
        ("Poster cut: four crescents lying in each other, teal, brown-black, teal, brown-black, with a mustard ring in the top one and a second ring beside; the teal lone trough with mustard stop end and solder bands in four dark bracket bands; two burnt-orange bearers.", "Plakatschnitt: vier ineinanderliegende Sicheln, petrol, braunschwarz, petrol, braunschwarz, mit einem senfgelben Ring in der obersten und einem zweiten Ring daneben; die petrolfarbene Einzelrinne mit senfgelbem Rinnenboden und Lötbändern in vier dunklen Halterbändern; zwei gebranntorange Unterleger."),
        ("Envelope 3.0 x 0.6 x 0.248 m. The sheet is thickened to 20 mm, inwards, so the four walls stacked at 20 mm close to one banded pack and the hollow of the top trough narrows to 116 mm; the pipe in it is therefore drawn 84 mm wide with a 44 mm bore, the pipe beside stays 100 mm with a 60 mm bore; back edge 30 mm above the springing; brackets 30 x 20 mm, the pairs 5 mm apart; wires thickened to 20 mm and sunk into the stack so that the height stays.", "Hüllmass 3,0 x 0,6 x 0,248 m. Das Blech ist auf 20 mm verstärkt, nach innen, sodass die vier im Abstand von 20 mm gestapelten Wände zu einem gebänderten Paket schliessen und die Höhlung der obersten Rinne sich auf 116 mm verengt; das Rohr darin ist deshalb 84 mm breit mit 44 mm Öffnung gezeichnet, das Rohr daneben bleibt 100 mm mit 60 mm Öffnung; Hinterkante 30 mm über dem Kämpfer; Rinnenhalter 30 x 20 mm, die Paare 5 mm auseinander; Drähte auf 20 mm verstärkt und in den Stapel versenkt, damit die Höhe bleibt."),
        ("Against 1:50: the beads are merged into the walls; the dent is enlarged to 240 mm length and 30 mm depth; solder bands counted down from three to two of 40 mm, patina streaks from three to one of 30 mm; the outlet opening is enlarged to 120 x 110 mm; the stop end is a 20 mm plate inside the wall; bearers are plain squares.", "Gegenüber 1:50: die Wulste sind in den Wänden aufgegangen; die Delle ist auf 240 mm Länge und 30 mm Tiefe vergrössert; Lötbänder von drei auf zwei mit 40 mm reduziert, Patinastreifen von drei auf einen mit 30 mm; die Ablauföffnung ist auf 120 x 110 mm vergrössert; der Rinnenboden ist eine 20-mm-Platte in der Wand; die Unterleger sind einfache Quadrate."),
        ("Beads, the solder band on the stack, two patina streaks, cut corners of the bearers.", "Wulste, das Lötband am Stapel, zwei Patinastreifen, gebrochene Ecken der Unterleger."))
    modelled = decisions(
        ("The poster cut in the round: 24 unlit solids, the bundle and the lone gutter on their own bones, every bracket on its own.", "Der Plakatschnitt als Körper: 24 unbeleuchtete Volumen, Bündel und Einzelrinne an ihren eigenen Knochen, jeder Rinnenhalter an seinem."),
        ("Four extruded C walls of 20 mm, still open above and at the ends; turned tubes with a bore; C bands with arm for the brackets; round 20 mm bars for the ties.", "Vier extrudierte C-Wände von 20 mm, weiterhin oben und an den Enden offen; gedrehte Rohre mit Bohrung; C-Bänder mit Arm für die Rinnenhalter; runde 20-mm-Stäbe für die Bindungen."),
        ("The outlet stays a real opening between two wall strips; the dent is a narrower tube; solder bands stand 3 mm proud on both faces; the patina streak is a 30 mm bar half sunk into the wall.", "Der Ablauf bleibt eine echte Öffnung zwischen zwei Wandstreifen; die Delle ist ein schmaleres Rohr; Lötbänder stehen beidseits 3 mm vor; der Patinastreifen ist ein 30-mm-Stab, zur Hälfte in die Wand versenkt."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.07)
    f.slab("bearer-a", BA, [(.26, 0), (.34, 0), (.34, .08), (.26, .08)], -.34, .26, MU, WOOD, order(-.34, .34, .08))
    f.slab("bearer-b", BB_, [(2.66, 0), (2.74, 0), (2.74, .08), (2.66, .08)], -.34, .26, MU, WOOD, order(-.34, 2.74, .08))
    sweep(f, "stack-lower", BU, shell(0, .158, .078, .036, 180, 360, .04, 7), 0, 3.0, TE, ZINC, order(-.079, 3.0, .198))
    sweep(f, "stack-top", BU, shell(0, .198, .078, .036, 180, 360, .046, 7), 0, 2.8, BB, ZINC, order(-.078, 2.8, .244))
    tube(f, "pipe-in-trough-near", BU, .199, 0, .043, .02, .5, 1.1, MU, ZINC, order(-.043, 1.1, .25), 14)
    tube(f, "pipe-in-trough-dent", BU, .174, 0, .018, 0, 1.1, 1.4, MU, ZINC, order(-.018, 1.4, .25), 14)
    tube(f, "pipe-in-trough-far", BU, .199, 0, .043, .02, 1.4, 2.5, MU, ZINC, order(-.043, 2.5, .25), 14)
    tube(f, "pipe-beside", BU, .13, .13, .05, .025, .5, 2.5, MU, ZINC, order(.08, 2.5, .18), 14)
    sweep(f, "gutter", GU, shell(-.195, .162, .078, .036, 180, 360, .03, 7), 0, 3.0, TE, ZINC, order(-.273, 3.0, .192))
    sweep(f, "stop-end", GU, arc(-.195, .162, .042, .042, 180, 360, 7), 2.94, 3.0, MU, ZINC, order(-.237, 3.01, .163))
    for i, x0, x1 in [(1, .25, .3), (2, .3, .35), (3, 2.65, 2.7), (4, 2.7, 2.75)]:
        sweep(f, f"hook-{i}", f"hook-{i}", shell(-.195, .162, .082, .036, 180, 360, .079, 7), x0, x1, BB, STEEL, order(-.277, x1, .241))
    drawn = decisions(
        ("Stencil: a teal crescent with a brown-black crescent lying in it and a mustard pipe on top, a second mustard pipe beside; the teal lone trough with a mustard plug at its closed end under four dark bracket bands; two mustard bearers.", "Schablone: eine petrolfarbene Sichel mit einer braunschwarzen Sichel darin und einem senfgelben Rohr obenauf, ein zweites senfgelbes Rohr daneben; die petrolfarbene Einzelrinne mit senfgelbem Pfropfen am geschlossenen Ende unter vier dunklen Halterbändern; zwei senfgelbe Unterleger."),
        ("Envelope 3.0 x 0.6 x 0.248 m. The sheet is thickened to 36 mm, inwards, and the four nested troughs are counted down to two, stacked at 40 mm, so the hollow is 84 mm wide; the pipe in it is drawn 86 mm wide with a 40 mm bore, the pipe beside 100 mm with a 50 mm bore, their walls 23 and 25 mm so that the bore keeps the smallest feature; brackets widened from 25 to 50 mm and thickened to 36 mm, the pairs closed up.", "Hüllmass 3,0 x 0,6 x 0,248 m. Das Blech ist auf 36 mm verstärkt, nach innen, und die vier ineinandergelegten Rinnen sind auf zwei reduziert, im Abstand von 40 mm gestapelt, die Höhlung ist 84 mm breit; das Rohr darin ist 86 mm breit mit 40 mm Öffnung gezeichnet, das Rohr daneben 100 mm mit 50 mm Öffnung, ihre Wände 23 und 25 mm, damit die Öffnung das kleinste Merkmal hält; Rinnenhalter von 25 auf 50 mm verbreitert und auf 36 mm verstärkt, die Paare geschlossen."),
        ("Against 1:100: four crescents become two, the dark one still sawn 200 mm short; the two ties are dropped, because a 36 mm bar would mask the crescents; the dent is enlarged to a solid neck of 300 mm length and 50 mm depth; stop end and solder are merged into one mustard plug of 60 mm set inside the wall, so the C of the trough still reads around it; bearers turn mustard, so three inks remain: teal, mustard and brown-black.", "Gegenüber 1:100: aus vier Sicheln werden zwei, die dunkle weiterhin 200 mm kürzer gesägt; die zwei Bindungen entfallen, weil ein 36-mm-Stab die Sicheln verdecken würde; die Delle ist zu einem vollen Hals von 300 mm Länge und 50 mm Tiefe vergrössert; Rinnenboden und Lot sind in einem senfgelben Pfropfen von 60 mm aufgegangen, der in der Wand sitzt, sodass das C der Rinne darum lesbar bleibt; die Unterleger werden senfgelb, es bleiben drei Farben: Petrol, Senfgelb und Braunschwarz."),
        ("The outlet opening, the solder band at the open end, the patina streak, both ties, two of the four nested troughs.", "Die Ablauföffnung, das Lötband am offenen Ende, der Patinastreifen, beide Bindungen, zwei der vier ineinandergelegten Rinnen."))
    modelled = decisions(
        ("The stencil in the round: 14 unlit solids, the troughs still open above and at their ends, the bundle still lifting and the brackets still sliding.", "Die Schablone als Körper: 14 unbeleuchtete Volumen, die Rinnen weiterhin oben und an den Enden offen, das Bündel weiterhin abhebend und die Rinnenhalter weiterhin gleitend."),
        ("Three extruded C walls of 36 mm, four C bands with arm, three turned tubes with a bore, one solid neck, one plug.", "Drei extrudierte C-Wände von 36 mm, vier C-Bänder mit Arm, drei gedrehte Rohre mit Bohrung, ein voller Hals, ein Pfropfen."),
        ("The two crescents differ in ink, so the nested stack does not close to one mass from the end or from above.", "Die zwei Sicheln unterscheiden sich in der Farbe, sodass der Stapel weder vom Ende noch von oben zu einer Masse schliesst."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    f.slab("bearer-a", BA, [(.26, 0), (.34, 0), (.34, .08), (.26, .08)], -.34, .26, MU, WOOD, order(-.34, .34, .08))
    f.slab("bearer-b", BB_, [(2.66, 0), (2.74, 0), (2.74, .08), (2.66, .08)], -.34, .26, MU, WOOD, order(-.34, 2.74, .08))
    sweep(f, "stack", BU, arc(0, .158, .078, .078, 180, 360, 5) + [(.078, .2), (-.078, .2)], 0, 3.0, TE, ZINC, order(-.078, 3.0, .2))
    tube(f, "pipe-in-trough", BU, .2, 0, .044, 0, .5, 2.5, MU, ZINC, order(-.044, 2.5, .25), 8)
    tube(f, "pipe-beside", BU, .13, .13, .05, 0, .5, 2.5, MU, ZINC, order(.08, 2.5, .18), 8)
    sweep(f, "gutter", GU, arc(-.195, .162, .078, .078, 180, 360, 5) + [(-.117, .188), (-.273, .188)], 0, 3.0, TE, ZINC, order(-.273, 3.0, .188))
    for i, x0, x1 in [(1, .22, .3), (2, .3, .38), (3, 2.62, 2.7), (4, 2.7, 2.78)]:
        sweep(f, f"hook-{i}", f"hook-{i}", arc(-.195, .162, .082, .082, 180, 360, 5) + [(-.113, .241), (-.193, .241), (-.193, .192), (-.277, .192)], x0, x1, BB, STEEL, order(-.277, x1, .241))
    drawn = decisions(
        ("Pictogram: two teal half-round bars side by side, the stack with a mustard bar on top and a second beside, the lone gutter under two pairs of dark bracket blocks, on two mustard bearers.", "Piktogramm: zwei petrolfarbene Halbrundstäbe nebeneinander, der Stapel mit einem senfgelben Stab obenauf und einem zweiten daneben, die Einzelrinne unter zwei Paaren dunkler Halterklötze, auf zwei senfgelben Unterlegern."),
        ("Envelope 3.0 x 0.6 x 0.244 m, as the realistic 1:500 body: the stack is one half round of 156 mm closed at 120 mm height, the lone gutter one of 104 mm height; the pipes are solid bars of 88 and 100 mm, the upper one half sunk into the stack; each bracket is widened from 25 to 80 mm and its arm thickened to 80 mm, inwards, the pairs closed up into blocks of 160 mm.", "Hüllmass 3,0 x 0,6 x 0,244 m, wie der realistische Körper in 1:500: der Stapel ist ein Halbrund von 156 mm, bei 120 mm Höhe geschlossen, die Einzelrinne eines von 104 mm Höhe; die Rohre sind volle Stäbe von 88 und 100 mm, der obere zur Hälfte in den Stapel versenkt; jeder Rinnenhalter ist von 25 auf 80 mm verbreitert und sein Arm auf 80 mm verstärkt, nach innen, die Paare zu Klötzen von 160 mm geschlossen."),
        ("Against 1:200: both crescents are merged into one closed teal bar and the sawn end is given up; the troughs and pipes are no longer hollow, because a wall of the smallest feature leaves no opening; stop end, dent and tie are dropped; three inks remain.", "Gegenüber 1:200: beide Sicheln sind in einem geschlossenen petrolfarbenen Stab aufgegangen, das gesägte Ende ist aufgegeben; Rinnen und Rohre sind nicht mehr hohl, weil eine Wand von der Grösse des kleinsten Merkmals keine Öffnung lässt; Rinnenboden, Delle und Bindung entfallen; es bleiben drei Farben."),
        ("The hollows of troughs and pipes, the second ink of the stack, every trace of use.", "Die Höhlungen von Rinnen und Rohren, die zweite Farbe des Stapels, jede Gebrauchsspur."))
    modelled = decisions(
        ("The pictogram in the round: 10 unlit solids, the bundle still lifting with both pipes and each bracket still on its own bone.", "Das Piktogramm als Körper: 10 unbeleuchtete Volumen, das Bündel hebt weiterhin mit beiden Rohren ab und jeder Rinnenhalter bleibt an seinem Knochen."),
        ("Two extruded half rounds, two turned bars, four extruded bracket blocks with arm, two bearers of 80 mm.", "Zwei extrudierte Halbrunde, zwei gedrehte Stäbe, vier extrudierte Halterklötze mit Arm, zwei Unterleger von 80 mm."),
        ("Unlike the realistic block the pipe on the stack is its own mustard bar, so the stack reads as carrying a pipe from every side.", "Anders als der realistische Block ist das Rohr auf dem Stapel ein eigener senfgelber Stab, sodass der Stapel von jeder Seite als Träger eines Rohrs lesbar ist."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
