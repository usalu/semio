"""🧯 Aquarell sheet of the used fire dampers: three open zinc casings stepped on an ochre pallet, a paper-white blade in each mouth, the dark drive on the right cheek, mortar crusts left as bare paper, beside them the grey wall with its waiting opening."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, FLAT, CROSS, LIMB, text, soft, stroke, blob, cut
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH = "🧱️components/used-fire-dampers"
G, B, H, M, W, C, R, T, A, Y = "galvanised-steel", "calcium-silicate", "actuator-housing", "mortar", "softwood", "cable-sheath", "brass", "sealing-tape", "aluminium", "aerated-concrete"
BLUE, GREY, PALE, COOL, PAPER = "ultramarine-pale", "neutral-tint", "neutral-tint-pale", "shadow-blue", "paper"
OCHRE, OCHRE2, SEPIA, PINE, PINE2 = "yellow-ochre-pale", "yellow-ochre", "sepia", "burnt-sienna-pale", "burnt-sienna"
PAL, SPA, WALL = "pallet", "spacers", "wall"
D = {1: (.08, .174), 2: (.62, .174), 3: (.35, .574)}
NOTES = text("Three used fire dampers painted wet: pale ultramarine casings with a neutral touch low on the shadow side, a paper-white blade in every open mouth, the dark drive as the accent of each cheek, mortar crusts as bare paper with a grey lower edge, sepia for tape and cut cables, and a pale grey wall whose mortared opening waits for the upper damper.",
             "Drei gebrauchte Brandschutzklappen, nass gemalt: helle Gehäuse in Ultramarin mit einem Neutraltupfer unten auf der Schattenseite, ein papierweisses Klappenblatt in jedem offenen Mund,"
             " der dunkle Antrieb als Akzent jeder Wange, Mörtelkrusten als blankes Papier mit grauem Unterrand, Sepia für Dichtband und abgeschnittene Kabel, dazu eine hellgraue Wand, deren vermörtelte Öffnung auf die obere Klappe wartet.")


def quad(x0, x1, y0, y1, bow=(0, 0, 0, 0), at=.5):
    """▱ A hand-bowed four-corner wash: how far the bottom, right, top and left edges sway."""
    m, h = x0 + (x1 - x0) * at, y0 + (y1 - y0) * (1 - at)
    return [(x0, y0, K), (m, y0 + bow[0]), (x1, y0, K), (x1 + bow[1], h), (x1, y1, K), (m, y1 + bow[2]), (x0, y1, K), (x0 + bow[3], h)]


def on(d, points):
    """📌 Points placed on the cheek of damper `d` (ahead, up from the rear lower corner of its casing), carried to its place."""
    return [(q[0] + D[d][0], q[1] + D[d][1], *q[2:]) for q in points]


def top(d, points):
    """📌 Points placed on the top of damper `d` (ahead from its rear end, left), carried to its place."""
    return [(q[0] + D[d][0], *q[1:]) for q in points]


def face(d, points):
    """📌 Points placed in the mouth of damper `d` (left, up from its floor), carried to its place."""
    return [(q[0], q[1] + D[d][1], *q[2:]) for q in points]


def smooth(points, steps=4):
    """🌊 The closed brush contour as a polygon for the model; `K` points stay corners."""
    out, n = [], len(points)
    for i in range(n):
        a, b, c, d = (points[(i + k) % n] for k in (-1, 0, 1, 2))
        out.append(b[:2])
        if len(b) > 2 and len(c) > 2: continue
        a, d = b if len(b) > 2 else a, c if len(c) > 2 else d
        for k in range(1, steps):
            t = k / steps
            out.append(tuple(.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in (0, 1)))
    return out


def plate(p, i, bone, mat, sw, view, points, lo, hi, holes=(), role="body", tone=.85):
    """✂️ The contour of one view pushed through a thickness in the world: E_ along z, F_ along x, P_ along y."""
    o = p.s.bones[bone]["frame"]["o"]
    place = {E_: lambda q: (q[0] - o[0], q[1] - o[1]), F_: lambda q: (q[1] - o[1], q[0] - o[2]), P_: lambda q: (q[1] - o[2], q[0] - o[0])}[view]
    base = {E_: o[2], F_: o[0], P_: o[1]}[view]

    def turned(ring, sign):
        ring = [place(q) for q in ring]
        area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1]))
        return ring if area * sign > 0 else ring[::-1]
    extra = {"holes": [[[round(c, 5) for c in q] for q in turned(smooth(h), -1)] for h in holes]} if holes else {}
    p.add(cut(i, bone, mat, sw, turned(smooth(points), 1), {E_: "xy", F_: "yz", P_: "zx"}[view], lo - base, hi - base, role=role, tone=tone, **extra))


def along(p, i, bone, mat, sw, *sections, role="body", tone=.85):
    """➡️ A soft board running ahead: world sections (x, y, z, half z, half y, exponent)."""
    p.add(soft(i, bone, mat, sw, [(*p.local(bone, q[:3]), *q[3:]) for q in sections], rot=CROSS, role=role, tone=tone))


def up(p, i, bone, mat, sw, *sections, role="body", tone=.85):
    """⬆️ A soft block rising: world sections (x, y, z, half x, half z, exponent)."""
    p.add(soft(i, bone, mat, sw, [(*p.local(bone, q[:3]), *q[3:]) for q in sections], rot=FLAT, role=role, tone=tone))


def rod(p, i, bone, mat, sw, a, b, r, role="detail", tone=.6):
    p.add(stroke(i, bone, mat, sw, p.local(bone, a), p.local(bone, b), r, r, role=role, tone=tone))


def bead(p, i, bone, mat, sw, at, radii, role="texture", tone=.6):
    p.add(blob(i, bone, mat, sw, p.local(bone, at), radii, role=role, tone=tone))


def leaf(p, d, i, sections, sw, z, mat=B, line=True, tone=.95, views=(F_,)):
    """🚪 A part of the turning blade, the same body in drawing and model: sections (up the closed blade, behind it, left, half thickness, half width, exponent)."""
    name, bone, role = "d%d-%s" % (d, i), "blade-%d" % d, "body" if line else "texture"
    if views: p._loft(name, bone, sections, LIMB, sw, tone, z, role, views)
    p.add(soft(name, bone, mat, sw, sections, role=role, tone=tone))


def veil(s, view, i, bone, points, z, layers=2, holes=()):
    """🫥 Opaque paper under a pale wash that hides something in this view."""
    for k in range(layers):
        s.wash(view, "%s-veil-%d" % (i, k), bone, points, PAPER, .95, z + k / 100, role="texture", holes=holes)


def s50(p):
    s = p.s
    cheeks = {
        1: dict(z=4, casing=quad(.006, .494, 0, .3, (.003, 0, -.004, 0), .45), touch=[(.1, .012), (.3, .008), (.484, .01, K), (.485, .2), (.468, .235), (.45, .04), (.36, .028), (.22, .034)], cool=[(.27, .04), (.37, .036), (.368, .11), (.345, .15), (.33, .08)],
                crusts=[[(.072, .034), (.14, .02), (.218, .046, K), (.254, .098, K), (.18, .105, K), (.07, .078)]], drops=[[(.142, .025, K), (.183, .031), (.214, .05, K), (.226, .082), (.245, .097, K), (.2, .078), (.17, .048)]],
                humps=[[(.07, .296, K), (.27, .296, K), (.255, .312), (.19, .315), (.12, .31), (.085, .314)]], cable=((.42, .27), (.392, .318))),
        2: dict(z=5, casing=quad(.006, .494, 0, .3, (-.003, 0, .003, 0), .6), touch=[(.03, .01, K), (.25, .013), (.484, .009, K), (.485, .285), (.47, .27), (.462, .05), (.37, .03), (.19, .045), (.07, .03)], cool=[(.29, .03), (.37, .035), (.369, .17), (.35, .13), (.33, .06)],
                crusts=[[(.098, .192), (.18, .184), (.262, .208, K), (.274, .268, K), (.19, .287, K), (.088, .264)]], drops=[[(.182, .189, K), (.222, .191), (.257, .212, K), (.253, .24), (.266, .264, K), (.238, .25), (.222, .212)]],
                humps=[[(.082, .296, K), (.274, .296, K), (.262, .314), (.2, .311), (.14, .317), (.095, .31)]], cable=((.42, .27), (.44, .322))),
        3: dict(z=1, casing=quad(.006, .494, 0, .3, (.002, 0, -.003, 0), .4), touch=[(.18, .012), (.35, .007), (.484, .011, K), (.486, .15), (.47, .19), (.455, .035), (.38, .022), (.3, .055), (.24, .04)], cool=[(.02, .285, K), (.2, .289), (.36, .286), (.3, .272), (.14, .277), (.022, .25)],
                crusts=[[(.066, .042), (.12, .03, K), (.152, .088, K), (.126, .122, K), (.068, .113)], [(.2, .2), (.268, .19, K), (.283, .258, K), (.222, .287), (.196, .24)]], drops=[[(.118, .036, K), (.126, .064), (.146, .087, K), (.124, .093), (.112, .066)], [(.265, .196, K), (.263, .227), (.276, .256, K), (.25, .255), (.249, .222)]],
                humps=[[(.066, .296, K), (.158, .296, K), (.14, .312), (.09, .31)], [(.122, .296, K), (.28, .296, K), (.262, .315), (.2, .311), (.145, .316)]], cable=((.42, .27), (.386, .316)))}
    for d, q in cheeks.items():
        b, z = "damper-%d" % d, q["z"]
        i = "d%d-" % d
        if d != 3: veil(s, E_, i + "casing", b, on(d, q["casing"]), z - .3)
        s.wash(E_, i + "casing", b, on(d, q["casing"]), BLUE, .85, z)
        s.glaze(E_, i + "touch", b, on(d, q["touch"]), GREY, .62, z + .1)
        s.glaze(E_, i + "cool", b, on(d, q["cool"]), COOL, .75, z + .12)
        for k, (crust, drop) in enumerate(zip(q["crusts"], q["drops"])):
            s.glaze(E_, i + "crust-under-%d" % k, b, on(d, crust), PAPER, .95, z + .15)
            s.wash(E_, i + "crust-%d" % k, b, on(d, crust), PAPER, .95, z + .2, hatch="granulation")
            s.glaze(E_, i + "crust-drop-%d" % k, b, on(d, drop), PALE, .9, z + .22)
            plate(p, i + "crust-%d" % k, b, M, PAPER, E_, on(d, crust), -.212, -.198, tone=.95)
            plate(p, i + "crust-drop-%d" % k, b, M, PALE, E_, on(d, drop), -.216, -.21, role="texture", tone=.9)
        for k, hump in enumerate(q["humps"]):
            s.wash(E_, i + "hump-%d" % k, b, on(d, hump), PAPER, .95, z - .05)
        s.glaze(E_, i + "axle", b, on(d, [(.153, .151), (.169, .134), (.187, .149), (.171, .167)]), SEPIA, .5, z + .24)
        s.glaze(E_, i + "plate", b, on(d, [(.294, .058, K), (.356, .06, K), (.355, .101, K), (.295, .1, K)]), PAPER, .95, z + .25)
        s.wash(E_, i + "release", b, on(d, quad(.294, .356, .189, .271, (.001, 0, -.001, .001))), PALE, .9, z + .3)
        s.glaze(E_, i + "release-touch", b, on(d, [(.315, .193), (.352, .192, K), (.352, .262), (.34, .235)]), GREY, .7, z + .32)
        s.wash(E_, i + "drive", b, on(d, quad(.374, .466, .024, .276, (.002, -.002, .001, .002))), PALE, .9, z + .4)
        shade = {1: [(.4, .03), (.46, .03, K), (.461, .268, K), (.444, .262), (.438, .16), (.418, .085)], 2: [(.385, .03), (.46, .03, K), (.461, .24), (.449, .27), (.447, .14), (.43, .07)], 3: [(.41, .03), (.46, .03, K), (.461, .268, K), (.42, .268), (.437, .2), (.425, .1)]}[d]
        s.glaze(E_, i + "drive-touch", b, on(d, shade), GREY, .7, z + .42)
        s.glaze(E_, i + "drive-core", b, on(d, [(.436, .034), (.459, .034, K), (.459, .13), (.449, .09)]), SEPIA, .5, z + .44)
        s.glaze(E_, i + "hub", b, on(d, [(.4, .076), (.41, .058), (.431, .059), (.44, .077), (.429, .094), (.409, .092)]), PAPER, .95, z + .46)
        s.pencil(E_, i + "ghost", b, on(d, [(.388, .142, K), (.387, .234, K), (.448, .236, K)]), z + .47)
        (ax, ay), (bx, by) = q["cable"]
        s.glaze(E_, i + "cable", b, on(d, [(ax - .008, ay, K), (ax + .008, ay, K), (bx + .007, by, K), (bx - .007, by - .003, K)]), SEPIA, .6, z + .38)
        for name, x0, x1, t in (("rear", 0, .017, .001), ("front", .483, .5, -.001)):
            s.wash(E_, i + "rim-" + name, b, on(d, quad(x0, x1, -.03, .33, (0, t, 0, t))), BLUE, .9, z + .6)
        s.glaze(E_, i + "rim-touch", b, on(d, [(.488, -.026, K), (.4985, -.026, K), (.498, .27), (.491, .15)]), GREY, .65, z + .65)
        o = D[d]
        outer, inner = face(d, quad(-.2, .2, 0, .3, (.002, -.001, -.002, .001))), face(d, quad(-.193, .193, .007, .293, (.002, 0, -.002, 0)))
        ring, hole = {1: (quad(-.23, .23, -.03, .33, (.001, 0, -.001, 0)), quad(-.194, .194, .006, .294)), 2: (quad(-.23, .23, -.03, .33, (.002, -.002, -.002, .002)), quad(-.194, .194, .006, .294, (-.002, .001, .002, -.002), .4)),
                      3: (quad(-.23, .23, -.03, .33, (-.002, .002, .002, -.001), .6), quad(-.194, .194, .006, .294, (.002, -.002, -.001, .002), .6))}[d]
        plate(p, i + "casing", b, G, BLUE, F_, outer, o[0] + .003, o[0] + .497, holes=[inner])
        plate(p, i + "frame-rear", b, G, BLUE, F_, face(d, ring), o[0], o[0] + .014, holes=[face(d, hole)], tone=.9)
        plate(p, i + "frame-front", b, G, BLUE, F_, face(d, ring), o[0] + .486, o[0] + .5, holes=[face(d, hole)], tone=.9)
        plate(p, i + "touch", b, G, GREY, E_, on(d, q["touch"]), -.206, -.198, role="texture", tone=.62)
        left = {1: [(.022, .012, K), (.26, .01), (.4, .014), (.22, .04), (.09, .1), (.024, .19)], 2: [(.02, .012, K), (.17, .01), (.31, .02), (.15, .055), (.05, .15), (.022, .27)], 3: [(.022, .014, K), (.33, .009), (.46, .016), (.29, .05), (.13, .058), (.024, .12)]}[d]
        plate(p, i + "touch-left", b, G, GREY, E_, on(d, left), .198, .206, role="texture", tone=.62)
        inside = {1: [(.23, -.186), (.4, -.187), (.48, -.186, K), (.481, .03), (.42, -.04), (.33, -.13)], 2: [(.22, -.187), (.48, -.187, K), (.481, .09), (.44, .05), (.38, -.09), (.29, -.15)], 3: [(.25, -.186), (.48, -.186, K), (.481, -.02), (.4, -.08), (.33, -.15)]}[d]
        plate(p, i + "inside", b, G, GREY, P_, top(d, inside), o[1] + .284, o[1] + .295, role="texture", tone=.62)
        cheek = {1: [(.08, .05), (.2, .042, K), (.272, .12, K), (.2, .202, K), (.098, .17)], 2: [(.07, .18), (.16, .16), (.252, .2, K), (.24, .28, K), (.1, .27)], 3: [(.09, .03), (.24, .05, K), (.262, .13, K), (.15, .152), (.08, .1)]}[d]
        plate(p, i + "crust-left", b, M, PAPER, E_, on(d, cheek), .198, .212, tone=.95)
        plate(p, i + "drive", b, H, PALE, E_, on(d, quad(.374, .466, .024, .276, (.002, -.002, .001, .002))), -.288, -.199, tone=.9)
        plate(p, i + "drive-touch", b, H, GREY, E_, on(d, shade), -.293, -.286, role="texture", tone=.7)
        plate(p, i + "drive-side", b, H, GREY, F_, face(d, [(-.281, .032, K), (-.206, .031, K), (-.207, .267, K), (-.225, .24), (-.235, .12), (-.26, .06)]), o[0] + .463, o[0] + .47, role="texture", tone=.7)
        bead(p, i + "hub", b, H, PAPER, (o[0] + .42, o[1] + .076, -.288), (.02, .019, .011), role="detail", tone=.95)
        plate(p, i + "release", b, H, PALE, E_, on(d, quad(.294, .356, .189, .271, (.001, 0, -.001, .001))), -.24, -.199, tone=.9)
        plate(p, i + "release-touch", b, H, GREY, E_, on(d, [(.315, .193), (.352, .192, K), (.352, .262), (.34, .235)]), -.245, -.238, role="texture", tone=.7)
        bead(p, i + "axle", b, G, SEPIA, (o[0] + .17, o[1] + .15, -.202), (.016, .016, .01), tone=.5)
        plate(p, i + "plate", b, A, PAPER, E_, on(d, [(.294, .058, K), (.356, .06, K), (.355, .101, K), (.295, .1, K)]), -.209, -.199, role="texture", tone=.95)
        rod(p, i + "cable", b, C, SEPIA, (o[0] + ax, o[1] + ay, -.248), (o[0] + bx, o[1] + by, -.248), .006)
        rod(p, i + "probe", b, G, GREY, (o[0] + .325, o[1] + .23, -.196), (o[0] + .325, o[1] + .232, -.112), .006)
        plate(p, i + "link", b, R, OCHRE2, F_, face(d, [(-.114, .214, K), (-.096, .213, K), (-.095, .247, K), (-.113, .247, K)]), o[0] + .318, o[0] + .332, role="detail", tone=.8)
        leaf(p, d, "blade", [(-.145, 0, 0, .02, .19, 12), (.01, .001, .001, .0205, .1905, 12), (.145, 0, 0, .02, .19, 12)], PAPER, {1: 3.1, 2: 5.1, 3: 7.1}[d], views=(F_,) if d != 1 else ())
        cool = {1: [(-.138, -.0205, .03, .002, .14), (-.11, -.021, .06, .003, .12), (-.06, -.021, .13, .003, .05), (.03, -.0205, .165, .002, .015)], 2: [(-.138, -.0205, .02, .002, .155), (-.105, -.021, .08, .003, .1), (-.03, -.021, .14, .003, .042), (.08, -.0205, .168, .002, .014)], 3: [(-.138, -.0205, .05, .002, .12), (-.12, -.021, .07, .003, .105), (-.07, -.021, .145, .003, .034), (-.01, -.0205, .17, .002, .012)]}[d]
        leaf(p, d, "blade-cool", cool, COOL, {1: 3.2, 2: 5.2, 3: 7.2}[d], line=False, tone=.8, views=(F_,) if d != 1 else ())
        soot = {1: [(.07, -.0215, -.03, .003, .005), (.02, -.022, .0, .004, .014), (-.05, -.0215, -.02, .003, .006)], 2: [(.075, -.0215, -.06, .003, .006), (.02, -.022, -.005, .004, .017), (-.02, -.022, .012, .004, .013), (-.07, -.0215, -.012, .003, .005)], 3: [(.06, -.0215, .04, .003, .006), (.03, -.022, .07, .004, .018), (-.01, -.022, .1, .004, .012), (-.03, -.0215, .115, .003, .005)]}[d]
        leaf(p, d, "blade-soot", soot, GREY, {1: 3.3, 2: 5.3, 3: 7.3}[d], line=False, tone=.6, views=(F_,) if d != 1 else ())
    for d, z in ((2, 5), (3, 7)):
        b, i = "damper-%d" % d, "d%d-" % d
        ring, hole = {2: (quad(-.23, .23, -.03, .33, (.002, -.002, -.002, .002)), quad(-.194, .194, .006, .294, (-.002, .001, .002, -.002), .4)), 3: (quad(-.23, .23, -.03, .33, (-.002, .002, .002, -.001), .6), quad(-.194, .194, .006, .294, (.002, -.002, -.001, .002), .6))}[d]
        if d == 2:
            s.wash(F_, i + "mouth", b, face(d, quad(-.196, .196, .004, .296)), BLUE, .6, z, role="texture")
            s.glaze(F_, i + "gloom", b, face(d, [(-.188, .288, K), (.0, .289), (.187, .287, K), (.1, .272), (-.06, .268), (-.155, .235), (-.172, .15), (-.187, .07)]), GREY, .55, z + .4)
        else: leaf(p, d, "blade-gloom", [(.141, -.0205, 0, .002, .187), (.126, -.021, -.02, .003, .165), (.108, -.021, -.115, .003, .07), (.05, -.021, -.172, .003, .013), (-.03, -.0205, -.181, .002, .005)], GREY, 7.4, line=False, tone=.55)
        s.wash(F_, i + "probe", b, face(d, [(-.194, .223, K), (-.108, .225, K), (-.108, .238, K), (-.194, .239, K)]), GREY, .7, z + .45, role="texture")
        s.glaze(F_, i + "link", b, face(d, [(-.115, .211, K), (-.094, .21, K), (-.093, .249, K), (-.114, .25, K)]), OCHRE2, .85, z + .46)
        s.wash(F_, i + "drive", b, face(d, quad(-.289, -.207, .024, .276, (.001, 0, .001, .002))), PALE, .9, z + .5)
        s.glaze(F_, i + "drive-touch", b, face(d, {2: [(-.262, .031), (-.212, .03, K), (-.212, .268, K), (-.226, .24), (-.232, .12)], 3: [(-.275, .031), (-.212, .03, K), (-.212, .22), (-.224, .16), (-.24, .07)]}[d]), GREY, .7, z + .52)
        s.glaze(F_, i + "hub", b, face(d, quad(-.298, -.284, .058, .094)), SEPIA, .5, z + .49)
        s.glaze(F_, i + "cable", b, face(d, quad(-.2555, -.2405, .27, .32, (0, .003, 0, .003))), SEPIA, .6, z + .48)
        s.wash(F_, i + "frame-under", b, face(d, ring), PAPER, .95, z + .7, role="texture", holes=[face(d, hole)])
        s.wash(F_, i + "frame", b, face(d, ring), BLUE, .9, z + .8, holes=[face(d, hole)])
        legs = {2: [(-.14, -.025, K), (.225, -.025, K), (.226, .24), (.213, .29), (.204, .16), (.202, -.002, K), (.0, -.004)], 3: [(.02, -.025, K), (.225, -.025, K), (.226, .31), (.212, .32), (.204, .22), (.202, -.002, K), (.12, -.005)]}[d]
        s.glaze(F_, i + "legs", b, face(d, legs), GREY, .62, z + .85)
        plate(p, i + "legs", b, G, GREY, F_, face(d, legs), D[d][0] + .498, D[d][0] + .505, role="texture", tone=.62)
        for k, (a, c, y) in enumerate({2: ((-.19, -.02, .314), (.06, .2, .312), (-.1, .12, -.017)), 3: ((-.2, .03, .315), (-.05, .17, -.015))}[d]):
            tape = [(a, y - .006), ((a + c) / 2, y - .008), (c, y - .005), (c - .012, y + .007), ((a + c) / 2, y + .005), (a + .015, y + .008)]
            s.glaze(F_, i + "tape-%d" % k, b, face(d, tape), SEPIA, .5, z + .9)
            plate(p, i + "tape-%d" % k, b, T, SEPIA, F_, face(d, tape), D[d][0] + .5, D[d][0] + .507, role="texture", tone=.5)
    plate(p, "d1-legs", "damper-1", G, GREY, F_, face(1, [(-.02, -.025, K), (.225, -.025, K), (.226, .2), (.212, .25), (.204, .1), (.202, -.002, K), (.1, -.004)]), .578, .585, role="texture", tone=.62)
    roofs = {1: (3, [(.16, -.19), (.42, -.192), (.48, -.19, K), (.48, .02), (.42, -.06), (.3, -.13)], [[(.07, -.17), (.15, -.19), (.24, -.15, K), (.272, -.05, K), (.2, .022, K), (.11, -.03), (.063, -.09)], [(.1, .09), (.19, .07, K), (.262, .12, K), (.24, .18, K), (.13, .19)]], [[(.155, -.185, K), (.2, -.172), (.234, -.146, K), (.24, -.1), (.262, -.053, K), (.222, -.07), (.205, -.13)], [(.19, .076, K), (.218, .11), (.254, .123, K), (.236, .168, K), (.21, .128)]]),
             2: (3, [(.26, -.19), (.48, -.19, K), (.48, .1), (.44, .06), (.4, -.08), (.34, -.15)], [[(.08, -.08), (.17, -.122), (.272, -.06, K), (.277, .08, K), (.19, .152, K), (.088, .11)]], [[(.172, -.116, K), (.218, -.076), (.265, -.055, K), (.254, .01), (.268, .074, K), (.236, .05), (.222, -.03)]]),
             3: (6, [(.2, -.188), (.38, -.192), (.48, -.19, K), (.481, .14), (.45, .05), (.4, -.03), (.37, -.12), (.28, -.16)], [[(.064, -.19), (.14, -.18, K), (.162, -.1, K), (.09, -.068)], [(.15, 0), (.26, -.04, K), (.282, .1, K), (.21, .182, K), (.118, .14)]], [[(.136, -.176, K), (.138, -.14), (.154, -.103, K), (.124, -.12)], [(.256, -.034, K), (.249, .03), (.272, .098, K), (.23, .122), (.228, .05)]])}
    for d, (z, touch, crusts, drops) in roofs.items():
        b, i, y = "damper-%d" % d, "d%d-" % d, D[d][1] + .3
        roof = top(d, quad(.006, .494, -.2, .2, {1: (.003, 0, -.003, 0), 2: (-.002, 0, .003, 0), 3: (.003, 0, .002, 0)}[d], .4 + .05 * d))
        s.wash(P_, i + "drive", b, top(d, quad(.374, .466, -.289, -.207, (.001, -.001, 0, .001))), PALE, .9, z)
        s.glaze(P_, i + "drive-touch", b, top(d, [(.395, -.284), (.46, -.283, K), (.46, -.212, K), (.44, -.24)]), GREY, .7, z + .02)
        s.wash(P_, i + "release", b, top(d, quad(.294, .356, -.241, -.2)), GREY, .6, z, role="texture")
        s.glaze(P_, i + "cable", b, top(d, {1: quad(.385, .428, -.256, -.241), 2: quad(.413, .447, -.256, -.241), 3: quad(.379, .428, -.256, -.241)}[d]), SEPIA, .6, z + .04)
        veil(s, P_, i + "roof", b, roof, z + .06, 3 if d == 3 else 2)
        s.wash(P_, i + "roof", b, roof, BLUE, .85, z + .1)
        s.glaze(P_, i + "roof-touch", b, top(d, touch), GREY, .62, z + .2)
        plate(p, i + "roof-touch", b, G, GREY, P_, top(d, touch), y - .002, y + .006, role="texture", tone=.62)
        for k, (crust, drop) in enumerate(zip(crusts, drops)):
            s.glaze(P_, i + "slab-under-%d" % k, b, top(d, crust), PAPER, .95, z + .25)
            s.wash(P_, i + "slab-%d" % k, b, top(d, crust), PAPER, .95, z + .3, hatch="granulation")
            s.glaze(P_, i + "slab-drop-%d" % k, b, top(d, drop), PALE, .9, z + .32)
            plate(p, i + "slab-%d" % k, b, M, PAPER, P_, top(d, crust), y - .002, y + .013, tone=.95)
            plate(p, i + "slab-drop-%d" % k, b, M, PALE, P_, top(d, drop), y + .011, y + .017, role="texture", tone=.9)
        for name, x0, x1 in (("rear", 0, .017), ("front", .483, .5)):
            s.wash(P_, i + "rim-" + name, b, top(d, quad(x0, x1, -.23, .23, (0, .001, 0, .001))), BLUE, .9, z + .5)
    s.glaze(P_, "d3-roof-cool", "damper-3", top(3, [(.03, .188, K), (.25, .191), (.47, .188), (.36, .172), (.16, .178), (.032, .14)]), COOL, .75, 6.22)
    slab = quad(0, 1.2, .1, .144, (-.003, .001, .002, -.001), .4)
    veil(s, E_, "deck", PAL, slab, 6)
    s.wash(E_, "deck", PAL, slab, OCHRE, .9, 6.3)
    s.glaze(E_, "deck-touch", PAL, [(.38, .106), (.8, .104), (1.192, .105, K), (1.193, .138, K), (1.05, .122), (.7, .121)], OCHRE2, .7, 6.4)
    s.pencil(E_, "deck-line", PAL, [(.05, .1225), (.2, .125), (.36, .122)], 6.5)
    blocks = (quad(0, .145, .02, .101, (0, .002, 0, .001)), [(.527, .02, K), (.6, .021), (.648, .02, K), (.659, .036), (.674, .047, K), (.672, .101, K), (.527, .101, K), (.529, .06)], quad(1.055, 1.2, .02, .101, (0, -.001, 0, .002)))
    touches = ([(.08, .026), (.138, .025, K), (.139, .094, K), (.118, .06)], [(.575, .027), (.64, .026), (.664, .052), (.665, .094, K), (.64, .062)], [(1.1, .026), (1.193, .025, K), (1.193, .095, K), (1.165, .07), (1.135, .044)])
    for k, (q, t) in enumerate(zip(blocks, touches)):
        veil(s, E_, "block-%d" % k, PAL, q, 6.05)
        s.wash(E_, "block-%d" % k, PAL, q, OCHRE, .9, 6.2)
        s.glaze(E_, "block-touch-%d" % k, PAL, t, OCHRE2, .7, 6.25)
        plate(p, "block-near-%d" % k, PAL, W, OCHRE, E_, q, -.4, -.3)
        plate(p, "block-touch-%d" % k, PAL, W, OCHRE2, E_, t, -.404, -.396, role="texture", tone=.7)
        x = (.0725, .6, 1.1275)[k]
        up(p, "block-mid-%d" % k, PAL, W, OCHRE, (x, .02, 0, .0725, .0725, 8), (x + .002, .06, .001, .071, .071, 8), (x, .101, 0, .0725, .0725, 8))
        up(p, "block-far-%d" % k, PAL, W, OCHRE, (x, .02, .35, .0725, .05, 8), (x - .002, .06, .349, .071, .049, 8), (x, .101, .35, .0725, .05, 8))
        plate(p, "cross-%d" % k, PAL, W, OCHRE2, P_, quad(x - .0725, x + .0725, -.398, .398), .1, .122, role="texture", tone=.7)
    s.glaze(E_, "block-split", PAL, [(.644, .022), (.662, .028), (.676, .046), (.66, .05), (.65, .037)], SEPIA, .5, 6.27)
    plate(p, "block-split", PAL, W, SEPIA, E_, [(.632, .021), (.65, .022), (.674, .05), (.672, .066), (.655, .045)], -.402, -.33, role="texture", tone=.5)
    veil(s, E_, "skid", PAL, quad(0, 1.2, 0, .022), 6)
    s.wash(E_, "skid", PAL, quad(0, 1.2, 0, .022, (0, 0, -.002, 0)), OCHRE, .9, 6.1)
    for k, (w, h) in enumerate(((-.35, .05), (0, .0725), (.35, .05))):
        along(p, "skid-%d" % k, PAL, W, OCHRE, (0, .011, w, h, .011, 8), (.55, .0105, w + .001, h - .002, .0105, 8), (1.2, .011, w, h, .011, 8))
        s.wash(F_, "foot-%d" % k, PAL, quad(w - h, w + h, 0, .101, (0, .002, 0, -.001)), OCHRE, .9, 2)
        s.glaze(F_, "foot-touch-%d" % k, PAL, [(w - h * .1, .006), (w + h - .006, .005, K), (w + h - .006, .093, K), (w + h * .55, .055)], OCHRE2, .7, 2.1)
    s.wash(F_, "deck-end", PAL, quad(-.4, .4, .1, .144, (.002, -.001, .001, .001)), OCHRE, .9, 2.2)
    s.glaze(F_, "deck-end-touch", PAL, [(-.12, .105), (.393, .104, K), (.394, .138, K), (.22, .124), (.03, .119)], OCHRE2, .7, 2.3)
    s.pencil(F_, "deck-end-line", PAL, [(-.392, .1235), (-.2, .121), (.02, .123)], 2.4)
    for k, x in enumerate((.0725, .6, 1.1275)):
        s.wash(P_, "cross-%d" % k, PAL, quad(x - .0725, x + .0725, -.396, .396), OCHRE2, .75, 1, role="texture")
    for k, (a, c, t) in enumerate(((-.4, -.256, .002), (-.227, -.128, -.002), (-.072, .073, .002), (.128, .227, .002), (.256, .4, -.002))):
        board_ = quad(0, 1.2, a, c, (t, .001, -t, 0), .35 + .07 * k)
        s.wash(P_, "board-%d" % k, PAL, board_, OCHRE, .9, 1.2)
        plate(p, "board-%d" % k, PAL, W, OCHRE, P_, board_, .121, .144, tone=.9)
    s.glaze(P_, "board-touch", PAL, [(.55, -.393), (.9, -.395), (1.193, -.393, K), (1.194, -.29), (1.12, -.32), (.95, -.365), (.75, -.375)], OCHRE2, .7, 1.3)
    s.glaze(P_, "board-touch-left", PAL, [(1.02, .27), (1.193, .262, K), (1.193, .39, K), (1.15, .35)], OCHRE2, .7, 1.3)
    s.pencil(P_, "grain-0", PAL, [(.06, -.33), (.25, -.336), (.42, -.329)], 1.4)
    s.pencil(P_, "grain-1", PAL, [(.3, .33), (.52, .326), (.75, .332)], 1.4)
    lath = quad(.07, 1.13, .504, .544, (.003, 0, .002, 0), .45)
    veil(s, E_, "lath", SPA, lath, 3)
    s.wash(E_, "lath", SPA, lath, PINE, .9, 3.2)
    s.glaze(E_, "lath-touch", SPA, [(.6, .509), (.9, .507), (1.123, .508, K), (1.124, .538, K), (1.02, .521), (.8, .519)], PINE2, .65, 3.3)
    for k, w in enumerate((-.14, .14)):
        s.wash(F_, "lath-%d" % k, SPA, quad(w - .03, w + .03, .504, .544), PINE, .9, 3)
        s.glaze(F_, "lath-touch-%d" % k, SPA, [(w - .008, .508), (w + .026, .507, K), (w + .026, .54, K), (w + .012, .524)], PINE2, .65, 3.1)
        rail = quad(.07, 1.13, w - .03, w + .03, (.002, 0, -.002, 0), .4 + .2 * k)
        veil(s, P_, "lath-%d" % k, SPA, rail, 4)
        s.wash(P_, "lath-%d" % k, SPA, rail, PINE, .9, 4.2)
        s.glaze(P_, "lath-touch-%d" % k, SPA, [(.86, w - .025), (1.0, w - .026), (1.124, w - .025, K), (1.124, w + .018), (1.03, w - .008)], PINE2, .65, 4.3)
        along(p, "lath-%d" % k, SPA, W, PINE, (.07, .524, w, .03, .02, 8), (.6, .5245, w + .001, .0295, .0195, 8), (1.13, .524, w, .03, .02, 8))
    plate(p, "lath-touch", SPA, W, PINE2, E_, [(.6, .509), (.9, .507), (1.123, .508, K), (1.124, .538, K), (1.02, .521), (.8, .519)], -.174, -.167, role="texture", tone=.65)
    edge = quad(.92, 1.12, 0, 1.15, (0, .002, -.002, -.002), .4)
    veil(s, E_, "wall", WALL, edge, 2, 3)
    s.wash(E_, "wall", WALL, edge, PALE, .8, 2.2, hatch="granulation")
    shade = [(1.03, .56), (1.112, .555, K), (1.113, 1.02), (1.095, 1.09), (1.075, .9), (1.06, .72)]
    s.glaze(E_, "wall-touch", WALL, shade, GREY, .55, 2.3)
    s.pencil(E_, "wall-joint-0", WALL, [(.924, .751), (1.02, .748), (1.116, .75)], 2.4)
    s.pencil(E_, "wall-joint-1", WALL, [(.924, .899), (1.02, .902), (1.116, .9)], 2.4)
    plate(p, "wall-shade", WALL, Y, GREY, E_, shade, .494, .503, role="texture", tone=.55)
    wall, gap = quad(.5, 1.5, 0, 1.15, (0, -.003, -.004, .003), .45), quad(.75, 1.25, .5, .9, (.003, -.003, -.003, .002), .55)
    collar, mouth = quad(.75, 1.25, .5, .9, (.003, -.003, -.003, .002), .55), quad(.802, 1.198, .552, .848, (-.002, .002, .002, -.002))
    s.wash(F_, "wall", WALL, wall, PALE, .8, 1, holes=[gap], hatch="granulation")
    s.wash(F_, "collar", WALL, collar, PAPER, .95, 1.2, holes=[mouth])
    low = [(.66, .012, K), (1.488, .012, K), (1.49, .44), (1.486, .78, K), (1.462, .6), (1.44, .34), (1.36, .2), (1.24, .15), (1.12, .16), (1.0, .1), (.86, .06), (.74, .055)]
    s.glaze(F_, "wall-touch", WALL, low, GREY, .55, 1.3)
    drip = [(.95, .51), (1.24, .507, K), (1.243, .84), (1.215, .72), (1.206, .55, K), (1.08, .54)]
    s.glaze(F_, "collar-touch", WALL, drip, PALE, .95, 1.35)
    for k, q in enumerate(([(.505, .25), (.9, .253), (1.32, .249)], [(.505, .751), (.62, .749), (.745, .752)], [(1.255, .75), (1.36, .752), (1.43, .749)], [(.505, .9), (.63, .903), (.745, .9)], [(1.1, .01), (1.098, .13), (1.101, .245)], [(.85, .255), (.852, .37), (.849, .495)])):
        s.pencil(F_, "wall-joint-%d" % k, WALL, q, 1.5)
    veil(s, P_, "wall", WALL, quad(.92, 1.12, .5, 1.5), 8, 3)
    s.wash(P_, "wall", WALL, quad(.92, 1.12, .5, 1.5, (0, .002, 0, -.003), .55), PALE, .8, 8.2, hatch="granulation")
    crown = [(1.0, .51), (1.112, .508, K), (1.113, .95), (1.1, 1.18), (1.075, .92), (1.05, .68)]
    s.glaze(P_, "wall-touch", WALL, crown, GREY, .55, 8.3)
    s.pencil(P_, "wall-line", WALL, [(.95, 1.02), (.955, 1.2), (.948, 1.4)], 8.4)
    plate(p, "wall", WALL, Y, PALE, F_, wall, .92, 1.12, holes=[gap], tone=.8)
    plate(p, "collar", WALL, M, PAPER, F_, collar, .915, 1.123, holes=[mouth], tone=.95)
    plate(p, "wall-touch", WALL, Y, GREY, F_, low, 1.118, 1.128, role="texture", tone=.55)
    plate(p, "wall-back", WALL, Y, GREY, F_, [(.512, .012, K), (.8, .01), (1.05, .016), (.82, .1), (.64, .28), (.56, .56), (.514, .8)], .912, .922, role="texture", tone=.55)
    plate(p, "collar-touch", WALL, M, PALE, F_, drip, 1.121, 1.128, role="texture", tone=.95)
    plate(p, "wall-crown", WALL, Y, GREY, P_, crown, 1.142, 1.152, role="texture", tone=.55)
    s.ground(E_, "ground", "yard", [(-.14, 0), (.5, .008), (1.2, 0), (1.42, -.01), (1.05, -.03), (.3, -.026), (-.06, -.022)])
    s.ground(F_, "ground", "yard", [(-.52, 0), (.4, .008), (1.52, 0), (1.72, -.011), (1.2, -.03), (.2, -.026), (-.4, -.024)])
    s.ground(P_, "ground", "yard", [(.8, -.42), (1.2, -.41), (1.26, -.15), (1.42, -.3), (1.36, -.49), (1.0, -.52)])
    s.ground(P_, "ground-wall", "yard", [(1.1, .5), (1.13, .85), (1.13, 1.2), (1.24, .95), (1.27, .6), (1.18, .45)])


def s100(p):
    s = p.s
    cheeks = {1: dict(z=4, bow=(.004, 0, -.005, 0), touch=[(.14, .016), (.45, .014, K), (.452, .23), (.42, .1), (.3, .05)], crust=[(.068, .035), (.23, .035, K), (.255, .11, K), (.15, .125), (.072, .1)], drop=[(.15, .024), (.226, .04, K), (.246, .104, K), (.2, .072)]),
              2: dict(z=5, bow=(-.004, 0, .004, 0), touch=[(.05, .016), (.45, .014, K), (.452, .28, K), (.43, .16), (.34, .06), (.18, .05)], crust=[(.088, .195), (.268, .205, K), (.272, .282, K), (.1, .284)], drop=[(.18, .186), (.26, .208, K), (.251, .24), (.262, .274, K), (.22, .23)]),
              3: dict(z=1, bow=(.003, 0, -.004, 0), touch=[(.22, .014), (.45, .015, K), (.452, .17), (.4, .055), (.31, .075)], crust=[(.064, .035), (.152, .025, K), (.16, .118, K), (.068, .122)], drop=[(.11, .05), (.146, .034, K), (.152, .108, K), (.125, .08)])}
    left = {1: [(.05, .018, K), (.36, .016), (.18, .07), (.052, .18)], 2: [(.05, .018, K), (.24, .016), (.13, .1), (.052, .27)], 3: [(.05, .018, K), (.43, .018), (.2, .06), (.054, .12)]}
    for d, q in cheeks.items():
        b, i, z, o = "damper-%d" % d, "d%d-" % d, q["z"], D[d]
        body = on(d, quad(.012, .488, 0, .3, q["bow"], .4))
        if d != 3: veil(s, E_, i + "casing", b, body, z - .3)
        s.wash(E_, i + "casing", b, body, BLUE, .85, z)
        s.glaze(E_, i + "touch", b, on(d, q["touch"]), GREY, .62, z + .1)
        s.glaze(E_, i + "crust-under", b, on(d, q["crust"]), PAPER, .95, z + .15)
        s.wash(E_, i + "crust", b, on(d, q["crust"]), PAPER, .95, z + .2)
        s.glaze(E_, i + "crust-drop", b, on(d, q["drop"]), PALE, .95, z + .22)
        s.wash(E_, i + "release", b, on(d, quad(.29, .355, .19, .27, (0, 0, 0, .002))), GREY, .55, z + .3, role="texture")
        s.wash(E_, i + "drive", b, on(d, quad(.374, .466, .024, .276, (.003, -.002, .002, .003))), PALE, .9, z + .4)
        s.glaze(E_, i + "drive-touch", b, on(d, [(.392, .034), (.458, .034, K), (.459, .255), (.437, .18), (.42, .09)]), GREY, .75, z + .42)
        for name, x0, x1, sw in (("rear", 0, .03, BLUE), ("front", .47, .5, GREY)):
            s.wash(E_, i + "rim-" + name, b, on(d, quad(x0, x1, -.03, .33, (0, .002, 0, .002))), sw, .9 if sw == BLUE else .45, z + .6, role="texture")
        ring, hole = face(d, quad(-.23, .23, -.03, .33, (.003, -.003, -.003, .003), .4 + .1 * (d - 1))), face(d, quad(-.186, .186, .014, .286, (-.003, .002, .003, -.003), .6 - .1 * (d - 1)))
        plate(p, i + "casing", b, G, BLUE, F_, face(d, quad(-.2, .2, 0, .3, (.003, -.002, -.003, .002))), o[0] + .01, o[0] + .49, holes=[face(d, quad(-.187, .187, .013, .287))])
        plate(p, i + "frame-rear", b, G, BLUE, F_, ring, o[0], o[0] + .026, holes=[hole], tone=.9)
        plate(p, i + "frame-front", b, G, BLUE, F_, ring, o[0] + .474, o[0] + .5, holes=[hole], tone=.9)
        plate(p, i + "touch", b, G, GREY, E_, on(d, q["touch"]), -.212, -.196, role="texture", tone=.62)
        plate(p, i + "touch-left", b, G, GREY, E_, on(d, left[d]), .196, .212, role="texture", tone=.62)
        plate(p, i + "inside", b, G, GREY, P_, top(d, [(.23, -.178), (.46, -.18, K), (.462, .05), (.4, -.03), (.31, -.13)]), o[1] + .27, o[1] + .29, role="texture", tone=.62)
        plate(p, i + "crust", b, M, PAPER, E_, on(d, q["crust"]), -.216, -.198, tone=.95)
        plate(p, i + "crust-drop", b, M, PALE, E_, on(d, q["drop"]), -.225, -.214, role="texture", tone=.95)
        plate(p, i + "crust-left", b, M, PAPER, E_, on(d, {1: [(.08, .04), (.26, .06), (.24, .19), (.1, .18)], 2: [(.07, .17), (.25, .18), (.24, .278), (.09, .274)], 3: [(.09, .03), (.25, .04), (.262, .14), (.09, .13)]}[d]), .198, .216, tone=.95)
        plate(p, i + "drive", b, H, PALE, E_, on(d, quad(.374, .466, .024, .276, (.003, -.002, .002, .003))), -.289, -.198, tone=.9)
        plate(p, i + "drive-touch", b, H, GREY, E_, on(d, [(.392, .034), (.458, .034, K), (.459, .255), (.437, .18), (.42, .09)]), -.298, -.286, role="texture", tone=.75)
        plate(p, i + "drive-side", b, H, GREY, F_, face(d, [(-.275, .035, K), (-.207, .033, K), (-.208, .26), (-.235, .13)]), o[0] + .462, o[0] + .474, role="texture", tone=.75)
        plate(p, i + "release", b, H, GREY, E_, on(d, quad(.29, .355, .19, .27, (0, 0, 0, .002))), -.24, -.198, role="texture", tone=.55)
        views = (F_,) if d != 1 else ()
        leaf(p, d, "blade", [(-.138, 0, 0, .02, .184, 12), (.02, .002, .001, .021, .185, 12), (.138, 0, 0, .02, .184, 12)], PAPER, {1: 3.1, 2: 5.1, 3: 7.1}[d], views=views)
        leaf(p, d, "blade-cool", {1: [(-.128, -.021, .03, .004, .13), (-.09, -.022, .08, .006, .085), (.02, -.021, .155, .004, .018)], 2: [(-.128, -.021, .02, .004, .145), (-.07, -.022, .09, .006, .075), (.07, -.021, .155, .004, .018)], 3: [(-.128, -.021, .06, .004, .105), (-.1, -.022, .1, .006, .068), (-.02, -.021, .155, .004, .018)]}[d], COOL, {1: 3.2, 2: 5.2, 3: 7.2}[d], line=False, tone=.85, views=views)
    for d, z in ((2, 5), (3, 7)):
        b, i = "damper-%d" % d, "d%d-" % d
        ring, hole = face(d, quad(-.23, .23, -.03, .33, (.003, -.003, -.003, .003), .4 + .1 * (d - 1))), face(d, quad(-.186, .186, .014, .286, (-.003, .002, .003, -.003), .6 - .1 * (d - 1)))
        if d == 2:
            s.wash(F_, i + "mouth", b, face(d, quad(-.192, .192, .008, .292)), BLUE, .6, z, role="texture")
            s.glaze(F_, i + "gloom", b, face(d, [(-.178, .278, K), (.176, .277, K), (.02, .25), (-.13, .235), (-.176, .1)]), GREY, .6, z + .4)
        else: leaf(p, d, "blade-gloom", [(.134, -.021, -.03, .004, .15), (.105, -.022, -.09, .006, .09), (.07, -.022, -.155, .006, .024), (0, -.021, -.172, .004, .008)], GREY, 7.4, line=False, tone=.6)
        s.wash(F_, i + "drive", b, face(d, quad(-.289, -.206, .024, .276, (.002, 0, .002, .003))), PALE, .9, z + .5)
        s.glaze(F_, i + "drive-touch", b, face(d, [(-.268, .034), (-.214, .033, K), (-.214, .25), (-.236, .13)]), GREY, .75, z + .52)
        s.wash(F_, i + "frame-under", b, ring, PAPER, .95, z + .7, role="texture", holes=[hole])
        s.wash(F_, i + "frame", b, ring, BLUE, .9, z + .8, holes=[hole])
    legs = {1: [(0, -.022, K), (.222, -.022, K), (.223, .22), (.2, .14), (.198, .006, K), (.1, .004)], 2: [(-.12, -.022, K), (.222, -.022, K), (.223, .27), (.2, .17), (.198, .006, K), (0, .004)], 3: [(.04, -.022, K), (.222, -.022, K), (.223, .31), (.2, .21), (.198, .006, K), (.12, .004)]}
    for d, leg in legs.items():
        if d != 1: s.glaze(F_, "d%d-legs" % d, "damper-%d" % d, face(d, leg), GREY, .62, {2: 5.85, 3: 7.85}[d])
        plate(p, "d%d-legs" % d, "damper-%d" % d, G, GREY, F_, face(d, leg), D[d][0] + .494, D[d][0] + .508, role="texture", tone=.62)
    roofs = {1: (3, [(.2, -.185), (.46, -.186, K), (.46, .0), (.35, -.1)], [(.08, -.17), (.225, -.165, K), (.265, -.04, K), (.13, .01), (.07, -.09)], [(.16, -.176), (.22, -.158, K), (.225, -.1), (.255, -.044, K), (.2, -.08)]),
             2: (3, [(.28, -.185), (.46, -.186, K), (.46, .08), (.4, -.05)], [(.09, -.08), (.2, -.1, K), (.27, -.04, K), (.268, .1, K), (.12, .12)], [(.205, -.092, K), (.262, -.036, K), (.243, .03), (.258, .092, K), (.21, .02)]),
             3: (6, [(.17, -.184), (.46, -.186, K), (.462, .13), (.4, 0), (.31, -.12)], [(.135, .0), (.262, -.04, K), (.282, .11, K), (.2, .168, K), (.12, .125)], [(.21, -.002), (.256, -.03, K), (.248, .04), (.27, .106, K), (.215, .08)])}
    for d, (z, touch, crust, drop) in roofs.items():
        b, i, y = "damper-%d" % d, "d%d-" % d, D[d][1] + .3
        s.wash(P_, i + "drive", b, top(d, quad(.374, .466, -.289, -.2)), GREY, .6, z)
        s.wash(P_, i + "release", b, top(d, quad(.29, .355, -.242, -.2)), GREY, .5, z, role="texture")
        roof = top(d, quad(.012, .488, -.2, .2, (.004, 0, -.004, 0), .3 + .1 * d))
        veil(s, P_, i + "roof", b, roof, z + .06, 3 if d == 3 else 2)
        s.wash(P_, i + "roof", b, roof, BLUE, .85, z + .1)
        s.glaze(P_, i + "roof-touch", b, top(d, touch), GREY, .62, z + .2)
        s.glaze(P_, i + "slab-under", b, top(d, crust), PAPER, .95, z + .25)
        s.wash(P_, i + "slab", b, top(d, crust), PAPER, .95, z + .3)
        s.glaze(P_, i + "slab-drop", b, top(d, drop), PALE, .95, z + .32)
        plate(p, i + "roof-touch", b, G, GREY, P_, top(d, touch), y - .004, y + .011, role="texture", tone=.62)
        plate(p, i + "slab", b, M, PAPER, P_, top(d, crust), y - .002, y + .016, tone=.95)
        plate(p, i + "slab-drop", b, M, PALE, P_, top(d, drop), y + .014, y + .024, role="texture", tone=.95)
        for name, x0, x1, sw in (("rear", 0, .03, BLUE), ("front", .47, .5, GREY)):
            s.wash(P_, i + "rim-" + name, b, top(d, quad(x0, x1, -.23, .23, (0, .002, 0, .002))), sw, .9 if sw == BLUE else .45, z + .5, role="texture")
    pallet = [(0, 0, K), (.6, .001), (1.2, 0, K), (1.2, .144, K), (.5, .147), (0, .144, K)]
    forks = [quad(.147, .525, .026, .1, (.002, -.002, 0, .002)), quad(.675, 1.053, .026, .1, (-.001, .003, .002, -.002))]
    veil(s, E_, "pallet", PAL, pallet, 6, holes=forks)
    s.wash(E_, "pallet", PAL, pallet, OCHRE, .9, 6.2, holes=forks)
    s.glaze(E_, "pallet-touch", PAL, [(.6, .11), (1.186, .106, K), (1.187, .136, K), (.9, .126)], OCHRE2, .7, 6.3)
    lumps = ([(.075, .012), (.137, .012, K), (.137, .095), (.112, .06)], [(.588, .012), (.665, .012, K), (.665, .096), (.638, .055)], [(1.11, .012), (1.19, .012, K), (1.19, .098), (1.158, .06)])
    for k, q in enumerate(lumps):
        s.glaze(E_, "foot-touch-%d" % k, PAL, q, OCHRE2, .7, 6.3)
        plate(p, "foot-touch-%d" % k, PAL, W, OCHRE2, E_, q, -.409, -.395, role="texture", tone=.7)
        x = (.0725, .6, 1.1275)[k]
        for j, (w, h) in enumerate(((-.35, .05), (0, .0725), (.35, .05))):
            up(p, "block-%d-%d" % (k, j), PAL, W, OCHRE, (x, .02, w, .0725, h, 8), (x + .003, .06, w + .001, .071, h - .002, 8), (x, .102, w, .0725, h, 8))
    for k, (w, h) in enumerate(((-.35, .05), (0, .0725), (.35, .05))):
        along(p, "skid-%d" % k, PAL, W, OCHRE, (0, .013, w, h, .013, 8), (.5, .0125, w + .002, h - .003, .0125, 8), (1.2, .013, w, h, .013, 8))
        s.wash(F_, "foot-%d" % k, PAL, quad(w - h, w + h, 0, .104, (0, .003, 0, -.002)), OCHRE, .9, 2)
        s.glaze(F_, "foot-touch-%d" % k, PAL, [(w, .012), (w + h - .01, .01, K), (w + h - .01, .092), (w + h * .5, .055)], OCHRE2, .7, 2.1)
    s.wash(F_, "deck-end", PAL, quad(-.4, .4, .1, .144, (.003, -.001, .001, .001)), OCHRE, .9, 2.2)
    s.glaze(F_, "deck-end-touch", PAL, [(-.05, .107), (.386, .106, K), (.387, .136, K), (.15, .124)], OCHRE2, .7, 2.3)
    s.wash(P_, "deck", PAL, quad(0, 1.2, -.4, .4, (.004, -.003, -.004, .003)), OCHRE, .9, 1)
    s.glaze(P_, "deck-touch", PAL, [(.5, -.385), (1.185, -.386, K), (1.186, -.2), (1.1, -.31), (.8, -.355)], OCHRE2, .7, 1.1)
    s.pencil(P_, "deck-line-0", PAL, [(.03, -.248), (.6, -.252), (1.17, -.247)], 1.2)
    s.pencil(P_, "deck-line-1", PAL, [(.03, .25), (.6, .246), (1.17, .251)], 1.2)
    for k, (a, c) in enumerate(((-.4, -.27), (-.225, .225), (.27, .4))):
        plate(p, "deck-%d" % k, PAL, W, OCHRE, P_, quad(0, 1.2, a, c, (.002, .001, -.002, 0), .4 + .1 * k), .1, .144, tone=.9)
    lath = quad(.07, 1.13, .504, .544, (.003, 0, .003, 0), .4)
    veil(s, E_, "lath", SPA, lath, 3)
    s.wash(E_, "lath", SPA, lath, PINE, .9, 3.2)
    s.glaze(E_, "lath-touch", SPA, [(.65, .51), (1.118, .51, K), (1.119, .537, K), (.95, .525)], PINE2, .65, 3.3)
    plate(p, "lath-touch", SPA, W, PINE2, E_, [(.65, .51), (1.118, .51, K), (1.119, .537, K), (.95, .525)], -.18, -.166, role="texture", tone=.65)
    for k, w in enumerate((-.14, .14)):
        rail = quad(.07, 1.13, w - .03, w + .03, (.003, 0, -.002, 0), .6 - .2 * k)
        s.wash(F_, "lath-%d" % k, SPA, quad(w - .032, w + .032, .502, .546), PINE, .9, 3)
        veil(s, P_, "lath-%d" % k, SPA, rail, 4)
        s.wash(P_, "lath-%d" % k, SPA, rail, PINE, .9, 4.2)
        along(p, "lath-%d" % k, SPA, W, PINE, (.07, .524, w, .03, .02, 8), (.5, .5245, w + .002, .029, .0195, 8), (1.13, .524, w, .03, .02, 8))
    edge = quad(.92, 1.12, 0, 1.15, (0, .003, -.003, -.003), .45)
    veil(s, E_, "wall", WALL, edge, 2, 3)
    s.wash(E_, "wall", WALL, edge, PALE, .8, 2.2, hatch="granulation")
    shade = [(1.02, .57), (1.105, .565, K), (1.106, .98), (1.075, .82)]
    s.glaze(E_, "wall-touch", WALL, shade, GREY, .55, 2.3)
    wall, gap = quad(.5, 1.5, 0, 1.15, (0, -.005, -.006, .004), .4), quad(.75, 1.25, .5, .9, (.004, -.004, -.004, .003), .55)
    mouth = quad(.803, 1.197, .553, .847, (-.003, .002, .003, -.002))
    s.wash(F_, "wall", WALL, wall, PALE, .8, 1, holes=[gap], hatch="granulation")
    s.wash(F_, "collar", WALL, gap, PAPER, .95, 1.2, holes=[mouth])
    low = [(.78, .02, K), (1.478, .02, K), (1.482, .4), (1.478, .68, K), (1.44, .42), (1.34, .2), (1.18, .18), (1.02, .09)]
    s.glaze(F_, "wall-touch", WALL, low, GREY, .55, 1.3)
    drip = [(.98, .515), (1.235, .512, K), (1.238, .8), (1.208, .66), (1.204, .546, K)]
    s.glaze(F_, "collar-touch", WALL, drip, PALE, .95, 1.35)
    s.pencil(F_, "wall-joint-0", WALL, [(.51, .25), (.85, .254), (1.25, .249)], 1.5)
    s.pencil(F_, "wall-joint-1", WALL, [(.51, 1.0), (.95, .996), (1.4, 1.001)], 1.5)
    veil(s, P_, "wall", WALL, quad(.92, 1.12, .5, 1.5), 8, 3)
    s.wash(P_, "wall", WALL, quad(.92, 1.12, .5, 1.5, (0, .003, 0, -.004), .5), PALE, .8, 8.2, hatch="granulation")
    crown = [(1.0, .52), (1.105, .518, K), (1.106, .98), (1.085, 1.08), (1.05, .75)]
    s.glaze(P_, "wall-touch", WALL, crown, GREY, .55, 8.3)
    plate(p, "wall", WALL, Y, PALE, F_, wall, .92, 1.12, holes=[gap], tone=.8)
    plate(p, "collar", WALL, M, PAPER, F_, gap, .912, 1.126, holes=[mouth], tone=.95)
    plate(p, "wall-touch", WALL, Y, GREY, F_, low, 1.115, 1.133, role="texture", tone=.55)
    plate(p, "collar-touch", WALL, M, PALE, F_, drip, 1.122, 1.136, role="texture", tone=.95)
    plate(p, "wall-shade", WALL, Y, GREY, E_, shade, .488, .505, role="texture", tone=.55)
    plate(p, "wall-crown", WALL, Y, GREY, P_, crown, 1.14, 1.158, role="texture", tone=.55)
    plate(p, "wall-back", WALL, Y, GREY, F_, [(.52, .02, K), (.95, .018), (.7, .2), (.58, .5), (.522, .7)], .905, .925, role="texture", tone=.55)
    s.ground(E_, "ground", "yard", [(-.16, 0), (.55, .012), (1.25, 0), (1.48, -.02), (.9, -.05), (-.05, -.04)])
    s.ground(F_, "ground", "yard", [(-.55, 0), (.45, .012), (1.55, 0), (1.76, -.02), (1.0, -.05), (-.42, -.04)])
    s.ground(P_, "ground", "yard", [(.8, -.43), (1.2, -.42), (1.28, -.12), (1.46, -.32), (1.36, -.53), (1.0, -.55)])
    s.ground(P_, "ground-wall", "yard", [(1.1, .48), (1.13, .9), (1.13, 1.22), (1.27, .92), (1.29, .56)])


def s200(p):
    s = p.s
    girder = [(0, -.03, K), (.055, -.03, K), (.058, .004, K), (.25, .008), (.442, .004, K), (.445, -.03, K), (.5, -.03, K), (.503, .15), (.5, .33, K), (.445, .33, K), (.442, .296, K), (.25, .292), (.058, .296, K), (.055, .33, K), (0, .33, K), (-.003, .15)]
    low = {1: [(.08, .025), (.32, .022), (.318, .13), (.2, .07)], 2: [(.16, .024), (.32, .022), (.322, .22), (.27, .11)], 3: [(.07, .024), (.32, .022), (.318, .085), (.2, .1)]}
    drives = {1: quad(.33, .465, .024, .276, (.004, -.004, .003, .004)), 2: quad(.33, .465, .024, .276, (-.003, .003, .004, -.004)), 3: quad(.33, .465, .024, .276, (.004, .004, -.004, .004), .6)}
    left = {1: [(.075, .03, K), (.36, .03), (.17, .11), (.077, .2)], 2: [(.075, .03, K), (.25, .03), (.15, .15), (.077, .27)], 3: [(.075, .03, K), (.42, .032), (.22, .085), (.077, .13)]}
    for d, z in ((1, 4), (2, 5), (3, 1)):
        b, i, o = "damper-%d" % d, "d%d-" % d, D[d]
        if d != 3: veil(s, E_, i + "casing", b, on(d, girder), z - .3)
        s.wash(E_, i + "casing", b, on(d, girder), BLUE, .85, z)
        s.glaze(E_, i + "touch", b, on(d, low[d]), GREY, .55, z + .1)
        s.wash(E_, i + "drive", b, on(d, drives[d]), GREY, .8, z + .4, role="texture")
        ring, hole = face(d, quad(-.23, .23, -.03, .33, (.005, -.005, -.005, .005), .35 + .1 * d)), face(d, quad(-.172, .172, .028, .272, (-.004, .004, .004, -.004), .65 - .1 * d))
        plate(p, i + "casing", b, G, BLUE, F_, face(d, quad(-.2, .2, .002, .298, (.004, -.002, -.004, .002))), o[0] + .02, o[0] + .48, holes=[face(d, quad(-.174, .174, .026, .274))])
        plate(p, i + "frame-rear", b, G, BLUE, F_, ring, o[0], o[0] + .052, holes=[hole], tone=.9)
        plate(p, i + "frame-front", b, G, BLUE, F_, ring, o[0] + .448, o[0] + .5, holes=[hole], tone=.9)
        plate(p, i + "touch", b, G, GREY, E_, on(d, low[d]), -.222, -.19, role="texture", tone=.55)
        plate(p, i + "touch-left", b, G, GREY, E_, on(d, left[d]), .19, .22, role="texture", tone=.55)
        plate(p, i + "drive", b, H, GREY, E_, on(d, drives[d]), -.29, -.19, role="texture", tone=.8)
        plate(p, i + "inside", b, G, GREY, P_, top(d, [(.26, -.162), (.44, -.164, K), (.442, .06), (.35, -.06)]), o[1] + .25, o[1] + .28, role="texture", tone=.62)
        views = (F_,) if d != 1 else ()
        leaf(p, d, "blade", [(-.125, 0, 0, .024, .17, 12), (.03, .003, .002, .025, .1715, 12), (.125, 0, 0, .024, .17, 12)], PAPER, {1: 3.1, 2: 5.1, 3: 7.1}[d], line=False, views=views)
        leaf(p, d, "blade-cool", {1: [(-.108, -.025, .04, .008, .11), (-.05, -.027, .1, .01, .055), (.03, -.025, .13, .008, .024)], 2: [(-.108, -.025, .03, .008, .12), (-.03, -.027, .1, .01, .055), (.07, -.025, .13, .008, .024)], 3: [(-.108, -.025, .06, .008, .09), (-.07, -.027, .1, .01, .055), (-.01, -.025, .13, .008, .024)]}[d], COOL, {1: 3.2, 2: 5.2, 3: 7.2}[d], line=False, tone=.9, views=views)
        if d == 1: continue
        y = {2: 5, 3: 7}[d]
        if d == 2:
            s.wash(F_, i + "mouth", b, face(d, quad(-.184, .184, .016, .284)), BLUE, .6, y, role="texture")
            s.glaze(F_, i + "gloom", b, face(d, [(-.16, .262, K), (.158, .26, K), (-.06, .222), (-.158, .11)]), GREY, .55, y + .4)
        else: leaf(p, d, "blade-gloom", [(.118, -.025, -.03, .008, .13), (.085, -.027, -.105, .01, .055), (.02, -.025, -.15, .008, .012)], GREY, 7.4, line=False, tone=.55)
        s.wash(F_, i + "drive", b, face(d, quad(-.29, -.2, .024, .276, (.004, 0, .004, .004))), GREY, .8, y + .5, role="texture")
        s.wash(F_, i + "frame-under", b, ring, PAPER, .95, y + .7, role="texture", holes=[hole])
        s.wash(F_, i + "frame", b, ring, BLUE, .9, y + .8, holes=[hole])
    legs = {1: [(.02, -.018, K), (.216, -.018, K), (.217, .2), (.186, .13), (.184, .016, K)], 2: [(-.1, -.018, K), (.216, -.018, K), (.217, .26), (.186, .17), (.184, .016, K)], 3: [(.05, -.018, K), (.216, -.018, K), (.217, .3), (.186, .2), (.184, .016, K)]}
    for d, leg in legs.items():
        if d != 1: s.glaze(F_, "d%d-legs" % d, "damper-%d" % d, face(d, leg), GREY, .6, {2: 5.85, 3: 7.85}[d])
        plate(p, "d%d-legs" % d, "damper-%d" % d, G, GREY, F_, face(d, leg), D[d][0] + .49, D[d][0] + .515, role="texture", tone=.6)
    lid = [(0, -.23, K), (.055, -.23, K), (.058, -.198, K), (.25, -.194), (.442, -.198, K), (.445, -.23, K), (.5, -.23, K), (.503, 0), (.5, .23, K), (.445, .23, K), (.442, .198, K), (.25, .202), (.058, .198, K), (.055, .23, K), (0, .23, K), (-.003, 0)]
    crusts = {1: [(.07, -.13, K), (.21, -.15, K), (.275, -.05, K), (.2, .0), (.19, .075, K), (.08, .04, K)], 2: [(.08, -.1, K), (.2, -.125, K), (.275, .02, K), (.2, .1, K), (.075, .07, K)], 3: [(.08, -.06, K), (.19, -.145, K), (.28, -.02, K), (.255, .085, K), (.17, .06), (.09, .1, K)]}
    glooms = {1: [(.28, -.175), (.43, -.17, K), (.43, .06), (.36, -.06)], 2: [(.3, -.17), (.43, -.17, K), (.43, .12), (.37, .02)], 3: [(.24, -.172), (.43, -.17, K), (.432, .15), (.36, 0)]}
    for d, z in ((1, 3), (2, 3), (3, 6)):
        b, i, y = "damper-%d" % d, "d%d-" % d, D[d][1] + .3
        s.wash(P_, i + "drive", b, top(d, quad(.33, .465, -.29, -.19)), GREY, .8, z, role="texture")
        veil(s, P_, i + "lid", b, top(d, lid), z + .06, 3 if d == 3 else 2)
        s.wash(P_, i + "lid", b, top(d, lid), BLUE, .85, z + .1)
        s.glaze(P_, i + "lid-touch", b, top(d, glooms[d]), GREY, .6, z + .2)
        s.glaze(P_, i + "crust-under", b, top(d, crusts[d]), PAPER, .95, z + .25)
        s.glaze(P_, i + "crust", b, top(d, crusts[d]), PAPER, .95, z + .3)
        plate(p, i + "lid-touch", b, G, GREY, P_, top(d, glooms[d]), y - .01, y + .018, role="texture", tone=.6)
        plate(p, i + "crust", b, M, PAPER, P_, top(d, crusts[d]), y - .01, y + .016, role="texture", tone=.95)
    pallet = [(0, 0, K), (.145, 0, K), (.147, .098, K), (.525, .1, K), (.5275, 0, K), (.6725, 0, K), (.675, .1, K), (1.053, .098, K), (1.055, 0, K), (1.2, 0, K), (1.203, .07), (1.2, .144, K), (.6, .148), (0, .144, K), (-.003, .08)]
    veil(s, E_, "pallet", PAL, pallet, 6)
    s.wash(E_, "pallet", PAL, pallet, OCHRE, .9, 6.2)
    toe = [(.8, .108), (1.07, .104), (1.075, .015, K), (1.187, .015, K), (1.188, .13, K), (.98, .128)]
    s.glaze(E_, "pallet-touch", PAL, toe, OCHRE2, .7, 6.3)
    plate(p, "pallet-touch", PAL, W, OCHRE2, E_, toe, -.418, -.385, role="texture", tone=.7)
    s.wash(F_, "pallet", PAL, [(-.4, 0, K), (-.3, 0, K), (-.298, .098, K), (-.075, .1, K), (-.073, 0, K), (.073, 0, K), (.075, .1, K), (.298, .098, K), (.3, 0, K), (.4, 0, K), (.403, .08), (.4, .144, K), (0, .147), (-.4, .144, K), (-.403, .07)], OCHRE, .9, 2)
    s.glaze(F_, "pallet-touch", PAL, [(.02, .11), (.312, .106), (.315, .014, K), (.388, .014, K), (.389, .132, K), (.2, .128)], OCHRE2, .7, 2.1)
    s.wash(P_, "pallet", PAL, quad(0, 1.2, -.4, .4, (.006, -.004, -.006, .004)), OCHRE, .9, 1)
    s.glaze(P_, "pallet-touch", PAL, [(.55, -.375), (1.17, -.372, K), (1.172, -.12), (1.12, -.29), (.85, -.33)], OCHRE2, .7, 1.1)
    plate(p, "deck", PAL, W, OCHRE, P_, quad(0, 1.2, -.4, .4, (.006, -.004, -.006, .004)), .098, .144, tone=.9)
    for k, x in enumerate((.0725, .6, 1.1275)):
        for j, (w, h) in enumerate(((-.35, .05), (0, .0725), (.35, .05))):
            up(p, "block-%d-%d" % (k, j), PAL, W, OCHRE, (x, 0, w, .0725, h, 8), (x + .003, .05, w + .002, .071, h - .002, 8), (x, .102, w, .0725, h, 8))
    lath = quad(.07, 1.13, .497, .551, (.004, 0, .003, 0), .4)
    veil(s, E_, "lath", SPA, lath, 3)
    s.wash(E_, "lath", SPA, lath, PINE, .95, 3.2, role="texture")
    for k, w in enumerate((-.14, .14)):
        s.wash(F_, "lath-%d" % k, SPA, quad(w - .034, w + .034, .497, .551), PINE, .95, 3, role="texture")
        rail = quad(.07, 1.13, w - .034, w + .034, (.004, 0, -.003, 0), .4 + .2 * k)
        veil(s, P_, "lath-%d" % k, SPA, rail, 4)
        s.wash(P_, "lath-%d" % k, SPA, rail, PINE, .95, 4.2, role="texture")
        along(p, "lath-%d" % k, SPA, W, PINE, (.07, .524, w, .034, .027, 8), (.55, .5245, w + .003, .033, .026, 8), (1.13, .524, w, .034, .027, 8))
    edge = quad(.92, 1.12, 0, 1.15, (0, .005, -.004, -.005), .4)
    veil(s, E_, "wall", WALL, edge, 2, 3)
    s.wash(E_, "wall", WALL, edge, PALE, .85, 2.2)
    shade = [(1.0, .59), (1.09, .58, K), (1.092, 1.0), (1.05, .82)]
    s.glaze(E_, "wall-touch", WALL, shade, GREY, .5, 2.3)
    wall, gap = quad(.5, 1.5, 0, 1.15, (0, -.008, -.01, .008), .4), quad(.8, 1.2, .55, .85, (-.004, .004, .005, -.004), .55)
    s.wash(F_, "wall", WALL, wall, PALE, .85, 1, holes=[gap])
    low = [(.9, .035, K), (1.46, .035, K), (1.462, .56, K), (1.39, .26), (1.2, .17)]
    s.glaze(F_, "wall-touch", WALL, low, GREY, .5, 1.3)
    veil(s, P_, "wall", WALL, quad(.92, 1.12, .5, 1.5), 8, 3)
    s.wash(P_, "wall", WALL, quad(.92, 1.12, .5, 1.5, (0, .005, 0, -.006), .5), PALE, .85, 8.2)
    crown = [(.99, .54), (1.09, .535, K), (1.092, .98), (1.05, .8)]
    s.glaze(P_, "wall-touch", WALL, crown, GREY, .5, 8.3)
    plate(p, "wall", WALL, Y, PALE, F_, wall, .92, 1.12, holes=[gap])
    plate(p, "wall-touch", WALL, Y, GREY, F_, low, 1.11, 1.143, role="texture", tone=.5)
    plate(p, "wall-shade", WALL, Y, GREY, E_, shade, .478, .51, role="texture", tone=.5)
    plate(p, "wall-crown", WALL, Y, GREY, P_, crown, 1.135, 1.165, role="texture", tone=.5)
    plate(p, "wall-back", WALL, Y, GREY, F_, [(.54, .035, K), (1.0, .035), (.74, .24), (.545, .66)], .895, .93, role="texture", tone=.5)
    s.ground(E_, "ground", "yard", [(-.2, 0), (.55, .02), (1.35, 0), (1.55, -.05), (.7, -.1), (-.08, -.08)])
    s.ground(F_, "ground", "yard", [(-.6, 0), (.45, .02), (1.62, 0), (1.85, -.05), (.8, -.1), (-.46, -.08)])
    s.ground(P_, "ground", "yard", [(.8, -.44), (1.2, -.43), (1.3, -.1), (1.52, -.36), (1.34, -.6), (1.0, -.6)])
    s.ground(P_, "ground-wall", "yard", [(1.1, .47), (1.13, 1.0), (1.17, 1.24), (1.33, .85), (1.3, .5)])


def s500(p):
    s = p.s
    bands = {1: (quad(.075, .6, .15, .5, (.01, .0, -.01, .008), .4), 4), 2: (quad(.6, 1.12, .15, .5, (-.008, -.01, .01, .0), .6), 5), 3: (quad(.35, .85, .5, .904, (.01, -.01, -.012, .01), .45), 1)}
    drops = {1: [(.36, .17), (.53, .175, K), (.54, .46, K), (.42, .47), (.4, .3)], 2: [(.9, .17), (1.075, .172, K), (1.085, .47, K), (.95, .455), (.955, .3)], 3: [(.6, .56), (.8, .555, K), (.81, .85, K), (.68, .862), (.69, .68)]}
    for d, (band, z) in bands.items():
        b, i = "damper-%d" % d, "d%d-" % d
        if d != 3: veil(s, E_, i + "band", b, band, z - .3)
        s.wash(E_, i + "band", b, band, BLUE, .9, z, role="body" if d == 3 else "texture")
        s.glaze(E_, i + "drive", b, drops[d], GREY, .75, z + .4)
        low, high = {1: (.15, .5), 2: (.15, .5), 3: (.5, .904)}[d]
        ring = quad(-.23, .23, low, high, (.008, -.008, -.01, .008), .35 + .1 * d)
        hole = quad(-.15, .15, D[d][1] + .045, D[d][1] + .255, (-.006, .006, .006, -.006), .65 - .1 * d)
        plate(p, i + "band", b, G, BLUE, F_, ring, {1: .075, 2: .602, 3: .35}[d], {1: .598, 2: 1.12, 3: .85}[d], holes=[hole], tone=.9)
        plate(p, i + "drive", b, H, GREY, E_, drops[d], -.305, -.215, role="texture", tone=.75)
        leaf(p, d, "blade", [(-.1, 0, 0, .037, .147, 12), (.02, .003, .003, .038, .149, 12), (.1, 0, 0, .037, .147, 12)], PAPER, {1: 3.1, 2: 5.1, 3: 7.1}[d], line=False, views=(F_,) if d != 1 else ())
        s.wash(P_, i + "drive", b, {1: quad(.37, .54, -.305, -.2), 2: quad(.91, 1.085, -.305, -.2), 3: quad(.62, .81, -.305, -.2)}[d], GREY, .75, {1: 3, 2: 3, 3: 6}[d], role="texture")
        lid = {1: quad(.075, .6, -.23, .23, (.01, 0, -.01, .008)), 2: quad(.6, 1.12, -.23, .23, (-.008, -.008, .01, 0)), 3: quad(.35, .85, -.23, .23, (.01, -.01, .012, .01), .4)}[d]
        veil(s, P_, i + "lid", b, lid, {1: 3.06, 2: 3.06, 3: 6.06}[d], 3 if d == 3 else 2)
        s.wash(P_, i + "lid", b, lid, BLUE, .9, {1: 3.1, 2: 3.1, 3: 6.1}[d], role="body" if d == 3 else "texture")
        if d == 1: continue
        y = {2: 5, 3: 7}[d]
        if d == 2: s.wash(F_, i + "mouth", b, quad(-.17, .17, D[d][1] + .02, D[d][1] + .28), BLUE, .6, y, role="texture")
        s.wash(F_, i + "drive", b, face(d, quad(-.305, -.21, .0, .295, (.008, 0, .008, .008))), GREY, .75, y + .5, role="texture")
        s.wash(F_, i + "ring", b, ring, BLUE, .95, y + .8, role="body" if d == 3 else "texture", holes=[hole])
    knee = [(-.02, .555, K), (.205, .55, K), (.208, .8), (.172, .82), (.166, .612, K), (.05, .606)]
    s.glaze(F_, "d3-knee", "damper-3", knee, GREY, .6, 7.9)
    plate(p, "d3-knee", "damper-3", G, GREY, F_, knee, .82, .885, role="texture", tone=.6)
    gloom = [(.55, -.18), (.8, -.17, K), (.8, .1), (.7, -.03)]
    s.glaze(P_, "d3-gloom", "damper-3", gloom, GREY, .6, 6.2)
    plate(p, "d3-gloom", "damper-3", G, GREY, P_, gloom, .88, .93, role="texture", tone=.6)
    veil(s, E_, "pallet", PAL, quad(0, 1.2, 0, .15), 6)
    s.wash(E_, "pallet", PAL, quad(0, 1.2, 0, .15, (.01, .008, -.006, -.008)), OCHRE, .95, 6.2, role="texture")
    toe = [(.62, .03, K), (1.17, .03, K), (1.172, .12, K), (.9, .1)]
    s.glaze(E_, "pallet-toe", PAL, toe, OCHRE2, .7, 6.3)
    plate(p, "pallet-toe", PAL, W, OCHRE2, E_, toe, -.43, -.37, role="texture", tone=.7)
    s.wash(F_, "pallet", PAL, quad(-.4, .4, 0, .15, (.01, .006, -.006, -.006)), OCHRE, .95, 2, role="texture")
    s.wash(P_, "pallet", PAL, quad(0, 1.2, -.4, .4, (.012, -.01, -.01, .01)), OCHRE, .95, 1, role="texture")
    plate(p, "pallet", PAL, W, OCHRE, P_, quad(0, 1.2, -.4, .4, (.012, -.01, -.01, .01)), 0, .149, tone=.9)
    batten = quad(.07, 1.13, .47, .57, (.008, 0, .006, 0))
    veil(s, E_, "batten", SPA, batten, 5.6)
    s.glaze(E_, "batten", SPA, batten, PINE, .95, 5.8)
    s.glaze(F_, "batten", SPA, quad(-.19, .19, .47, .57), PINE, .95, 3)
    s.glaze(P_, "batten", SPA, quad(.07, 1.13, -.19, .19, (.008, 0, -.008, 0)), PINE, .95, 2)
    plate(p, "batten", SPA, W, PINE, E_, batten, -.19, .19, tone=.9)
    edge = quad(.92, 1.12, 0, 1.15, (0, .01, -.01, -.01), .4)
    veil(s, E_, "wall", WALL, edge, 2, 3)
    s.wash(E_, "wall", WALL, edge, PALE, .9, 2.2, role="texture")
    wall, gap = quad(.5, 1.5, 0, 1.15, (0, -.015, -.018, .012), .4), quad(.8, 1.2, .53, .87, (-.008, .008, .01, -.008), .55)
    s.wash(F_, "wall", WALL, wall, PALE, .9, 1, role="texture", holes=[gap])
    low = [(1.0, .07, K), (1.43, .07, K), (1.432, .5, K), (1.3, .25)]
    s.glaze(F_, "wall-drop", WALL, low, GREY, .5, 1.3)
    veil(s, P_, "wall", WALL, quad(.92, 1.12, .5, 1.5), 8, 3)
    s.wash(P_, "wall", WALL, quad(.92, 1.12, .5, 1.5, (0, .01, 0, -.012)), PALE, .9, 8.2, role="texture")
    plate(p, "wall", WALL, Y, PALE, F_, wall, .92, 1.12, holes=[gap], tone=.9)
    plate(p, "wall-drop", WALL, Y, GREY, F_, low, 1.09, 1.165, role="texture", tone=.5)
    s.ground(E_, "ground", "yard", [(-.25, 0), (.6, .03), (1.5, 0), (1.2, -.2), (-.08, -.17)])
    s.ground(F_, "ground", "yard", [(-.68, 0), (.5, .03), (1.85, 0), (1.4, -.2), (-.42, -.17)])
    s.ground(P_, "ground", "yard", [(.8, -.46), (1.25, -.44), (1.55, -.42), (1.35, -.68), (.95, -.68)])


SHEETS = [
    (50, s50,
     [("Three pale ultramarine boxes in steps on an ochre pallet, each with a dark drive and a paper-white crust of mortar on its cheek; from ahead a flange frame round a white blade with the gloom of the casing above it, beside it the grey wall with a white collar of mortar.",
       "Drei helle Kästen in Ultramarin, gestuft auf einer Ockerpalette, jeder mit dunklem Antrieb und papierweisser Mörtelkruste auf der Wange; von vorn ein Flanschrahmen um ein weisses Klappenblatt mit dem Dunkel des Gehäuses darüber, daneben die graue Wand mit weissem Mörtelkragen."),
      ("Flange rims 17 mm, cable stubs and probe 13 to 16 mm, crusts on the top up to 21 mm in the drawing; everything else at its size.",
       "Flanschkanten 17 mm, Kabelstummel und Fühler 13 bis 16 mm, Krusten auf der Oberseite bis 21 mm breit gezeichnet; alles andere in seiner Größe."),
      ("Skids, deck boards and cross boards one band each from the side, block joints of the wall as a few pencil strokes, tape as sepia dashes, soot as one stroke per blade.",
       "Kufen, Deck- und Querbretter von der Seite je ein Band, Steinfugen der Wand als wenige Bleistiftstriche, Dichtband als Sepiastriche, Russ als ein Strich je Blatt."),
      ("Brackets, blade stops, corner holes, thermal break; the rear lower damper from ahead and the blades from the side and from above, which stay covered in every pose.",
       "Konsolen, Blattanschläge, Eckbohrungen, thermische Trennung; die hintere untere Klappe von vorn und die Blätter von der Seite und von oben, die in jeder Stellung verdeckt bleiben.")],
     [("Each casing is a hollow tube between two flange frames cut from the drawn contours, with a blade that turns inside it; drive, release, probe and crusts are bodies of their own.",
       "Jedes Gehäuse ist ein hohles Rohr zwischen zwei Flanschrahmen aus den gezeichneten Konturen, darin ein Klappenblatt, das sich dreht; Antrieb, Auslösung, Fühler und Krusten sind eigene Körper."),
      ("Sheet 7 mm, frames 14 mm deep, crusts 12 to 13 mm, second touches 4 to 10 mm proud.", "Blech 7 mm, Rahmen 14 mm tief, Krusten 12 bis 13 mm, zweite Tupfer 4 bis 10 mm vorstehend."),
      ("Touches are thin plates cut from the glazes, the hub and the axle end are drops.", "Tupfer sind dünne Platten aus den Lasuren, Nabe und Achsende sind Tropfen."),
      ("Axles inside the casing, blade stops, brackets, pencil strokes, cool glazes on the casings, ground wash.", "Achsen im Gehäuse, Blattanschläge, Konsolen, Bleistiftstriche, kühle Lasuren auf den Gehäusen, Bodenlavierung.")]),
    (100, s100,
     [("The same steps with fewer touches: one sweep per cheek, the drive half dark, the release one dot, one crust per face; the front rims turn dark without a line.",
       "Dieselben Stufen mit weniger Tupfern: ein Schwung je Wange, der Antrieb halb dunkel, die Auslösung ein Punkt, eine Kruste je Fläche; die vorderen Kanten werden ohne Linie dunkel."),
      ("Rims 30 mm, frame bars 44 mm, battens 40 mm.", "Kanten 30 mm, Rahmenbalken 44 mm, Latten 40 mm."),
      ("Pallet one wash with two fork openings, deck from above one wash with two pencil strokes, wall with two bed joints.", "Palette eine Lavierung mit zwei Gabelöffnungen, Deck von oben eine Lavierung mit zwei Bleistiftstrichen, Wand mit zwei Lagerfugen."),
      ("Cable stubs, probe and link, type plates, tape, soot, axle ends, the split of the pallet block.", "Kabelstummel, Fühler und Lot, Typenschilder, Dichtband, Russ, Achsenden, der Bruch am Palettenklotz.")],
     [("Hollow casings of 13 mm with frames and a turning blade, drive and release as blocks, wall with a proud collar of mortar.", "Hohle Gehäuse von 13 mm mit Rahmen und drehendem Blatt, Antrieb und Auslösung als Blöcke, Wand mit vorstehendem Mörtelkragen."),
      ("Frames 26 mm deep, touches 8 to 14 mm proud, crusts 16 mm.", "Rahmen 26 mm tief, Tupfer 8 bis 14 mm vorstehend, Krusten 16 mm."),
      ("Three deck boards instead of five on nine blocks and three skids.", "Drei Deckbretter statt fünf auf neun Klötzen und drei Kufen."),
      ("Cross boards, cables, probe, tape, soot, pencil strokes.", "Querbretter, Kabel, Fühler, Dichtband, Russ, Bleistiftstriche.")]),
    (200, s200,
     [("One wash per damper with its four flange lugs, on it one grey touch and the dark drive; from ahead two frames with a white blade; one crust of bare paper on each top.",
       "Eine Lavierung je Klappe mit ihren vier Flanschecken, darauf ein grauer Tupfer und der dunkle Antrieb; von vorn zwei Rahmen mit weissem Blatt; eine Kruste aus blankem Papier auf jeder Oberseite."),
      ("Rims 55 mm, frame bars 58 mm, battens 54 mm high and 68 mm wide.", "Kanten 55 mm, Rahmenbalken 58 mm, Latten 54 mm hoch und 68 mm breit."),
      ("Drive and release one block, pallet one contour with three feet, battens one pale sienna stroke without a line.", "Antrieb und Auslösung ein Block, Palette eine Kontur mit drei Füßen, Latten ein Strich in hellem Siena ohne Linie."),
      ("Mortar on the cheeks, collar of the wall opening, deck joints, all pencil strokes.", "Mörtel auf den Wangen, Kragen der Wandöffnung, Deckfugen, alle Bleistiftstriche.")],
     [("Hollow tubes with two frames and a turning blade, one block per drive, one crust per top.", "Hohle Rohre mit zwei Rahmen und drehendem Blatt, ein Block je Antrieb, eine Kruste je Oberseite."),
      ("Walls 26 mm, frames 52 mm deep, touches 15 to 32 mm proud.", "Wände 26 mm, Rahmen 52 mm tief, Tupfer 15 bis 32 mm vorstehend."),
      ("Deck one slab on nine blocks, open for the forks on all sides.", "Deck eine Platte auf neun Klötzen, auf allen Seiten offen für die Gabeln."),
      ("Skids, release, mortar on the sides, ground wash.", "Kufen, Auslösung, Mörtel an den Seiten, Bodenlavierung.")]),
    (500, s500,
     [("Three pale blots in steps over an ochre dash, each with one dark drop for its drive, parted by a pale sienna stroke; beside them a grey sheet with a square light in it.",
       "Drei helle Flecken gestuft über einem Ockerstrich, jeder mit einem dunklen Tropfen als Antrieb, getrennt durch einen Strich in hellem Siena; daneben ein graues Blatt mit einem eckigen Licht darin."),
      ("Casings widened to their flange outline, frame bars about 80 mm, battens 100 mm high, blades 200 x 294 mm.", "Gehäuse bis zum Flanschumriss verbreitert, Rahmenbalken etwa 80 mm, Latten 100 mm hoch, Blätter 200 x 294 mm."),
      ("Only the upper damper carries the pencil; the two battens are one stroke.", "Nur die obere Klappe trägt den Bleistift; die zwei Latten sind ein Strich."),
      ("Rims, feet of the pallet, every trace of use.", "Kanten, Füße der Palette, alle Gebrauchsspuren.")],
     [("Three open blocks with thick walls and a turning blade in each, a dark drop as drive, the wall one plate with its opening.", "Drei offene Blöcke mit dicken Wänden und je einem drehenden Blatt, ein dunkler Tropfen als Antrieb, die Wand eine Platte mit ihrer Öffnung."),
      ("Walls about 80 mm, drives 75 mm proud, touches 26 to 45 mm proud.", "Wände etwa 80 mm, Antriebe 75 mm vorstehend, Tupfer 26 bis 45 mm vorstehend."),
      ("Lower casings lengthened to meet, the upper one deepened to its battens.", "Untere Gehäuse bis zur Berührung verlängert, das obere bis auf die Latten vertieft."),
      ("Flanges, feet, mortar, ground wash.", "Flansche, Füße, Mörtel, Bodenlavierung.")])]
if __name__ == "__main__":
    for scale, artist, drawn, modelled in SHEETS:
        page = Garden(PATH, scale, {})
        artist(page)
        keys = ("essence", "proportions", "simplified", "omitted")
        page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
