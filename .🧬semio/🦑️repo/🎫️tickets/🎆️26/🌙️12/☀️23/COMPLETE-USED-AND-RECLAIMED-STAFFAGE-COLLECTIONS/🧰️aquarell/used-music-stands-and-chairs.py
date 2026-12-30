"""🎼 Used music stands and orchestra chairs in aquarell at 1:50, 1:100, 1:200 and 1:500: four stacked chairs as pale alizarin cushions on dark neutral brush lines, four folded stands as pale nickel lines under dark desk plates with their yellowed booklets. Every chair and every stand is a whole figure of its own on its own bones, so the set can be dealt out into a row of desks. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, ALL, text, blob
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-music-stands-and-chairs", "set"
PS, BP, UP, BK, NI, LS, PA = "painted-steel", "beech-plywood", "upholstery", "black-plastic", "nickel-steel", "lacquered-steel", "paper"
FP = (F_, P_)
INK = {"tube": (PS, "neutral-tint", .6), "rust": (PS, "burnt-sienna", .62), "ply": (BP, "yellow-ochre-pale", .88), "wool": (UP, "alizarin-pale", .88), "wool2": (UP, "alizarin", .68), "worn": (UP, "paper", .95),
       "cap": (BK, "sepia", .5), "nickel": (NI, "neutral-tint-pale", .85), "nickel2": (NI, "neutral-tint", .64), "desk": (LS, "neutral-tint-pale", .82), "desk2": (LS, "neutral-tint", .62), "desk3": (LS, "sepia", .5),
       "sheet": (PA, "paper", .95), "sheet2": (PA, "yellow-ochre-pale", .9), "fold": (PA, "graphite", .35)}
NOTES = text("Four stacked orchestra chairs with four folded music stands on the top seat, painted wet: worn wool cushions in pale alizarin with a full touch at the seat fronts, black enamel tubes as dark neutral brush lines, "
             "dulled nickel tubes as pale neutral lines, black desk plates as pale neutral washes with a dark touch low on the right, yellowed booklets as bare paper. Each chair and each stand is complete on its own bones.",
             "Vier gestapelte Orchesterstühle mit vier gefalteten Notenpulten auf dem obersten Sitz, nass gemalt: abgewetzte Wollpolster in hellem Alizarin mit vollem Tupfer an den Sitzvorderkanten, "
             "schwarz lackierte Rohre als dunkle neutrale Pinsellinien, mattes Nickelrohr als helle neutrale Linien, schwarze Pultplatten als helle neutrale Lavierung mit dunklem Tupfer unten rechts, "
             "vergilbte Hefte als blankes Papier. Jeder Stuhl und jedes Pult ist auf seinen eigenen Knochen vollständig.")
STEP = {1: (0.0, 0.0), 2: (0.04, 0.08), 3: (0.08, 0.16), 4: (0.12, 0.24)}


def zc(k, e, f, pl):
    """🪜 Paint order of a chair part: beside each other in the side view, nearer chairs on top in front, higher parts on top in plan."""
    return (e + .1 * k, 10 * k + f, pl + .1 * k)


def zs(i, j):
    """🪜 Paint order of a stand part in the pile on the top seat."""
    return (30 + i + .01 * j, 60 + i + .01 * j, 30 + i + .01 * j)


def C(p, id, k, ink, z, rings, line=False):
    """☁️ A cushion or board of chair k from hand-placed rings in the coordinates of the bottom chair."""
    dx, dy = STEP[k]
    p.cloud(id, f"chair-{k}", ink, z, *[(x + dx, y + dy, *rest) for x, y, *rest in rings])
    if not line: pool(p, {id})


def D(p, id, k, ink, z, centre, radii):
    """🟤 A touch of the brush tip on chair k."""
    dx, dy = STEP[k]
    p.dab(id, f"chair-{k}", ink, z, (centre[0] + dx, centre[1] + dy, centre[2]), radii)
    pool(p, {id})


def L(p, id, k, ink, z, points, r, views=ALL):
    """🖌️ One brush line of chair k through points of the bottom chair."""
    dx, dy = STEP[k]
    bone = f"chair-{k}"
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, [(*p.local(bone, (x + dx, y + dy, w)), r, r) for x, y, w in points], swatch, material, tone, z, line=False, views=views, tips=False)


def T(p, id, bone, ink, z, points, line=False, views=ALL, role="body"):
    """🖌️ A brush line or plate in the frame of its bone: (along, normal, lateral, half thickness, half width[, exponent])."""
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, points, swatch, material, tone, z, line=line, views=views, tips=False, role=role)


def S(p, id, bone, ink, z, sections, line=False, views=ALL):
    """🫓 A plate, sheet or flat touch in the plane of its bone: (along, normal, lateral, half thickness, half width[, exponent]) in order along the bone."""
    material, swatch, tone = p.palette[ink]
    p.soft(id, bone, sections, swatch, material, tone, z, line=line, views=views, flow=3 if line else 6)


def single(p, hidden):
    """🙈 Takes the far twin of a pair out of the side view, where two equal washes would double."""
    p.s.views[E_] = [shape for shape in p.s.views[E_] if not shape["id"].endswith(hidden)]


def ground(p, t):
    """🌊 The ultramarine stroke under the stack, thickness `t`, and its puddle to the lower right in plan."""
    p.s.ground(E_, "ground", ROOT, [(-.33, 0), (-.05, .2 * t), (.3, 0), (.47, -.4 * t), (.12, -t), (-.24, -.8 * t)])
    p.s.ground(F_, "ground", ROOT, [(-.31, 0), (0, .2 * t), (.3, 0), (.4, -.45 * t), (.06, -t), (-.25, -.75 * t)])
    p.s.ground(P_, "ground", ROOT, [(.16, -.27), (.44, -.33), (.68, -.24), (.64, -.04), (.59, -.2), (.4, -.26)])


def s50(p):
    sway = {1: (.0, .002), 2: (.003, -.002), 3: (-.002, .003), 4: (.002, -.001)}
    for k in (1, 2, 3, 4):
        a, b = sway[k]
        C(p, f"back-board-{k}", k, "ply", zc(k, 1, 1, 6), [(-.218, .631, 0, .0075, .208, 6), (-.24 + a, .735, 0, .008, .216, 6), (-.2605, .836, .002, .0075, .212, 6)])
        C(p, f"back-pad-{k}", k, "wool", zc(k, 2, 2, 7), [(-.2, .643, 0, .013, .194, 5), (-.221 + a, .74 + b, 0, .017, .202, 5), (-.241, .83, 0, .013, .196, 5)], line=True)
        C(p, f"back-touch-{k}", k, "wool2", zc(k, 3, 3, 8), [(-.193, .647, .03, .012, .15), (-.199 + a, .672, .045 + b, .016, .165), (-.206, .705, .07, .011, .12)])
        C(p, f"seat-board-{k}", k, "ply", zc(k, 4, 4, 3), [(0, .417, 0, .211, .206, 7), (.002 + a, .432, 0, .21, .205, 7)])
        C(p, f"seat-pad-{k}", k, "wool", zc(k, 5, 5, 4), [(0, .432, 0, .207, .202, 5), (.003 + a, .452 + b, .002, .212, .207, 5), (-.002, .472, 0, .203, .199, 5)], line=True)
        C(p, f"seat-touch-{k}", k, "wool2", zc(k, 6, 6, 5), [(.165, .434, 0, .05, .17), (.178 + a, .45, .01, .045, .185), (.17, .466, 0, .03, .15)])
        D(p, f"seat-wear-{k}", k, "worn", zc(k, 7, 7, 5.5), (.075 + a, .472, -.03 + 4 * b), (.06, .004, .12))
        for side, w in (("l", .225), ("r", -.225)):
            L(p, f"back-leg-{k}-{side}", k, "tube", zc(k, 8, .5, 1), [(-.242, 0, w), (-.207 + a, .2, w), (-.171, .41, w), (-.214 + b, .62, w), (-.262, .845, w)], .01)
            L(p, f"front-leg-{k}-{side}", k, "tube", zc(k, 9, 8, 1), [(.202, 0, w), (.188 + b, .205, w), (.171, .41, w)], .01)
            L(p, f"stretcher-{k}-{side}", k, "tube", zc(k, 3.5, 3.5, 2), [(-.168, .409, w * .667), (0, .412 + b, w * .667), (.168, .409, w * .667)], .009)
            D(p, f"front-glide-{k}-{side}", k, "cap", zc(k, 9.5, 8.5, .5), (.201, .008, w), (.015, .008, .015))
            D(p, f"back-glide-{k}-{side}", k, "cap", zc(k, 9.4, .6, .5), (-.241, .008, w), (.015, .008, .015))
        L(p, f"front-rail-{k}", k, "tube", zc(k, 3.6, 3.6, 2), [(.171, .41, -.222), (.171, .411 + b, 0), (.171, .41, .222)], .009, views=FP)
        L(p, f"back-rail-{k}", k, "tube", zc(k, 3.6, 3.4, 2), [(-.171, .41, -.222), (-.171, .41, .222)], .009, views=())
        D(p, f"chip-rust-{k}", k, "rust", zc(k, 9.6, 8.6, 1.5), (.192 - .004 * k, .1 + .05 * k, .225), (.013, .022, .013))
        dx, dy = STEP[k]
        p.add(blob(f"label-{k}", f"chair-{k}", PA, "paper", p.local(f"chair-{k}", (-.2535 + dx, .73 + dy, .12)), (.016, .004, .03), role="detail", tone=.95))
        p.s.pencil(E_, f"seam-{k}", f"chair-{k}", [(-.2 + dx, .452 + dy + b), (dx + a, .455 + dy), (.2 + dx, .451 + dy)], 5.5 + .1 * k)
        p.s.pencil(F_, f"seam-{k}", f"chair-{k}", [(-.195, .452 + dy), (a, .455 + dy + b), (.196, .451 + dy)], 10 * k + 5.5)
    bow = {1: .002, 2: -.002, 3: .001, 4: .003}
    ears = {1: (.02, .005), 2: (0, .027), 3: (.012, .012), 4: (.032, 0)}
    for i in (1, 2, 3, 4):
        c = bow[i]
        for leg in "bc":
            T(p, f"leg-{i}-{leg}", f"leg-{i}-{leg}", "nickel", zs(i, 0), [(0, 0, 0, .0075, .0075), (.17, c, 0, .0075, .0075), (.338, 0, 0, .0075, .0075)])
            T(p, f"foot-{i}-{leg}", f"leg-{i}-{leg}", "cap", zs(i, 1), [(.334, 0, 0, .009, .009), (.352, 0, 0, .009, .009)])
            T(p, f"strut-{i}-{leg}", f"strut-{i}-{leg}", "nickel", zs(i, 2), [(0, 0, 0, .0075, .0075), (.14, 0, 0, .0075, .0075)])
        T(p, f"outer-{i}", f"stand-{i}", "nickel", zs(i, 3), [(0, 0, 0, .008, .008), (.25, c, 0, .008, .008), (.5, 0, 0, .008, .008)])
        T(p, f"inner-{i}", f"inner-{i}", "nickel", zs(i, 4), [(0, 0, 0, .0075, .0075), (.26, -c, 0, .0075, .0075), (.5, 0, 0, .0075, .0075)])
        T(p, f"sleeve-{i}", f"sleeve-{i}", "nickel2", zs(i, 5), [(-.015, 0, 0, .012, .012), (.015, 0, 0, .013, .013)])
        T(p, f"clamp-{i}", f"stand-{i}", "nickel2", zs(i, 6), [(.47, 0, 0, .012, .012), (.5, 0, 0, .013, .013)])
        T(p, f"head-{i}", f"inner-{i}", "nickel2", zs(i, 7), [(.497, 0, 0, .014, .014), (.52, .002, 0, .019, .016), (.54, 0, 0, .014, .014)])
        T(p, f"strut-{i}-a", f"strut-{i}-a", "nickel", zs(i, 8), [(0, 0, 0, .0075, .0075), (.14, 0, 0, .0075, .0075)])
        T(p, f"leg-{i}-a", f"leg-{i}-a", "nickel", zs(i, 9), [(0, 0, 0, .0075, .0075), (.17, c, 0, .0075, .0075), (.338, 0, 0, .0075, .0075)])
        T(p, f"foot-{i}-a", f"leg-{i}-a", "cap", zs(i, 10), [(.334, 0, 0, .009, .009), (.352, 0, 0, .009, .009)])
        S(p, f"plate-{i}", f"desk-{i}", "desk", zs(i, 11), [(0, 0, 0, .0075, .236, 8), (.1, .001, c, .0075, .241, 8), (.2, 0, .002, .0075, .239, 8), (.29, 0, 0, .0075, .236, 8)])
        S(p, f"plate-touch-{i}", f"desk-{i}", "desk2", zs(i, 12), [(.03, 0, -.2, .0115, .025), (.14, 0, -.185 + c, .0115, .045), (.23, 0, -.14, .0115, .09), (.286, 0, -.11, .0115, .115)], views=FP)
        S(p, f"plate-core-{i}", f"desk-{i}", "desk3", zs(i, 13), [(.245, 0, -.2, .013, .018), (.283, 0, -.18, .013, .04)], views=FP)
        for side, w, bend in (("l", .125, ears[i][0]), ("r", -.125, ears[i][1])):
            S(p, f"ear-{i}-{side}", f"desk-{i}", "desk", zs(i, 14), [(-.044, bend, w, .0075, .108, 6), (-.002, 0, w, .0075, .113, 6)])
        S(p, f"booklet-{i}", f"desk-{i}", "sheet", zs(i, 15), [(-.006, -.0115, 0, .004, .206, 8), (.14, -.0115, .003, .004, .211, 8), (.287, -.0115, 0, .004, .207, 8)], line=True, views=FP)
        S(p, f"booklet-yellow-{i}", f"desk-{i}", "sheet2", zs(i, 16), [(.04, -.0125, -.165, .0045, .03), (.16, -.0125, -.15 + c, .0045, .05), (.22, -.0125, -.135, .0045, .06)], views=FP)
        T(p, f"fold-{i}", f"desk-{i}", "fold", zs(i, 17), [(0, -.016, 0, .002, .002), (.284, -.016, c, .002, .002)], line=True, views=FP, role="detail")
        S(p, f"ledge-{i}", f"ledge-{i}", "desk", zs(i, 18), [(0, .004, 0, .006, .238, 6), (.036, .004, 0, .006, .236, 6)], line=True)
    single(p, ("-r", "-c"))
    ground(p, .03)


def s100(p):
    sway = {1: (.002, -.002), 2: (-.003, .002), 3: (.003, .003), 4: (0, -.003)}
    for k in (1, 2, 3, 4):
        a, b = sway[k]
        C(p, f"back-{k}", k, "wool", zc(k, 2, 2, 7), [(-.205, .635, 0, .022, .2, 5), (-.228 + a, .74 + b, 0, .027, .214, 5), (-.249, .838, 0, .021, .206, 5)], line=True)
        C(p, f"back-touch-{k}", k, "wool2", zc(k, 3, 3, 8), [(-.19, .645, .03, .016, .14), (-.198, .676 + b, .05, .02, .16), (-.207, .71, .07, .013, .11)])
        C(p, f"seat-{k}", k, "wool", zc(k, 5, 5, 4), [(0, .418, 0, .208, .203, 5), (.003 + a, .446, 0, .213, .208, 5), (-.002, .473, 0, .204, .2, 5)], line=True)
        C(p, f"seat-touch-{k}", k, "wool2", zc(k, 6, 6, 5), [(.17, .428, 0, .045, .16), (.183 + a, .447, .01, .042, .18), (.172, .466, 0, .028, .14)])
        D(p, f"seat-wear-{k}", k, "worn", zc(k, 7, 7, 5.5), (.07 + a, .473, -.03 + 5 * b), (.062, .005, .125))
        for side, w in (("l", .218), ("r", -.218)):
            L(p, f"back-leg-{k}-{side}", k, "tube", zc(k, 8, .5, 1), [(-.236, 0, w), (-.203 + b, .2, w), (-.168, .41, w), (-.21 + a, .62, w), (-.256, .84, w)], .015)
            L(p, f"front-leg-{k}-{side}", k, "tube", zc(k, 9, 8, 1), [(.196, 0, w), (.183 + a, .2, w), (.168, .41, w)], .015)
            L(p, f"stretcher-{k}-{side}", k, "tube", zc(k, 3.5, 3.5, 2), [(-.165, .404, w * .69), (.165, .406 + b, w * .69)], .015)
        dx, dy = STEP[k]
        p.s.pencil(E_, f"seam-{k}", f"chair-{k}", [(-.19 + dx, .447 + dy), (dx + 2 * a, .451 + dy), (.19 + dx, .446 + dy)], 5.5 + .1 * k)
    D(p, "chip-rust-2", 2, "rust", zc(2, 9.6, 8.6, 1.5), (.188, .2, .218), (.019, .03, .019))
    bow = {1: -.003, 2: .003, 3: .002, 4: -.002}
    for i in (1, 2, 3, 4):
        c = bow[i]
        for j, leg in enumerate("bca"):
            T(p, f"leg-{i}-{leg}", f"leg-{i}-{leg}", "nickel", zs(i, j), [(0, 0, 0, .015, .015), (.17, c, 0, .015, .015), (.337, 0, 0, .015, .015)])
        T(p, f"outer-{i}", f"stand-{i}", "nickel", zs(i, 3), [(0, 0, 0, .015, .015), (.25, c, 0, .015, .015), (.5, 0, 0, .015, .015)])
        T(p, f"inner-{i}", f"inner-{i}", "nickel", zs(i, 4), [(0, 0, 0, .015, .015), (.5, 0, 0, .015, .015)])
        T(p, f"sleeve-{i}", f"sleeve-{i}", "nickel2", zs(i, 5), [(-.016, 0, 0, .019, .019), (.016, 0, 0, .019, .019)])
        T(p, f"clamp-{i}", f"stand-{i}", "nickel2", zs(i, 6), [(.468, 0, 0, .019, .019), (.502, 0, 0, .019, .019)])
        T(p, f"head-{i}", f"inner-{i}", "nickel2", zs(i, 7), [(.5, 0, 0, .02, .02), (.542, 0, 0, .021, .02)])
        top = {1: -.04, 2: 0, 3: -.04, 4: 0}[i]
        S(p, f"plate-{i}", f"desk-{i}", "desk", zs(i, 11), [(top, 0, 0, .015, .236, 6), (.12, .001, c, .015, .242, 6), (.29, 0, 0, .015, .237, 6)])
        S(p, f"plate-touch-{i}", f"desk-{i}", "desk2", zs(i, 12), [(.03, 0, -.195, .024, .03), (.15, 0, -.18 + c, .024, .05), (.24, 0, -.135, .024, .095), (.288, 0, -.11, .024, .115)], views=FP)
        if i in (2, 4):
            w = -.13 if i == 2 else .13
            S(p, f"ear-{i}", f"desk-{i}", "desk", zs(i, 14), [(-.046, .03, w, .015, .104, 6), (-.002, 0, w, .015, .108, 6)])
            S(p, f"top-{i}", f"desk-{i}", "desk", zs(i, 13), [(-.042, 0, -w * .85, .015, .13, 6), (0, 0, -w * .85, .015, .13, 6)])
        S(p, f"booklet-{i}", f"desk-{i}", "sheet", zs(i, 15), [(-.004, -.02, 0, .005, .205, 8), (.14, -.02, .003, .005, .21, 8), (.286, -.02, 0, .005, .206, 8)], line=True, views=FP)
        S(p, f"ledge-{i}", f"ledge-{i}", "desk", zs(i, 18), [(0, .006, 0, .008, .238, 6), (.04, .006, 0, .008, .235, 6)], line=True)
    single(p, ("-r", "-c"))
    ground(p, .05)


def s200(p):
    sway = {1: (-.003, .003), 2: (.004, 0), 3: (0, -.004), 4: (.003, .004)}
    for k in (1, 2, 3, 4):
        a, b = sway[k]
        C(p, f"back-{k}", k, "wool", zc(k, 2, 2, 7), [(-.2, .632, 0, .03, .21, 4), (-.226 + a, .74, 0, .036, .226, 4), (-.246, .84, 0, .03, .215, 4)], line=True)
        C(p, f"back-touch-{k}", k, "wool2", zc(k, 3, 3, 8), [(-.172, .645, .03, .02, .15), (-.182, .68 + b, .05, .026, .17), (-.194, .72, .07, .017, .12)])
        C(p, f"seat-{k}", k, "wool", zc(k, 5, 5, 4), [(0, .392, 0, .207, .215, 4), (.004 + a, .432, 0, .214, .222, 4), (-.002, .474, 0, .204, .212, 4)], line=True)
        C(p, f"seat-touch-{k}", k, "wool2", zc(k, 6, 6, 5), [(.165, .4, 0, .05, .16), (.185, .43 + b, .01, .05, .19), (.17, .462, 0, .035, .15)])
        for side, w in (("l", .2), ("r", -.2)):
            L(p, f"back-leg-{k}-{side}", k, "tube", zc(k, 8, .5, 1), [(-.22, .005, w), (-.19 + a, .2, w), (-.16, .41, w), (-.2, .62, w), (-.24, .842, w)], .03)
            L(p, f"front-leg-{k}-{side}", k, "tube", zc(k, 9, 8, 1), [(.18, 0, w), (.17 + b, .2, w), (.16, .4, w)], .03)
    bow = {1: .004, 2: -.004, 3: -.002, 4: .003}
    for i in (1, 2, 3, 4):
        c = bow[i]
        for j, leg in enumerate("bca"):
            T(p, f"leg-{i}-{leg}", f"leg-{i}-{leg}", "nickel", zs(i, j), [(0, 0, 0, .03, .03), (.17, c, 0, .03, .03), (.323, 0, 0, .024, .024)])
        T(p, f"outer-{i}", f"stand-{i}", "nickel", zs(i, 3), [(-.005, 0, 0, .03, .03), (.25, c, 0, .03, .03), (.5, 0, 0, .03, .03)])
        T(p, f"inner-{i}", f"inner-{i}", "nickel", zs(i, 4), [(0, 0, 0, .028, .028), (.5, 0, 0, .028, .028)])
        T(p, f"head-{i}", f"inner-{i}", "nickel2", zs(i, 7), [(.485, 0, 0, .036, .036), (.545, 0, 0, .037, .036)])
        S(p, f"plate-{i}", f"desk-{i}", "desk", zs(i, 11), [(-.04, 0, 0, .03, .236, 6), (.08, .002, 0, .03, .242, 6), (.2, 0, c, .03, .24, 6), (.29, 0, 0, .03, .236, 6)])
        S(p, f"plate-touch-{i}", f"desk-{i}", "desk2", zs(i, 12), [(.03, 0, -.19, .045, .035), (.15, 0, -.175 + c, .045, .06), (.24, 0, -.13, .045, .1), (.288, 0, -.11, .045, .12)], views=FP)
        S(p, f"booklet-{i}", f"desk-{i}", "sheet", zs(i, 15), [(-.004, -.036, 0, .006, .2, 6), (.14, -.036, .003, .006, .207, 6), (.286, -.036, 0, .006, .2, 6)], line=True, views=FP)
        S(p, f"ledge-{i}", f"ledge-{i}", "desk", zs(i, 18), [(0, .01, 0, .012, .236, 5), (.06, .01, 0, .012, .232, 5)])
    single(p, ("-r", "-c"))
    ground(p, .1)


def s500(p):
    sway = {1: (.005, 0), 2: (-.005, .005), 3: (0, -.006), 4: (.006, .004)}
    for k in (1, 2, 3, 4):
        a, b = sway[k]
        C(p, f"back-{k}", k, "wool", zc(k, 2, 2, 7), [(-.17, .625, 0, .07, .22, 3), (-.2 + a, .74, 0, .075, .236, 3), (-.2, .85, 0, .07, .225, 3)])
        C(p, f"back-touch-{k}", k, "wool2", zc(k, 3, 3, 8), [(-.11, .64, .03, .045, .15), (-.12, .7 + b, .05, .055, .17), (-.135, .77, .06, .04, .12)])
        C(p, f"seat-{k}", k, "wool", zc(k, 5, 5, 4), [(0, .33, 0, .2, .22, 3), (.006 + a, .4, 0, .222, .236, 3), (-.004, .48, 0, .204, .222, 3)])
        C(p, f"seat-touch-{k}", k, "wool2", zc(k, 6, 6, 5), [(.17, .34, 0, .06, .15), (.2, .4 + b, .01, .07, .19), (.18, .46, 0, .05, .14)])
        for side, w in (("l", .165), ("r", -.165)):
            L(p, f"back-leg-{k}-{side}", k, "tube", zc(k, 8, .5, 1), [(-.17, .007, w), (-.14 + a, .4, w), (-.2, .83, w)], .07)
            L(p, f"front-leg-{k}-{side}", k, "tube", zc(k, 9, 8, 1), [(.14, 0, w), (.135, .34, w)], .07)
    for i in (1, 2, 3, 4):
        for j, leg in enumerate("bca"):
            T(p, f"leg-{i}-{leg}", f"leg-{i}-{leg}", "nickel", zs(i, j), [(0, 0, 0, .07, .07), (.297, 0, 0, .04, .04)])
        T(p, f"outer-{i}", f"stand-{i}", "nickel", zs(i, 3), [(-.005, 0, 0, .07, .07), (.5, 0, 0, .07, .07)])
        T(p, f"inner-{i}", f"inner-{i}", "nickel", zs(i, 4), [(0, 0, 0, .06, .06), (.525, 0, 0, .06, .06)])
        S(p, f"desk-{i}", f"desk-{i}", "desk", zs(i, 11), [(-.04, 0, 0, .06, .236, 4), (.14, 0, .004 * (i - 2), .06, .244, 4), (.325, 0, 0, .06, .236, 4)])
        S(p, f"desk-touch-{i}", f"desk-{i}", "desk2", zs(i, 12), [(.05, 0, -.17, .095, .05), (.2, 0, -.15, .095, .085), (.31, 0, -.12, .095, .115)], views=FP)
        S(p, f"booklet-{i}", f"desk-{i}", "sheet", zs(i, 15), [(0, -.066, 0, .008, .19, 4), (.29, -.066, 0, .008, .19, 4)], views=FP)
    single(p, ("-r", "-c"))
    ground(p, .2)


SHEETS = [
    (50, s50,
     [("Eight whole figures: each chair is a pale alizarin seat and back cushion with a full touch at the worn front, a bare-paper wear patch, ochre plywood, dark neutral tube lines with sepia glides and one rust chip; each stand a pale nickel tube with dark collars, three legs and struts, a pale neutral plate with a dark wedge low on the right, bent corners, the paper booklet and the ledge.",
       "Acht ganze Figuren: jeder Stuhl ein hell alizarinrotes Sitz- und Lehnenpolster mit vollem Tupfer an der abgewetzten Vorderkante, blankem Abriebfleck, ockerfarbenem Sperrholz, dunklen neutralen Rohrlinien mit Sepiagleitern und einer Rostabplatzung; jedes Pult ein helles Nickelrohr mit dunklen Muffen, drei Beinen und Streben, einer hellen neutralen Platte mit dunklem Keil unten rechts, verbogenen Ecken, Heft und Leiste."),
      ("Seat 0.47 m high, stack 1.09 m, 0.83 m long, 0.48 m wide. Chair tubes 20 mm, stand tubes and legs 15 to 16 mm, plates and plywood 15 mm (0.3 mm on paper) instead of 1 and 10 mm. The corner bends are drawn one and a half times as strong.",
       "Sitz 0,47 m hoch, Stapel 1,09 m, 0,83 m lang, 0,48 m breit. Stuhlrohre 20 mm, Pultrohre und Beine 15 bis 16 mm, Platten und Sperrholz 15 mm (0,3 mm auf dem Papier) statt 1 und 10 mm. Die Eckknicke sind anderthalbfach verstärkt."),
      ("Tubes, plates and legs carry no pencil; the pencil is on cushions, booklets and ledges. Knees and bends are part of the leg lines, buffers of the stretchers.",
       "Rohre, Platten und Beine tragen keinen Bleistift; er liegt auf Polstern, Heften und Leisten. Knie und Bögen gehören zu den Beinlinien, Puffer zu den Stapelstegen."),
      ("Upright plugs, wing screws, end pieces, perforation; the label is in the model only. The far tube lines and the third leg are left out of the side view, where they would double the wash.",
       "Rohrstopfen, Flügelschrauben, Endstücke, Lochung; das Etikett ist nur im Modell. Die hinteren Rohrlinien und das dritte Bein fehlen in der Seitenansicht, wo sie die Lavierung verdoppeln würden.")],
     [("Every drawn wash is a soft body of its own bone: cushions as pillow lofts, tubes as round brush-line lofts, plates as thin pillow boards; the full touches stand proud at the seat fronts, low on the backs and low right on the plates.",
       "Jede gemalte Lavierung ist ein weicher Körper auf seinem Knochen: Polster als Kissenlofts, Rohre als runde Pinsellinien, Platten als dünne Kissenbretter; die vollen Tupfer stehen an den Sitzvorderkanten, unten an den Lehnen und unten rechts an den Platten vor."),
      ("As the 1:50 drawing; second touches proud by 4 to 13 mm.", "Wie die Zeichnung 1:50; zweite Tupfer stehen 4 bis 13 mm vor."),
      ("Tube bends are kinks of one loft; the back rail exists in the model only.", "Rohrbögen sind Knicke eines Lofts; die hintere Zarge gibt es nur im Modell."),
      ("Plugs, wing screws, end pieces, perforation, ground wash.", "Stopfen, Flügelschrauben, Endstücke, Lochung, Bodenlavierung.")]),
    (100, s100,
     [("Each chair is one seat and one back cushion with their full touches and the wear patch on four tube lines and two stacking bars; each stand one tube line with three dark collars, three legs, the plate with its dark wedge, the booklet and the ledge. Only the two strongest corner bends remain.",
       "Jeder Stuhl ist ein Sitz- und ein Lehnenpolster mit vollen Tupfern und Abriebfleck auf vier Rohrlinien und zwei Stapelstegen; jedes Pult eine Rohrlinie mit drei dunklen Muffen, drei Beinen, der Platte mit dunklem Keil, Heft und Leiste. Nur die zwei stärksten Eckknicke bleiben."),
      ("All tubes, legs and plates are painted 30 mm wide (0.3 mm on paper), the ledge 40 mm deep.", "Alle Rohre, Beine und Platten sind 30 mm breit gemalt (0,3 mm auf dem Papier), die Leiste 40 mm tief."),
      ("Plywood merges into the cushions, rails and buffers into one bar per side, inner and outer tube have one width.", "Das Sperrholz geht in den Polstern auf, Zargen und Puffer in einem Steg je Seite, Innen- und Aussenrohr haben eine Breite."),
      ("Glides, foot caps, struts, labels, the sepia core; one rust chip instead of four, four seam strokes.", "Gleiter, Fusskappen, Streben, Etiketten, der Sepiakern; eine Rostabplatzung statt vier, vier Nahtstriche.")],
     [("About a hundred soft bodies, one per wash: every chair and stand stays complete when it is taken off the stack.", "Rund hundert weiche Körper, einer je Lavierung: jeder Stuhl und jedes Pult bleibt vollständig, wenn es vom Stapel genommen wird."),
      ("As the 1:100 drawing; second touches proud by 9 to 15 mm.", "Wie die Zeichnung 1:100; zweite Tupfer stehen 9 bis 15 mm vor."),
      ("Seat board and pad are one pillow loft, the bent corner is one tilted board.", "Sitzbrett und Polster sind ein Kissenloft, die verbogene Ecke ist ein gekipptes Brett."),
      ("Glides, foot caps, struts, labels, ground wash.", "Gleiter, Fusskappen, Streben, Etiketten, Bodenlavierung.")]),
    (200, s200,
     [("One wash per mass and figure: seat block and back with one full touch each on four thick tube lines; the stand is a tube line with its dark head, three tapering legs, the dark-wedged plate, the paper booklet and the ledge.",
       "Eine Lavierung je Masse und Figur: Sitzblock und Lehne mit je einem vollen Tupfer auf vier dicken Rohrlinien; das Pult ist eine Rohrlinie mit dunklem Kopf, drei verjüngten Beinen, der Platte mit dunklem Keil, dem Papierheft und der Leiste."),
      ("Tubes, legs, plates and ledges are painted 60 mm wide (0.3 mm on paper), the seat block 80 mm thick.", "Rohre, Beine, Platten und Leisten sind 60 mm breit gemalt (0,3 mm auf dem Papier), der Sitzblock 80 mm dick."),
      ("Seat, rails and bars are one block, back board and pad one cushion, the plate one flat sheet; only cushions and booklets carry the pencil.", "Sitz, Zargen und Stege sind ein Block, Lehnenbrett und Polster ein Kissen, die Platte ein flaches Blech; nur Polster und Hefte tragen den Bleistift."),
      ("Sleeve, clamp, bent corners, wear patches, rust, seams.", "Muffe, Klemme, verbogene Ecken, Abriebflecken, Rost, Nähte.")],
     [("Seventy-two soft bodies; the second touches are bodies of their own, proud at the seat fronts, the backs and the right of the plates.", "Zweiundsiebzig weiche Körper; die zweiten Tupfer sind eigene Körper, vorstehend an Sitzvorderkanten, Lehnen und rechts an den Platten."),
      ("As the 1:200 drawing; second touches proud by 15 to 25 mm.", "Wie die Zeichnung 1:200; zweite Tupfer stehen 15 bis 25 mm vor."),
      ("Each leg is one tapering loft, the head a short thick one.", "Jedes Bein ist ein verjüngter Loft, der Kopf ein kurzer dicker."),
      ("Sleeve, clamp, bent corners, ground wash.", "Muffe, Klemme, verbogene Ecken, Bodenlavierung.")]),
    (500, s500,
     [("Blots without pencil: each chair a pale alizarin seat slab and back with a full drop on four stubby dark strokes, each stand a pale stroke with three leg strokes and the dark-wedged desk with its paper sheet, the sign of the object. Stacked they run into one blot, dealt out each is whole.",
       "Flecken ohne Bleistift: jeder Stuhl ein hell alizarinroter Sitzblock und eine Lehne mit vollem Tropfen auf vier kurzen dunklen Strichen, jedes Pult ein heller Strich mit drei Beinstrichen und der Platte mit dunklem Keil und Papierblatt, dem Zeichen des Gegenstands. Gestapelt fliessen sie zu einem Fleck zusammen, aufgestellt ist jedes ganz."),
      ("Every stroke is 120 to 140 mm wide (0.24 to 0.28 mm on paper), seat and back 150 mm thick; chair legs are moved 60 mm inward so the width stays 0.48 m.", "Jeder Strich ist 120 bis 140 mm breit (0,24 bis 0,28 mm auf dem Papier), Sitz und Lehne 150 mm dick; die Stuhlbeine sind 60 mm nach innen gerückt, damit die Breite 0,48 m bleibt."),
      ("The desk takes the ledge in; uprights end in the back wash.", "Die Platte nimmt die Leiste auf; die Lehnenrohre enden in der Lehnenlavierung."),
      ("Head, sleeve, clamp, every pencil line and every trace but the full drops.", "Kopf, Muffe, Klemme, jede Bleistiftlinie und jede Spur ausser den vollen Tropfen.")],
     [("Sixty-four soft bodies: thick strokes and slabs, each chair and stand complete; the full drops and the dark wedges stand out as bodies of their own.", "Vierundsechzig weiche Körper: dicke Striche und Blöcke, jeder Stuhl und jedes Pult vollständig; volle Tropfen und dunkle Keile stehen als eigene Körper vor."),
      ("As the 1:500 drawing; second touches proud by 35 to 50 mm.", "Wie die Zeichnung 1:500; zweite Tupfer stehen 35 bis 50 mm vor."),
      ("Tubes are straight tapering lofts of two or three sections.", "Rohre sind gerade, verjüngte Lofts aus zwei oder drei Schnitten."),
      ("Head, sleeve, clamp, ledge as a part, ground wash.", "Kopf, Muffe, Klemme, Leiste als Teil, Bodenlavierung.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
