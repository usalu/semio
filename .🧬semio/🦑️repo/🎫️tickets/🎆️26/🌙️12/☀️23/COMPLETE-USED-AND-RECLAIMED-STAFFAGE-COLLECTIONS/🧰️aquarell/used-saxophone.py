"""🎷 Used alto saxophone on its folding stand beside its closed case in aquarell at 1:50, 1:100, 1:200 and 1:500: lacquered brass as pale ochre with full ochre on the shadow side, the worn lacquer as burnt sienna, nickel keys as neutral tint with paper pearls, stand, strap and mouthpiece as dark brush lines, the tolex case as a pale neutral wash over alizarin plush. Every number is placed by hand, each scale for itself."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.realpath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import math
import board
from board import E_, F_, P_, K, ALL, LIMB, n, r, text, turn, lathe, cut, slab
from c_kit import IDENT, zof
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-saxophone", "floor"
EF, EP, FP = (E_, F_), (E_, P_), (F_, P_)
INK = {"brass": ("brass-lacquer", "yellow-ochre-pale", .9), "brass2": ("brass-lacquer", "yellow-ochre", .68), "deep": ("brass-lacquer", "burnt-sienna", .6), "light": ("brass-lacquer", "paper", .95),
       "worn": ("brass-worn", "burnt-sienna", .62), "nickel": ("nickel-plate", "neutral-tint-pale", .9), "nickel2": ("nickel-plate", "neutral-tint", .62), "band": ("nickel-plate", "paper", .95), "pearl": ("pearl", "paper", .95),
       "ebonite": ("ebonite", "neutral-tint", .6), "ebonite2": ("ebonite", "sepia", .5), "cork": ("cork", "burnt-sienna-pale", .85), "strap": ("nylon-strap", "neutral-tint", .62),
       "pad": ("neoprene-pad", "neutral-tint-pale", .85), "pad2": ("neoprene-pad", "neutral-tint", .6), "steel": ("steel-black", "neutral-tint", .6), "steel2": ("steel-black", "sepia", .5),
       "rubber": ("foam-rubber", "neutral-tint", .45), "tolex": ("case-ply-tolex", "neutral-tint-pale", .85), "tolex2": ("case-ply-tolex", "neutral-tint", .6), "tolex3": ("case-ply-tolex", "sepia", .5),
       "blank": ("case-ply-tolex", "paper", .95), "scuff": ("tolex-worn", "burnt-sienna-pale", .85), "ghost": ("tolex-worn", "paper", .95), "plush": ("foam-plush", "alizarin-pale", .85), "plush2": ("foam-plush", "alizarin", .65),
       "latch": ("nickel-steel", "paper", .95), "rust": ("nickel-steel", "burnt-sienna", .6), "handle": ("handle-pvc", "neutral-tint", .6),
       "gb": ("brass-lacquer", "graphite", .35), "gn": ("nickel-plate", "graphite", .35), "gc": ("case-ply-tolex", "graphite", .35)}
NOTES = text("Used alto saxophone on a black folding stand beside its closed shaped case, painted wet: the lacquered brass is a pale ochre wash with full ochre on the shadow side and inside the open bell, "
             "the lacquer worn to bare brass is burnt sienna under the bell rim, round the thumb hook and under the bow, the nickel cups are neutral tint with pearls of bare paper, "
             "stand, strap and ebonite mouthpiece are dark brush lines, the tolex case is a pale neutral wash with neutral tint low on the shadow side over alizarin plush.",
             "Gebrauchtes Altsaxophon auf schwarzem Klappständer neben seinem geschlossenen Formkoffer, nass gemalt: das lackierte Messing ist eine helle Ockerlavierung "
             "mit vollem Ocker auf der Schattenseite und im offenen Schallbecher, der bis aufs Messing abgegriffene Lack ist gebrannte Siena unter dem Becherrand, um den Daumenhaken und unter dem Knie, "
             "die vernickelten Deckel sind Neutraltinte mit Perlen aus blankem Papier, Ständer, Gurt und Ebonitmundstück sind dunkle Pinsellinien, "
             "der Tolexkoffer ist eine helle neutrale Lavierung mit Neutraltinte unten auf der Schattenseite über Alizarinplüsch.")


def qmul(a, b):
    """✖️ The turn `b` followed by the turn `a` (quaternions x, y, z, w)."""
    return [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
            a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]]


def run(p, id, bone, ink, z, pts, views=ALL, solid=True, role="body", plane="uv", proud=(0, 0, 0)):
    """🖌️ One soft body through placed points (u, v, w, half across the path in its plane, half out of the plane[, exponent]) of its bone, the same for drawing and model: the sections stand across a path that lies in the plane uv or uw, or are stacked along w (`plane="w"`: half along u, half along v). `proud` shifts the model body only."""
    material, swatch, tone = p.palette[ink]
    a, b = (0, 2) if plane == "uw" else (0, 1)
    angles, last = [], 0.0
    for i in range(len(pts)):
        lo, hi = pts[max(i - 1, 0)], pts[min(i + 1, len(pts) - 1)]
        angle = math.degrees(math.atan2(hi[b] - lo[b], hi[a] - lo[a]))
        while angle - last > 180: angle -= 360
        while angle - last < -180: angle += 360
        angles.append(angle)
        last = angle

    def sections(shift):
        out = []
        for q, angle in zip(pts, angles):
            rot = IDENT if plane == "w" else qmul(turn("w", angle), LIMB) if plane == "uv" else qmul(turn("v", -angle), LIMB)
            rx, ry = (q[4], q[3]) if plane == "uw" else (q[3], q[4])
            section = {"at": [n(q[0] + shift[0]), n(q[1] + shift[1]), n(q[2] + shift[2])], "rx": max(n(rx), .0005), "ry": max(n(ry), .0005)}
            if len(q) > 5: section["exponent"] = q[5]
            section["rotation"] = [r(c) for c in rot]
            out.append(section)
        return out

    for view in views:
        p.s._add(view, {"id": id, "bone": bone, "role": role, "z": zof(z, view), "filled": True, "tone": tone, "swatch": swatch, "kind": "loft", "sections": sections((0, 0, 0))})
    if solid:
        body = board._solid(id, "loft", bone, material, swatch, role, tone, {})
        body.update(sections=sections(proud), capStart=True, capEnd=True)
        p.add(body)


def touch(p, id, bone, ink, z, pts, **more):
    """💧 A second wash without a line."""
    run(p, id, bone, ink, z, pts, role="texture", **more)


def member(p, id, bone, ink, z, pts, **more):
    """🦯 A thin dark member (stand tube, strap cord, lever): a brush line inside the fine pencil, so it also stands in the line views."""
    run(p, id, bone, ink, z, pts, role="detail", **more)


def pen(p, id, bone, ink, z, pts, width=.0035, **more):
    """✏️ A graphite stroke that follows its bone in every view."""
    run(p, id, bone, ink, z, [(*q, width, width) for q in pts], role="detail", **more)


def ball(p, id, bone, ink, z, at, radii, axis="v", e=None, **more):
    """🫧 A round touch at (u, v, w) with half extents along u, v, w, sliced across `axis`."""
    (u, v, w), (ru, rv, rw), tail = at, radii, (() if e is None else (e,))
    cuts = ((-.93, .37), (-.6, .8), (0, 1), (.6, .8), (.93, .37))
    if axis == "u": pts = [(u + ru * t, v, w, rv * k, rw * k, *tail) for t, k in cuts]
    elif axis == "v": pts = [(u, v + rv * t, w, ru * k, rw * k, *tail) for t, k in cuts]
    else: pts = [(u, v, w + rw * t, ru * k, rv * k, *tail) for t, k in cuts]
    run(p, id, bone, ink, z, pts, plane="w" if axis == "w" else "uv", **more)


def under(p, id, bone, ink, z, pts, views, layers=2, **more):
    """📄 Opaque paper under a pale wash that covers something dark: drawing only."""
    for k in range(layers):
        run(p, f"{id}-paper-{k + 1}", bone, ink, z, pts, views=views, solid=False, role="texture", **more)


def line(p, id, bone, ink, z, pts, views=ALL, role="detail"):
    """🪢 A brush line through points (u, v, w, half, half) that leave the planes of the bone."""
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, pts, swatch, material, tone, z, views=views, role=role, tips=False)


def spun(p, id, bone, ink, profile, role="body"):
    """🏺 A hollow turned body of the model about the axis of its bone."""
    material, swatch, tone = p.palette[ink]
    p.add(lathe(id, bone, material, swatch, profile, [1, 0, 0], [0, 0, 0], role=role, tone=tone))


def carve(p, id, bone, ink, outline, lo, hi, hole=None, role="body"):
    """✂️ A hand-drawn outline (w, u) pushed through from v = lo to hi, optionally with a hole: walls and plates of the case in the model."""
    material, swatch, tone = p.palette[ink]
    p.add(cut(id, bone, material, swatch, outline, "zx", lo, hi, role=role, tone=tone, holes=[[list(q) for q in reversed(hole)]] if hole else None))


def lidded(sections):
    """🧳 The sections of the case base carried to the lid above it (the lid frame lies on the hinge)."""
    return [(u, .0315, w - .321, .0315, hw, e) for u, v, w, hv, hw, e in sections]


def s200(p):
    out = [(.068, 0), (.035, .02), (.028, .06), (.028, .62), (.045, .668), (.083, .686), (.231, .686), (.29, .662), (.321, .596), (.321, .05), (.305, .012), (.276, 0)]
    inn = [(.075, .012), (.046, .028), (.04, .062), (.04, .618), (.054, .658), (.086, .674), (.228, .674), (.281, .652), (.309, .594), (.309, .053), (.296, .022), (.272, .012)]
    base = [(0, -.0245, .172, .046, .104, 5), (.03, -.0245, .174, .0475, .143, 5), (.33, -.025, .175, .048, .147, 6), (.62, -.0245, .1745, .0475, .146, 5), (.668, -.0245, .165, .047, .124, 5), (.686, -.0245, .157, .044, .074, 5)]
    under(p, "base", "case", "blank", (.8, .8, .8), base, EP, layers=3)
    run(p, "base", "case", "tolex", (1, 4, 1), base, solid=False)
    carve(p, "base-wall", "case", "tolex", out, -.066, .023, inn)
    carve(p, "base-bottom", "case", "tolex", out, -.072, -.066)
    carve(p, "bed-pad", "case", "plush", inn, -.066, -.056)
    run(p, "bed-pad", "case", "plush", 1.1, [(.03, -.06, .174, .002, .12, 4), (.33, -.06, .175, .002, .134, 4), (.65, -.06, .17, .002, .11, 4)], views=(P_,), solid=False, role="texture")
    touch(p, "base-touch", "case", "tolex2", (1.3, 4.3, 1.3), [(.36, -.05, .022, .016, .008, 3), (.5, -.044, .022, .026, .008, 3), (.62, -.042, .022, .028, .008, 3)], views=(E_,))
    touch(p, "handle", "case", "handle", (1.45, 3.9, .9), [(.28, 0, .006, .014, .02), (.343, .001, .002, .016, .022), (.406, 0, .006, .014, .02)])
    lid = lidded(base)
    under(p, "lid", "lid", "blank", 1.55, lid, (P_,), layers=3)
    run(p, "lid", "lid", "tolex", (1.2, 4.2, 1.6), lid, solid=False)
    carve(p, "lid-wall", "lid", "tolex", [(w - .321, u) for w, u in out], 0, .057, [(w - .321, u) for w, u in inn])
    carve(p, "lid-top", "lid", "tolex", [(w - .321, u) for w, u in out], .057, .063)
    carve(p, "lid-pad", "lid", "plush", [(w - .321, u) for w, u in inn], .047, .057)
    touch(p, "lid-touch", "lid", "tolex2", (1.3, 4.3, 1.7), [(.3, .066, -.262, .008, .022, 3), (.48, .066, -.24, .008, .045, 3), (.62, .066, -.2, .008, .08, 3), (.668, .066, -.17, .008, .075, 3)], views=(P_,))
    member(p, "column", "stand", "steel", (3, 6, 3.2), [(.148, .021, 0, .022, .022), (.07, .064, 0, .022, .022), (.012, .1, 0, .023, .023), (0, .16, 0, .022, .022), (.001, .28, 0, .022, .022), (0, .41, 0, .022, .022)])
    for side, sign, views in (("right", -1, ALL), ("left", 1, FP)):
        line(p, f"leg-back-{side}", "stand", "steel", (2.5, 1.5, 2), [(0, .1, 0, .02, .02), (-.13, .061, sign * .072, .02, .02), (-.258, .021, sign * .143, .02, .02)], views=views)
    member(p, "yoke", "stand", "steel", (8, 6.2, 3.5), [(-.105, .408, -.07, .014, .014), (-.02, .408, -.072, .014, .014), (.004, .408, -.04, .014, .014), (.004, .408, .04, .014, .014), (-.02, .408, .072, .014, .014), (-.105, .408, .07, .014, .014)], plane="uw")
    member(p, "strap", "strap", "strap", (4, 1, 2.5), [(0, 0, 0, .014, .014), (.2, .001, 0, .014, .015), (.38, 0, 0, .015, .022), (.43, 0, 0, .017, .058), (.462, 0, 0, .014, .045)])
    body = [(.52, 0, 0, .02, .02), (.4, .001, 0, .022, .022), (.2, -.001, 0, .026, .026), (.03, 0, 0, .03, .03), (-.03, -.012, 0, .032, .032), (-.052, -.052, 0, .033, .033), (-.03, -.092, 0, .034, .034), (0, -.104, 0, .0345, .0345)]
    under(p, "body", "sax", "light", (4.9, 2.9, 5.7), body, EP, layers=1)
    run(p, "body", "sax", "brass", (5, 3, 5.8), body)
    touch(p, "wear-bow", "sax", "worn", (5.2, 3.2, 5.85), [(-.06, -.03, 0, .022, .028), (-.07, -.052, 0, .024, .03), (-.06, -.076, 0, .022, .028)])
    touch(p, "keywork", "sax", "nickel2", (6, 3.5, 5.9), [(.08, -.04, 0, .011, .017), (.2, -.035, 0, .011, .018), (.35, -.03, 0, .01, .016), (.47, -.026, 0, .009, .014)])
    bell = [(0, 0, 0, .0345, .0345), (.15, .001, 0, .041, .041), (.26, 0, 0, .05, .05), (.325, 0, 0, .064, .064)]
    under(p, "bell", "bell", "light", (5.4, 4.9, 4.9), bell, FP, layers=1)
    run(p, "bell", "bell", "brass", (5.5, 5, 5), bell, solid=False)
    spun(p, "bell", "bell", "brass", [(0, 0), (0, .0345), (.15, .041), (.26, .05), (.325, .064), (.325, .059), (.26, .045), (.15, .036), (.03, .03), (.03, 0)])
    wear = [(.285, 0, 0, .0595, .0595), (.314, 0, 0, .0665, .0665)]
    touch(p, "wear-bell", "bell", "worn", (5.6, 5.1, 5.1), wear, views=EF, solid=False)
    spun(p, "wear-bell", "bell", "worn", [(.285, .0595), (.314, .0665), (.314, .059), (.285, .052), (.285, .0595)], role="texture")
    touch(p, "bell-touch", "bell", "brass2", (5.7, 5.2, 5.15), [(.04, -.018, 0, .012, .025), (.15, -.021, 0, .014, .028), (.25, -.027, 0, .014, .03)], solid=False)
    touch(p, "bell-touch", "bell", "brass2", 0, [(.04, -.043, 0, .01, .014), (.15, -.05, 0, .01, .016), (.25, -.059, 0, .01, .018)], views=())
    ball(p, "bell-keys", "bell", "nickel2", (7.5, 5.5, 5.3), (.15, 0, -.052), (.062, .028, .01), axis="w", role="texture", views=EP)
    ball(p, "bell-mouth", "bell", "brass2", (0, 5.6, 5.6), (.3225, 0, 0), (.0025, .051, .051), axis="u", role="texture", views=FP, solid=False)
    run(p, "neck", "neck", "brass", (5, 2.5, 6), [(0, 0, 0, .02, .02), (.035, .004, 0, .02, .02), (.066, .03, 0, .02, .02), (.078, .065, 0, .02, .02), (.084, .1, 0, .02, .02)])
    run(p, "mouthpiece", "neck", "ebonite", (5.2, 2.4, 6.5), [(.086, .105, 0, .02, .02), (.093, .15, 0, .02, .019), (.099, .186, 0, .012, .012)])
    p.s.ground(E_, "ground", ROOT, [(-.5, 0), (-.1, .02), (.32, 0), (.38, -.05), (-.02, -.1), (-.46, -.07)])
    p.s.ground(F_, "ground", ROOT, [(-.44, 0), (0, .02), (.42, 0), (.48, -.05), (.05, -.1), (-.4, -.07)])
    p.s.ground(P_, "ground", ROOT, [(.1, -.47), (.3, -.44), (.38, -.2), (.36, .2), (.3, -.1), (.22, -.36)])


def s500(p):
    run(p, "base", "case", "tolex2", (1, 4, 1), [(0, -.0245, .172, .047, .1, 4), (.05, -.0245, .1745, .0475, .146, 5), (.6, -.0245, .1745, .0475, .146, 5), (.686, -.0245, .16, .045, .085, 4)])
    run(p, "lid", "lid", "tolex", (1.2, 4.2, 1.6), [(0, .0315, -.149, .0315, .1, 4), (.05, .0315, -.1465, .0315, .146, 5), (.6, .0315, -.1465, .0315, .146, 5), (.686, .0315, -.161, .03, .085, 4)])
    member(p, "column", "stand", "steel", (3, 6, 3.2), [(.14, .036, 0, .03, .03), (.04, .09, 0, .032, .032), (0, .15, 0, .03, .03), (0, .4, 0, .03, .03)])
    for side, sign, views in (("right", -1, ALL), ("left", 1, FP)):
        line(p, f"leg-back-{side}", "stand", "steel", (2.5, 1.5, 2), [(0, .1, 0, .028, .028), (-.12, .066, sign * .066, .028, .028), (-.245, .03, sign * .135, .028, .028)], views=views)
    member(p, "strap", "strap", "strap", (4, 1, 2.5), [(0, 0, 0, .018, .018), (.25, 0, 0, .018, .02), (.42, 0, 0, .02, .04), (.46, 0, 0, .016, .035)])
    under(p, "body", "sax", "light", 4.9, [(.3, .001, 0, .026, .026), (.04, 0, 0, .033, .033), (-.035, -.015, 0, .035, .035), (-.055, -.055, 0, .036, .036), (-.03, -.095, 0, .037, .037), (.02, -.108, 0, .038, .038), (.2, -.132, 0, .049, .049)], (E_,), layers=1)
    run(p, "body", "sax", "brass", (5, 3, 5), [(.52, 0, 0, .022, .022), (.3, .001, 0, .026, .026), (.04, 0, 0, .033, .033), (-.035, -.015, 0, .035, .035), (-.055, -.055, 0, .036, .036), (-.03, -.095, 0, .037, .037), (.02, -.108, 0, .038, .038), (.18, -.129, 0, .047, .047), (.27, -.142, 0, .058, .058), (.322, -.149, 0, .07, .07)])
    ball(p, "wear-bow", "sax", "worn", (5.2, 3.2, 5.2), (-.075, -.062, 0), (.035, .04, .034), role="texture")
    run(p, "neck", "neck", "ebonite", (5.3, 2.5, 6), [(0, 0, 0, .022, .022), (.05, .012, 0, .022, .022), (.076, .06, 0, .022, .022), (.088, .12, 0, .022, .022), (.099, .186, 0, .016, .016)])
    p.s.ground(E_, "ground", ROOT, [(-.55, 0), (-.1, .04), (.4, 0), (.3, -.2), (-.4, -.16)])
    p.s.ground(F_, "ground", ROOT, [(-.5, 0), (0, .04), (.5, 0), (.4, -.2), (-.36, -.16)])
    p.s.ground(P_, "ground", ROOT, [(.15, -.55), (.42, -.4), (.46, .1), (.34, -.1), (.26, -.4)])


def s100(p):
    out = [(.068, 0), (.04, .012), (.028, .045), (.028, .63), (.04, .664), (.083, .686), (.231, .686), (.285, .668), (.317, .625), (.321, .596), (.321, .045), (.309, .014), (.276, 0)]
    inn = [(.07, .008), (.046, .018), (.036, .047), (.036, .628), (.046, .658), (.084, .678), (.23, .678), (.28, .661), (.31, .622), (.313, .596), (.313, .047), (.303, .02), (.275, .008)]
    base = [(0, -.0245, .172, .045, .104, 5), (.014, -.0245, .174, .047, .136, 6), (.045, -.0245, .1745, .0475, .1465, 6), (.33, -.025, .175, .048, .147, 6), (.6, -.0245, .1745, .0475, .1465, 6), (.65, -.0245, .168, .047, .136, 5), (.676, -.0245, .16, .046, .108, 5), (.686, -.0245, .157, .043, .074, 5)]
    under(p, "base", "case", "blank", (.8, .8, .8), base, EP, layers=3)
    run(p, "base", "case", "tolex", (1, 4, 1), base, solid=False)
    carve(p, "base-wall", "case", "tolex", out, -.066, .023, inn)
    carve(p, "base-bottom", "case", "tolex", out, -.072, -.066)
    carve(p, "bed-pad", "case", "plush", inn, -.066, -.059)
    run(p, "bed-pad", "case", "plush", 1.1, [(.02, -.061, .174, .0015, .125, 4), (.33, -.061, .175, .0015, .138, 4), (.62, -.061, .174, .0015, .136, 4), (.668, -.061, .165, .0015, .1, 4)], views=(P_,), solid=False, role="texture")
    run(p, "bed-block", "case", "plush2", 1.2, [(.542, -.04, .14, .015, .078, 4), (.605, -.038, .142, .017, .088, 4), (.668, -.04, .14, .015, .07, 4)], views=(P_,), role="texture")
    touch(p, "base-touch", "case", "tolex2", (1.3, 4.3, 1.3), [(.26, -.056, .0245, .01, .004, 3), (.4, -.048, .0245, .021, .004, 3), (.53, -.042, .0245, .028, .004, 3), (.625, -.04, .0245, .029, .004, 3)], views=(E_,))
    touch(p, "scuff", "case", "scuff", (1.4, 4.4, 1.4), [(.46, -.059, .0225, .011, .003, 3), (.53, -.057, .0225, .015, .003, 3), (.6, -.06, .0225, .01, .003, 3)], views=(E_,))
    for k, u in ((1, .153), (2, .533)):
        ball(p, f"latch-{k}", "case", "latch", (1.5, 4.5, 1.5), (u, .02, .0245), (.018, .019, .004), axis="w", e=4, role="texture", views=(E_,))
    member(p, "handle", "case", "handle", (1.45, 3.9, .9), [(.283, 0, .012, .012, .012), (.3, 0, .002, .012, .012), (.343, .001, -.002, .012, .012), (.386, 0, .002, .012, .012), (.403, 0, .012, .012, .012)], plane="uw")
    pen(p, "seam", "case", "gc", (1.6, 4.6, 1.6), [(.06, .023, .0265), (.34, .0235, .0265), (.63, .023, .0265)], views=(E_,))
    lid = lidded(base)
    under(p, "lid", "lid", "blank", 1.55, lid, (P_,), layers=3)
    run(p, "lid", "lid", "tolex", (1.2, 4.2, 1.6), lid, solid=False)
    carve(p, "lid-wall", "lid", "tolex", [(w - .321, u) for w, u in out], 0, .057, [(w - .321, u) for w, u in inn])
    carve(p, "lid-top", "lid", "tolex", [(w - .321, u) for w, u in out], .057, .063)
    carve(p, "lid-pad", "lid", "plush", [(w - .321, u) for w, u in inn], .05, .057)
    run(p, "lid-pad", "lid", "plush", (1.25, 4.25, 0), [(.03, .052, -.147, .0012, .125, 4), (.33, .052, -.146, .0012, .138, 4), (.65, .052, -.15, .0012, .115, 4)], views=EF, solid=False, role="texture")
    touch(p, "lid-touch", "lid", "tolex2", (1.3, 4.3, 1.7), [(.27, .065, -.27, .004, .014, 3), (.42, .065, -.255, .004, .03, 3), (.56, .065, -.228, .004, .055, 3), (.64, .065, -.195, .004, .08, 3), (.672, .065, -.165, .004, .082, 3)], views=(P_,))
    touch(p, "sticker-ghost", "lid", "ghost", (1.35, 4.35, 1.75), [(.272, .0645, -.154, .003, .034, 4), (.328, .0645, -.153, .003, .038, 4), (.384, .0645, -.155, .003, .035, 4)], views=(P_,))
    member(p, "column", "stand", "steel", (3, 6, 3.2), [(0, .085, 0, .016, .016), (.001, .25, 0, .015, .015), (0, .412, 0, .015, .015)])
    ball(p, "hub", "stand", "steel2", (2.7, 5.9, 3.1), (0, .1, 0), (.021, .02, .021), role="texture")
    member(p, "leg-front", "stand", "steel", (2.5, 6.5, 2), [(0, .1, 0, .015, .015), (.075, .06, 0, .015, .015), (.144, .019, 0, .015, .015)])
    for side, sign, views in (("right", -1, ALL), ("left", 1, FP)):
        line(p, f"leg-back-{side}", "stand", "steel", (2.5, 1.5, 2), [(0, .1, 0, .015, .015), (-.135, .06, sign * .075, .015, .015), (-.262, .019, sign * .146, .015, .015)], views=views)
    member(p, "cradle-arm", "stand", "steel", (2.6, 2, 2.2), [(-.2, .106, 0, .015, .015), (-.1, .104, 0, .015, .015), (-.01, .105, 0, .015, .015)])
    ball(p, "cradle-pad", "stand", "rubber", (2.65, 2.1, 2.3), (-.196, .124, 0), (.03, .013, .025), e=4, role="texture")
    member(p, "yoke", "stand", "steel", (8, 6.2, 3.5), [(-.108, .408, -.064, .012, .012), (-.05, .408, -.065, .012, .012), (-.008, .408, -.058, .012, .012), (.003, .408, -.03, .012, .012), (.003, .408, .03, .012, .012), (-.008, .408, .058, .012, .012), (-.05, .408, .065, .012, .012), (-.108, .408, .064, .012, .012)], plane="uw")
    member(p, "strap-cord", "strap", "strap", (4, 1, 2.5), [(0, 0, 0, .012, .012), (.2, .001, 0, .012, .013), (.4, 0, 0, .012, .014)])
    run(p, "strap-pad", "strap", "pad2", (4.1, 1.1, 2.6), [(.4, 0, -.059, .008, .017), (.432, 0, -.05, .008, .017), (.455, 0, -.025, .008, .017), (.461, 0, 0, .008, .017), (.455, 0, .025, .008, .017), (.432, 0, .05, .008, .017), (.4, 0, .059, .008, .017)], plane="uw")
    bow = [(0, 0, 0, .03, .03), (-.022, -.005, 0, .031, .031), (-.042, -.022, 0, .0315, .0315), (-.052, -.052, 0, .032, .032), (-.042, -.082, 0, .033, .033), (-.022, -.099, 0, .0335, .0335), (0, -.104, 0, .034, .034)]
    under(p, "bow", "sax", "light", (4.7, 2.7, 2.9), bow, EP, layers=1)
    run(p, "bow", "sax", "brass", (4.8, 2.8, 3), bow)
    touch(p, "wear-bow", "sax", "worn", (4.9, 2.9, 3.05), [(-.054, -.028, 0, .02, .026), (-.066, -.044, 0, .022, .028), (-.068, -.06, 0, .022, .029), (-.06, -.076, 0, .02, .026)])
    tube = [(0, 0, 0, .03, .03), (.17, .001, 0, .0245, .0245), (.34, -.001, 0, .0185, .0185), (.5, 0, 0, .0145, .0145), (.52, 0, 0, .0155, .0155)]
    under(p, "body-tube", "sax", "light", 5.7, tube, (P_,), layers=1)
    run(p, "body-tube", "sax", "brass", (5, 3, 5.8), tube)
    touch(p, "tube-touch", "sax", "brass2", (5.1, 3.1, 5.85), [(.04, -.013, 0, .01, .019), (.2, -.011, 0, .008, .015), (.36, -.008, 0, .006, .011), (.47, -.006, 0, .005, .008)], proud=(0, -.01, 0))
    run(p, "keys-upper", "sax", "nickel2", (6, 3.5, 5.9), [(.345, -.027, 0, .008, .012), (.39, -.0275, 0, .0095, .016), (.43, -.025, 0, .008, .013), (.474, -.0235, 0, .007, .011)])
    run(p, "keys-lower", "sax", "nickel2", (6, 3.5, 5.9), [(.075, -.039, 0, .009, .015), (.13, -.0375, 0, .0105, .019), (.19, -.035, 0, .01, .0175), (.25, -.032, 0, .008, .014)])
    ball(p, "key-low-c", "sax", "nickel2", (6.5, 2.9, 3.1), (-.04, -.085, -.045), (.026, .026, .005), axis="w", role="texture", views=EP)
    bell = [(0, 0, 0, .034, .034), (.1, .001, 0, .038, .038), (.2, 0, 0, .0435, .0435), (.27, 0, 0, .0505, .0505), (.305, 0, 0, .057, .057), (.325, 0, 0, .063, .063)]
    under(p, "bell", "bell", "light", (5.4, 4.9, 4.9), bell, FP, layers=1)
    run(p, "bell", "bell", "brass", (5.5, 5, 5), bell, solid=False)
    spun(p, "bell", "bell", "brass", [(0, 0), (0, .034), (.1, .038), (.2, .0435), (.27, .0505), (.305, .057), (.325, .063), (.325, .0595), (.305, .0535), (.27, .047), (.2, .04), (.1, .0345), (.025, .031), (.025, 0)])
    ball(p, "bell-floor", "bell", "deep", 0, (.034, 0, 0), (.008, .028, .028), axis="u", role="texture", views=())
    touch(p, "wear-bell", "bell", "worn", (5.6, 5.1, 5.1), [(.28, 0, 0, .0545, .0545), (.296, 0, 0, .0575, .0575), (.311, 0, 0, .0615, .0615)], views=EF, solid=False)
    spun(p, "wear-bell", "bell", "worn", [(.28, .0545), (.296, .0575), (.311, .0615), (.311, .058), (.296, .054), (.28, .051), (.28, .0545)], role="texture")
    touch(p, "bell-touch", "bell", "brass2", (5.7, 5.2, 5.15), [(.03, -.016, 0, .012, .024), (.12, -.018, 0, .0135, .027), (.2, -.021, 0, .015, .03), (.25, -.025, 0, .013, .03)], solid=False)
    touch(p, "bell-touch", "bell", "brass2", 0, [(.03, -.038, 0, .006, .013), (.12, -.0425, 0, .006, .015), (.2, -.0475, 0, .006, .016), (.25, -.053, 0, .006, .017)], views=())
    ball(p, "bell-keys", "bell", "nickel", (7.5, 5.5, 5.3), (.151, 0, -.057), (.064, .03, .005), axis="w", e=4, views=EP)
    ball(p, "bell-keys-window", "bell", "nickel2", (7.6, 5.55, 5.35), (.151, 0, -.063), (.04, .017, .003), axis="w", role="texture", views=(E_,))
    ball(p, "bell-mouth", "bell", "brass2", (0, 5.6, 5.6), (.3232, 0, 0), (.002, .052, .052), axis="u", role="texture", views=FP, solid=False)
    ball(p, "bell-mouth-core", "bell", "deep", (0, 5.65, 5.65), (.3236, -.013, 0), (.002, .03, .034), axis="u", role="texture", views=FP, solid=False)
    pen(p, "bell-lip", "bell", "gb", (5.8, 5.7, 5.7), [(.3245, -.06, 0), (.3255, 0, 0), (.3245, .06, 0)], views=(E_,), solid=False)
    run(p, "neck", "neck", "brass", (5, 2.5, 6), [(0, 0, 0, .0145, .0145), (.025, .001, 0, .014, .014), (.052, .013, 0, .0135, .0135), (.07, .036, 0, .013, .013), (.078, .066, 0, .0125, .0125), (.084, .1, 0, .0125, .0125)])
    run(p, "mouthpiece", "mouthpiece", "ebonite", (5.2, 2.4, 6.5), [(-.01, 0, 0, .01, .01), (.004, 0, 0, .0145, .0145), (.05, 0, 0, .014, .014), (.08, 0, 0, .009, .009), (.094, 0, 0, .005, .005)])
    p.s.ground(E_, "ground", ROOT, [(-.48, 0), (-.25, .008), (.05, .01), (.3, 0), (.35, -.025), (.05, -.05), (-.3, -.045), (-.45, -.03)])
    p.s.ground(F_, "ground", ROOT, [(-.43, 0), (-.15, .01), (.2, .008), (.41, 0), (.45, -.025), (.15, -.05), (-.2, -.045), (-.4, -.03)])
    p.s.ground(P_, "ground", ROOT, [(.08, -.43), (.24, -.42), (.31, -.3), (.33, -.05), (.3, .2), (.285, -.02), (.26, -.28), (.19, -.39)])


def s50(p):
    out = [(.068, 0), (.044, .008), (.031, .026), (.028, .05), (.027, .33), (.028, .631), (.034, .656), (.05, .675), (.083, .686), (.231, .686), (.27, .677), (.302, .652), (.318, .62), (.321, .596), (.322, .33), (.321, .045), (.314, .022), (.298, .007), (.276, 0)]
    inn = [(.07, .006), (.05, .012), (.038, .028), (.034, .05), (.033, .33), (.034, .63), (.04, .652), (.054, .668), (.083, .68), (.23, .68), (.266, .671), (.296, .648), (.312, .618), (.315, .596), (.316, .33), (.315, .046), (.308, .025), (.294, .012), (.276, .006)]
    base = [(0, -.024, .172, .044, .104, 5), (.008, -.0245, .173, .0465, .129, 6), (.018, -.0245, .174, .047, .139, 6), (.04, -.0245, .1745, .0475, .1465, 6), (.2, -.025, .175, .0478, .1475, 6), (.42, -.0243, .1745, .0472, .1472, 6),
            (.596, -.0245, .1745, .0475, .1465, 6), (.624, -.0245, .1725, .0475, .1445, 6), (.649, -.0245, .1675, .0472, .1365, 6), (.669, -.0245, .1625, .047, .1215, 5), (.682, -.0245, .1585, .045, .1, 5), (.686, -.024, .157, .042, .074, 5)]
    under(p, "base", "case", "blank", (.8, .8, .8), base, EP, layers=3)
    run(p, "base", "case", "tolex", (1, 4, 1), base, solid=False)
    carve(p, "base-wall", "case", "tolex", out, -.066, .023, inn)
    carve(p, "base-bottom", "case", "tolex", out, -.072, -.066)
    carve(p, "bed-pad", "case", "plush", inn, -.066, -.06)
    run(p, "bed-pad", "case", "plush", 1.1, [(.012, -.061, .173, .0012, .118, 4), (.045, -.061, .1745, .0012, .139, 4), (.33, -.061, .175, .0012, .14, 4), (.6, -.061, .1745, .0012, .139, 4), (.65, -.061, .168, .0012, .126, 4), (.676, -.061, .16, .0012, .09, 4)], views=(P_,), solid=False, role="texture")
    run(p, "bed-block", "case", "plush", 1.2, [(.542, -.04, .14, .015, .08, 4), (.575, -.0385, .142, .0175, .088, 4), (.635, -.038, .142, .0175, .088, 4), (.668, -.04, .139, .015, .072, 4)], views=(P_,))
    touch(p, "bed-touch", "case", "plush2", 1.15, [(.09, -.0585, .205, .002, .028, 3), (.22, -.0585, .193, .002, .04, 3), (.36, -.0585, .176, .002, .055, 3), (.47, -.0585, .158, .002, .07, 3), (.53, -.0585, .15, .002, .06, 3)], views=(P_,))
    run(p, "bed-saddle", "case", "plush2", 1.2, [(.063, -.03, .0895, .022, .028, 4), (.0805, -.029, .0895, .024, .03, 4), (.098, -.03, .0895, .022, .028, 4)], views=(P_,), role="texture")
    touch(p, "base-touch", "case", "tolex2", (1.3, 4.3, 1.3), [(.2, -.06, .0255, .008, .003, 3), (.32, -.052, .0255, .018, .003, 3), (.45, -.045, .0255, .026, .003, 3), (.56, -.04, .0255, .031, .003, 3), (.628, -.039, .0255, .03, .003, 3)], views=(E_,))
    touch(p, "base-core", "case", "tolex3", (1.35, 4.35, 1.35), [(.5, -.064, .0238, .005, .003, 3), (.57, -.062, .0238, .0075, .003, 3), (.625, -.063, .0238, .005, .003, 3)], views=(E_,))
    touch(p, "end-touch", "case", "tolex2", (1.3, 4.3, 1.3), [(.683, -.038, .2, .022, .028, 3), (.6895, -.04, .2, .02, .026, 3)], views=(F_,))
    touch(p, "scuff-edge", "case", "scuff", (1.4, 4.4, 1.4), [(.458, -.06, .0222, .009, .002, 3), (.526, -.058, .0222, .013, .002, 3), (.597, -.061, .0222, .008, .002, 3)], views=(E_,))
    for k, u in ((1, .153), (2, .533)):
        ball(p, f"latch-{k}", "case", "latch", (1.5, 4.5, 1.5), (u, .02, .0255), (.018, .019, .003), axis="w", e=4, role="texture", views=(E_,))
        ball(p, f"latch-rust-{k}", "case", "rust", (1.6, 4.6, 1.6), (u + .007, .011, .022), (.008, .0075, .002), axis="w", role="texture", views=(E_,), solid=False)
        p.add(slab(f"hinge-{k}", "case", "nickel-steel", "paper", (.05, .024, .003), (u, .023, .3225), role="detail", tone=.95, round=.001))
    member(p, "handle-grip", "case", "handle", (1.45, 3.9, .9), [(.29, 0, .001, .009, .009), (.343, .0015, -.001, .0095, .0095), (.396, 0, .001, .009, .009)])
    for k, u in ((1, .283), (2, .403)):
        touch(p, f"handle-post-{k}", "case", "handle", (1.44, 3.89, .89), [(u, 0, -.002, .0075, .0075), (u, 0, .014, .0075, .0075), (u, 0, .028, .0075, .0075)], plane="uw")
    pen(p, "seam", "case", "gc", (1.7, 4.7, 1.7), [(.05, .023, .0265), (.2, .0238, .0265), (.45, .0225, .0265), (.64, .023, .0265)], width=.003, views=(E_,))
    lid = lidded(base)
    under(p, "lid", "lid", "blank", 1.55, lid, (P_,), layers=3)
    run(p, "lid", "lid", "tolex", (1.2, 4.2, 1.6), lid, solid=False)
    carve(p, "lid-wall", "lid", "tolex", [(w - .321, u) for w, u in out], 0, .057, [(w - .321, u) for w, u in inn])
    carve(p, "lid-top", "lid", "tolex", [(w - .321, u) for w, u in out], .057, .063)
    carve(p, "lid-pad", "lid", "plush", [(w - .321, u) for w, u in inn], .051, .057)
    run(p, "lid-pad", "lid", "plush", (1.25, 4.25, 0), [(.012, .053, -.148, .0012, .118, 4), (.045, .053, -.1465, .0012, .139, 4), (.33, .053, -.146, .0012, .14, 4), (.6, .053, -.1465, .0012, .139, 4), (.65, .053, -.153, .0012, .126, 4), (.676, .053, -.161, .0012, .09, 4)], views=EF, solid=False, role="texture")
    touch(p, "lid-touch", "lid", "tolex2", (1.3, 4.3, 1.7), [(.25, .0655, -.272, .003, .012, 3), (.34, .0655, -.264, .003, .021, 3), (.44, .0655, -.25, .003, .034, 3), (.54, .0655, -.232, .003, .05, 3), (.61, .0655, -.21, .003, .068, 3), (.652, .0655, -.185, .003, .082, 3), (.674, .0655, -.165, .003, .08, 3)], views=(P_,))
    touch(p, "lid-core", "lid", "tolex3", (1.32, 4.32, 1.72), [(.6, .0662, -.268, .003, .008, 3), (.64, .0662, -.258, .003, .013, 3), (.665, .0662, -.24, .003, .014, 3)], views=(P_,))
    touch(p, "sticker-ghost", "lid", "ghost", (1.35, 4.35, 1.75), [(.273, .0648, -.154, .002, .032, 4), (.3, .0648, -.1525, .002, .0375, 4), (.355, .0648, -.1545, .002, .0378, 4), (.383, .0648, -.156, .002, .033, 4)], views=(P_,))
    pen(p, "sticker-edge", "lid", "gc", (1.4, 4.4, 1.8), [(.275, .065, -.119), (.33, .065, -.116), (.38, .065, -.12)], width=.003, views=(P_,), solid=False)

    member(p, "column", "stand", "steel", (3, 6, 3.2), [(0, .086, 0, .0095, .0095), (.0012, .2, 0, .0095, .0097), (-.0008, .31, 0, .0096, .0095), (0, .412, 0, .0095, .0095)])
    ball(p, "hub", "stand", "steel2", (2.7, 5.9, 3.1), (0, .1, 0), (.017, .016, .017), role="texture")
    member(p, "leg-front", "stand", "steel", (2.5, 6.5, 2), [(0, .1, 0, .008, .008), (.05, .0745, 0, .008, .008), (.1, .0435, 0, .008, .008), (.15, .0135, 0, .008, .008)])
    ball(p, "foot-front", "stand", "rubber", (2.55, 6.6, 2.05), (.15, .0125, 0), (.0125, .0125, .0125), role="texture")
    for side, sign, views in (("right", -1, ALL), ("left", 1, FP)):
        line(p, f"leg-back-{side}", "stand", "steel", (2.5, 1.5, 2), [(0, .1, 0, .008, .008), (-.09, .0725, sign * .05, .008, .008), (-.18, .043, sign * .1, .008, .008), (-.27, .0135, sign * .15, .008, .008)], views=views)
        ball(p, f"foot-back-{side}", "stand", "rubber", (2.55, 1.55, 2.05), (-.27, .0125, sign * .15), (.0125, .0125, .0125), role="texture", views=views)
        member(p, f"yoke-prong-{side}", "stand", "steel", (8, 6.3, 3.5), [(-.11, .4082, sign * .0623, .0075, .0075), (-.055, .4092, sign * .0628, .0075, .0075), (0, .4082, sign * .0623, .0075, .0075)], views=views)
        touch(p, f"yoke-sleeve-{side}", "stand", "rubber", (8.1, 6.35, 3.55), [(-.111, .4082, sign * .0623, .0095, .0095), (-.085, .4088, sign * .0626, .01, .01), (-.06, .4085, sign * .0625, .0095, .0095)], views=views)
    member(p, "cradle-arm", "stand", "steel", (2.6, 2, 2.2), [(-.2187, .103, 0, .0075, .0075), (-.11, .1045, 0, .0075, .0075), (-.003, .103, 0, .0075, .0075)])
    ball(p, "cradle-pad", "stand", "rubber", (2.65, 2.1, 2.3), (-.1957, .119, 0), (.028, .011, .024), e=4, role="texture")
    member(p, "yoke-bar", "stand", "steel", (3.1, 6.2, 3.5), [(0, .4082, -.0623, .0075, .0075), (.001, .4082, 0, .0075, .0075), (0, .4082, .0623, .0075, .0075)], plane="uw")
    p.s.glaze(E_, "chip-column", "stand", [(-.007, .262), (.006, .268), (.007, .292), (-.006, .286)], "paper", .95, 3.2)
    p.s.glaze(E_, "chip-hub", "stand", [(-.012, .094), (.004, .09), (.01, .104), (-.006, .108)], "paper", .95, 3.2)
    p.s.glaze(E_, "chip-yoke", "stand", [(-.042, .403), (-.022, .402), (-.02, .413), (-.04, .414)], "paper", .95, 8.2)

    touch(p, "strap-hook", "strap", "nickel2", (4, 1, 2.5), [(-.003, 0, 0, .004, .004), (.02, .0005, 0, .004, .004), (.04, 0, 0, .004, .004)])
    ball(p, "strap-slider", "strap", "strap", (4.05, 1.05, 2.55), (.049, 0, 0), (.013, .004, .013), e=4, role="texture")
    for side, sign, views in (("right", -1, ALL), ("left", 1, FP)):
        member(p, f"strap-cord-{side}", "strap", "strap", (4, 1, 2.5), [(.05, 0, sign * .008, .004, .004), (.22, .001, sign * .034, .004, .004), (.4, 0, sign * .059, .004, .004)], plane="uw", views=views)
    run(p, "strap-pad", "strap", "pad", (4.1, 1.1, 2.6), [(.4, 0, -.059, .005, .017), (.425, 0, -.054, .005, .017), (.447, 0, -.036, .005, .017), (.458, 0, -.013, .005, .017), (.458, 0, .013, .005, .017), (.447, 0, .036, .005, .017), (.425, 0, .054, .005, .017), (.4, 0, .059, .005, .017)], plane="uw")
    touch(p, "strap-pad-touch", "strap", "pad2", (4.2, 1.2, 2.7), [(.449, 0, -.03, .004, .011), (.4605, 0, 0, .004, .011), (.449, 0, .03, .004, .011)], plane="uw", proud=(.004, 0, 0))

    bow = [(0, 0, 0, .0302, .03), (-.014, -.002, 0, .0304, .0303), (-.027, -.0075, 0, .0308, .0306), (-.038, -.0155, 0, .031, .031), (-.046, -.0265, 0, .0314, .0313), (-.051, -.039, 0, .0318, .0317), (-.0525, -.052, 0, .0322, .032),
           (-.0505, -.065, 0, .0326, .0325), (-.0455, -.078, 0, .033, .0328), (-.0375, -.089, 0, .0333, .0332), (-.0265, -.097, 0, .0336, .0335), (-.0135, -.102, 0, .0338, .0338), (0, -.104, 0, .034, .034)]
    under(p, "bow", "sax", "light", (4.7, 2.7, 2.9), bow, EP)
    run(p, "bow", "sax", "brass", (4.8, 2.8, 3), bow)
    touch(p, "wear-bow", "sax", "worn", (4.9, 2.9, 3.05), [(-.053, -.028, 0, .019, .025), (-.064, -.043, 0, .0215, .028), (-.0665, -.057, 0, .022, .029), (-.061, -.071, 0, .02, .027), (-.05, -.083, 0, .017, .024)])
    touch(p, "bow-ferrule", "sax", "brass2", (5.05, 3.05, 5.82), [(-.005, 0, 0, .0318, .0318), (.006, 0, 0, .0316, .0316)])
    tube = [(0, 0, 0, .0302, .03), (.06, .0008, 0, .0281, .028), (.13, -.0006, 0, .0256, .0257), (.2, .0005, 0, .0231, .023), (.27, -.0004, 0, .0206, .0207), (.34, .0006, 0, .0182, .0181), (.42, 0, 0, .0154, .0155), (.49, 0, 0, .013, .013), (.497, 0, 0, .0152, .0152), (.52, 0, 0, .015, .015)]
    under(p, "body-tube", "sax", "light", 5.7, tube, (P_,))
    run(p, "body-tube", "sax", "brass", (5, 3, 5.8), tube)
    touch(p, "tube-touch", "sax", "brass2", (5.1, 3.1, 5.85), [(.03, -.014, 0, .011, .02), (.15, -.0125, 0, .0095, .017), (.3, -.0098, 0, .0075, .013), (.44, -.0075, 0, .0055, .009)], proud=(0, -.008, 0))
    touch(p, "wear-thumb", "sax", "worn", (5.2, 3.2, 5.9), [(.186, 0, 0, .0258, .0258), (.21, 0, 0, .0249, .0249), (.234, 0, 0, .024, .024)])
    touch(p, "thumb-hook", "sax", "nickel2", (5.3, 2.95, 5.95), [(.2, .022, 0, .008, .004), (.2008, .033, 0, .007, .004), (.2015, .043, 0, .005, .004)], views=EP)
    for name, u, v, radius in (("key-g-sharp", .3055, -.031, .0117), ("key-low-e-flat", .0855, -.0395, .0156)):
        ball(p, name, "sax", "nickel2", (6, 3.5, 5.9), (u, v, 0), (radius, .006, radius), role="detail")
    ball(p, "guard-low-c", "sax", "nickel", (6.5, 2.9, 3.1), (-.04, -.0855, -.05), (.027, .0265, .004), axis="w", views=EP)
    ball(p, "key-low-c", "sax", "nickel2", (6.6, 2.95, 3.15), (-.0395, -.085, -.0545), (.017, .017, .002), axis="w", role="texture", views=(E_,))
    ball(p, "side-keys", "sax", "nickel2", (6.2, 3.4, 5.88), (.28, .009, -.035), (.038, .01, .003), axis="w", e=3, role="texture", views=EP)
    ball(p, "palm-keys", "sax", "nickel2", (4.95, 3.4, 5.88), (.44, .005, .0285), (.038, .011, .003), axis="w", e=3, role="texture", views=FP)
    ball(p, "pinky-keys", "sax", "nickel2", (6.2, 3.45, 5.87), (.085, -.0385, -.033), (.02, .003, .017), e=4, role="texture")
    ball(p, "table-keys", "sax", "nickel2", (4.95, 3.45, 5.87), (.3075, -.0255, .029), (.0225, .003, .017), e=4, role="texture", views=FP)
    pen(p, "rod-upper", "sax", "gn", (6.3, 3.6, 5.95), [(.335, -.0162, -.0194), (.4, -.015, -.0178), (.457, -.0135, -.0161)], width=.003)
    pen(p, "rod-lower", "sax", "gn", (6.3, 3.6, 5.95), [(.11, -.0213, -.0254), (.19, -.0195, -.0232), (.262, -.0179, -.0213)], width=.003)
    pen(p, "bell-brace", "sax", "gb", (5.2, 3.2, 3.2), [(.2, -.022, 0), (.2005, -.055, 0), (.2, -.089, 0)], width=.003, views=(E_,))
    for name, wc, radius, vc in (("key-b", .0167, .01, -.0103), ("key-a", .0176, .0115, -.0107), ("key-g", .0188, .013, -.0113), ("key-f", .022, .0155, -.0128), ("key-e", .0232, .0165, -.0133), ("key-d", .0246, .0175, -.014)):
        ball(p, f"{name}-cup", name, "nickel2", (6, 3.5, 5.9), (0, vc, wc), (radius, .0055, radius), role="detail")
        ball(p, f"{name}-pearl", name, "pearl", (6.1, 3.6, 6), (0, vc - .0045, wc), (.0075, .0025, .0075), role="texture")

    bell = [(0, 0, 0, .034, .034), (.06, .001, 0, .0362, .036), (.12, -.001, 0, .0388, .039), (.18, 0, 0, .042, .042), (.235, .001, 0, .0463, .046), (.27, 0, 0, .0505, .0505), (.295, 0, 0, .055, .055), (.312, 0, 0, .059, .059), (.325, 0, 0, .0625, .0625)]
    under(p, "bell", "bell", "light", (5.4, 4.9, 4.9), bell, FP)
    run(p, "bell", "bell", "brass", (5.5, 5, 5), bell, solid=False)
    spun(p, "bell", "bell", "brass", [(0, 0), (0, .034), (.06, .0362), (.12, .0388), (.18, .042), (.235, .0463), (.27, .0505), (.295, .055), (.312, .059), (.322, .0618), (.325, .0625), (.3255, .0605),
                                      (.312, .0565), (.295, .0525), (.27, .048), (.235, .0438), (.18, .0395), (.12, .0363), (.06, .0337), (.02, .032), (.02, 0)])
    ball(p, "bell-floor", "bell", "deep", 0, (.028, 0, 0), (.006, .029, .029), axis="u", role="texture", views=())
    touch(p, "bell-ferrule", "bell", "brass2", (5.55, 5.05, 5.05), [(-.004, 0, 0, .0358, .0358), (.006, 0, 0, .0358, .0358)])
    touch(p, "wear-bell", "bell", "worn", (5.6, 5.1, 5.1), [(.284, 0, 0, .0548, .0548), (.298, 0, 0, .0572, .0572), (.311, 0, 0, .0602, .0602)], views=EF, solid=False)
    spun(p, "wear-bell", "bell", "worn", [(.284, .0548), (.298, .0572), (.311, .0602), (.311, .0577), (.298, .0547), (.284, .0522), (.284, .0548)], role="texture")
    touch(p, "bell-touch", "bell", "brass2", (5.7, 5.2, 5.15), [(.03, -.016, 0, .012, .024), (.09, -.0172, 0, .013, .026), (.15, -.019, 0, .0142, .028), (.21, -.0215, 0, .015, .03), (.25, -.024, 0, .014, .03)], solid=False)
    touch(p, "bell-touch", "bell", "brass2", 0, [(.03, -.0365, 0, .004, .012), (.09, -.039, 0, .004, .013), (.15, -.0415, 0, .004, .014), (.21, -.0455, 0, .004, .015), (.25, -.049, 0, .004, .016)], views=())
    touch(p, "bell-light", "bell", "light", (5.75, 5.25, 5.2), [(.05, .02, 0, .004, .012), (.15, .023, 0, .005, .014), (.24, .027, 0, .004, .012)], views=(E_,), proud=(0, .016, 0))
    run(p, "guard-bell", "bell", "nickel", (7.5, 5.5, 5.3), [(.151, 0, -.0605, .063, .03, 4), (.151, 0, -.056, .06, .028, 4)], plane="w")
    for name, u, radius in (("key-low-b", .121, .02), ("key-low-b-flat", .183, .0215)):
        ball(p, name, "bell", "nickel2", (7.6, 5.55, 5.35), (u, 0, -.0625), (radius, radius, .002), axis="w", role="texture", views=(E_,))
    pen(p, "bell-key-rod", "bell", "gn", (7.7, 5.6, 5.4), [(.0905, .03, -.0495), (.15, .0305, -.0495), (.2115, .03, -.0495)], width=.003, views=(E_,))
    ball(p, "bell-mouth", "bell", "brass2", (0, 5.6, 5.6), (.3235, 0, 0), (.002, .053, .053), axis="u", role="texture", views=FP, solid=False)
    ball(p, "bell-mouth-core", "bell", "deep", (0, 5.65, 5.65), (.3238, -.014, 0), (.002, .03, .034), axis="u", role="texture", views=FP, solid=False)
    pen(p, "bell-lip", "bell", "gb", (5.8, 5.7, 5.7), [(.3245, -.0605, 0), (.3255, 0, 0), (.3245, .0605, 0)], width=.003, views=(E_,), solid=False)

    run(p, "neck", "neck", "brass", (5, 2.5, 6), [(0, 0, 0, .0135, .0135), (.012, 0, 0, .0135, .0135), (.022, .0005, 0, .0115, .0115), (.042, .007, 0, .011, .011), (.059, .019, 0, .0102, .0102), (.071, .037, 0, .0094, .0094), (.076, .058, 0, .0088, .0088), (.08, .079, 0, .008, .008), (.084, .1, 0, .0075, .0075)])
    touch(p, "neck-touch", "neck", "brass2", (5.1, 2.6, 6.05), [(.012, -.006, 0, .004, .007), (.03, -.0055, 0, .004, .007), (.046, .001, 0, .0035, .006), (.06, .011, 0, .003, .005)], proud=(.002, -.004, 0))
    member(p, "octave-lever", "octave-key", "nickel2", (5.3, 2.7, 6.1), [(-.03, -.0107, 0, .004, .004), (-.01, -.0065, 0, .004, .004), (.006, .003, 0, .004, .004), (.02, .015, 0, .004, .004), (.026, .026, 0, .004, .004)])
    touch(p, "neck-cork", "mouthpiece", "cork", (5.15, 2.35, 6.4), [(-.013, 0, 0, .0078, .0078), (.001, 0, 0, .0078, .0078)])
    run(p, "mouthpiece", "mouthpiece", "ebonite", (5.2, 2.4, 6.5), [(0, 0, 0, .0122, .0122), (.004, 0, 0, .013, .013), (.04, .0003, 0, .0128, .0128), (.052, 0, 0, .0118, .0118), (.075, 0, 0, .0085, .0085), (.09, 0, 0, .005, .005), (.094, 0, 0, .0035, .0035)])
    touch(p, "mouthpiece-touch", "mouthpiece", "ebonite2", (5.25, 2.45, 6.55), [(.008, .006, 0, .004, .008), (.03, .0062, 0, .0045, .008), (.07, .004, 0, .003, .005)], proud=(0, .004, 0))
    touch(p, "ligature", "mouthpiece", "band", (5.3, 2.5, 6.6), [(.036, 0, 0, .0148, .0148), (.048, 0, 0, .0146, .0146), (.06, 0, 0, .0142, .0142)])
    p.s.ground(E_, "ground", ROOT, [(-.46, 0), (-.3, .004), (-.1, .006), (.1, .004), (.29, 0), (.325, -.016), (.15, -.028), (-.1, -.03), (-.3, -.026), (-.44, -.018)])
    p.s.ground(F_, "ground", ROOT, [(-.42, 0), (-.2, .005), (.05, .006), (.25, .004), (.4, 0), (.435, -.016), (.25, -.028), (0, -.03), (-.25, -.026), (-.4, -.018)])
    p.s.ground(P_, "ground", ROOT, [(.06, -.41), (.2, -.405), (.285, -.33), (.305, -.1), (.3, .12), (.285, .24), (.281, .05), (.275, -.15), (.25, -.3), (.17, -.385)])


SHEETS = [
    (200, s200,
     [("One wash per mass: case base, lid, the J of tube and bow, the bell, the neck; stand and strap are dark brush lines inside the fine pencil, the mouthpiece a dark wash in pencil, the keywork a strip without a line; one ochre touch on the bell, sienna under its rim and under the bow.",
       "Eine Lavierung je Masse: Kofferunterteil, Deckel, das J aus Rohr und Knie, der Becher, der S-Bogen; Ständer und Gurt sind dunkle Pinsellinien im feinen Bleistift, das Mundstück eine dunkle Lavierung in Bleistift, die Mechanik ein Streifen ohne Linie; "
       "ein Ockertupfer am Becher, Siena unter seinem Rand und unter dem Knie."),
      ("Stand tubes painted 44 mm wide (0.22 mm on paper) instead of 19 mm, yoke 28 mm, strap 28 mm, neck 40 mm, tube top 40 mm.",
       "Ständerrohre 44 mm breit gemalt (0,22 mm auf dem Papier) statt 19 mm, Gabel 28 mm, Gurt 28 mm, S-Bogen 40 mm, Rohrende 40 mm."),
      ("Tube and bow are one J; all keys of the body are one neutral strip down the front, the bell keys one touch on the flank; front leg and column are one bent stroke; the two strap cords and the pad are one line that ends in a blot.",
       "Rohr und Knie sind ein J; alle Klappen des Korpus sind ein neutraler Streifen an der Vorderseite, die Becherklappen ein Tupfer an der Flanke; Vorderbein und Säule sind ein geknickter Strich; "
       "die zwei Gurtschnüre und das Polster sind eine Linie, die in einem Klecks endet."),
      ("Cradle arm (lost in the back legs), latches, thumb hook, low C key, pearls, ligature, feet, scuff and sticker ghost, all pencil details.",
       "Auflagearm (geht in den Hinterbeinen auf), Schlösser, Daumenhaken, tiefe C-Klappe, Perlen, Blattschraube, Füße, Schramme und Aufkleberschatten, alle Bleistiftdetails.")],
     [("Case base and lid are shells with wall, floor and plush; the bell is a hollow turned shell 5 mm thick; J, neck and stand are soft lofts; second touches stand 10 to 20 mm proud on the shadow side.",
       "Kofferunterteil und Deckel sind Schalen mit Wand, Boden und Plüsch; der Becher ist eine hohle gedrehte Schale von 5 mm; J, S-Bogen und Ständer sind weiche Lofts; "
       "die zweiten Tupfer stehen 10 bis 20 mm vor auf der Schattenseite."),
      ("Same painted widths as the drawing; bell wall 5 mm, case wall 12 mm so that the rim reads.", "Dieselben gemalten Breiten wie in der Zeichnung; Becherwand 5 mm, Kofferwand 12 mm, damit der Rand lesbar ist."),
      ("The wear under the bell rim is a turned ring, the ochre touch a narrow strap along the bell flank, the lid touch a swayed wedge along the handle edge.",
       "Der Abrieb unter dem Becherrand ist ein gedrehter Ring, der Ockertupfer ein schmaler Streifen an der Becherflanke, der Deckeltupfer ein geschwungener Keil an der Griffkante."),
      ("Ground wash, bell mouth glaze (the bell is really open), bed block and neck saddle.", "Bodenlavierung, Lasur der Bechermündung (der Becher ist wirklich offen), Kniepolster und S-Bogen-Sattel.")]),
    (500, s500,
     [("A pale ochre J with its bell in pencil, a sienna drop under the bow, a dark curl for neck and mouthpiece, the case as a dark base under a pale lid, the stand as a dark tripod; every part keeps a pencil line, so the line views show the whole group.",
       "Ein helles ockerfarbenes J mit Becher in Bleistift, ein Sienatropfen unter dem Knie, ein dunkler Bogen für S-Bogen und Mundstück, "
       "der Koffer als dunkles Unterteil unter hellem Deckel, der Ständer als dunkles Dreibein; jedes Teil behält eine Bleistiftlinie, damit die Linienansichten die ganze Gruppe zeigen."),
      ("Tube painted 44 to 76 mm wide, bell 140 mm, neck 44 mm, strap 36 mm, stand 56 to 64 mm (0.11 to 0.13 mm on paper; the 0.3 mm of the ladder would swallow an object of 1.7 mm).",
       "Rohr 44 bis 76 mm breit gemalt, Becher 140 mm, S-Bogen 44 mm, Gurt 36 mm, Ständer 56 bis 64 mm (0,11 bis 0,13 mm auf dem Papier; "
       "die 0,3 mm der Leiter würden ein Objekt von 1,7 mm verschlucken)."),
      ("Tube, bow and bell are one body on the body bone; neck and mouthpiece are one dark stroke; column and front leg one bent stroke; cords and pad one line.",
       "Rohr, Knie und Becher sind ein Körper am Korpusknochen; S-Bogen und Mundstück sind ein dunkler Strich; Säule und Vorderbein ein geknickter Strich; Schnüre und Polster eine Linie."),
      ("All keys and guards, the hollow of bell and case, handle, yoke, cradle arm, latches, hinges, feet, every reserved light and every pencil detail.",
       "Alle Klappen und Schutzkörbe, die Höhlung von Becher und Koffer, Griff, Gabel, Auflagearm, Schlösser, Scharniere, Füße, jedes ausgesparte Licht und jedes Bleistiftdetail.")],
     [("Nine soft bodies: dark base, pale lid, bent column, two back legs, the J with its bell, the sienna drop standing 19 mm proud under the bow, neck and strap.",
       "Neun weiche Körper: dunkles Unterteil, heller Deckel, geknickte Säule, zwei Hinterbeine, das J mit Becher, der Sienatropfen 19 mm vorstehend unter dem Knie, S-Bogen und Gurt."),
      ("As the 1:500 drawing; the case base carries the second swatch so that lid and base separate.", "Wie die Zeichnung 1:500; das Kofferunterteil trägt die zweite Farbe, damit sich Deckel und Unterteil trennen."),
      ("The bell is closed, as in the realistic body of this scale; lid and base are solid cushions.", "Der Becher ist geschlossen wie im realistischen Körper dieses Massstabs; Deckel und Unterteil sind volle Kissen."),
      ("Ground wash; everything the drawing omits.", "Bodenlavierung; alles, was die Zeichnung weglässt.")]),
    (100, s100,
     [("Tube, bow, bell and neck are pale ochre washes in pencil with an ochre touch down the shadow side; the keys are two lumpy neutral strips, the bell guard a pale plate with one dark window; "
       "sienna under the bell rim and under the bow; the case is a pale neutral wash with a touch low on the right, a scuff and two paper latches.",
       "Rohr, Knie, Becher und S-Bogen sind helle Ockerlavierungen in Bleistift mit einem Ockertupfer an der Schattenseite; die Klappen sind zwei bucklige neutrale Streifen, "
       "der Becherschutz eine helle Platte mit einem dunklen Fenster; Siena unter dem Becherrand und unter dem Knie; der Koffer ist eine helle neutrale Lavierung "
       "mit einem Tupfer unten rechts, einer Schramme und zwei Papierschlössern."),
      ("Stand tubes painted 30 mm wide (0.3 mm on paper) instead of 16 to 19 mm, yoke and strap 24 mm, neck 25 to 29 mm, mouthpiece 28 mm, handle 24 mm.",
       "Ständerrohre 30 mm breit gemalt (0,3 mm auf dem Papier) statt 16 bis 19 mm, Gabel und Gurt 24 mm, S-Bogen 25 bis 29 mm, Mundstück 28 mm, Griff 24 mm."),
      ("The six moving cups and the fixed ones merge into an upper and a lower strip; yoke bar and prongs are one U; the two strap cords are one line; feet merge into the leg ends.",
       "Die sechs beweglichen und die festen Deckel gehen in einem oberen und einem unteren Streifen auf; Gabelsteg und Zinken sind ein U; die zwei Gurtschnüre sind eine Linie; die Füße gehen in den Beinenden auf."),
      ("Pearls, ligature, octave key, ferrules, brace, thumb hook and its wear, side, palm, table and little-finger plates, strap hook and slider, rust spots, chips of the stand.",
       "Perlen, Blattschraube, Oktavklappe, Zwingen, Strebe, Daumenhaken und sein Abrieb, Seiten-, Handballen-, Tisch- und Kleinfingerdrücker, Gurthaken und Schieber, Rostflecken, Lackabplatzer am Ständer.")],
     [("Case base and lid are shells of 8 mm wall with floor, plush and bow block; the bell is a hollow turned shell with a dark floor; the second touches stand 4 to 10 mm proud: a strap along tube and bell, a ring under the rim, a sleeve under the bow.",
       "Kofferunterteil und Deckel sind Schalen mit 8 mm Wand, Boden, Plüsch und Kniepolster; der Becher ist eine hohle gedrehte Schale mit dunklem Grund; die zweiten Tupfer stehen 4 bis 10 mm vor: "
       "ein Streifen an Rohr und Becher, ein Ring unter dem Rand, eine Manschette unter dem Knie."),
      ("Same painted widths as the drawing; bell wall 3.5 mm.", "Dieselben gemalten Breiten wie in der Zeichnung; Becherwand 3,5 mm."),
      ("The key strips are soft lofts on the front of the tube, the guard a rounded plate 57 mm beside the bell axis; scuff, sticker ghost and case touches are thin swayed lenses on the flat faces.",
       "Die Klappenstreifen sind weiche Lofts an der Rohrvorderseite, der Schutz eine gerundete Platte 57 mm neben der Becherachse; Schramme, Aufkleberschatten und Koffertupfer sind dünne geschwungene Linsen auf den ebenen Flächen."),
      ("Ground wash, paper underlays, bell mouth glaze and the pencil of the bell lip.", "Bodenlavierung, Papierunterlagen, Lasur der Bechermündung und der Bleistift der Becherlippe.")]),
    (50, s50,
     [("The slim cone, the tight bow and the flared open bell are pale ochre washes in pencil, full ochre down the shadow side and in the bell mouth with a sienna core; the lacquer worn to bare brass is burnt sienna "
       "under the rim, round the thumb hook and under the bow; eight neutral cups with six paper pearls run down the front, the guards are pale plates with dark round windows; stand, strap and mouthpiece are dark; "
       "the case is a pale neutral wash with neutral tint and a sepia core low on the right, a sienna scuff, the paper ghost of a sticker and a rust spot on each latch.",
       "Der schlanke Konus, das enge Knie und der ausladende offene Becher sind helle Ockerlavierungen in Bleistift, voller Ocker an der Schattenseite und in der Bechermündung mit einem Sienakern; "
       "der bis aufs Messing abgegriffene Lack ist gebrannte Siena unter dem Rand, um den Daumenhaken und unter dem Knie; acht neutrale Deckel mit sechs Papierperlen laufen an der Vorderseite hinab, "
       "die Schutzkörbe sind helle Platten mit dunklen runden Fenstern; Ständer, Gurt und Mundstück sind dunkel; der Koffer ist eine helle neutrale Lavierung "
       "mit Neutraltinte und einem Sepiakern unten rechts, einer Schramme in Siena, dem Papierschatten eines Aufklebers und einem Rostfleck an jedem Schloss."),
      ("Legs, cradle arm and yoke painted 15 to 16 mm wide (0.3 mm on paper), strap cords and octave lever 8 mm instead of 6 mm, pearls 15 mm instead of 13 mm, pencil strokes 6 to 7 mm.",
       "Beine, Auflagearm und Gabel 15 bis 16 mm breit gemalt (0,3 mm auf dem Papier), Gurtschnüre und Oktavhebel 8 mm statt 6 mm, Perlen 15 mm statt 13 mm, Bleistiftstriche 6 bis 7 mm."),
      ("Each cup is one soft lens with its chimney, hinge tube and arm; the touch plates are single lenses; the guards are closed plates whose windows are the dark cups behind them; the far back leg, prong and cord are left out of the side view, where they hide behind their twins.",
       "Jeder Deckel ist eine weiche Linse samt Kamin, Achsrohr und Arm; die Drücker sind einzelne Linsen; die Schutzkörbe sind geschlossene Platten, deren Fenster die dunklen Deckel dahinter sind; "
       "das hintere Bein, die hintere Zinke und die hintere Schnur fehlen in der Seitenansicht, wo sie hinter ihren Zwillingen liegen."),
      ("Octave touch, thumb rest, strap ring, key of the high C, posts and ribs, guard feet, octave post, yoke pad, hinges in the drawing, tone holes under the cups.",
       "Oktavdrücker, Daumenauflage, Gurtring, Klappe des hohen C, Böckchen und Rippen, Füße der Schutzkörbe, Oktavböckchen, Gabelpolster, Scharniere in der Zeichnung, Tonlöcher unter den Deckeln.")],
     [("Case base and lid are shells of 6 mm wall with floor, plush bed, bow block and neck saddle; the bell is a hollow turned shell of 2.5 mm with a rim and a dark floor; every cup turns on its own bone; "
       "the second touches stand 2 to 8 mm proud: straps down tube, bell and neck, a ring under the rim, sleeves round the thumb hook and under the bow.",
       "Kofferunterteil und Deckel sind Schalen mit 6 mm Wand, Boden, Plüschbett, Kniepolster und S-Bogen-Sattel; der Becher ist eine hohle gedrehte Schale von 2,5 mm mit Rand und dunklem Grund; "
       "jeder Deckel dreht an seinem eigenen Knochen; die zweiten Tupfer stehen 2 bis 8 mm vor: Streifen an Rohr, Becher und S-Bogen, ein Ring unter dem Rand, Manschetten um den Daumenhaken und unter dem Knie."),
      ("Same painted widths as the drawing; pencil strokes are graphite lofts 6 to 7 mm thick.", "Dieselben gemalten Breiten wie in der Zeichnung; Bleistiftstriche sind Graphitlofts von 6 bis 7 mm."),
      ("Tube, bow and neck are lofts whose sections stand across their path; feet, cups, pearls and plates are lenses; case touches, scuff and sticker ghost are thin swayed lenses on the flat faces; the hinges are two small plates.",
       "Rohr, Knie und S-Bogen sind Lofts, deren Schnitte quer zu ihrem Weg stehen; Füße, Deckel, Perlen und Platten sind Linsen; Koffertupfer, Schramme und Aufkleberschatten sind dünne geschwungene Linsen auf den ebenen Flächen; "
       "die Scharniere sind zwei kleine Platten."),
      ("Ground wash, paper underlays, rust spots and chips (paint on the paper only), bell mouth glaze and lip, sticker edge.", "Bodenlavierung, Papierunterlagen, Rostflecken und Abplatzer (nur Farbe auf dem Papier), Lasur und Lippe der Bechermündung, Aufkleberkante.")]),
]
ONLY = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if ONLY and scale not in ONLY: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
