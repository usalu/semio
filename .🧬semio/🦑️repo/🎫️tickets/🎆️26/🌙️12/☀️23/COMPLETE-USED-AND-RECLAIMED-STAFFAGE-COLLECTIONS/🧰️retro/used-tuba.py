"""🎺️ Retro: used B flat tuba standing on its bell in the open gig bag beside its playing stand, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-tuba.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, blob, cross, decisions, pts, sub, turn, unit
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-tuba", "🪑️objects/used-tuba"
G, F, H, B, S = "bag", "flap", "tuba", "bell", "stand"
PAD, RUBBED, WEB, BUCKLE, BRASS, WORN, NICKEL, SILVER, STEEL = "nylon-padded", "nylon-worn", "webbing", "buckle-plastic", "brass-lacquer", "brass-worn", "nickel-silver", "silver-plate", "steel-coated"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used tuba: a burnt-orange gig bag with mustard gores and a teal lining, in it the mustard tuba with orange inner tubing, cream valves and guard and a hollow bell with an orange inside; beside it the playing stand with a teal foot and an orange cradle.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Tuba gezeichnet: ein gebranntoranger Gigbag mit senfgelben Keilen und petrolfarbenem Futter, darin die senfgelbe Tuba mit orangen Innenrohren, cremefarbenen Ventilen und Bogenschutz und einem hohlen Schallstück mit orangem Inneren; daneben der Spielständer mit petrolfarbenem Fuss und oranger Gabel."}


def rank(near, ahead, top):
    """🧭️ Paint order of a part: elevation by its near (lowest lateral) face, front by its forward face, plan by its top."""
    return (3 - near, ahead, top)


def bow(cx, cy, r, stations):
    """🌉️ Stations of an upright bow about (cx, cy) with centre radius r, each (degrees, tube radius, pulled in by a dent), in the plane of the big tubes."""
    return [(cx + (r - d) * math.cos(math.radians(a)), cy + (r - d) * math.sin(math.radians(a)), 0, t) for a, t, d in stations]


def pipe(f, id, bone, normal, stations, swatch, material, z, role="body"):
    """🪈️ A round tube through world points (x, y, z, radius) lying in the plane with the given normal, free of twist when it turns into the lateral axis."""
    out = []
    for i, (*p, r) in enumerate(stations):
        along = unit(sub(stations[min(i + 1, len(stations) - 1)][:3], stations[max(i - 1, 0)][:3]))
        out.append(f.section(bone, p, r, r, 2, normal, cross(along, normal)))
    f._loft(id, bone, out, swatch, material, z, role, kit.VIEWS, True, {})


def horn(f, shell, inside, throat, mouth):
    """🔔️ The hollow bell: outer flare with its own inside wall, an orange skin behind the rim and a dark funnel below it; drawn as the filled flare, from above with mouth and throat as rings."""
    outer, inner = shell
    f.turned("bell", B, [(outer[0][0], 0)] + outer + [(outer[-1][0], 0)], MU, BRASS, (2.90, -.005, .05), d3=False)
    f.turned("bell", B, outer + inner, MU, BRASS, 0, views=())
    f.turned("bell-mouth", B, [(.9502, 0), (.9502, mouth[0]), (.952, mouth[0]), (.952, 0)], OR, BRASS, .052, views=("plan",), d3=False)
    f.turned("bell-mouth", B, inside, OR, BRASS, 0, views=())
    f.turned("bell-throat", B, [(.953, 0), (.953, mouth[1]), (.954, mouth[1]), (.954, 0)], BB, BRASS, .054, views=("plan",), d3=False)
    f.turned("bell-throat", B, throat, BB, BRASS, 0, views=())


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    for tag, ink, near, ahead, top, quad in [
        ("floor", OR, -.215, .285, .02, [(.285, 0), (-.24, 0), (-.218, .02), (.263, .02)]),
        ("bell-side", OR, -.215, -.218, .21, [(-.24, 0), (-.24, .21), (-.218, .214), (-.218, .02)]),
        ("shoulder", MU, -.215, -.083, .494, [(-.24, .21), (-.105, .49), (-.083, .494), (-.218, .214)]),
        ("stack-side", OR, -.215, -.083, .9, [(-.105, .49), (-.105, .89), (-.083, .885), (-.083, .494)]),
        ("gore-left", MU, -.215, -.02, .994, [(-.105, .89), (-.035, .995), (-.023, .975), (-.083, .885)]),
        ("top", OR, -.215, .207, .995, [(-.035, .995), (.205, .995), (.196, .975), (-.023, .975)]),
        ("gore-right", MU, -.215, .284, .993, [(.205, .995), (.285, .915), (.263, .906), (.196, .975)]),
        ("handle-side", OR, -.215, .285, .915, [(.285, 0), (.285, .915), (.263, .906), (.263, .02)])]:
        f.slab(f"gusset-{tag}", G, quad, -.215, .215, ink, PAD, rank(near, ahead, top))
    f.slab("back-panel", G, [(.285, 0), (-.24, 0), (-.24, .21), (-.105, .49), (-.105, .89), (-.035, .995), (.205, .995), (.285, .915)], .215, .235, OR, PAD, rank(.215, .285, .995))
    f.slab("lining", G, [(.263, .02), (-.218, .02), (-.218, .214), (-.083, .494), (-.083, .885), (-.023, .975), (.196, .975), (.263, .906)], .207, .215, TE, PAD, rank(.207, .263, .975))
    f.path("handle", G, [(.284, .428, 0, .009), (.311, .452, 0, .0125), (.312, .5, 0, .013), (.311, .548, 0, .0125), (.284, .572, 0, .009)], BB, WEB, rank(-.013, .325, .585))
    for tag, x in [("1", -.02), ("2", .12)]:
        f.slab(f"strap-{tag}", G, [(x - .02, .2), (x + .02, .2), (x + .028, .88), (x - .028, .88)], .235, .243, BB, WEB, rank(.235, x + .028, .88))
        f.slab(f"buckle-{tag}", G, [(x - .024, .3), (x + .024, .3), (x + .031, .345), (x - .031, .345)], .243, .251, MU, BUCKLE, rank(.243, x + .031, .345))
    f.slab("pocket-wall-near", G, [(-.181, .56), (-.105, .56), (-.105, .65), (-.185, .65)], -.07, -.064, TE, PAD, rank(-.07, -.105, .65))
    f.slab("pocket-wall-far", G, [(-.181, .56), (-.105, .56), (-.105, .65), (-.185, .65)], .064, .07, TE, PAD, rank(.064, -.105, .65))
    f.slab("pocket-wall-end", G, [(-.181, .56), (-.175, .56), (-.179, .65), (-.185, .65)], -.064, .064, TE, PAD, rank(-.064, -.175, .65))
    f.slab("pocket-bottom", G, [(-.175, .56), (-.105, .56), (-.105, .566), (-.175, .566)], -.064, .064, TE, PAD, rank(-.064, -.105, .566))
    f.run("repair-patch", G, [(.284, .19, .072, .072, 9), (.288, .19, .067, .067, 9)], MU, RUBBED, rank(-.112, .288, .262), zc=-.04)
    f.slab("base-scuff", G, [(-.21, 0), (.25, 0), (.236, .05), (.1, .062), (-.06, .044), (-.19, .06)], .235, .238, CR, RUBBED, rank(.235, .25, .062), role="detail")
    f.board("flap", F, [(.285, 0), (.285, .895), (.205, .975), (-.035, .975), (-.105, .87), (-.105, .47), (-.24, .19), (-.24, 0)], .008, .02, OR, PAD, rank(-1.19, .285, .012))
    f.board("flap-lining", F, [(.269, .012), (.269, .888), (.198, .959), (-.027, .959), (-.089, .865), (-.089, .466), (-.224, .186), (-.224, .012)], 0, .008, TE, PAD, rank(-1.174, .269, .02))
    f.board("plush-pressed", F, [(-.17, .1), (.17, .1), (.118, .16), (.082, .25), (.066, .4), (.06, .72), (.03, .765), (-.03, .765), (-.06, .72), (-.066, .4), (-.082, .25), (-.118, .16)], -.0025, 0, OR, RUBBED, rank(-.98, .17, .0225))

    horn(f, ([(.355, .056), (.48, .061), (.6, .067), (.7, .077), (.78, .093), (.84, .114), (.885, .14), (.92, .173), (.94, .2), (.947, .213), (.95, .213)], [(.95, .204), (.93, .176), (.905, .147), (.87, .119), (.825, .096), (.765, .077), (.69, .064), (.58, .055), (.355, .046)]),
         [(.95, .204), (.93, .176), (.905, .147), (.88, .127), (.88, .123), (.905, .143), (.93, .172), (.95, .2)],
         [(.88, .127), (.87, .119), (.825, .096), (.765, .077), (.69, .064), (.58, .055), (.572, 0), (.58, 0), (.588, .05), (.69, .059), (.765, .072), (.825, .091), (.87, .114), (.88, .122)], (.2, .123))
    f.turned("bell-rim-wear", B, [(.908, .16), (.908, .1625), (.92, .1755), (.94, .2025), (.945, .2125), (.945, .206), (.938, .194), (.92, .17)], OR, WORN, (2.905, -.004, .051))
    f.path("bell-stack", H, [(0, .6, 0, .056), (0, .7, 0, .0562), (0, .8125, 0, .0565)], MU, BRASS, (2.91, 0, .51))
    f.path("bottom-bow", H, bow(.105, .8125, .105, [(180, .0565, 0), (160, .0555, 0), (140, .0545, 0), (120, .0535, 0), (100, .0525, 0), (84, .0515, 0)]), MU, BRASS, (2.92, .105, .5))
    f.path("bow-guard", H, bow(.105, .8125, .105, [(88, .0535, 0), (74, .053, 0), (62, .048, .005), (48, .044, .009), (34, .047, .005), (22, .0505, 0), (6, .0495, 0)]), CR, NICKEL, (2.925, .212, .501), role="detail")
    f.orb("bow-dent", H, (.169, .883, -.041), (.034, .017, .007), OR, WORN, (2.93, .213, .502), rotation=turn("z", -42))
    f.path("outer-branch", H, [(.21, .82, 0, .047), (.21, .65, 0, .0445), (.21, .45, 0, .041), (.21, .279, 0, .037)], MU, BRASS, (2.921, .21, .52))
    f.path("outer-branch-wear", H, [(.21, .54, 0, .0448), (.21, .36, 0, .0412)], OR, WORN, (2.926, .211, .521))
    f.path("top-bow", H, [(.21, .285, 0, .037), (.2075, .262, 0, .037), (.196, .245, 0, .0365), (.18, .235, 0, .036), (.1625, .2315, 0, .0355), (.145, .235, 0, .035), (.129, .245, 0, .034), (.1175, .262, 0, .0335), (.115, .285, 0, .033)], OR, BRASS, (2.918, .205, .55))
    f.path("inner-branch", H, [(.115, .279, 0, .033), (.115, .45, 0, .031), (.115, .6, 0, .0285)], OR, BRASS, (2.917, .11, .53))
    pipe(f, "cross-bow", H, (1, 0, 0), [(.115, .59, 0, .028), (.115, .612, -.007, .028), (.115, .629, -.024, .027), (.115, .636, -.0475, .026), (.115, .629, -.071, .025), (.115, .612, -.088, .0245), (.115, .585, -.095, .024)], MU, BRASS, (3.0, .139, .531))
    f.path("front-branch", H, [(.115, .6, -.095, .024), (.115, .53, -.095, .019), (.115, .445, -.095, .014)], MU, BRASS, (3.001, .14, .532))
    f.path("main-crook", "main-slide", [(.115, .485, -.095, .012), (.115, .449, -.095, .0125), (.1253, .4243, -.095, .0125), (.15, .414, -.095, .0125), (.1747, .4243, -.095, .0125), (.185, .449, -.095, .0125), (.185, .485, -.095, .012)], OR, BRASS, (3.004, .15, .47))
    for tag, x in [("in", .115), ("out", .185)]:
        f.path(f"main-stocking-{tag}", H, [(x, .455, -.095, .0155), (x, .49, -.095, .0155)], CR, NICKEL, (3.006, .218, .533), role="detail")
    f.path("return-and-small-bow", H, [(.185, .47, -.095, .012), (.185, .694, -.095, .0115), (.1757, .729, -.095, .0115), (.15, .7546, -.095, .011), (.115, .764, -.095, .011), (.08, .7546, -.095, .011), (.0543, .729, -.095, .0107), (.045, .68, -.095, .0105)], OR, BRASS, (3.003, .216, .5))
    f.path("valve-line", H, [(.045, .438, -.095, .0125), (.045, .692, -.095, .0125)], BB, NICKEL, (3.005, .02, .511))
    pipe(f, "leadpipe", H, (0, 1, 0), [(.08, .369, -.095, .0085), (.13, .369, -.095, .0085), (.152, .369, -.086, .0085), (.163, .369, -.062, .009), (.163, .369, .03, .0092), (.163, .369, .124, .0095)], MU, BRASS, (3.007, .16, .534))
    f.path("leadpipe-front", H, [(.045, .45, -.095, .011), (.045, .402, -.095, .0105), (.0545, .379, -.095, .01), (.082, .369, -.095, .0095)], OR, BRASS, (3.008, .06, .535))
    f.path("leadpipe-wear", H, [(.163, .369, .04, .0112), (.163, .369, .086, .0112)], OR, WORN, (2.89, .161, .536))
    f.path("receiver", H, [(.163, .369, .09, .013), (.163, .369, .127, .013)], CR, NICKEL, (2.889, .162, .537), role="detail")
    for i, y in enumerate([.549, .409]):
        f.path(f"bell-brace-{i + 1}", H, [(.045, y, 0, .005), (.1, y, 0, .005)], CR, NICKEL, (2.912, .009, .52 + .001 * i), role="detail")
    for tag, x, y, r, a in [("bell", 0, .612, .0595, .001), ("bow-bell", 0, .8125, .0595, .106), ("bow-outer", .21, .8125, .0495, .214), ("top-outer", .21, .279, .0395, .2115), ("top-inner", .115, .279, .0355, .206)]:
        f.path(f"ferrule-{tag}", H, [(x, y - .008, 0, r), (x, y + .008, 0, r)], CR, NICKEL, (2.927, a, .552), role="detail")
    for i, (x, y, skew) in enumerate([(-.039, .499, .03), (-.014, .554, .002), (-.049, .609, -.027), (-.049, .664, -.055)]):
        n = i + 1
        f.path(f"crook-{n}", f"slide-{n}", [(x + .046, y - .014, -.095, .0095), (x, y - .014, -.095, .0105), (x - .01, y - .01, -.095, .0108), (x - .014, y, -.095, .011), (x - .01, y + .01, -.095, .0108), (x, y + .014, -.095, .0105), (x + .046, y + .014, -.095, .0095)], OR, BRASS, (3.01, -.03, .44))
        f.path(f"stub-{n}", H, [(x + .024, y, -.095, .021), (.04, y, -.095, .021)], CR, NICKEL, (3.011, .01, .512), role="detail", n=5)
        f.turned(f"casing-{n}", f"valve-{n}", [(-.038, 0), (-.038, .014), (-.034, .02), (-.029, .0245), (.027, .0245), (.031, .018), (.031, 0)], CR, NICKEL, (3.02, .045, .45), role="detail")
        f.turned(f"bearing-{n}", f"valve-{n}", [(.031, 0), (.031, .017), (.0335, .0155), (.0335, 0)], MU, NICKEL, (3.021, .046, .451))
        f.board(f"stop-arm-{n}", f"rotor-{n}", [(.0012, -.008), (.0062, -.008), (.0062, .024), (.0012, .024)], -.0055, .0055, BB, NICKEL, (3.022, .047, .452))
        f.board(f"lever-{n}", f"lever-{n}", [(-.077, -.0105), (-.036, -.0105), (-.024, -.0045), (.012, -.0035), (.046, skew - .004), (.046, skew + .004), (.008, .0045), (-.024, .0045), (-.036, .0105), (-.077, .0105)], -.002, .0045, CR, NICKEL, (3.05, .131, .46), role="detail")
    f.path("lever-rod", H, [(.115, .505, -.131, .004), (.115, .631, -.131, .004)], BB, NICKEL, (3.04, .13, .538), slender=True)
    for i, y in enumerate([.515, .62]):
        f.path(f"rod-post-{i + 1}", H, [(.115, y, -.13, .004), (.115, y, -.1, .005)], BB, NICKEL, (3.039, .1295, .539 + .001 * i))
    f.turned("mouthpiece", "mouthpiece", [(0, 0), (0, .006), (.03, .007), (.05, .0105), (.066, .019), (.077, .0235), (.085, .0225), (.085, 0)], CR, SILVER, rank(-.045, -.121, .611), role="detail")
    f.turned("stand-base", S, [(0, 0), (0, .14), (.01, .14), (.018, .126), (.022, .034), (.046, .02), (.046, 0)], TE, STEEL, rank(-.063, -.52, .046))
    f.turned("stand-column", S, [(.03, 0), (.03, .0175), (.33, .013), (.33, 0)], BB, STEEL, rank(.06, -.643, .33))
    f.turned("stand-rod", S, [(.33, 0), (.33, .0105), (.58, .009), (.58, 0)], BB, STEEL, rank(.067, -.65, .579))
    f.turned("stand-clamp", S, [(.32, 0), (.32, .0175), (.327, .021), (.347, .021), (.354, .015), (.354, 0)], MU, STEEL, rank(.056, -.639, .354))
    f.path("stand-screw", S, [(-.676, .337, .077, .005), (-.695, .337, .077, .008), (-.707, .337, .077, .009)], OR, STEEL, rank(.068, -.67, .346))
    f.slab("stand-cradle", S, [(-.73, .646), (-.725, .606), (-.703, .576), (-.617, .576), (-.595, .606), (-.59, .646), (-.603, .648), (-.608, .614), (-.624, .588), (-.696, .588), (-.712, .614), (-.717, .648)], .037, .117, OR, STEEL, rank(.037, -.59, .648))
    drawn = decisions(
        ("The open gig bag as a cut-out of 20 mm on paper: a burnt-orange frame with three mustard gores and a teal lining, in it the tuba on its bell, a broad mustard flare and a fat mustard U with a cream guard, orange inner tubing, four cream valve drums with mustard faces and a fan of four cream levers; the flap lies in front with its teal plush, the playing stand stands beside it.", "Der offene Gigbag als Scherenschnitt von 20 mm auf dem Papier: ein gebranntoranger Rahmen mit drei senfgelben Keilen und petrolfarbenem Futter, darin die Tuba auf dem Schallstück, ein breiter senfgelber Trichter und ein dickes senfgelbes U mit cremefarbenem Bogenschutz, orange Innenrohre, vier cremefarbene Ventiltrommeln mit senfgelben Deckeln und ein Fächer aus vier cremefarbenen Hebeln; die Klappe liegt mit petrolfarbenem Plüsch davor, der Spielständer steht daneben."),
        ("Envelope kept at 1.125 x 1.441 x 0.995 m. The bag walls are 22 mm, the right shoulder is cut 80 mm deep; the big tubes taper from 113 to 57 mm, the front branch from 48 to 28 mm; straps and buckles are wedges, the column of the stand tapers from 35 to 18 mm; levers are 21 mm wide; pen 0.13 mm.", "Hüllmass 1,125 x 1,441 x 0,995 m gehalten. Die Taschenwände sind 22 mm stark, die rechte Schulter ist 80 mm tief geschnitten; die grossen Rohre verjüngen sich von 113 auf 57 mm, der vordere Ast von 48 auf 28 mm; Gurte und Schnallen sind Keile, die Säule des Ständers verjüngt sich von 35 auf 18 mm; die Hebel sind 21 mm breit; Stift 0,13 mm."),
        ("Return tube and small bow are one tube, the two stubs of a valve one cream block, cap and casing one drum, hub and stop arm one dark bar. From above the bell shows an orange mouth and a dark throat as two rings. Traces of use: the dent in the bottom bow bends the cream guard by 17 mm and carries an orange kidney, bare brass as orange bands on the bell rim, the outer branch and the leadpipe, a mustard patch on the handle side, a cream scuff along the base of the back, the pressed plush as the orange ghost of the tuba on the flap.", "Rücklaufrohr und kleiner Bogen sind ein Rohr, die zwei Stutzen eines Ventils ein cremefarbener Block, Deckel und Gehäuse eine Trommel, Nabe und Anschlagflügel ein dunkler Stab. Von oben zeigt das Schallstück eine orange Mündung und einen dunklen Schlund als zwei Ringe. Gebrauchsspuren: die Delle im Unterbogen biegt den cremefarbenen Schutz um 17 mm und trägt eine orange Niere, blankes Messing als orange Bänder an Schallstückrand, äusserem Ast und Mundrohr, ein senfgelber Flicken auf der Griffseite, ein cremefarbener Streifen am Fuss der Rückwand, der gepresste Plüsch als oranger Schatten der Tuba auf der Klappe."),
        ("Rim bead, leadpipe brace, valve hubs and rear caps as parts of their own, zip and seams.", "Randwulst, Mundrohrstütze, Naben und hintere Ventildeckel als eigene Teile, Reissverschluss und Nähte."))
    modelled = decisions(
        ("The same cut-out in the round: 88 unlit solids on bag, flap, tuba, bell, slides, valves, rotors, levers, mouthpiece and stand.", "Derselbe Scherenschnitt als Körper: 88 unbeleuchtete Volumen an Tasche, Klappe, Tuba, Schallstück, Zügen, Ventilen, Wechseln, Hebeln, Mundstück und Ständer."),
        ("Tubes are round lofts with the tapers of the drawing, bell, valves, mouthpiece and stand lathe work, bag, flap, levers and cradle extruded plates.", "Rohre sind runde Lofts mit den Verjüngungen der Zeichnung, Schallstück, Ventile, Mundstück und Ständer Drehteile, Tasche, Klappe, Hebel und Gabel extrudierte Platten."),
        ("Bag and pocket are hollow, made of single walls; the bell is a hollow shell 9 to 15 mm thick with an orange skin behind the rim and a dark funnel down to 0.37 m; wear bands are sleeves 1 to 3 mm proud, patch and scuff plates 3 mm proud.", "Tasche und Zubehörtasche sind hohl, aus einzelnen Wänden; das Schallstück ist eine hohle Schale von 9 bis 15 mm mit oranger Haut hinter dem Rand und dunklem Trichter bis in 0,37 m Tiefe; blanke Bänder sind Hülsen, 1 bis 3 mm vorstehend, Flicken und Schürfstreifen 3 mm vorstehende Platten."),
        ("The tubes other than the bell are closed; brace, bead, zip and seams have no solid.", "Die Rohre ausser dem Schallstück sind geschlossen; Stütze, Wulst, Reissverschluss und Nähte haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    for tag, ink, ahead, top, quad in [
        ("floor", OR, .285, .022, [(.285, 0), (-.24, 0), (-.215, .022), (.261, .022)]),
        ("bell-side", OR, -.215, .2, [(-.24, 0), (-.24, .2), (-.215, .205), (-.215, .022)]),
        ("shoulder", MU, -.08, .485, [(-.24, .2), (-.105, .48), (-.08, .485), (-.215, .205)]),
        ("stack-side", OR, -.08, .88, [(-.105, .48), (-.105, .88), (-.08, .875), (-.08, .485)]),
        ("gore-left", MU, -.018, .994, [(-.105, .88), (-.03, .995), (-.018, .974), (-.08, .875)]),
        ("top", OR, .2, .995, [(-.03, .995), (.2, .995), (.191, .974), (-.018, .974)]),
        ("gore-right", MU, .284, .993, [(.2, .995), (.285, .91), (.261, .902), (.191, .974)]),
        ("handle-side", OR, .285, .91, [(.285, 0), (.285, .91), (.261, .902), (.261, .022)])]:
        f.slab(f"gusset-{tag}", G, quad, -.215, .213, ink, PAD, rank(-.215, ahead, top))
    f.slab("back-panel", G, [(.285, 0), (-.24, 0), (-.24, .2), (-.105, .48), (-.105, .88), (-.03, .995), (.2, .995), (.285, .91)], .213, .235, OR, PAD, rank(.213, .285, .995))
    f.slab("lining", G, [(.261, .022), (-.215, .022), (-.215, .205), (-.08, .485), (-.08, .875), (-.018, .974), (.191, .974), (.261, .902)], .2, .213, TE, PAD, rank(.2, .261, .974))
    f.path("handle", G, [(.282, .43, 0, .013), (.31, .46, 0, .015), (.31, .54, 0, .015), (.282, .57, 0, .013)], BB, WEB, rank(-.015, .325, .585), n=4)
    for tag, x in [("1", -.02), ("2", .12)]:
        f.slab(f"strap-{tag}", G, [(x - .022, .2), (x + .022, .2), (x + .03, .88), (x - .03, .88)], .235, .25, BB, WEB, rank(.235, x + .03, .88))
    f.slab("pocket-wall-near", G, [(-.18, .555), (-.105, .555), (-.105, .65), (-.185, .65)], -.07, -.055, TE, PAD, rank(-.07, -.105, .65))
    f.slab("pocket-wall-far", G, [(-.18, .555), (-.105, .555), (-.105, .65), (-.185, .65)], .055, .07, TE, PAD, rank(.055, -.105, .65))
    f.slab("pocket-wall-end", G, [(-.18, .555), (-.17, .555), (-.174, .65), (-.185, .65)], -.055, .055, TE, PAD, rank(-.055, -.17, .65))
    f.slab("pocket-bottom", G, [(-.17, .555), (-.105, .555), (-.105, .566), (-.17, .566)], -.055, .055, TE, PAD, rank(-.055, -.105, .566))
    f.run("repair-patch", G, [(.284, .19, .075, .075, 10), (.29, .19, .075, .075, 10)], MU, RUBBED, rank(-.115, .29, .265), zc=-.04)
    f.slab("base-scuff", G, [(-.21, 0), (.25, 0), (.235, .065), (-.03, .045), (-.19, .065)], .235, .24, CR, RUBBED, rank(.235, .25, .065), role="detail")
    f.board("flap", F, [(.285, 0), (.285, .89), (.2, .975), (-.03, .975), (-.105, .86), (-.105, .46), (-.24, .18), (-.24, 0)], .006, .02, OR, PAD, rank(-1.19, .285, .014))
    f.board("flap-lining", F, [(.262, .02), (.262, .88), (.19, .952), (-.018, .952), (-.082, .853), (-.082, .455), (-.217, .175), (-.217, .02)], 0, .006, TE, PAD, rank(-1.17, .262, .02))
    f.board("plush-pressed", F, [(-.17, .11), (.17, .11), (.09, .24), (.062, .42), (.055, .74), (-.055, .74), (-.062, .42), (-.09, .24)], -.004, 0, OR, RUBBED, rank(-.955, .17, .024))

    horn(f, ([(.355, .057), (.6, .067), (.76, .087), (.85, .118), (.915, .168), (.947, .213), (.95, .213)], [(.95, .2), (.92, .16), (.86, .11), (.77, .077), (.6, .054), (.355, .044)]),
         [(.95, .2), (.92, .16), (.875, .1225), (.875, .1165), (.92, .154), (.95, .194)],
         [(.875, .1225), (.86, .11), (.77, .077), (.6, .054), (.59, 0), (.6, 0), (.61, .048), (.77, .07), (.86, .103), (.875, .1155)], (.196, .117))
    f.turned("bell-rim-wear", B, [(.9, .148), (.9, .161), (.915, .172), (.945, .2125), (.945, .199), (.92, .162)], OR, WORN, (2.905, -.004, .051))
    f.path("stack-and-bow", H, [(0, .59, 0, .057)] + bow(.105, .8125, .105, [(180, .0565, 0), (150, .055, 0), (118, .0535, 0), (85, .052, 0)]), MU, BRASS, (2.91, 0, .5))
    f.path("bow-guard", H, bow(.105, .8125, .105, [(90, .0545, 0), (70, .052, .002), (47, .041, .014), (25, .0495, .002), (4, .05, 0)]), CR, NICKEL, (2.925, .212, .501), role="detail")
    f.path("outer-branch", H, [(.21, .82, 0, .047), (.21, .55, 0, .043), (.21, .279, 0, .037)], MU, BRASS, (2.921, .21, .52))
    f.path("outer-branch-wear", H, [(.21, .54, 0, .0465), (.21, .36, 0, .0425)], OR, WORN, (2.926, .211, .521))
    f.path("top-bow-and-inner-branch", H, [(.21, .3, 0, .037), (.21, .275, 0, .037), (.196, .245, 0, .0365), (.1625, .2315, 0, .0355), (.129, .245, 0, .034), (.115, .275, 0, .033), (.115, .6, 0, .0285)], OR, BRASS, (2.918, .205, .55))
    f.path("ferrule-bell", H, [(0, .598, 0, .062), (0, .628, 0, .062)], CR, NICKEL, (2.927, .001, .552), role="detail")
    f.path("ferrule-top", H, [(.21, .27, 0, .041), (.21, .3, 0, .041)], CR, NICKEL, (2.928, .2115, .553), role="detail")
    pipe(f, "cross-and-front-branch", H, (1, 0, 0), [(.115, .59, 0, .028), (.115, .622, -.014, .028), (.115, .636, -.0475, .026), (.115, .622, -.081, .025), (.115, .585, -.095, .024), (.115, .46, -.095, .016)], MU, BRASS, (3.0, .14, .531))
    f.path("main-crook", "main-slide", [(.115, .5, -.095, .015), (.115, .449, -.095, .015), (.1253, .4243, -.095, .015), (.15, .414, -.095, .015), (.1747, .4243, -.095, .015), (.185, .449, -.095, .015), (.185, .5, -.095, .015)], OR, BRASS, (3.004, .15, .47))
    f.path("return-and-small-bow", H, [(.185, .47, -.095, .0145), (.185, .694, -.095, .0145), (.165, .744, -.095, .0145), (.115, .762, -.095, .014), (.065, .744, -.095, .0135), (.045, .68, -.095, .0135)], OR, BRASS, (3.003, .216, .54))
    f.path("valve-line", H, [(.045, .44, -.095, .014), (.045, .692, -.095, .014)], BB, NICKEL, (3.005, .02, .511))
    pipe(f, "leadpipe", H, (0, 1, 0), [(.07, .369, -.095, .011), (.135, .369, -.095, .011), (.158, .369, -.075, .011), (.163, .369, -.04, .011), (.163, .369, .1, .011)], MU, BRASS, (3.007, .16, .534))
    f.path("leadpipe-front", H, [(.045, .455, -.095, .013), (.045, .4, -.095, .013), (.058, .377, -.095, .012), (.09, .369, -.095, .012)], OR, BRASS, (3.008, .06, .535))
    f.path("receiver", H, [(.163, .369, .085, .016), (.163, .369, .127, .016)], CR, NICKEL, (2.889, .162, .537), role="detail")
    for i, (x, y, skew) in enumerate([(-.039, .499, .03), (-.014, .554, .002), (-.049, .609, -.027), (-.049, .664, -.055)]):
        n = i + 1
        f.run(f"crook-{n}", f"slide-{n}", [(x - .025, y, .014, .011, 3), (x - .017, y, .021, .012, 4), (.03, y, .023, .012, 5)], OR, BRASS, (3.01, -.03, .44), zc=-.095)
        f.turned(f"casing-{n}", f"valve-{n}", [(-.038, 0), (-.038, .018), (-.03, .0255), (.026, .0255), (.031, .019), (.031, 0)], CR, NICKEL, (3.02, .045, .45), role="detail")
        f.board(f"stop-arm-{n}", f"rotor-{n}", [(0, -.012), (.008, -.012), (.008, .026), (0, .026)], -.008, .008, BB, NICKEL, (3.022, .047, .452))
        f.board(f"lever-{n}", f"lever-{n}", [(-.076, -.0105), (-.03, -.0105), (.044, skew - .007), (.044, skew + .007), (-.03, .0105), (-.076, .0105)], -.002, .006, CR, NICKEL, (3.05, .131, .46), role="detail")
    f.turned("mouthpiece", "mouthpiece", [(0, 0), (0, .01), (.045, .011), (.07, .0235), (.085, .0235), (.085, 0)], CR, SILVER, rank(-.045, -.121, .611), role="detail")
    f.turned("stand-base", S, [(0, 0), (0, .14), (.014, .14), (.024, .1), (.03, .024), (.03, 0)], TE, STEEL, rank(-.063, -.52, .03))
    f.turned("stand-column", S, [(.02, 0), (.02, .02), (.34, .0145), (.58, .012), (.58, 0)], BB, STEEL, rank(.057, -.64, .575))
    f.turned("stand-clamp", S, [(.315, 0), (.315, .02), (.325, .026), (.347, .026), (.357, .018), (.357, 0)], MU, STEEL, rank(.051, -.634, .357))
    f.slab("stand-cradle", S, [(-.733, .648), (-.72, .59), (-.7, .568), (-.62, .568), (-.6, .59), (-.587, .648), (-.605, .648), (-.622, .588), (-.698, .588), (-.715, .648)], .037, .117, OR, STEEL, rank(.037, -.587, .648))
    drawn = decisions(
        ("The gig bag as a poster of 10 mm: orange frame with mustard gores, teal lining, the mustard tuba on its bell with a cream guard at the top, one orange inner loop, four cream drums with dark bars and a cream lever fan, four orange slide tongues; flap with the orange ghost of the tuba in front, the stand beside it.", "Der Gigbag als Plakat von 10 mm: oranger Rahmen mit senfgelben Keilen, petrolfarbenes Futter, die senfgelbe Tuba auf dem Schallstück mit cremefarbenem Schutz oben, eine orange Innenschleife, vier cremefarbene Trommeln mit dunklen Stäben und einem cremefarbenen Hebelfächer, vier orange Zugzungen; davor die Klappe mit dem orangen Schatten der Tuba, daneben der Ständer."),
        ("Envelope kept. Thickened so that they print: bag walls to 25 mm, small tubing from 21 to 28 mm, leadpipe from 17 to 22 mm, pocket walls to 11 and 15 mm, lever arms to 14 mm, straps to 15 mm, the rod of the stand to 24 mm; pen 0.1 mm.", "Hüllmass gehalten. Verstärkt, damit sie drucken: Taschenwände auf 25 mm, dünne Rohre von 21 auf 28 mm, Mundrohr von 17 auf 22 mm, Wände der Zubehörtasche auf 11 und 15 mm, Hebelarme auf 14 mm, Gurte auf 15 mm, die Stange des Ständers auf 24 mm; Stift 0,1 mm."),
        ("Merged against 1:50: stack with bottom bow, top bow with inner branch, cross bow with front branch, column with rod; each slide is one tongue without a slit, each valve one drum. Of five ferrules two stay, of four bare bands the ones on bell rim and outer branch. The dent flattens the cream guard by 24 mm; patch, scuff and pressed plush are kept as straight cuts.", "Gegenüber 1:50 verschmolzen: Konus mit Unterbogen, Oberbogen mit innerem Ast, Querbogen mit vorderem Ast, Säule mit Stange; jeder Zug ist eine Zunge ohne Schlitz, jedes Ventil eine Trommel. Von fünf Zwingen bleiben zwei, von vier blanken Bändern die an Schallstückrand und äusserem Ast. Die Delle flacht den cremefarbenen Schutz um 24 mm ab; Flicken, Schürfstreifen und gepresster Plüsch bleiben als gerade Schnitte."),
        ("Buckles, main slide stockings, valve faces, slide stubs, lever rod and posts, bell braces, dent kidney, leadpipe band, clamp screw.", "Schnallen, Hülsen des Hauptstimmzugs, Ventildeckel, Zugstutzen, Hebelachse und Pfosten, Schallstückstützen, Dellenniere, Band am Mundrohr, Klemmschraube."))
    modelled = decisions(
        ("61 unlit solids in the inks of the drawing on the same bones; stop arms, levers, slides and main slide keep their own.", "61 unbeleuchtete Volumen in den Farben der Zeichnung an denselben Knochen; Anschlagflügel, Hebel, Züge und Hauptstimmzug behalten je ihren."),
        ("Tubes are round lofts of at least 22 mm, slide tongues rounded lofts, bell, drums, mouthpiece and stand lathe work, walls, flap, levers and cradle plates.", "Rohre sind runde Lofts von mindestens 22 mm, Zugzungen gerundete Lofts, Schallstück, Trommeln, Mundstück und Ständer Drehteile, Wände, Klappe, Hebel und Gabel Platten."),
        ("Bag and pocket are hollow; the bell is a hollow shell 13 mm thick with an orange skin and a dark funnel down to 0.35 m; patch, scuff and plush are plates 4 to 6 mm proud.", "Tasche und Zubehörtasche sind hohl; das Schallstück ist eine hohle Schale von 13 mm mit oranger Haut und dunklem Trichter bis in 0,35 m Tiefe; Flicken, Schürfstreifen und Plüsch sind 4 bis 6 mm vorstehende Platten."),
        ("Everything the drawing omits; the tubes other than the bell are closed.", "Alles, was die Zeichnung weglässt; die Rohre ausser dem Schallstück sind geschlossen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    f.slab("gusset-floor", G, [(.285, 0), (-.24, 0), (-.204, .024), (.25, .024)], -.215, .2, OR, PAD, rank(-.215, .285, .024))
    f.slab("gusset-bell-side", G, [(-.24, 0), (-.24, .19), (-.105, .47), (-.105, .87), (-.072, .86), (-.072, .478), (-.204, .2), (-.204, .024)], -.215, .2, OR, PAD, rank(-.215, -.072, .87))
    f.slab("gusset-cap", G, [(-.105, .87), (-.025, .995), (.195, .995), (.285, .905), (.25, .89), (.182, .97), (-.008, .97), (-.072, .86)], -.215, .2, MU, PAD, rank(-.215, .284, .995))
    f.slab("gusset-handle-side", G, [(.285, 0), (.285, .905), (.25, .89), (.25, .024)], -.215, .2, OR, PAD, rank(-.215, .285, .905))
    f.slab("back-panel", G, [(.285, 0), (-.24, 0), (-.24, .19), (-.105, .47), (-.105, .87), (-.025, .995), (.195, .995), (.285, .905)], .2, .235, OR, PAD, rank(.2, .285, .994))
    f.slab("lining", G, [(.25, .024), (-.204, .024), (-.204, .2), (-.072, .478), (-.072, .86), (-.008, .97), (.182, .97), (.25, .89)], .185, .2, TE, PAD, rank(.185, .25, .97))
    f.run("handle", G, [(.28, .5, .075, .018, 8), (.32, .5, .055, .018, 8)], BB, WEB, rank(-.018, .32, .575))
    f.slab("strap-1", G, [(-.045, .2), (.005, .2), (.01, .88), (-.05, .88)], .235, .245, BB, WEB, rank(.235, .01, .88))
    f.slab("strap-2", G, [(.095, .2), (.145, .2), (.15, .88), (.09, .88)], .235, .245, BB, WEB, rank(.235, .15, .88))
    f.slab("pocket-wall-near", G, [(-.178, .55), (-.105, .55), (-.105, .65), (-.185, .65)], -.07, -.05, TE, PAD, rank(-.07, -.105, .65))
    f.slab("pocket-wall-far", G, [(-.178, .55), (-.105, .55), (-.105, .65), (-.185, .65)], .05, .07, TE, PAD, rank(.05, -.105, .65))
    f.slab("pocket-tray", G, [(-.178, .55), (-.105, .55), (-.105, .565), (-.168, .565), (-.172, .65), (-.185, .65)], -.05, .05, TE, PAD, rank(-.05, -.105, .649))
    f.run("repair-patch", G, [(.284, .19, .08, .08, 10), (.293, .19, .08, .08, 10)], MU, RUBBED, rank(-.12, .293, .27), zc=-.04)
    f.board("flap", F, [(.285, 0), (.285, .885), (.195, .975), (-.025, .975), (-.105, .85), (-.105, .45), (-.24, .17), (-.24, 0)], .007, .02, OR, PAD, rank(-1.19, .285, .013))
    f.board("flap-lining", F, [(.25, .035), (.25, .87), (.18, .94), (-.006, .94), (-.07, .84), (-.07, .442), (-.205, .162), (-.205, .035)], 0, .007, TE, PAD, rank(-1.155, .25, .02))
    f.board("plush-pressed", F, [(-.15, .13), (.17, .13), (.07, .32), (.06, .74), (-.045, .74), (-.055, .32)], -.006, 0, OR, RUBBED, rank(-.955, .17, .026))
    horn(f, ([(.35, .057), (.62, .068), (.8, .097), (.9, .153), (.946, .213), (.95, .213)], [(.95, .192), (.89, .127), (.79, .074), (.62, .05), (.35, .04)]),
         [(.95, .192), (.89, .127), (.88, .1217), (.88, .1097), (.89, .115), (.95, .18)],
         [(.88, .1217), (.79, .074), (.62, .05), (.61, 0), (.625, 0), (.635, .04), (.79, .062), (.88, .1097)], (.186, .11))
    f.path("stack-and-bow", H, [(0, .59, 0, .057), (0, .8125, 0, .0565), (.031, .887, 0, .055), (.112, .9175, 0, .0515)], MU, BRASS, (2.91, 0, .5))
    f.path("outer-branch", H, [(.2, .82, 0, .047), (.2, .55, 0, .045), (.2, .29, 0, .04)], MU, BRASS, (2.921, .21, .52))
    f.path("bow-guard", H, [(.105, .9165, 0, .0545), (.165, .884, 0, .046), (.2, .8, 0, .051)], CR, NICKEL, (2.925, .212, .501))
    f.path("branch-wear", H, [(.2, .55, 0, .05), (.2, .36, 0, .046)], OR, WORN, (2.926, .211, .521))
    f.path("inner-loop", H, [(.2, .3, 0, .04), (.193, .25, 0, .038), (.158, .232, 0, .036), (.122, .25, 0, .035), (.115, .3, 0, .034), (.115, .62, 0, .03)], OR, BRASS, (2.918, .205, .55))
    f.path("cross-knuckle", H, [(.115, .61, -.01, .03), (.115, .61, -.1, .026)], MU, BRASS, (3.0, .14, .531))
    f.path("front-loop", H, [(.12, .6, -.095, .02), (.12, .449, -.095, .02), (.15, .42, -.095, .02), (.182, .449, -.095, .02), (.182, .69, -.095, .02), (.16, .738, -.095, .02), (.113, .755, -.095, .02), (.066, .738, -.095, .02), (.045, .68, -.095, .02)], OR, BRASS, (3.003, .216, .54))
    f.run("slide-deck", H, [(-.066, .6, .085, .015, 5), (.02, .59, .1, .018, 9)], OR, BRASS, (3.01, .01, .512), zc=-.095)
    f.stack("valve-block", H, [(.469, .045, .03, .026, 7), (.694, .045, .03, .034, 7)], CR, NICKEL, (3.02, .0195, .513), zc=-.095)
    f.board("lever-fan", H, [(.363, -.055), (.463, -.055), (.455, .09), (.365, .09)], .126, .137, BB, NICKEL, (3.05, .217, .543))
    pipe(f, "leadpipe", H, (0, 1, 0), [(.045, .369, -.095, .018), (.14, .369, -.095, .018), (.163, .369, -.07, .018), (.163, .369, .125, .018)], MU, BRASS, (3.007, .16, .534))
    f.path("leadpipe-front", H, [(.045, .48, -.095, .018), (.045, .36, -.095, .018)], OR, BRASS, (3.008, .06, .535))
    f.turned("mouthpiece", "mouthpiece", [(0, 0), (0, .016), (.045, .017), (.065, .025), (.085, .025), (.085, 0)], CR, SILVER, rank(-.045, -.121, .612), role="detail")
    f.turned("stand-base", S, [(0, 0), (0, .14), (.03, .13), (.04, .03), (.04, 0)], TE, STEEL, rank(-.063, -.52, .04))
    f.turned("stand-column", S, [(.03, 0), (.03, .024), (.56, .018), (.56, 0)], BB, STEEL, rank(.053, -.636, .56))
    f.slab("stand-cradle", S, [(-.735, .64), (-.71, .55), (-.61, .55), (-.585, .64), (-.61, .645), (-.627, .588), (-.693, .588), (-.71, .645)], .037, .117, OR, STEEL, rank(.037, -.585, .645))
    drawn = decisions(
        ("The stencil of 5 mm: orange bag with a mustard cap and teal lining, the mustard bell and U with a cream corner, an orange loop, a cream valve block crossed by the dark lever fan, an orange slide deck; the teal flap with the orange ghost, the stand as disc, post and fork.", "Die Schablone von 5 mm: orange Tasche mit senfgelber Haube und petrolfarbenem Futter, senfgelbes Schallstück und U mit cremefarbener Ecke, eine orange Schleife, ein cremefarbener Ventilblock mit dunklem Hebelfächer davor, eine orange Zuglage; die petrolfarbene Klappe mit dem orangen Schatten, der Ständer als Scheibe, Stab und Gabel."),
        ("Envelope kept. Thickened towards the inside: bag walls 35 mm, back 35 mm, front loop from 28 to 40 mm, leadpipe 36 mm, mouthpiece shank 32 mm and cup 50 mm, column of the stand 48 to 36 mm; the outer branch moves 10 mm inwards so that it clears the wall; pen 0.1 mm.", "Hüllmass gehalten. Nach innen verstärkt: Taschenwände 35 mm, Rückwand 35 mm, vordere Schleife von 28 auf 40 mm, Mundrohr 36 mm, Mundstückschaft 32 mm und Kessel 50 mm, Säule des Ständers 48 bis 36 mm; der äussere Ast rückt 10 mm nach innen, damit er die Wand freilässt; Stift 0,1 mm."),
        ("Merged against 1:100: eight walls into four, main slide, return tube and small bow into one front loop, four drums into one block, four levers into one fan, four slides into one deck. The dent is a flat cut in the cream guard; the bare band, the patch and the pressed plush stay, enlarged to at least 90 mm.", "Gegenüber 1:100 verschmolzen: acht Wände zu vier, Hauptstimmzug, Rücklauf und kleiner Bogen zu einer vorderen Schleife, vier Trommeln zu einem Block, vier Hebel zu einem Fächer, vier Züge zu einer Lage. Die Delle ist ein flacher Schnitt im cremefarbenen Schutz; blankes Band, Flicken und gepresster Plüsch bleiben, auf mindestens 90 mm vergrössert."),
        ("Ferrules, receiver, stop arms, valve line, rim band, base scuff, clamp of the stand.", "Zwingen, Mundrohrhülse, Anschlagflügel, Ventilleitung, Randband, Schürfstreifen, Klemme des Ständers."))
    modelled = decisions(
        ("35 unlit solids on bag, flap, tuba, bell, mouthpiece and stand; valves, levers and slides stand still on the tuba as in the realistic body of this scale.", "35 unbeleuchtete Volumen an Tasche, Klappe, Tuba, Schallstück, Mundstück und Ständer; Ventile, Hebel und Züge ruhen wie im realistischen Körper dieses Massstabs auf der Tuba."),
        ("Tubes are round lofts of 36 mm and more, valve block and slide deck boxy lofts, bell, mouthpiece and post lathe work, walls, fan and fork plates.", "Rohre sind runde Lofts ab 36 mm, Ventilblock und Zuglage kantige Lofts, Schallstück, Mundstück und Stab Drehteile, Wände, Fächer und Gabel Platten."),
        ("Bag, pocket and bell stay hollow: walls of 15 to 35 mm, a bell shell of 21 mm with an orange skin and a dark funnel down to 0.32 m.", "Tasche, Zubehörtasche und Schallstück bleiben hohl: Wände von 15 bis 35 mm, eine Schallstückschale von 21 mm mit oranger Haut und dunklem Trichter bis in 0,32 m Tiefe."),
        ("Everything the drawing omits.", "Alles, was die Zeichnung weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    f.slab("gusset-floor", G, [(.285, 0), (-.24, 0), (-.19, .03), (.235, .03)], -.215, .185, OR, PAD, rank(-.215, .285, .03))
    f.slab("gusset-arch", G, [(-.24, 0), (-.24, .18), (-.105, .46), (-.105, .86), (-.02, .995), (.19, .995), (.285, .9), (.285, 0), (.235, .03), (.235, .88), (.17, .945), (.002, .945), (-.06, .848), (-.06, .47), (-.19, .2), (-.19, .03)], -.215, .185, OR, PAD, rank(-.215, .285, .995))
    f.slab("back-panel", G, [(.285, 0), (-.24, 0), (-.24, .18), (-.105, .46), (-.105, .86), (-.02, .995), (.19, .995), (.285, .9)], .185, .235, OR, PAD, rank(.185, .285, .994))
    f.slab("lining", G, [(.235, .03), (-.19, .03), (-.19, .2), (-.06, .47), (-.06, .848), (.002, .945), (.17, .945), (.235, .88)], .165, .185, TE, PAD, rank(.165, .235, .945))
    f.run("handle", G, [(.27, .5, .06, .04, 8), (.325, .5, .045, .04, 8)], BB, WEB, rank(-.04, .325, .56))
    f.board("flap", F, [(.285, 0), (.285, .88), (.19, .975), (-.02, .975), (-.105, .84), (-.105, .44), (-.24, .16), (-.24, 0)], .008, .02, OR, PAD, rank(-1.19, .285, .012))
    f.board("flap-lining", F, [(.235, .05), (.235, .86), (.17, .925), (.003, .925), (-.055, .83), (-.055, .43), (-.19, .15), (-.19, .05)], 0, .008, TE, PAD, rank(-1.14, .235, .02))
    f.turned("bell", B, [(.33, 0), (.33, .056), (.65, .07), (.84, .115), (.945, .213), (.95, .213), (.95, 0)], MU, BRASS, (2.90, -.005, .05))
    f.turned("bell-mouth", B, [(.95, 0), (.95, .17), (.955, .17), (.955, 0)], OR, BRASS, .052, views=("plan",))
    f.path("body-loop", H, [(0, .6, 0, .056), (0, .81, 0, .055), (.035, .885, 0, .052), (.1, .915, 0, .05), (.165, .885, 0, .05), (.19, .81, 0, .05), (.19, .3, 0, .05)], MU, BRASS, (2.91, 0, .5))
    f.path("inner-branch", H, [(.1, .235, 0, .044), (.1, .4, 0, .048), (.1, .6, 0, .045)], OR, BRASS, (2.905, .11, .53))
    f.stack("valve-mass", H, [(.469, .075, .1, .045, 7), (.699, .075, .1, .055, 7)], CR, NICKEL, (3.02, .217, .513), zc=-.08)
    f.path("leadpipe", H, [(.15, .4, -.085, .04), (.15, .37, .125, .04)], MU, BRASS, (3.007, .16, .534))
    f.turned("stand-post", S, [(0, 0), (0, .14), (.04, .13), (.06, .045), (.53, .04), (.53, 0)], BB, STEEL, rank(-.063, -.52, .53))
    f.stack("stand-cradle", S, [(.52, -.66, .05, .05, 8), (.588, -.66, .072, .055, 8)], OR, STEEL, rank(.022, -.588, .588), zc=.077)
    drawn = decisions(
        ("The pictogram of 2 mm: an orange arch with a teal field, in it a mustard bell and hook with a cream block, the teal flap at its foot and beside it a dark lollipop stand with an orange top.", "Das Piktogramm von 2 mm: ein oranger Bogen mit petrolfarbenem Feld, darin Schallstück und Haken in Senf mit einem cremefarbenen Block, am Fuss die petrolfarbene Klappe und daneben ein dunkler Ständer als Lutscher mit orangem Kopf."),
        ("Envelope kept. Thickened towards the inside: bag walls 50 mm (no more, the tuba has to stand in it), tubes 90 to 112 mm, leadpipe and post 80 mm, handle 80 mm wide; pen 0.1 mm.", "Hüllmass gehalten. Nach innen verstärkt: Taschenwände 50 mm (nicht mehr, die Tuba muss darin stehen), Rohre 90 bis 112 mm, Mundrohr und Stab 80 mm, Griff 80 mm breit; Stift 0,1 mm."),
        ("Merged against 1:200: side walls and cap into one arch, valves, levers, slides and front loop into one cream block, both leadpipe parts into one mustard bar, disc and post of the stand into one turned figure, fork into a block. Inks are orange, teal, mustard and cream with dark structure.", "Gegenüber 1:200 verschmolzen: Seitenwände und Haube zu einem Bogen, Ventile, Hebel, Züge und vordere Schleife zu einem cremefarbenen Block, beide Mundrohrteile zu einem senfgelben Stab, Scheibe und Stab des Ständers zu einer gedrehten Figur, Gabel zu einem Klotz. Die Farben sind Orange, Petrol, Senf und Creme mit dunkler Struktur."),
        ("Pocket and mouthpiece (85 mm, below the smallest feature of 100 mm), straps and all traces of use.", "Zubehörtasche und Mundstück (85 mm, unter der kleinsten Einzelheit von 100 mm), Gurte und alle Gebrauchsspuren."))
    modelled = decisions(
        ("15 unlit solids: open bag of four plates, handle, flap of two plates, bell, mouth, two tubes, valve block, leadpipe and the stand of two.", "15 unbeleuchtete Volumen: offene Tasche aus vier Platten, Griff, Klappe aus zwei Platten, Schallstück, Mündung, zwei Rohre, Ventilblock, Mundrohr und der Ständer aus zweien."),
        ("Bell and post are lathe work, tubes round lofts of five to seven stations, valve block, handle and cradle boxy lofts, bag and flap extruded plates.", "Schallstück und Stab sind Drehteile, Rohre runde Lofts mit fünf bis sieben Stationen, Ventilblock, Griff und Gabel kantige Lofts, Tasche und Klappe extrudierte Platten."),
        ("The bag stays hollow so that the tuba can leave it; the bell is a filled cone with a 5 mm orange mouth disc.", "Die Tasche bleibt hohl, damit die Tuba sie verlassen kann; das Schallstück ist ein gefüllter Kegel mit einer orangen Mündungsscheibe von 5 mm."),
        ("Pocket, mouthpiece, straps and traces have no solid.", "Zubehörtasche, Mundstück, Gurte und Spuren haben kein Volumen."))
    f.write(drawn, modelled)


for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
    {"50": s50, "100": s100, "200": s200, "500": s500}[scale]()
