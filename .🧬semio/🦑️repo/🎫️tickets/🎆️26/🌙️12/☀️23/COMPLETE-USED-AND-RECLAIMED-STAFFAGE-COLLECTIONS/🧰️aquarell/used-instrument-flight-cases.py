"""🧳 Used instrument flight cases (trunk on castors, a tall case and a low case on its lid) in aquarell at 1:50, 1:100, 1:200 and 1:500: pale neutral boxes with a dark swell on the shadow side, the metal frame reserved as bare paper, pale blue ball corners, three blue wheels and one grey stranger, ochre tape. Every number is placed by hand."""
import importlib, math, os, sys
HERE = os.path.dirname(os.path.realpath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell")]
import board
from board import E_, F_, P_, ALL, text, cut
from garden import Garden
brush = importlib.import_module("used-turntable-dj-setup")
body, touch, line, ball = brush.body, brush.touch, brush.line, brush.ball

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-instrument-flight-cases", "trunk"
EF, EP, FP = (E_, F_), (E_, P_), (F_, P_)
PLY, ALU, ZINC, FOAM = "laminate-ply", "aluminium", "zinc-steel", "pe-foam"
INK = {"film": (PLY, "neutral-tint-pale", .85), "film2": (PLY, "neutral-tint", .62), "film3": (PLY, "sepia", .5), "bare": (PLY, "paper", .95), "warm": (PLY, "burnt-sienna-pale", .85), "gf": (PLY, "graphite", .35),
       "alu": (ALU, "paper", .95), "alu2": (ALU, "shadow-blue", .7), "ga": (ALU, "graphite", .35), "zinc": (ZINC, "ultramarine-pale", .85), "zinc2": (ZINC, "neutral-tint", .6), "grip": ("grip-pvc", "sepia", .5),
       "blue": ("wheel-pu", "ultramarine", .65), "hub": ("wheel-pu", "paper", .95), "gw": ("wheel-pu", "graphite", .35), "grey": ("wheel-rubber", "neutral-tint", .6), "grey-hub": ("wheel-rubber", "paper", .95),
       "foam": (FOAM, "neutral-tint", .62), "foam2": (FOAM, "sepia", .5), "pressed": (FOAM, "neutral-tint-pale", .85), "tape": ("tape", "yellow-ochre-pale", .9), "tape2": ("tape", "yellow-ochre", .65), "ghost": ("tape", "paper", .9), "paint": ("stencil-paint", "paper", .95)}
NOTES = text("Three used flight cases painted wet: the dark film of the plywood is a pale neutral wash with neutral tint swelling to the shadow side and a small sepia core, the aluminium frame is reserved paper, corners and latches are pale blue zinc, the foam is a dark pool. "
             "Three wheels are blue as the asset says, the replacement is grey; the ochre of the tape is the choice of the painter. All coordinates are placed by hand on the published rig; nothing is converted from the realistic geometry.",
             "Drei gebrauchte Flightcases, nass gemalt: die dunkle Filmbeschichtung des Sperrholzes ist eine helle neutrale Lavierung mit zur Schattenseite anschwellender Neutraltinte und einem kleinen Kern in Sepia, der Aluminiumrahmen ist ausgespartes Papier, Ecken und Verschlüsse sind hellblaues Zink, der Schaumstoff ist ein dunkler See. "
             "Drei Räder sind blau, wie es das Asset sagt, das Ersatzrad ist grau; der Ocker des Klebebands ist die Wahl des Malers. Alle Koordinaten sind von Hand auf dem veröffentlichten Rig gesetzt; nichts ist aus der realistischen Geometrie umgerechnet.")
SEEN = {"z": (E_,), "x": (F_,), "y": (P_,)}


def on(face, t, m, at, across, thin):
    """📍 One ring of a plate that faces the world axis `face`: the way `t` along it, the middle `m` and half size across it, its depth `at` and half thickness."""
    return {"z": (t, m, at, across, thin), "x": (at, m, t, thin, across), "y": (t, at, m, thin, across)}[face]


def wall(p, id, bone, ink, face, way, span, at, thin, bow=(0, 0), views=None, role="body", under=0, edge=9, solid=True, quiet=()):
    """🧱 A soft plate from way[0] to way[1], span[0] to span[1] across; `bow` shifts it at a third and at two thirds of the way; in the views `quiet` it has no line."""
    (a, b), (lo, hi) = way, span
    rings = [on(face, a + (b - a) * t, (lo + hi) / 2 + shift, at, (hi - lo) / 2 + abs(shift) / 3, thin) for t, shift in ((0, 0), (.36, bow[0]), (.7, bow[1]), (1, 0))]
    draw = lambda shown, solid, role: body(p, id, bone, ink, "z" if face == "x" else "x", *[(*ring, edge) for ring in rings], views=shown, role=role, under=under, solid=solid)
    draw(SEEN[face] if views is None else views, solid, role)
    if quiet: draw(quiet, False, "texture")


def swell(p, id, bone, ink, face, at, thin, *marks, views=None, solid=True):
    """🌊 A second wash on a plate through marks (way, lower edge, upper edge)."""
    touch(p, id, bone, ink, "z" if face == "x" else "x", *[on(face, t, (lo + hi) / 2, at, (hi - lo) / 2, thin) for t, lo, hi in marks], views=SEEN[face] if views is None else views, solid=solid)


def dash(p, id, bone, ink, face, at, thin, *marks, views=None, role="texture", under=0):
    """🖌️ A flat brush stroke on a plate through marks (way, across, half width)."""
    line(p, id, bone, ink, *[(*{"z": (t, m, at), "x": (at, m, t), "y": (t, at, m)}[face], half, thin) for t, m, half in marks], views=SEEN[face] if views is None else views, role=role, thin=face, under=under)


def wheel(p, id, bone, ink, x, z, r, half, views=EF, role="body", under=0):
    """🛞 A standing wheel with round shoulders."""
    body(p, id, bone, ink, "z", (x, r, z - half, r * .86, r * .86), (x, r, z - half * .5, r, r), (x, r, z + half * .5, r, r), (x, r, z + half, r * .86, r * .86), views=views, role=role, under=under)


def s50(p):
    s = p.s
    wall(p, "a-near", "trunk", "film", "z", (-.6, .6), (.129, .727), -.2945, .0055, (.003, -.003), under=1)
    wall(p, "a-far", "trunk", "film", "z", (-.6, .6), (.129, .727), .2945, .0055, views=())
    wall(p, "a-front", "trunk", "film", "x", (-.3, .3), (.129, .727), .5945, .0055, (-.003, .002), under=1)
    wall(p, "a-rear", "trunk", "film", "x", (-.3, .3), (.129, .727), -.5945, .0055, views=())
    wall(p, "a-bottom-band", "trunk", "alu", "y", (-.603, .603), (-.303, .303), .143, .015, (.0008, -.0008), views=EF, role="texture")
    wall(p, "a-joint-band", "trunk", "alu", "y", (-.603, .603), (-.303, .303), .578, .021, (.0008, -.0006), views=EF, role="texture")
    wall(p, "a-top-band", "trunk", "alu", "y", (-.603, .603), (-.303, .303), .713, .015, (.002, -.002), views=(P_,))
    wall(p, "a-top-edge", "trunk", "alu", "y", (-.603, .603), (-.303, .303), .713, .015, views=EF, role="texture", solid=False)
    wall(p, "a-top-field", "trunk", "film", "y", (-.571, .571), (-.271, .271), .7265, .003, (.003, -.002), under=1)
    swell(p, "a-near-touch", "trunk", "film2", "z", -.3005, .002, (-.5, .162, .166), (-.3, .161, .2), (-.12, .161, .262), (.05, .161, .35), (.22, .161, .43), (.4, .161, .49), (.571, .161, .526))
    swell(p, "a-near-core", "trunk", "film3", "z", -.302, .002, (.17, .162, .166), (.32, .161, .188), (.46, .161, .243), (.57, .161, .318))
    swell(p, "a-lid-touch", "trunk", "film2", "z", -.3005, .002, (-.02, .601, .604), (.2, .601, .621), (.42, .601, .653), (.571, .601, .684))
    swell(p, "a-front-touch", "trunk", "film2", "x", .6005, .002, (-.271, .161, .222), (-.16, .161, .196), (-.03, .161, .214), (.09, .161, .3), (.18, .161, .372), (.271, .161, .398))
    swell(p, "a-front-core", "trunk", "film3", "x", .602, .002, (.08, .162, .166), (.17, .161, .204), (.27, .161, .286))
    swell(p, "a-front-lid-touch", "trunk", "film2", "x", .6005, .002, (.13, .601, .608), (.18, .601, .65), (.225, .601, .686), (.271, .601, .694))
    swell(p, "a-far-touch", "trunk", "film2", "z", .3005, .002, (-.571, .161, .43), (-.36, .161, .372), (-.12, .161, .262), (.12, .161, .208), (.36, .161, .176), (.5, .161, .166), views=())
    swell(p, "a-rear-touch", "trunk", "film2", "x", -.6005, .002, (-.271, .161, .3), (-.1, .161, .232), (.08, .161, .206), (.271, .161, .19), views=())
    swell(p, "a-top-touch", "trunk", "film2", "y", .7295, .0015, (.04, -.269, -.262), (.1, -.269, -.2), (.16, -.268, -.08), (.3, -.268, .04), (.46, -.268, .13), (.57, -.268, .17))
    for name, x, z in (("near-l", -.586, -.286), ("near-r", .586, -.286), ("far-l", -.586, .286), ("far-r", .586, .286)):
        lean, near, ahead = (.0015 if "l" in name[-1] else -.0015), "near" in name, name[-1] == "r"
        body(p, f"a-post-{name}", "trunk", "alu", "y", (x, .14, z, .0155, .0155, 6), (x + lean, .4, z, .016, .016, 6), (x, .715, z, .0155, .0155, 6), views=[v for v, seen in ((E_, near), (F_, ahead)) if seen], role="texture")
        for level, y in (("low", .143), ("high", .713)):
            ball(p, f"a-corner-{level}-{name}", "trunk", "zinc", x * .998, y, z * .998, .026, views=[v for v, seen in ((E_, near), (F_, ahead), (P_, level == "high")) if seen])
    line(p, "a-joint-line", "trunk", "ga", (-.57, .578, -.3045, .0012), (-.1, .5795, -.3045, .0012), (.57, .577, -.3045, .0012), views=(E_,), role="detail")
    line(p, "a-joint-line-front", "trunk", "ga", (.6045, .578, -.27, .0012), (.6045, .5768, .02, .0012), (.6045, .578, .27, .0012), views=(F_,), role="detail")
    dash(p, "a-band-cool", "trunk", "alu2", "z", -.3035, .001, (.14, .564, .001), (.24, .565, .0065), (.5, .566, .0082), (.57, .567, .006))
    dash(p, "a-foot-cool", "trunk", "alu2", "z", -.3035, .001, (-.05, .135, .001), (.2, .136, .0055), (.5, .137, .0075), (.565, .137, .006))
    for name, x, lift in (("l", -.337, .002), ("r", .33, -.001)):
        wall(p, f"a-latch-{name}", "trunk", "zinc", "z", (x - .086, x + .086), (.507 + lift, .634 + lift), -.3045, .0035, (.002, -.002), edge=7, views=EP)
        dash(p, f"a-latch-wing-{name}", "trunk", "zinc2", "z", -.3095, .0025, (x - .052, .552, .0125), (x, .55, .0075), (x + .053, .553, .0132))
        line(p, f"a-latch-pin-{name}", "trunk", "ga", (x, .565, -.3088, .0014), (x + .001, .611, -.3088, .0014), views=(E_,), role="detail")
    for name, x, views in (("front", .6035, (F_,)), ("rear", -.6035, ())):
        for side, z in (("near", -.142), ("far", .143)):
            wall(p, f"a-handle-{name}-{side}", "trunk", "zinc", "x", (z - .075, z + .075), (.346, .452), x, .0035, (.002, -.0015), edge=7, views=views)
            wall(p, f"a-recess-{name}-{side}", "trunk", "zinc2", "x", (z - .056, z + .056), (.361, .437), math.copysign(.6075, x), .0012, (-.001, .002), edge=6, views=views, role="texture")
            dash(p, f"a-grip-{name}-{side}", "trunk", "grip", "x", math.copysign(.612, x), .003, (z - .05, .386, .0075), (z, .381, .0092), (z + .05, .386, .0075), views=views)
    for name, x in (("l", -.42), ("m", 0), ("r", .42)): line(p, f"a-hinge-{name}", "trunk", "zinc2", (x - .036, .578, .306, .0095), (x + .036, .578, .306, .0095), views=())

    swell(p, "pool-07", "trunk", "film2", "z", -.3015, .002, (-.135, .345, .38), (-.1, .287, .437), (.0, .283, .442), (.08, .288, .436), (.108, .34, .39))
    swell(p, "pool-arrow-front", "trunk", "film2", "x", .6015, .002, (-.046, .36, .42), (-.02, .318, .478), (.022, .315, .482), (.047, .37, .43))
    dash(p, "zero-left", "trunk", "paint", "z", -.3045, .001, (-.069, .415, .005), (-.092, .4, .0085), (-.098, .362, .009), (-.091, .323, .0085), (-.068, .309, .005), under=1)
    dash(p, "zero-right", "trunk", "paint", "z", -.3045, .001, (-.054, .415, .005), (-.031, .4, .0085), (-.025, .362, .009), (-.032, .323, .0085), (-.055, .309, .005), under=1)
    dash(p, "seven-bar", "trunk", "paint", "z", -.3045, .001, (.0, .409, .0085), (.034, .411, .009), (.072, .409, .0085), under=1)
    dash(p, "seven-leg", "trunk", "paint", "z", -.3045, .001, (.069, .39, .008), (.049, .352, .0095), (.036, .309, .0085), under=1)
    for name, x, top in (("a", .438, .462), ("b", .51, .466)):
        dash(p, f"arrow-stem-{name}", "trunk", "paint", "z", -.3045, .001, (x, .335, .0085), (x + .001, .425, .0078), under=1)
        dash(p, f"arrow-head-{name}", "trunk", "paint", "z", -.3045, .001, (x, .418, .0225), (x + .001, .44, .0135), (x, top, .002), under=1)
    dash(p, "arrow-stem-front", "trunk", "paint", "x", .6045, .001, (.0, .335, .0085), (.001, .425, .0078), under=1)
    dash(p, "arrow-head-front", "trunk", "paint", "x", .6045, .001, (.0, .418, .0225), (.001, .44, .0135), (.0, .466, .002), under=1)
    wall(p, "a-ghost", "trunk", "ghost", "z", (-.562, -.452), (.225, .315), -.3012, .001, (.002, -.002), edge=7, role="texture")
    dash(p, "a-ghost-rest", "trunk", "tape", "z", -.3028, .001, (-.556, .297, .004), (-.535, .292, .0175), (-.5, .303, .009), (-.484, .31, .002))
    wall(p, "a-tape", "trunk", "tape", "z", (-.212, -.078), (.638, .674), -.3012, .001, (.004, .007), edge=6)
    dash(p, "a-tape-touch", "trunk", "tape2", "z", -.3028, .001, (-.16, .643, .001), (-.115, .651, .0062), (-.083, .656, .0095))
    dash(p, "a-scuff-1", "trunk", "bare", "z", -.3045, .001, (-.2, .172, .0012), (-.09, .178, .0042), (.03, .173, .0012))
    dash(p, "a-scuff-2", "trunk", "bare", "z", -.3045, .001, (.24, .184, .0012), (.36, .192, .0052), (.5, .181, .0012))
    dash(p, "a-scuff-3", "trunk", "bare", "x", .6045, .001, (.02, .185, .0012), (.12, .195, .005), (.23, .183, .0012))
    dash(p, "a-kick", "trunk", "warm", "z", -.3045, .001, (.05, .206, .002), (.11, .213, .0085), (.17, .2, .002))
    for name, marks in (("1", ((-.275, .5), (-.235, .468), (-.222, .428))), ("2", ((.1, .458), (.17, .492), (.235, .487)))): dash(p, f"a-scratch-{name}", "trunk", "gf", "z", -.3032, .0012, *[(t, m, .0012) for t, m in marks], role="detail")
    dash(p, "a-scratch-3", "trunk", "gf", "x", .6032, .0012, (-.19, .528, .0012), (-.06, .543, .0012), (.09, .533, .0012), role="detail")
    dash(p, "a-top-tape", "trunk", "tape", "y", .7318, .0008, (.062, -.101, .021), (.105, -.106, .0225), (.148, -.104, .02))
    dash(p, "a-top-scratch", "trunk", "gf", "y", .732, .0012, (.065, .03, .0012), (.105, .11, .0012), (.115, .19, .0012), role="detail")

    for pair, x, bone in (("front", .475, "wheels-front"), ("rear", -.545, "wheels-rear")):
        for side, z in (("near", -.22), ("far", .22)):
            views = [v for v, seen in ((E_, side == "near"), (F_, pair == "front")) if seen]
            spare = (pair, side) == ("rear", "near")
            if not spare: wheel(p, f"wheel-{pair}-{side}", bone, "blue", x, z, .05, .016, views=views)
            line(p, f"hub-{pair}-{side}", bone, "grey-hub" if spare else "hub", (x, .05, z - .0205, .0165), (x, .05, z + .0205, .0165), views=[v for v in views if v == E_])
            line(p, f"spoke-{pair}-{side}", bone, "gw", (x - .013, .055, z - .0225, .0012), (x + .013, .045, z - .0225, .0012), views=[v for v in views if v == E_], role="detail")
            for cheek, w in (("a", -.0255), ("b", .0255)):
                dash(p, f"fork-{pair}-{side}-{cheek}", "trunk", "zinc2", "z", z + w, .0025, (x + .002, .06, .009), (x + .016, .082, .0145), (x + .034, .106, .023), views=[v for v in views if v == F_ or cheek == "a"])
            wall(p, f"plate-{pair}-{side}", "trunk", "zinc", "y", (x - .017, x + .088), (z - .0425, z + .0425), .117, .0105, edge=6, views=views)
    flat = [(-.594, .062), (-.588, .078), (-.57, .093), (-.545, .0995), (-.519, .0925), (-.501, .076), (-.495, .05), (-.501, .024), (-.515, .0055), (-.545, .001), (-.573, .0058), (-.59, .026)]
    s.wash(E_, "wheel-rear-near", "wheels-rear", flat, "neutral-tint", .6, 12.38)
    p.add(cut("wheel-rear-near", "wheels-rear", "wheel-rubber", "neutral-tint", [(x + .545, y - .05) for x, y in flat], "xy", -.24, -.2, tone=.6))
    for side, z in (("near", -.22), ("far", .22)): dash(p, f"brake-{side}", "trunk", "zinc", "y", .098, .004, (.545, z, .017), (.592, z, .0145), views=(E_,) if side == "near" else (F_,))

    wall(p, "b-near", "case-b", "film", "z", (-.57, .03), (.7395, 1.1375), -.2445, .0055, (-.002, .003), under=2)
    wall(p, "b-far", "case-b", "film", "z", (-.57, .03), (.7395, 1.1375), .2445, .0055, views=())
    wall(p, "b-front", "case-b", "film", "x", (-.25, .25), (.7395, 1.1375), .0245, .0055, (.002, -.002), under=1)
    wall(p, "b-rear", "case-b", "film", "x", (-.25, .25), (.7395, 1.1375), -.5645, .0055, views=())
    wall(p, "b-bottom-band", "case-b", "alu", "y", (-.573, .033), (-.253, .253), .754, .015, (.0008, -.0006), views=EF, role="texture")
    wall(p, "b-joint-band", "case-b", "alu", "y", (-.573, .033), (-.253, .253), 1.0385, .021, (-.0008, .0006), views=EF, role="texture")
    wall(p, "b-top-band", "case-b", "alu", "y", (-.573, .033), (-.253, .253), 1.1235, .015, (-.002, .002), views=(P_,), under=2)
    wall(p, "b-top-edge", "case-b", "alu", "y", (-.573, .033), (-.253, .253), 1.1235, .015, views=EF, role="texture", solid=False)
    wall(p, "b-top-field", "case-b", "film", "y", (-.541, .001), (-.221, .221), 1.137, .003, (-.003, .002), under=1)
    swell(p, "b-near-touch", "case-b", "film2", "z", -.2505, .002, (-.262, .773, .779), (-.2, .772, .822), (-.14, .772, .915), (-.08, .772, .975), (.001, .772, 1.006))
    swell(p, "b-near-core", "case-b", "film3", "z", -.252, .002, (-.085, .773, .779), (-.05, .772, .83), (.0, .772, .905))
    swell(p, "b-lid-touch", "case-b", "film2", "z", -.2505, .002, (-.38, 1.0605, 1.064), (-.27, 1.0605, 1.073), (-.13, 1.0605, 1.074), (.001, 1.0605, 1.088))
    swell(p, "b-far-touch", "case-b", "film2", "z", .2505, .002, (-.541, .772, .96), (-.42, .772, .87), (-.27, .772, .815), (-.1, .772, .79), views=())
    swell(p, "b-front-touch", "case-b", "film2", "x", .0305, .002, (-.05, .773, .79), (.08, .772, .9), (.221, .772, .99))
    swell(p, "b-front-lid-touch", "case-b", "film2", "x", .0305, .002, (-.06, 1.0605, 1.064), (.07, 1.0605, 1.079), (.221, 1.0605, 1.104))
    swell(p, "b-top-touch", "case-b", "film2", "y", 1.14, .0015, (-.538, -.219, -.196), (-.44, -.219, -.182), (-.33, -.219, -.194), (-.22, -.219, -.165), (-.12, -.218, -.09), (-.05, -.218, .02), (.0, -.218, .07))
    swell(p, "b-top-core", "case-b", "film3", "y", 1.1415, .0015, (-.14, -.218, -.212), (-.06, -.218, -.17), (.0, -.218, -.105))
    for name, x, z in (("near-l", -.556, -.236), ("near-r", .016, -.236), ("far-l", -.556, .236), ("far-r", .016, .236)):
        near, ahead = "near" in name, name[-1] == "r"
        body(p, f"b-post-{name}", "case-b", "alu", "y", (x, .75, z, .0155, .0155, 6), (x + .001, .93, z, .0158, .0158, 6), (x, 1.125, z, .0155, .0155, 6), views=[v for v, seen in ((E_, near), (F_, ahead)) if seen], role="texture")
        for level, y in (("low", .7535), ("high", 1.1235)):
            ball(p, f"b-corner-{level}-{name}", "case-b", "zinc", x + (.001 if x < 0 else -.001), y, z, .026, views=[v for v, seen in ((E_, near), (F_, ahead), (P_, level == "high")) if seen])
    line(p, "b-joint-line", "case-b", "ga", (-.54, 1.0385, -.2545, .0012), (-.3, 1.0375, -.2545, .0012), (.0, 1.039, -.2545, .0012), views=(E_,), role="detail")
    line(p, "b-joint-line-front", "case-b", "ga", (.0345, 1.0385, -.22, .0012), (.0345, 1.0395, .0, .0012), (.0345, 1.038, .22, .0012), views=(F_,), role="detail")
    dash(p, "b-band-cool", "case-b", "alu2", "z", -.2535, .001, (-.22, 1.025, .001), (-.14, 1.026, .006), (.0, 1.027, .0075))
    for name, x in (("l", -.43), ("r", -.126)):
        wall(p, f"b-latch-{name}", "case-b", "zinc", "z", (x - .054, x + .054), (.985, 1.087), -.2545, .0035, (.0015, -.0015), edge=7, views=EP)
        dash(p, f"b-latch-wing-{name}", "case-b", "zinc2", "z", -.2595, .0025, (x - .034, 1.019, .0112), (x, 1.018, .0072), (x + .034, 1.02, .0115))
    for name, x, way in (("rear", -.5735, -1), ("front", .0335, 1)):
        wall(p, f"b-handle-{name}", "case-b", "zinc", "x", (-.075, .075), (.852, .957), x, .0035, (.0015, -.001), edge=7, views=(F_,) if way > 0 else ())
        dash(p, f"b-grip-{name}", "case-b", "grip", "x", x + way * .0055, .003, (-.05, .889, .0075), (.0, .885, .009), (.05, .889, .0075), views=(F_,) if way > 0 else ())
    swell(p, "pool-12", "case-b", "film2", "z", -.2515, .002, (-.35, .86, .9), (-.32, .815, .945), (-.25, .812, .95), (-.2, .816, .944), (-.172, .86, .905))
    dash(p, "one-flick", "case-b", "paint", "z", -.2545, .001, (-.316, .899, .0055), (-.3, .915, .0072), under=1)
    dash(p, "one", "case-b", "paint", "z", -.2545, .001, (-.29, .924, .0078), (-.291, .885, .0085), (-.29, .84, .0082), under=1)
    dash(p, "two-bow", "case-b", "paint", "z", -.2545, .001, (-.26, .908, .005), (-.24, .925, .008), (-.217, .912, .0088), (-.226, .885, .008), (-.244, .867, .0065), under=1)
    dash(p, "two-foot", "case-b", "paint", "z", -.2545, .001, (-.258, .846, .008), (-.234, .845, .0085), (-.208, .847, .008), under=1)
    wall(p, "b-ghost", "case-b", "ghost", "z", (-.545, -.488), (1.061, 1.105), -.2512, .001, (.001, -.002), edge=6, role="texture")
    dash(p, "b-scratch", "case-b", "gf", "z", -.2532, .0012, (-.5, .95, .0012), (-.47, .92, .0012), (-.4, .905, .0012), role="detail")
    dash(p, "b-foot-scuff", "case-b", "bare", "z", -.2545, .001, (-.13, .79, .0012), (-.07, .797, .0045), (.0, .79, .0012))
    dash(p, "tape-cross-long", "case-b", "tape", "y", 1.1428, .0008, (-.325, -.153, .0205), (-.318, -.07, .0225), (-.31, .014, .0205))
    dash(p, "tape-cross-short", "case-b", "tape", "y", 1.144, .0008, (-.404, -.082, .0205), (-.318, -.073, .0222), (-.234, -.058, .0205))
    dash(p, "tape-cross-touch", "case-b", "tape2", "y", 1.1453, .0008, (-.306, -.146, .002), (-.301, -.1, .0062), (-.262, -.078, .0066), (-.236, -.07, .003))
    wall(p, "b-top-ghost", "case-b", "ghost", "y", (-.186, -.068), (.065, .152), 1.1405, .001, (.002, -.002), edge=7, role="texture")
    dash(p, "b-top-ghost-rest", "case-b", "tape", "y", 1.1425, .0008, (-.18, .143, .004), (-.155, .137, .0125), (-.118, .144, .004))
    dash(p, "b-top-scratch-1", "case-b", "gf", "y", 1.1412, .0012, (-.52, .1, .0012), (-.42, .15, .0012), (-.31, .163, .0012), role="detail")
    dash(p, "b-top-scratch-2", "case-b", "bare", "y", 1.1435, .001, (-.15, -.19, .0012), (-.1, -.125, .0045), (-.045, -.1, .0012))

    wall(p, "c-floor", "case-c", "alu", "y", (.167, .573), (-.273, .273), .7535, .0145, (.0006, -.0006), views=EF, role="texture")
    wall(p, "c-near", "case-c", "film", "z", (.17, .57), (.7395, .9075), -.2645, .0055, (.002, -.001), under=2)
    wall(p, "c-far", "case-c", "film", "z", (.17, .57), (.7395, .9075), .2645, .0055, views=())
    wall(p, "c-front", "case-c", "film", "x", (-.27, .27), (.7395, .9075), .5645, .0055, (-.0015, .002), under=2)
    wall(p, "c-rear", "case-c", "film", "x", (-.27, .27), (.7395, .9075), .1755, .0055, views=())
    wall(p, "c-rim-near", "case-c", "alu", "z", (.168, .572), (.887, .9085), -.2655, .0065, (.0005, -.0005), views=EP, role="texture")
    wall(p, "c-rim-far", "case-c", "alu", "z", (.168, .572), (.887, .9085), .2655, .0065, views=(P_,), role="texture")
    wall(p, "c-rim-front", "case-c", "alu", "x", (-.272, .272), (.887, .9085), .5655, .0065, (.0005, -.0005), views=FP, role="texture")
    wall(p, "c-rim-rear", "case-c", "alu", "x", (-.272, .272), (.887, .9085), .1745, .0065, views=(P_,), role="texture")
    wall(p, "c-foam", "case-c", "foam", "y", (.181, .559), (-.259, .259), .7705, .0045, (.002, -.002), under=1)
    wall(p, "c-foam-pressed", "case-c", "pressed", "y", (.236, .47), (-.17, .2), .7755, .001, (.008, -.006), edge=3.2, role="texture")
    swell(p, "c-foam-core", "case-c", "foam2", "y", .7762, .001, (.25, -.257, -.248), (.36, -.257, -.225), (.47, -.256, -.165), (.557, -.255, -.02))
    swell(p, "c-near-touch", "case-c", "film2", "z", -.2705, .002, (.186, .769, .798), (.26, .769, .812), (.36, .769, .803), (.45, .769, .826), (.51, .769, .866), (.555, .769, .88))
    swell(p, "c-front-touch", "case-c", "film2", "x", .5705, .002, (-.06, .77, .774), (.03, .769, .812), (.1, .769, .858), (.18, .769, .874), (.255, .769, .88))
    swell(p, "c-front-core", "case-c", "film3", "x", .572, .002, (.1, .77, .773), (.18, .769, .785), (.255, .769, .815))
    for name, x, z in (("near-l", .1762, -.2638), ("near-r", .5638, -.2638), ("far-l", .1762, .2638), ("far-r", .5638, .2638)):
        near, ahead = "near" in name, name[-1] == "r"
        views = [v for v, seen in ((E_, near), (F_, ahead)) if seen]
        body(p, f"c-post-{name}", "case-c", "alu", "y", (x, .75, z, .0076, .0076, 6), (x, .895, z, .0076, .0076, 6), views=views, role="texture")
        ball(p, f"c-corner-low-{name}", "case-c", "zinc", x + (.0038 if x < .3 else -.0038), .7485, z + (.0038 if z < 0 else -.0038), .021, views=views)
    for name, z in (("near", -.2735), ("far", .2735)):
        wall(p, f"c-handle-{name}", "case-c", "zinc", "z", (.294, .444), (.781, .885), z, .0035, (.0015, -.0015), edge=7, views=(E_,) if z < 0 else ())
        wall(p, f"c-recess-{name}", "case-c", "zinc2", "z", (.313, .425), (.796, .871), math.copysign(.2775, z), .0012, (-.001, .001), edge=6, views=(E_,) if z < 0 else (), role="texture")
        dash(p, f"c-grip-{name}", "case-c", "grip", "z", math.copysign(.282, z), .003, (.319, .822, .0075), (.369, .817, .0092), (.419, .822, .0075), views=(E_,) if z < 0 else ())
    for name, z in (("near", -.149), ("far", .147)):
        wall(p, f"c-latch-{name}", "case-c", "zinc", "x", (z - .054, z + .054), (.847, .9075), .5745, .0035, (.001, -.001), edge=7, views=FP)
        dash(p, f"c-latch-wing-{name}", "case-c", "zinc2", "x", .5795, .0025, (z - .034, .876, .0105), (z, .875, .007), (z + .034, .877, .011))
        line(p, f"c-hinge-{name}", "case-c", "zinc2", (.162, .9085, z - .036, .007), (.162, .9085, z + .036, .007), views=(P_,))
    swell(p, "pool-03", "case-c", "film2", "x", .5715, .002, (-.076, .795, .822), (-.05, .768, .849), (.01, .766, .851), (.06, .769, .848), (.08, .797, .82))
    dash(p, "nought-left", "case-c", "paint", "x", .5745, .001, (-.026, .835, .004), (-.043, .822, .0076), (-.043, .796, .0076), (-.026, .782, .004), under=1)
    dash(p, "nought-right", "case-c", "paint", "x", .5745, .001, (-.016, .835, .004), (.0, .822, .0076), (.0, .796, .0076), (-.016, .782, .004), under=1)
    dash(p, "three-top", "case-c", "paint", "x", .5745, .001, (.018, .835, .005), (.04, .8345, .0065), (.051, .823, .005), under=1)
    dash(p, "three-low", "case-c", "paint", "x", .5745, .001, (.036, .806, .0045), (.051, .796, .0068), (.045, .781, .0068), (.018, .779, .005), under=1)

    wall(p, "lid-near", "lid-c", "film", "z", (.17, .57), (.9095, .9875), -.2645, .0055, (-.001, .001), under=2)
    wall(p, "lid-far", "lid-c", "film", "z", (.17, .57), (.9095, .9875), .2645, .0055, views=(F_,))
    wall(p, "lid-front", "lid-c", "film", "x", (-.27, .27), (.9095, .9875), .5645, .0055, (.001, -.001), quiet=(P_,), under=2)
    wall(p, "lid-rear", "lid-c", "film", "x", (-.27, .27), (.9095, .9875), .1755, .0055, views=())
    wall(p, "lid-rim-near", "lid-c", "alu", "z", (.168, .572), (.9085, .93), -.2655, .0065, (-.0005, .0005), views=ALL, role="texture")
    wall(p, "lid-rim-far", "lid-c", "alu", "z", (.168, .572), (.9085, .93), .2655, .0065, views=(F_,), role="texture")
    wall(p, "lid-rim-front", "lid-c", "alu", "x", (-.272, .272), (.9085, .93), .5655, .0065, (-.0005, .0005), views=FP, role="texture")
    wall(p, "lid-rim-rear", "lid-c", "alu", "x", (-.272, .272), (.9085, .93), .1745, .0065, views=(F_,), role="texture")
    wall(p, "lid-foam", "lid-c", "foam", "y", (.181, .559), (-.259, .259), .9565, .0045, (-.002, .002), views=(F_,), under=1)
    swell(p, "lid-foam-core", "lid-c", "foam2", "y", .9515, .001, (.19, .05, .257), (.29, .12, .257), (.4, .2, .257), (.5, .246, .256), views=(F_,))
    wall(p, "lid-top", "lid-c", "alu", "y", (.167, .573), (-.273, .273), .974, .0145, (.002, -.0015), quiet=EF, under=2)
    wall(p, "lid-field", "lid-c", "film", "y", (.199, .541), (-.241, .241), .987, .003, (.002, -.003), under=1)
    swell(p, "lid-top-touch", "lid-c", "film2", "y", .99, .0015, (.262, -.239, -.2), (.33, -.239, -.152), (.4, -.225, -.055), (.47, -.17, .07), (.538, -.07, .19))
    swell(p, "lid-near-touch", "lid-c", "film2", "z", -.2705, .002, (.36, .9315, .934), (.46, .9315, .942), (.555, .9315, .956))
    swell(p, "lid-front-touch", "lid-c", "film2", "x", .5705, .002, (.0, .9315, .934), (.13, .9315, .943), (.255, .9315, .957))
    for name, x, z in (("near-l", .18, -.26), ("near-r", .56, -.26), ("far-l", .18, .26), ("far-r", .56, .26)): ball(p, f"lid-corner-{name}", "lid-c", "zinc", x, .9785, z, .021, views=[v for v, seen in ((E_, "near" in name), (F_, name[-1] == "r"), (P_, True)) if seen])
    for name, z in (("near", -.149), ("far", .147)): wall(p, f"lid-keeper-{name}", "lid-c", "zinc", "x", (z - .054, z + .054), (.9095, .949), .5745, .0035, (-.001, .001), edge=7, views=FP)
    wall(p, "lid-ghost", "lid-c", "ghost", "y", (.243, .364), (.025, .163), .9905, .001, (.003, -.002), edge=7, role="texture")
    dash(p, "lid-ghost-rest", "lid-c", "tape", "y", .9925, .0008, (.252, .154, .004), (.28, .145, .0135), (.32, .153, .004))
    dash(p, "lid-scratch", "lid-c", "gf", "y", .9912, .0012, (.27, -.02, .0012), (.33, -.045, .0012), (.4, -.035, .0012), role="detail")
    s.ground(E_, "ground", ROOT, [(-.72, 0.0), (-.1, .003), (.5, 0.0), (.84, -.012), (.45, -.034), (-.2, -.03), (-.6, -.018)])
    s.ground(F_, "ground", ROOT, [(-.38, 0.0), (0.0, .003), (.3, 0.0), (.53, -.012), (.25, -.034), (-.1, -.03), (-.32, -.018)])
    s.ground(P_, "ground", ROOT, [(.618, .2), (.622, -.1), (.618, -.3), (.3, -.318), (-.35, -.32), (.1, -.366), (.55, -.385), (.7, -.34), (.73, -.1), (.7, .08)])


def s100(p):
    s = p.s
    wall(p, "a-near", "trunk", "film", "z", (-.6, .6), (.13, .725), -.29, .01, (.005, -.004), under=1, edge=7)
    wall(p, "a-far", "trunk", "film", "z", (-.6, .6), (.13, .725), .29, .01, views=(), edge=7)
    wall(p, "a-front", "trunk", "film", "x", (-.3, .3), (.13, .725), .59, .01, (-.004, .004), under=1, edge=7)
    wall(p, "a-rear", "trunk", "film", "x", (-.3, .3), (.13, .725), -.59, .01, views=(), edge=7)
    wall(p, "a-foot-band", "trunk", "alu", "y", (-.604, .604), (-.304, .304), .1455, .0175, (.0015, -.001), views=EF, role="texture", edge=6)
    wall(p, "a-joint-band", "trunk", "alu", "y", (-.605, .605), (-.305, .305), .579, .0245, (-.001, .0015), views=EF, role="texture", edge=6)
    wall(p, "a-top", "trunk", "alu", "y", (-.604, .604), (-.304, .304), .7105, .0175, (.004, -.003), quiet=EF, edge=6)
    wall(p, "a-top-field", "trunk", "film", "y", (-.563, .563), (-.262, .262), .7265, .004, (-.005, .003), under=1, role="texture", edge=7)
    swell(p, "a-near-touch", "trunk", "film2", "z", -.301, .004, (-.42, .166, .172), (-.18, .164, .238), (.08, .164, .37), (.34, .164, .478), (.566, .164, .53))
    swell(p, "a-near-core", "trunk", "film3", "z", -.304, .004, (.24, .166, .172), (.4, .164, .215), (.565, .164, .325))
    swell(p, "a-front-touch", "trunk", "film2", "x", .601, .004, (-.262, .164, .25), (-.1, .164, .216), (.06, .164, .27), (.17, .164, .4), (.266, .164, .43))
    swell(p, "a-far-touch", "trunk", "film2", "z", .301, .004, (-.565, .164, .44), (-.3, .164, .33), (.0, .164, .235), (.3, .164, .18), views=())
    swell(p, "a-rear-touch", "trunk", "film2", "x", -.601, .004, (-.265, .164, .31), (-.05, .164, .235), (.2, .164, .2), views=())
    swell(p, "a-top-touch", "trunk", "film2", "y", .7305, .003, (.05, -.258, -.24), (.14, -.258, -.11), (.34, -.257, .07), (.56, -.256, .16))
    for name, x, z in (("near-l", -.584, -.284), ("near-r", .584, -.284), ("far-l", -.584, .284), ("far-r", .584, .284)):
        near, ahead = "near" in name, name[-1] == "r"
        body(p, f"a-post-{name}", "trunk", "alu", "y", (x, .15, z, .0195, .0195, 5), (x * .998, .42, z, .0205, .0205, 5), (x, .7, z, .0195, .0195, 5), views=[v for v, seen in ((E_, near), (F_, ahead)) if seen], role="texture")
        for level, y in (("low", .146), ("high", .71)): ball(p, f"a-corner-{level}-{name}", "trunk", "zinc", x * .998, y, z * .997, .028, views=[v for v, seen in ((E_, near), (F_, ahead), (P_, level == "high")) if seen], role="texture")
    line(p, "a-joint-line", "trunk", "ga", (-.55, .579, -.3075, .002), (-.05, .582, -.3075, .002), (.55, .577, -.3075, .002), views=(E_,), role="detail")
    for name, x in (("l", -.335), ("r", .328)):
        wall(p, f"a-latch-{name}", "trunk", "zinc", "z", (x - .085, x + .085), (.51, .632), -.3065, .004, (.003, -.004), edge=5, role="texture", views=EP)
        dash(p, f"a-latch-wing-{name}", "trunk", "zinc2", "z", -.3125, .003, (x - .045, .549, .019), (x, .546, .0135), (x + .047, .55, .02))
    for name, x, views in (("front", .6055, (F_,)), ("rear", -.6055, ())):
        for side, z in (("near", -.143), ("far", .142)):
            wall(p, f"a-handle-{name}-{side}", "trunk", "zinc", "x", (z - .072, z + .072), (.348, .452), x, .004, (.003, -.002), edge=5, views=views, role="texture")
            dash(p, f"a-grip-{name}-{side}", "trunk", "grip", "x", x + math.copysign(.0055, x), .002, (z - .042, .392, .0145), (z, .386, .0175), (z + .042, .392, .0145), views=views)
    swell(p, "pool-07", "trunk", "film2", "z", -.3025, .004, (-.19, .34, .385), (-.15, .268, .447), (-.02, .263, .452), (.09, .268, .446), (.125, .335, .39))
    dash(p, "zero", "trunk", "paint", "z", -.3085, .002, (-.105, .414, .009), (-.137, .397, .0155), (-.143, .352, .0165), (-.122, .306, .0158), (-.084, .309, .0155), (-.067, .355, .0165), (-.079, .398, .0155), (-.098, .412, .009), under=1)
    dash(p, "seven", "trunk", "paint", "z", -.3085, .002, (-.02, .41, .0145), (.03, .412, .0158), (.08, .41, .0145), under=1)
    dash(p, "seven-leg", "trunk", "paint", "z", -.3085, .002, (.068, .388, .0135), (.048, .345, .0162), (.036, .298, .0148), under=1)
    dash(p, "arrow-stem", "trunk", "paint", "z", -.3085, .002, (.48, .33, .0155), (.481, .41, .0155), under=1)
    dash(p, "arrow-head", "trunk", "paint", "z", -.3085, .002, (.48, .405, .0365), (.481, .438, .021), (.48, .472, .003), under=1)
    wall(p, "a-ghost", "trunk", "ghost", "z", (-.558, -.448), (.222, .312), -.302, .002, (.004, -.003), edge=5, role="texture")
    dash(p, "a-tape", "trunk", "tape", "z", -.3035, .002, (-.215, .649, .0165), (-.145, .657, .0195), (-.075, .663, .0165))
    dash(p, "a-scuff", "trunk", "bare", "z", -.3085, .002, (.08, .187, .003), (.27, .199, .0125), (.47, .185, .003))
    dash(p, "a-scratch", "trunk", "gf", "z", -.3055, .002, (.09, .47, .002), (.17, .506, .002), (.24, .498, .002), role="detail")

    for pair, x, bone in (("front", .475, "wheels-front"), ("rear", -.545, "wheels-rear")):
        for side, z in (("near", -.22), ("far", .22)):
            views = [v for v, seen in ((E_, side == "near"), (F_, pair == "front")) if seen]
            ink, hub = ("grey", "grey-hub") if (pair, side) == ("rear", "near") else ("blue", "hub")
            wheel(p, f"wheel-{pair}-{side}", bone, ink, x, z, .05, .0185, views=views)
            line(p, f"hub-{pair}-{side}", bone, hub, (x + .004, .046, z - .0215, .017), (x + .004, .046, z + .0215, .017), views=[v for v in views if v == E_])
            dash(p, f"housing-{pair}-{side}", "trunk", "zinc2", "z", z - .021, .004, (x + .006, .078, .017), (x + .026, .1, .031), (x + .036, .122, .036), views=views)
            wall(p, f"plate-{pair}-{side}", "trunk", "zinc2", "y", (x - .012, x + .084), (z - .036, z + .036), .117, .013, views=(), role="texture", edge=5)

    wall(p, "b-near", "case-b", "film", "z", (-.57, .03), (.741, 1.136), -.24, .01, (-.004, .004), under=2, edge=7)
    wall(p, "b-far", "case-b", "film", "z", (-.57, .03), (.741, 1.136), .24, .01, views=(), edge=7)
    wall(p, "b-front", "case-b", "film", "x", (-.25, .25), (.741, 1.136), .02, .01, (.003, -.004), under=1, edge=7)
    wall(p, "b-rear", "case-b", "film", "x", (-.25, .25), (.741, 1.136), -.56, .01, views=(), edge=7)
    wall(p, "b-foot-band", "case-b", "alu", "y", (-.574, .034), (-.254, .254), .757, .017, (-.001, .001), views=EF, role="texture", edge=6)
    wall(p, "b-joint-band", "case-b", "alu", "y", (-.575, .035), (-.255, .255), 1.038, .0245, (.001, -.0015), views=EF, role="texture", edge=6)
    wall(p, "b-top", "case-b", "alu", "y", (-.574, .034), (-.254, .254), 1.121, .0175, (-.004, .003), quiet=EF, under=2, edge=6)
    wall(p, "b-top-field", "case-b", "film", "y", (-.534, -.006), (-.213, .213), 1.137, .004, (.004, -.004), under=1, role="texture", edge=7)
    swell(p, "b-near-touch", "case-b", "film2", "z", -.251, .004, (-.25, .776, .79), (-.17, .775, .88), (-.09, .775, .965), (-.004, .775, 1.0))
    swell(p, "b-far-touch", "case-b", "film2", "z", .251, .004, (-.534, .775, .96), (-.38, .775, .85), (-.16, .775, .8), views=())
    swell(p, "b-front-lid-touch", "case-b", "film2", "x", .031, .004, (-.03, 1.064, 1.068), (.1, 1.0635, 1.086), (.215, 1.0635, 1.1))
    swell(p, "b-front-touch", "case-b", "film2", "x", .031, .004, (-.04, .776, .8), (.1, .775, .91), (.215, .775, .985))
    swell(p, "b-top-touch", "case-b", "film2", "y", 1.141, .003, (-.525, -.209, -.17), (-.36, -.209, -.18), (-.18, -.209, -.12), (-.08, -.208, -.01), (-.01, -.208, .06))
    for name, x, z in (("near-l", -.555, -.235), ("near-r", .015, -.235), ("far-l", -.555, .235), ("far-r", .015, .235)):
        near, ahead = "near" in name, name[-1] == "r"
        body(p, f"b-post-{name}", "case-b", "alu", "y", (x, .76, z, .0185, .0185, 5), (x, .94, z * 1.002, .0195, .0195, 5), (x, 1.11, z, .0185, .0185, 5), views=[v for v, seen in ((E_, near), (F_, ahead)) if seen], role="texture")
        for level, y in (("low", .757), ("high", 1.1215)): ball(p, f"b-corner-{level}-{name}", "case-b", "zinc", x, y, z, .028, views=[v for v, seen in ((E_, near), (F_, ahead), (P_, level == "high")) if seen], role="texture")
    for name, x in (("l", -.43), ("r", -.125)): dash(p, f"b-latch-{name}", "case-b", "zinc", "z", -.2565, .004, (x - .052, 1.036, .045), (x + .001, 1.032, .05), (x + .052, 1.037, .046))
    for name, x, way in (("rear", -.5755, -1), ("front", .0355, 1)): wall(p, f"b-handle-{name}", "case-b", "zinc", "x", (-.072, .072), (.853, .957), x, .004, (.002, -.002), edge=5, views=(F_,) if way > 0 else (), role="texture")
    swell(p, "pool-12", "case-b", "film2", "z", -.2525, .004, (-.38, .86, .905), (-.34, .8, .958), (-.26, .796, .962), (-.18, .801, .956), (-.145, .86, .905))
    dash(p, "one-flick", "case-b", "paint", "z", -.2585, .002, (-.335, .893, .011), (-.315, .914, .0135), under=1)
    dash(p, "one", "case-b", "paint", "z", -.2585, .002, (-.301, .926, .0145), (-.302, .88, .0155), (-.301, .832, .015), under=1)
    dash(p, "two-bow", "case-b", "paint", "z", -.2585, .002, (-.262, .905, .01), (-.234, .924, .013), (-.206, .909, .0125), under=1)
    dash(p, "two-neck", "case-b", "paint", "z", -.2585, .002, (-.203, .902, .012), (-.217, .876, .0128), (-.24, .853, .0115), under=1)
    dash(p, "two-foot", "case-b", "paint", "z", -.2585, .002, (-.258, .835, .0145), (-.225, .834, .0155), (-.187, .837, .014), under=1)
    dash(p, "tape-cross-long", "case-b", "tape", "y", 1.1452, .0015, (-.33, -.155, .0265), (-.32, -.07, .0305), (-.309, .018, .0265))
    dash(p, "tape-cross-short", "case-b", "tape", "y", 1.1475, .0015, (-.41, -.084, .0265), (-.32, -.073, .03), (-.228, -.057, .0265))
    wall(p, "b-top-ghost", "case-b", "ghost", "y", (-.19, -.065), (.062, .152), 1.1415, .002, (.003, -.004), edge=5, role="texture")

    wall(p, "c-floor", "case-c", "alu", "y", (.166, .574), (-.274, .274), .756, .0165, (.001, -.001), views=EF, role="texture", edge=6)
    wall(p, "c-near", "case-c", "film", "z", (.17, .57), (.741, .9075), -.2605, .0095, (.003, -.002), under=2, edge=7)
    wall(p, "c-far", "case-c", "film", "z", (.17, .57), (.741, .9075), .2605, .0095, views=(), edge=7)
    wall(p, "c-front", "case-c", "film", "x", (-.27, .27), (.741, .9075), .5605, .0095, (-.003, .002), under=2, edge=7)
    wall(p, "c-rear", "case-c", "film", "x", (-.27, .27), (.741, .9075), .1795, .0095, views=(), edge=7)
    wall(p, "c-rim-near", "case-c", "alu", "z", (.167, .573), (.883, .9085), -.2625, .0115, (.001, -.001), views=EP, role="texture", edge=5)
    wall(p, "c-rim-far", "case-c", "alu", "z", (.167, .573), (.883, .9085), .2625, .0115, views=(P_,), role="texture", edge=5)
    wall(p, "c-rim-front", "case-c", "alu", "x", (-.273, .273), (.883, .9085), .5625, .0115, (.001, -.001), views=FP, role="texture", edge=5)
    wall(p, "c-rim-rear", "case-c", "alu", "x", (-.273, .273), (.883, .9085), .1775, .0115, views=(P_,), role="texture", edge=5)
    wall(p, "c-foam", "case-c", "foam", "y", (.189, .551), (-.251, .251), .779, .007, (.004, -.003), under=1, edge=7)
    wall(p, "c-foam-pressed", "case-c", "pressed", "y", (.24, .45), (-.15, .19), .7875, .002, (.014, -.008), edge=2.8, role="texture")
    swell(p, "c-near-touch", "case-c", "film2", "z", -.271, .004, (.196, .773, .806), (.33, .773, .81), (.46, .773, .838), (.556, .773, .876))
    swell(p, "c-front-touch", "case-c", "film2", "x", .571, .004, (-.08, .774, .778), (.09, .773, .826), (.256, .773, .876))
    for name, x, z in (("near-l", .1805, -.2595), ("near-r", .5595, -.2595), ("far-l", .1805, .2595), ("far-r", .5595, .2595)): ball(p, f"c-corner-low-{name}", "case-c", "zinc", x, .7535, z, .0235, views=[v for v, seen in ((E_, "near" in name), (F_, name[-1] == "r")) if seen], role="texture")
    for name, z in (("near", -.2755), ("far", .2755)):
        wall(p, f"c-handle-{name}", "case-c", "zinc", "z", (.297, .441), (.782, .878), z, .004, (.002, -.003), edge=5, views=(E_,) if z < 0 else (), role="texture")
        dash(p, f"c-grip-{name}", "case-c", "grip", "z", z + math.copysign(.0055, z), .002, (.327, .823, .0145), (.369, .817, .0172), (.411, .823, .0145), views=(E_,) if z < 0 else ())
    for name, z in (("near", -.149), ("far", .148)):
        dash(p, f"c-latch-{name}", "case-c", "zinc", "x", .5765, .004, (z - .052, .879, .0265), (z, .876, .0305), (z + .052, .879, .0265), views=FP)
        line(p, f"c-hinge-{name}", "case-c", "zinc2", (.1625, .9085, z - .036, .009), (.1625, .9085, z + .036, .009), views=())
    swell(p, "pool-03", "case-c", "film2", "x", .5725, .004, (-.1, .798, .828), (-.068, .764, .862), (.0, .761, .864), (.068, .764, .861), (.096, .8, .83))
    dash(p, "nought", "case-c", "paint", "x", .5785, .002, (-.036, .842, .007), (-.062, .82, .0142), (-.052, .788, .0145), (-.021, .789, .0145), (-.012, .82, .0142), (-.03, .842, .007), under=1)
    dash(p, "three-top", "case-c", "paint", "x", .5785, .002, (.014, .845, .009), (.042, .845, .0105), (.06, .829, .0075), under=1)
    dash(p, "three-low", "case-c", "paint", "x", .5785, .002, (.047, .811, .008), (.058, .789, .0095), under=1)
    dash(p, "three-foot", "case-c", "paint", "x", .5785, .002, (.048, .78, .0095), (.012, .78, .009), under=1)

    wall(p, "lid-near", "lid-c", "film", "z", (.17, .57), (.9095, .986), -.2605, .0095, (-.002, .001), under=2, edge=7)
    wall(p, "lid-far", "lid-c", "film", "z", (.17, .57), (.9095, .986), .2605, .0095, views=(F_,), edge=7)
    wall(p, "lid-front", "lid-c", "film", "x", (-.27, .27), (.9095, .986), .5605, .0095, (.002, -.001), quiet=(P_,), under=2, edge=7)
    wall(p, "lid-rear", "lid-c", "film", "x", (-.27, .27), (.9095, .986), .1795, .0095, views=(), edge=7)
    wall(p, "lid-rim-near", "lid-c", "alu", "z", (.167, .573), (.9085, .932), -.2625, .0115, (-.001, .001), views=ALL, role="texture", edge=5)
    wall(p, "lid-rim-far", "lid-c", "alu", "z", (.167, .573), (.9085, .932), .2625, .0115, views=(F_,), role="texture", edge=5)
    wall(p, "lid-rim-front", "lid-c", "alu", "x", (-.273, .273), (.9085, .932), .5625, .0115, (-.001, .001), views=FP, role="texture", edge=5)
    wall(p, "lid-rim-rear", "lid-c", "alu", "x", (-.273, .273), (.9085, .932), .1775, .0115, views=(F_,), role="texture", edge=5)
    wall(p, "lid-foam", "lid-c", "foam", "y", (.189, .551), (-.251, .251), .952, .006, (-.004, .003), views=(F_,), under=1, edge=7)
    wall(p, "lid-top", "lid-c", "alu", "y", (.166, .574), (-.274, .274), .972, .0165, (.004, -.003), quiet=EF, under=2, edge=6)
    wall(p, "lid-field", "lid-c", "film", "y", (.206, .534), (-.234, .234), .987, .004, (-.004, .003), under=1, role="texture", edge=7)
    swell(p, "lid-top-touch", "lid-c", "film2", "y", .991, .003, (.25, -.23, -.17), (.36, -.225, -.08), (.45, -.17, .06), (.53, -.06, .17))
    for name, x, z in (("near-l", .1805, -.2595), ("near-r", .5595, -.2595), ("far-l", .1805, .2595), ("far-r", .5595, .2595)): ball(p, f"lid-corner-{name}", "lid-c", "zinc", x, .9745, z, .0235, views=[v for v, seen in ((E_, "near" in name), (F_, name[-1] == "r"), (P_, True)) if seen], role="texture")
    for name, z in (("near", -.149), ("far", .148)): wall(p, f"lid-keeper-{name}", "lid-c", "zinc", "x", (z - .052, z + .052), (.9095, .949), .5765, .004, (-.001, .002), edge=5, views=FP, role="texture")
    wall(p, "lid-ghost", "lid-c", "ghost", "y", (.24, .366), (.02, .165), .9915, .002, (.005, -.004), edge=5, role="texture")
    s.ground(E_, "ground", ROOT, [(-.75, 0.0), (0.0, .005), (.5, 0.0), (.9, -.02), (.4, -.056), (-.25, -.05), (-.63, -.028)])
    s.ground(F_, "ground", ROOT, [(-.4, 0.0), (0.0, .005), (.32, 0.0), (.6, -.02), (.24, -.056), (-.12, -.05), (-.33, -.028)])
    s.ground(P_, "ground", ROOT, [(.618, .15), (.622, -.12), (.61, -.3), (.2, -.316), (-.28, -.322), (.15, -.39), (.6, -.4), (.75, -.33), (.77, -.05), (.71, .05)])


def s200(p):
    s = p.s
    wall(p, "a-near", "trunk", "film", "z", (-.608, .608), (.124, .727), -.292, .0165, (.009, -.007), under=1, edge=6)
    wall(p, "a-far", "trunk", "film", "z", (-.608, .608), (.124, .727), .292, .0165, views=(), edge=6)
    wall(p, "a-front", "trunk", "film", "x", (-.308, .308), (.124, .727), .5915, .0165, (-.008, .006), under=1, edge=6)
    wall(p, "a-rear", "trunk", "film", "x", (-.308, .308), (.124, .727), -.5915, .0165, views=(), edge=6)
    wall(p, "a-top", "trunk", "film", "y", (-.609, .609), (-.308, .308), .708, .019, (.008, -.006), under=1, edge=6)
    wall(p, "a-floor", "trunk", "film", "y", (-.6, .6), (-.3, .3), .14, .016, views=(), edge=6)
    wall(p, "a-band", "trunk", "alu", "y", (-.613, .613), (-.312, .312), .578, .031, (.003, -.003), views=EF, role="texture", edge=5)
    swell(p, "a-near-touch", "trunk", "film2", "z", -.311, .008, (-.3, .155, .168), (.0, .15, .29), (.3, .15, .44), (.575, .152, .518))
    swell(p, "a-front-touch", "trunk", "film2", "x", .611, .008, (-.25, .152, .22), (-.05, .15, .23), (.12, .15, .36), (.27, .152, .42))
    swell(p, "a-far-touch", "trunk", "film2", "z", .311, .008, (-.575, .152, .45), (-.25, .15, .3), (.2, .152, .2), views=())
    swell(p, "a-top-touch", "trunk", "film2", "y", .728, .006, (.06, -.28, -.24), (.24, -.282, -.02), (.575, -.28, .12))
    for name, x in (("l", -.335), ("r", .33)): dash(p, f"a-latch-{name}", "trunk", "zinc2", "z", -.3155, .006, (x - .06, .564, .038), (x, .557, .048), (x + .062, .566, .037))
    for name, x, views in (("front", .614, (F_,)), ("rear", -.614, ())): dash(p, f"a-handles-{name}", "trunk", "zinc", "x", x, .006, (-.2, .398, .028), (-.02, .388, .034), (.19, .4, .028), views=views)
    dash(p, "number", "trunk", "paint", "z", -.3175, .004, (-.13, .352, .022), (-.02, .366, .036), (.09, .35, .023))
    for pair, x, bone in (("front", .475, "wheels-front"), ("rear", -.545, "wheels-rear")):
        for side, z in (("near", -.22), ("far", .22)):
            views = [v for v, seen in ((E_, side == "near"), (F_, pair == "front")) if seen]
            wheel(p, f"wheel-{pair}-{side}", bone, "grey" if (pair, side) == ("rear", "near") else "blue", x, z, .05, .03, views=views, role="texture")
            line(p, f"housing-{pair}-{side}", "trunk", "zinc2", (x + .02, .088, z, .03), (x + .034, .114, z, .036), views=views)

    wall(p, "b-near", "case-b", "film", "z", (-.572, .032), (.738, 1.142), -.236, .0165, (-.007, .006), under=2, edge=6)
    wall(p, "b-far", "case-b", "film", "z", (-.572, .032), (.738, 1.142), .236, .0165, views=(), edge=6)
    wall(p, "b-front", "case-b", "film", "x", (-.252, .252), (.738, 1.142), .0155, .0165, (.006, -.005), under=2, edge=6)
    wall(p, "b-rear", "case-b", "film", "x", (-.252, .252), (.738, 1.142), -.5555, .0165, views=(), edge=6)
    wall(p, "b-top", "case-b", "film", "y", (-.573, .033), (-.253, .253), 1.127, .019, (-.007, .007), under=2, edge=6)
    wall(p, "b-floor", "case-b", "film", "y", (-.565, .025), (-.245, .245), .752, .013, views=(), edge=6)
    wall(p, "b-band", "case-b", "alu", "y", (-.578, .038), (-.257, .257), 1.032, .03, (-.003, .003), views=EF, role="texture", edge=5)
    swell(p, "b-near-touch", "case-b", "film2", "z", -.255, .008, (-.23, .766, .79), (-.13, .762, .9), (-.06, .762, .965), (.005, .764, .985))
    swell(p, "b-far-touch", "case-b", "film2", "z", .255, .008, (-.545, .764, .95), (-.38, .762, .85), (-.14, .764, .8), views=())
    swell(p, "b-front-touch", "case-b", "film2", "x", .035, .008, (.0, .766, .82), (.12, .762, .92), (.222, .764, .97))
    swell(p, "b-top-touch", "case-b", "film2", "y", 1.147, .006, (-.5, -.226, -.16), (-.3, -.228, -.165), (-.12, -.228, -.06), (.003, -.226, .07))
    dash(p, "tape-cross", "case-b", "tape", "y", 1.1495, .005, (-.4, -.03, .024), (-.32, -.045, .058), (-.235, -.06, .026))

    wall(p, "c-floor", "case-c", "film", "y", (.176, .564), (-.264, .264), .752, .0135, views=(), edge=6)
    wall(p, "c-near", "case-c", "film", "z", (.168, .572), (.738, .9085), -.2565, .0155, (.005, -.004), under=2, edge=5)
    wall(p, "c-far", "case-c", "film", "z", (.168, .572), (.738, .9085), .2565, .0155, views=(), quiet=(P_,), edge=5)
    wall(p, "c-front", "case-c", "film", "x", (-.272, .272), (.738, .9085), .5565, .0155, (-.004, .004), quiet=(P_,), under=2, edge=5)
    wall(p, "c-rear", "case-c", "film", "x", (-.272, .272), (.738, .9085), .1835, .0155, views=(), quiet=(P_,), edge=5)
    wall(p, "c-foam", "case-c", "foam", "y", (.194, .546), (-.246, .246), .772, .0085, (.008, -.006), role="texture", edge=5)
    swell(p, "c-near-touch", "case-c", "film2", "z", -.274, .008, (.2, .764, .81), (.36, .762, .815), (.545, .764, .868))
    swell(p, "c-front-touch", "case-c", "film2", "x", .574, .008, (-.04, .764, .774), (.12, .762, .82), (.243, .764, .87))
    wall(p, "lid-near", "lid-c", "film", "z", (.168, .572), (.9095, .99), -.2565, .0155, (-.003, .003), under=2, edge=5, role="texture")
    wall(p, "lid-far", "lid-c", "film", "z", (.168, .572), (.9095, .99), .2565, .0155, views=(F_,), edge=5, role="texture")
    wall(p, "lid-front", "lid-c", "film", "x", (-.272, .272), (.9095, .99), .5565, .0155, (.003, -.003), quiet=(P_,), under=2, edge=5, role="texture")
    wall(p, "lid-rear", "lid-c", "film", "x", (-.272, .272), (.9095, .99), .1835, .0155, views=(F_,), edge=5, role="texture")
    wall(p, "lid-foam", "lid-c", "foam", "y", (.194, .546), (-.246, .246), .956, .0075, (-.007, .006), views=(F_,), role="texture", under=1, edge=5)
    wall(p, "lid-top", "lid-c", "film", "y", (.167, .573), (-.273, .273), .9765, .0165, (.006, -.006), quiet=EF, under=2, edge=5)
    swell(p, "lid-top-touch", "lid-c", "film2", "y", .9945, .006, (.25, -.246, -.17), (.38, -.24, -.06), (.47, -.18, .08), (.545, -.08, .16))
    wall(p, "lid-band-near", "lid-c", "alu", "z", (.164, .576), (.91, .962), -.2735, .004, (.003, -.003), views=(E_,), role="texture", edge=5)
    wall(p, "lid-band-front", "lid-c", "alu", "x", (-.276, .276), (.91, .962), .5735, .004, (-.003, .003), views=(F_,), role="texture", edge=5)
    s.ground(E_, "ground", ROOT, [(-.8, 0.0), (0.0, .008), (.5, 0.0), (1.0, -.035), (.3, -.105), (-.4, -.09), (-.68, -.05)])
    s.ground(F_, "ground", ROOT, [(-.45, 0.0), (0.0, .008), (.35, 0.0), (.72, -.035), (.22, -.105), (-.18, -.09), (-.38, -.05)])
    s.ground(P_, "ground", ROOT, [(.622, .08), (.625, -.15), (.6, -.31), (.1, -.322), (-.2, -.33), (.2, -.44), (.65, -.45), (.84, -.35), (.84, -.05), (.74, .02)])


def s500(p):
    s = p.s
    body(p, "a-mass", "trunk", "film", "y", (.0, .116, .0, .598, .3, 6), (-.006, .3, .003, .611, .311, 6), (.005, .56, -.003, .606, .307, 6), (.0, .726, .0, .6, .302, 6), under=1)
    swell(p, "a-near-drop", "trunk", "film2", "z", -.309, .018, (-.1, .2, .235), (.08, .178, .3), (.3, .168, .44), (.45, .172, .5), (.54, .2, .47))
    swell(p, "a-far-drop", "trunk", "film2", "z", .309, .018, (-.53, .2, .44), (-.35, .17, .4), (-.1, .178, .28), (.1, .2, .235), views=())
    swell(p, "a-front-drop", "trunk", "film2", "x", .609, .018, (-.18, .19, .24), (.0, .172, .27), (.13, .17, .4), (.24, .19, .42))
    swell(p, "a-top-drop", "trunk", "film2", "y", .727, .014, (.08, -.23, -.13), (.3, -.262, .02), (.52, -.24, .06))
    for pair, x, bone in (("front", .475, "wheels-front"), ("rear", -.545, "wheels-rear")):
        for side, z in (("near", -.21), ("far", .21)):
            views = [v for v, seen in ((E_, side == "near"), (F_, pair == "front")) if seen]
            wheel(p, f"wheel-{pair}-{side}", bone, "grey" if (pair, side) == ("rear", "near") else "blue", x, z, .05, .055, views=views, role="texture")
            line(p, f"housing-{pair}-{side}", "trunk", "zinc2", (x + .03, .1, z, .045), (x + .03, .125, z, .05), views=())
    body(p, "b-mass", "case-b", "film", "y", (-.27, .737, .0, .296, .246, 5), (-.273, .88, .003, .304, .254, 5), (-.267, 1.05, -.002, .301, .251, 5), (-.27, 1.138, .0, .294, .244, 5), role="texture", under=2)
    swell(p, "b-near-drop", "case-b", "film2", "z", -.251, .018, (-.24, .8, .84), (-.15, .782, .95), (-.07, .782, 1.04), (.0, .8, 1.05))
    swell(p, "b-front-drop", "case-b", "film2", "x", .031, .018, (-.02, .8, .9), (.09, .782, 1.0), (.2, .79, 1.06))
    swell(p, "b-top-drop", "case-b", "film2", "y", 1.13, .014, (-.46, -.2, -.12), (-.28, -.212, -.12), (-.12, -.21, .0), (-.01, -.185, .05))
    body(p, "c-mass", "case-c", "film", "y", (.37, .737, .0, .198, .266, 5), (.372, .83, -.003, .204, .273, 5), (.37, .905, .0, .2, .269, 5), role="texture", under=2)
    wall(p, "c-foam", "case-c", "foam", "y", (.215, .525), (-.22, .22), .901, .008, (.012, -.008), role="texture", edge=4)
    swell(p, "c-near-drop", "case-c", "film2", "z", -.269, .016, (.34, .768, .79), (.45, .76, .85), (.545, .766, .89))
    swell(p, "c-front-drop", "case-c", "film2", "x", .569, .016, (.0, .768, .8), (.12, .76, .86), (.22, .766, .89))
    body(p, "lid-mass", "lid-c", "film", "y", (.37, .912, .0, .2, .269, 5), (.368, .95, .003, .204, .273, 5), (.37, .988, .0, .197, .266, 5), role="texture", under=2)
    swell(p, "lid-top-drop", "lid-c", "film2", "y", .983, .012, (.27, -.205, -.1), (.38, -.2, .02), (.46, -.13, .13), (.53, -.02, .19))
    wall(p, "lid-foam", "lid-c", "foam", "y", (.215, .525), (-.215, .215), .916, .008, (-.01, .012), views=(F_,), role="texture", edge=4)
    s.ground(E_, "ground", ROOT, [(-.8, 0.0), (0.0, .015), (.55, 0.0), (1.05, -.08), (.2, -.2), (-.6, -.12)])
    s.ground(F_, "ground", ROOT, [(-.45, 0.0), (0.0, .015), (.35, 0.0), (.8, -.08), (.15, -.2), (-.35, -.12)])
    s.ground(P_, "ground", ROOT, [(.625, .02), (.63, -.2), (.56, -.318), (.05, -.33), (.3, -.52), (.75, -.52), (.92, -.32), (.87, -.04)])


KEYS = ("essence", "proportions", "simplified", "omitted")
SHEETS = [
    (50, s50,
     [("A low trunk on small castors with a tall case behind and a low case ahead: pale neutral faces that turn dark to the lower right, a frame of bare paper on every edge, a double band across the lid joint, pale blue balls at the corners and latches that sit across the band. White stencil numbers 07, 12 and 03 and the arrow on the end are bare paper, each reserved in a small dark pool of neutral tint.",
       "Eine niedrige Truhe auf kleinen Rollen, hinten ein hohes, vorn ein flaches Case: helle neutrale Flächen, die nach rechts unten dunkel werden, an jeder Kante ein Rahmen aus leerem Papier, ein doppeltes Band über der Deckelfuge, hellblaue Kugeln an den Ecken und Verschlüsse quer über dem Band. Weiße Schablonenziffern 07, 12 und 03 und der Pfeil an der Stirn sind blankes Papier, jede in einem kleinen dunklen See aus Neutraltinte ausgespart."),
      ("Envelope 1.23 x 0.63 x 1.15 m. The lid joint is one band 42 to 43 mm high with a pencil line for the joint, stencil strokes are 13 to 19 mm wide, the hubs 33 mm.",
       "Hülle 1,23 x 0,63 x 1,15 m. Die Deckelfuge ist ein 42 bis 43 mm hohes Band mit einem Bleistiftstrich als Fuge, die Schablonenstriche sind 13 bis 19 mm breit, die Naben 33 mm."),
      ("Fork cheeks are one dark stroke. Traces: grey replacement wheel with a flat tread among blue ones, tape cross and tape strips, label ghosts with paper remains, light scuffs and one warm kick mark along the foot, pencil scratches.",
       "Gabelwangen sind ein dunkler Strich. Spuren: graues Ersatzrad mit abgeplatteter Lauffläche zwischen blauen, Kreuz und Streifen aus Klebeband, Etikettenschatten mit Papierresten, helle Schrammen und eine warme Trittspur am Fuß, Kratzer in Bleistift."),
      ("Rivets, embossing of the film, latch screws, the castors in plan (hidden under the trunk).", "Nieten, Prägung des Films, Schrauben der Verschlüsse, die Rollen in der Draufsicht (unter der Truhe verdeckt).")],
     [("Boxes of soft plates; the small case is hollow with a rim, a dark foam floor and foam in the lid; bands, posts, balls, latches and every second wash are bodies of their own.",
       "Kästen aus weichen Platten; das kleine Case ist hohl mit Rand, dunklem Schaumstoffboden und Schaumstoff im Deckel; Bänder, Pfosten, Kugeln, Verschlüsse und jede zweite Lavierung sind eigene Körper."),
      ("As the 1:50 drawing; walls 11 mm thick, second washes 2 to 4 mm proud, balls of the small case 42 mm so that they stay under the foam.",
       "Wie die Zeichnung 1:50; Wände 11 mm dick, zweite Lavierungen 2 bis 4 mm vorstehend, Kugeln des kleinen Cases 42 mm, damit sie unter dem Schaumstoff bleiben."),
      ("Trunk and tall case are closed boxes without lining, as their lids do not open in the rig.", "Truhe und hohes Case sind geschlossene Kästen ohne Auskleidung, denn ihre Deckel öffnen sich im Rig nicht."),
      ("Rivets, hinges of the tall case, the ground wash (paint on the paper).", "Nieten, Scharniere des hohen Cases, die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("A bigger brush: each face one pale wash and one swell, the paper frame a little wider, corners as blue dots without a line, latches as single touches, the numbers written in one go, each in its dark pool.",
       "Ein größerer Pinsel: jede Fläche eine helle Lavierung und eine Schwellung, der Papierrahmen etwas breiter, Ecken als blaue Punkte ohne Linie, Verschlüsse als einzelne Tupfer, die Ziffern in einem Zug geschrieben, jede in ihrem dunklen See."),
      ("Envelope 1.23 x 0.63 x 1.15 m. Bands are 33 to 49 mm high, posts 37 to 41 mm wide, numbers 18 to 33 mm wide in the stroke and up to a third larger than the real ones.",
       "Hülle 1,23 x 0,63 x 1,15 m. Bänder sind 33 bis 49 mm hoch, Pfosten 37 bis 41 mm breit, Ziffern 18 bis 33 mm im Strich und bis zu einem Drittel größer als die wirklichen."),
      ("Stencil bridges close; two arrows are one; fork and plate of a castor are one stroke; tape strip, tape cross, three label ghosts and one scuff remain of the traces.",
       "Die Schablonenstege schließen sich; zwei Pfeile sind einer; Gabel und Platte einer Rolle sind ein Strich; von den Spuren bleiben Klebestreifen, Klebekreuz, drei Etikettenschatten und eine Schramme."),
      ("Recesses, brake pedals, paper remains, the flat on the wheel, most pencil details.", "Mulden, Bremspedale, Papierreste, die abgeplattete Stelle am Rad, die meisten Bleistiftdetails.")],
     [("The same three boxes with thicker, softer plates; the small case stays hollow with a rim, foam floor and foam lid.", "Dieselben drei Kästen mit dickeren, weicheren Platten; das kleine Case bleibt hohl mit Rand, Schaumstoffboden und Schaumstoff im Deckel."),
      ("As the 1:100 drawing; walls 19 to 20 mm thick, second washes 5 to 8 mm proud.", "Wie die Zeichnung 1:100; Wände 19 bis 20 mm dick, zweite Lavierungen 5 bis 8 mm vorstehend."),
      ("Upright angles of the small case are left to its corner balls.", "Die senkrechten Winkel des kleinen Cases bleiben seinen Eckkugeln überlassen."),
      ("Hinges of trunk and tall case, brake pedals, the ground wash.", "Scharniere von Truhe und hohem Case, Bremspedale, die Bodenlavierung.")]),
    (200, s200,
     [("One wash per box, one dark swell each, one white band across; blue wheels and a grey one, an ochre touch on the tall case.", "Eine Lavierung je Kasten, je eine dunkle Schwellung, ein weißes Band quer darüber; blaue Räder und ein graues, ein Tupfer Ocker auf dem hohen Case."),
      ("Envelope 1.24 x 0.64 x 1.15 m. The bands are 52 to 62 mm high, wheels 60 mm wide, walls of the small case 31 mm.", "Hülle 1,24 x 0,64 x 1,15 m. Die Bänder sind 52 bis 62 mm hoch, Räder 60 mm breit, Wände des kleinen Cases 31 mm."),
      ("The frame shrinks to the band at the lid joint; the number is one white dash, the tape cross one touch, the two end handles one stroke.", "Der Rahmen schrumpft auf das Band an der Deckelfuge; die Nummer ist ein weißer Strich, das Klebekreuz ein Tupfer, die zwei Stirngriffe sind ein Strich."),
      ("Ball corners, edge angles, latches of the small cases, arrows, labels, scratches, every pencil detail.", "Kugelecken, Kantenwinkel, Verschlüsse der kleinen Cases, Pfeile, Etiketten, Kratzer, jedes Bleistiftdetail.")],
     [("Three soft boxes; the small one still opens and shows dark foam in base and lid.", "Drei weiche Kästen; der kleine öffnet sich noch und zeigt dunklen Schaumstoff in Unterteil und Deckel."),
      ("As the 1:200 drawing; walls 31 to 33 mm thick, second washes 8 to 16 mm proud.", "Wie die Zeichnung 1:200; Wände 31 bis 33 mm dick, zweite Lavierungen 8 bis 16 mm vorstehend."),
      ("Castor plate and fork are one short dark stroke.", "Platte und Gabel einer Rolle sind ein kurzer dunkler Strich."),
      ("Handles of the two upper cases, hinges, the ground wash.", "Griffe der beiden oberen Cases, Scharniere, die Bodenlavierung.")]),
    (500, s500,
     [("Three pale blots stacked as a step, each with one dark drop on the shadow side, on a blue dash.", "Drei helle Flecken, als Stufe gestapelt, jeder mit einem dunklen Tropfen auf der Schattenseite, auf einem blauen Strich."),
      ("Envelope 1.23 x 0.63 x 1.14 m. Wheels are 110 mm wide in front view.", "Hülle 1,23 x 0,63 x 1,14 m. Räder sind in der Vorderansicht 110 mm breit."),
      ("Only the trunk keeps the pencil; the low case is two washes, so that its lid still lifts and shows one dark pool of foam in each half.", "Nur die Truhe behält den Bleistift; das flache Case sind zwei Lavierungen, damit sein Deckel sich noch hebt und in jeder Hälfte einen dunklen See aus Schaumstoff zeigt."),
      ("Frame, corners, latches, handles, numbers, tape, every trace of use but the grey wheel.", "Rahmen, Ecken, Verschlüsse, Griffe, Ziffern, Klebeband, jede Gebrauchsspur bis auf das graue Rad.")],
     [("Four pillows on four round wheels with the dark drops as bodies of their own.", "Vier Kissen auf vier runden Rädern, die dunklen Tropfen als eigene Körper."),
      ("As the 1:500 drawing; second washes 12 to 18 mm proud.", "Wie die Zeichnung 1:500; zweite Lavierungen 12 bis 18 mm vorstehend."),
      ("The small case is closed below its foam, as the hollow is smaller than a drop of the brush.", "Das kleine Case ist unter seinem Schaumstoff geschlossen, denn der Hohlraum ist kleiner als ein Tropfen des Pinsels."),
      ("The hollow of the lid, the ground wash.", "Der Hohlraum des Deckels, die Bodenlavierung.")])]
if __name__ == "__main__":
    for scale, artist, drawn, modelled in SHEETS:
        page = Garden(PATH, scale, INK)
        artist(page)
        page.write({k: text(*w) for k, w in zip(KEYS, drawn)}, {k: text(*w) for k, w in zip(KEYS, modelled)}, NOTES)
