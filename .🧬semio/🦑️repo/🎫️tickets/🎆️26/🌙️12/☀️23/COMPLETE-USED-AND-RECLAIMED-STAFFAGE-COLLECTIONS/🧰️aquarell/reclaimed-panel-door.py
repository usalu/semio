"""🚪 Aquarell sheets of the reclaimed four-panel door (🧱️components/reclaimed-panel-door): four scales, each drawn for itself."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, ALL, text, soft
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-panel-door", "rack"
WOOD, BRASS, HINGE, PLASTER, SAWN = "painted-softwood", "tarnished-brass", "painted-hinge-steel", "lime-plaster", "sawn-softwood"
INK = {
    "white": (WOOD, "paper", .95), "grey": (WOOD, "neutral-tint-pale", .85), "dark": (WOOD, "neutral-tint", .6), "blue": (WOOD, "shadow-blue", .7), "green": (WOOD, "sap-green", .7),
    "bare": (WOOD, "burnt-sienna-pale", .85), "bare2": (WOOD, "burnt-sienna", .65), "hole": (WOOD, "sepia", .5), "pencil": (WOOD, "graphite", .35),
    "brass": (BRASS, "yellow-ochre", .75), "lever": (BRASS, "burnt-sienna", .65), "brass-core": (BRASS, "sepia", .5), "hinge": (HINGE, "shadow-blue", .7),
    "plaster": (PLASTER, "yellow-ochre-pale", .88), "rack": (SAWN, "neutral-tint-pale", .85), "rack2": (SAWN, "neutral-tint", .6), "warm": (SAWN, "burnt-sienna-pale", .85), "pencil-wood": (SAWN, "graphite", .35),
}
NOTES = text(
    "Reclaimed four-panel interior door in its own lining and architraves, leaning back in a timber door rack, painted wet: the off-white paint is bare paper inside a swaying pencil line, "
    "the four sunk panels are pale neutral washes with the raised fields reserved low and to the right, a grey scuff band lies along the bottom rail and shadow-blue runs down the lock edge. "
    "The rack is greyed timber with a warm remnant low on the struts. The tarnished brass plate with its drooping lever, the paint flakes down to the old green coat, "
    "the empty screw and nail holes, the sawn-off architrave foot and the plaster on the lining backs stay as touches of the brush.",
    "Wiederverwendete Vierfüllungs-Innentür in ihrem eigenen Futter mit Bekleidungen, zurückgelehnt in einem hölzernen Türenständer, nass gemalt: der gebrochen weisse Anstrich ist blankes Papier "
    "in einer schwankenden Bleistiftlinie, die vier vertieften Füllungen sind helle neutrale Lavierungen, deren erhabene Spiegel unten rechts ausgespart sind, "
    "ein graues Schleifband liegt auf dem unteren Querfries und Schattenblau läuft an der Schlosskante herab. Der Ständer ist vergrautes Holz mit einem warmen Rest unten an den Streben. "
    "Das angelaufene Messingschild mit dem hängenden Drücker, die Farbabplatzer bis auf den alten grünen Anstrich, die leeren Schrauben- und Nagellöcher, "
    "der abgesägte Bekleidungsfuss und der Putz auf den Futterrücken bleiben als Pinseltupfer.")


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers them completely."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def along(p, id, bone, ink, z, sections, **more):
    """🫧 A soft body running along u: sections (u, v, w, half v, half w[, exponent]), the same in drawing and model."""
    material, swatch, tone = INK[ink]
    p.soft(id, bone, sections, swatch, material, tone, z, **{"flow": 0, "cap": (0, 0), **more})


def rise(p, id, bone, ink, z, rings, line=True, views=ALL, solid=True):
    """🏺 A soft body through level rings placed in the world (x, y, z, half x, half z[, exponent]), carried into the frame of its bone."""
    material, swatch, tone = INK[ink]
    role = "body" if line else "texture"
    frame = p.s.bones[bone]["frame"]
    turn = orient([[frame[a][0], -frame[a][2], frame[a][1]] for a in "uvw"])
    sections = [(*p.local(bone, q[:3]), *q[3:]) for q in rings]
    if views: p._loft(id, bone, sections, turn, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=turn, role=role, tone=tone))


def brush(p, id, bone, ink, z, points, line=True, role="body", **more):
    """🖌️ One brush line through bone-frame points (u, v, w, half thickness, half width[, exponent]) with sections standing across the path."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, points, swatch, material, tone, z, line=line, role=role, tips=False, **more)


def tick(p, id, bone, z, points, ink="pencil", views=(E_,), thick=0.003):
    """✏️ A pencil stroke through bone-frame points (u, v, w)."""
    brush(p, id, bone, ink, z, [(*q, thick, thick) for q in points], role="detail", views=views)


def spot(p, id, bone, ink, z, at, radius, flat=0.2, wide=1, **more):
    """⚫ A flat touch of the brush tip at (u, v, w) of its bone."""
    material, swatch, tone = INK[ink]
    p.dot(id, bone, at, radius, swatch, material, tone, z, squash=(wide, flat), **more)


def paper(p, id, bone, z, sections, layers=2, views=(E_,)):
    """📄 Opaque paper under a white part, so that the rack behind does not shine through."""
    for k in range(layers):
        along(p, f"{id}-paper-{k}", bone, "white", z, sections, line=False, solid=False, views=views)


LEAF = lambda e: (e, e - 1.5, e)
HEAD = lambda e: (e, e, e + 2)


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.12, 0.0), (0.2, 0.007), (0.6, 0.003), (1.0, 0.008), (1.3, 0.0), (1.37, -0.017), (0.9, -0.03), (0.4, -0.025), (-0.07, -0.02)])
    s.ground(F_, "ground", ROOT, [(-0.53, 0.0), (-0.1, 0.008), (0.2, 0.003), (0.53, 0.0), (0.6, -0.018), (0.2, -0.03), (-0.2, -0.025), (-0.48, -0.02)])
    s.ground(P_, "ground", ROOT, [(0.2, -0.47), (0.6, -0.485), (1.0, -0.47), (1.14, -0.45), (1.15, 0.0), (1.16, 0.43), (1.22, 0.1), (1.25, -0.44), (1.17, -0.54), (0.7, -0.57), (0.25, -0.53)])
    for k, x, sway in ((1, 0.135, 0.003), (2, 1.065, -0.003)):
        brush(p, f"bearer-{k}", "rack", "rack", 1, [(x, 0.04, -0.45, 0.05, 0.04, 6), (x + sway, 0.041, -0.15, 0.051, 0.04, 6), (x - sway, 0.04, 0.15, 0.049, 0.041, 6), (x, 0.04, 0.45, 0.05, 0.04, 6)])
        rise(p, f"strut-{k}", "rack", "rack", 1.5, [(x, 0.08, 0.4, 0.03, 0.045, 5), (x + sway, 0.5, 0.294, 0.031, 0.044, 5), (x - sway, 1.0, 0.167, 0.03, 0.042, 5), (x, 1.42, 0.06, 0.03, 0.034, 5), (x, 1.5, 0.058, 0.029, 0.006, 5)])
        rise(p, f"post-{k}", "rack", "rack", 2, [(x, 0.08, -0.18, 0.03, 0.04, 6), (x + sway, 0.75, -0.086, 0.031, 0.04, 6), (x - sway, 1.4, 0.006, 0.0295, 0.041, 6), (x, 2.05, 0.097, 0.03, 0.04, 6)])
    along(p, "stop-batten", "rack", "rack2", (5, 1.1, 1.1), [(0.085, 0.1, -0.43, 0.02, 0.02, 5), (0.45, 0.102, -0.431, 0.021, 0.02, 5), (0.8, 0.099, -0.429, 0.0195, 0.02, 5), (1.115, 0.1, -0.43, 0.02, 0.02, 5)], line=False)
    along(p, "rack-rail-top", "rack", "rack", (1.8, 2.2, 1.8), [(0.0, 1.9, 0.129, 0.05, 0.013, 6), (0.4, 1.903, 0.129, 0.051, 0.013, 6), (0.8, 1.898, 0.129, 0.049, 0.013, 6), (1.2, 1.9, 0.129, 0.05, 0.013, 6)])
    along(p, "rack-rail-low", "rack", "rack", (1.8, 2.2, 1.6), [(0.0, 0.65, -0.047, 0.05, 0.013, 6), (0.5, 0.647, -0.047, 0.051, 0.013, 6), (1.2, 0.65, -0.047, 0.05, 0.013, 6)])
    rise(p, "strut-warm", "rack", "warm", 1.55, [(1.097, 0.1, 0.397, 0.004, 0.036), (1.097, 0.3, 0.346, 0.004, 0.03), (1.097, 0.52, 0.29, 0.004, 0.018), (1.097, 0.7, 0.245, 0.003, 0.005)], line=False, views=(F_,))
    rise(p, "post-shade", "rack", "rack2", 2.05, [(1.097, 0.1, -0.156, 0.004, 0.014), (1.097, 0.5, -0.094, 0.004, 0.018), (1.097, 0.95, -0.03, 0.004, 0.012), (1.097, 1.3, 0.022, 0.003, 0.004)], line=False, views=(F_,))
    brush(p, "bearer-shade", "rack", "rack2", 1.05, [(1.117, 0.03, -0.42, 0.016, 0.003), (1.117, 0.026, -0.1, 0.022, 0.003), (1.117, 0.03, 0.2, 0.014, 0.003), (1.117, 0.034, 0.4, 0.005, 0.003)], line=False, views=(F_,))
    hide(p, F_, "post-1", "strut-1", "bearer-1")
    tick(p, "strut-grain", "rack", 1.6, [(1.097, 0.9, 0.2), (1.097, 1.1, 0.146), (1.097, 1.3, 0.1)], ink="pencil-wood", views=(F_,))
    tick(p, "post-grain", "rack", 2.1, [(1.097, 1.5, 0.02), (1.097, 1.7, 0.05), (1.097, 1.95, 0.08)], ink="pencil-wood", views=(F_,))
    tick(p, "bearer-ring", "rack", 5.1, [(0.1, 0.02, -0.452), (0.135, 0.055, -0.452), (0.17, 0.024, -0.452)], ink="pencil-wood")
    tick(p, "rail-nail", "rack", 2.3, [(0.03, 1.88, 0.114), (0.05, 1.92, 0.114)], ink="pencil-wood")

    for name, side, sway in (("hinge", 1, 0.002), ("lock", -1, -0.002)):
        bone, foot = f"jamb-{name}", 0.0 if side > 0 else 0.09
        along(p, f"lining-{name}", bone, "white", (2.6, 3, 2.6), [(0.0, 0.0, 0.0, 0.012, 0.07, 8), (0.7, sway, 0.0, 0.0125, 0.07, 8), (1.4, -sway, 0.0, 0.012, 0.07, 8), (1.992, 0.0, 0.0, 0.012, 0.07, 8)])
        along(p, f"architrave-push-{name}", bone, "white", (2.7, 3.1, 2.7), [(0.0, side * 0.031, 0.079, 0.035, 0.009, 8), (1.0, side * 0.031 + sway, 0.079, 0.0355, 0.009, 8), (2.0, side * 0.031, 0.079, 0.035, 0.009, 8)])
        leg = [(foot, side * 0.041, -0.083, 0.04, 0.013, 8), (0.7, side * 0.041 + sway, -0.083, 0.0405, 0.013, 8), (1.4, side * 0.041 - sway, -0.083, 0.0395, 0.013, 8), (2.005, side * 0.041, -0.083, 0.04, 0.013, 8)]
        paper(p, f"architrave-pull-{name}", bone, 2.9, leg)
        along(p, f"architrave-pull-{name}", bone, "white", (3, 3.1, 3), leg)
    hide(p, F_, "lining-hinge", "architrave-push-hinge", "architrave-pull-hinge")
    along(p, "lining-head", "frame", "white", HEAD(2.6), [(0.0, 2.004, -0.088, 0.012, 0.07, 8), (0.45, 2.006, -0.088, 0.0125, 0.07, 8), (0.885, 2.004, -0.088, 0.012, 0.07, 8)])
    along(p, "architrave-push-head", "frame", "white", HEAD(2.7), [(-0.054, 2.035, -0.009, 0.035, 0.009, 8), (0.45, 2.037, -0.009, 0.0355, 0.009, 8), (0.939, 2.035, -0.009, 0.035, 0.009, 8)])
    along(p, "architrave-pull-head", "frame", "white", HEAD(3), [(-0.069, 2.045, -0.171, 0.04, 0.013, 8), (0.3, 2.047, -0.171, 0.0405, 0.013, 8), (0.65, 2.044, -0.171, 0.0395, 0.013, 8), (0.954, 2.045, -0.171, 0.04, 0.013, 8)])
    along(p, "head-shade", "frame", "grey", HEAD(3.1), [(0.42, 2.014, -0.186, 0.004, 0.003), (0.62, 2.017, -0.186, 0.009, 0.003), (0.82, 2.019, -0.186, 0.012, 0.003), (0.945, 2.02, -0.186, 0.008, 0.003)], line=False, views=(E_,), flow=1)
    along(p, "leaf-shadow", "jamb-lock", "blue", 3.1, [(0.12, -0.022, -0.098, 0.009, 0.002), (0.7, -0.021, -0.098, 0.008, 0.002), (1.4, -0.022, -0.098, 0.0085, 0.002), (1.96, -0.021, -0.098, 0.006, 0.002)], line=False, views=(E_,))
    along(p, "sawn-foot", "jamb-lock", "bare", 3.1, [(0.09, -0.041, -0.083, 0.038, 0.014), (0.108, -0.041, -0.083, 0.037, 0.014)], line=False, views=(E_, P_))
    along(p, "lining-shade", "jamb-lock", "grey", 3.2, [(0.08, -0.014, 0.046, 0.002, 0.021), (0.6, -0.014, 0.05, 0.002, 0.017), (1.2, -0.014, 0.056, 0.002, 0.011), (1.7, -0.014, 0.062, 0.002, 0.004)], line=False, views=(F_,), flow=1)
    for k, (bone, v, pts, views) in enumerate((("jamb-lock", -0.021, ((0.728, -0.02, 0.03), (0.8, 0.0, 0.05), (0.87, -0.012, 0.034)), (F_,)), ("jamb-lock", -0.021, ((1.568, -0.01, 0.03), (1.66, 0.002, 0.05), (1.77, 0.0, 0.036)), (F_,)),
                                               ("jamb-hinge", 0.021, ((0.408, -0.02, 0.03), (0.5, 0.0, 0.049), (0.58, -0.01, 0.036)), ()), ("jamb-hinge", 0.021, ((1.348, -0.01, 0.03), (1.41, 0.0, 0.046), (1.47, -0.012, 0.034)), ()))):
        along(p, f"plaster-{k}", bone, "plaster", 3.3, [(u, v, w, 0.009, half) for u, w, half in pts], views=views, flow=1)
    along(p, "plaster-head", "frame", "plaster", HEAD(3.3), [(0.2625, 2.025, -0.1, 0.009, 0.03), (0.37, 2.025, -0.09, 0.009, 0.05), (0.5025, 2.025, -0.1, 0.009, 0.034)], views=(P_, F_), flow=1)
    for k, (bone, u, v) in enumerate((("jamb-hinge", 0.52, 0.046), ("jamb-hinge", 1.48, 0.04), ("jamb-lock", 0.72, -0.04), ("jamb-lock", 1.61, -0.046))):
        spot(p, f"nail-hole-{k}", bone, "hole", 3.4, (u, v, -0.096), 0.008, views=(E_,))
    for k, u in enumerate((0.186, 0.941, 1.696)):
        along(p, f"hinge-frame-{k}", "jamb-hinge", "hinge", 4.4, [(u, 0.0195, -0.1035, 0.01, 0.01), (u + 0.035, 0.0195, -0.1035, 0.0105, 0.01), (u + 0.07, 0.0195, -0.1035, 0.01, 0.01)], line=False, views=(E_,))
        along(p, f"hinge-leaf-{k}", "leaf", "hinge", LEAF(4.4), [(u + 0.064, 0.0, 0.0, 0.01, 0.01), (u + 0.1, 0.0, 0.0, 0.0105, 0.01), (u + 0.134, 0.0, 0.0, 0.01, 0.01)], line=False, views=(E_,))

    slab = [(0.0, -0.45, 0.0135, 0.4425, 0.02, 14), (0.7, -0.452, 0.0135, 0.4435, 0.02, 14), (1.4, -0.449, 0.0135, 0.4418, 0.02, 14), (2.01, -0.45, 0.0135, 0.4425, 0.02, 14)]
    paper(p, "leaf", "leaf", LEAF(3.9), slab)
    along(p, "leaf", "leaf", "white", LEAF(4), slab, solid=False)
    for name, v in (("hinge", -0.0625), ("lock", -0.8375)):
        along(p, f"stile-{name}", "leaf", "white", 4, [(0.0, v, 0.0135, 0.055, 0.02, 8), (1.0, v - 0.001, 0.0135, 0.0555, 0.02, 8), (2.01, v, 0.0135, 0.055, 0.02, 8)], views=())
    for name, u, half in (("bottom", 0.1, 0.1), ("lock", 1.04, 0.08), ("top", 1.955, 0.055)):
        brush(p, f"rail-{name}", "leaf", "white", 4, [(u, -0.1175, 0.0135, half, 0.02, 8), (u + 0.001, -0.45, 0.0135, half, 0.02, 8), (u, -0.7825, 0.0135, half, 0.02, 8)], views=())
    for name, u0, u1 in (("lower", 0.2, 0.96), ("upper", 1.12, 1.9)):
        along(p, f"muntin-{name}", "leaf", "white", 4, [(u0, -0.45, 0.0135, 0.05, 0.02, 8), (u1, -0.45, 0.0135, 0.05, 0.02, 8)], views=())
        for side, v, sway in (("hinge", -0.25875, 0.003), ("lock", -0.64125, -0.003)):
            mid = (u0 + u1) / 2
            along(p, f"panel-{name}-{side}", "leaf", "grey", LEAF(4.1), [(u0, v, 0.0135, 0.14125, 0.006, 10), (mid, v + sway, 0.0135, 0.142, 0.006, 10), (u1, v, 0.0135, 0.14125, 0.006, 10)], line=False)
            along(p, f"field-{name}-{side}", "leaf", "white", LEAF(4.2), [(u0 + 0.028, v - 0.02, 0.0038, 0.095, 0.0037, 7), (mid - 0.02, v - 0.018 - sway, 0.0038, 0.097, 0.0037, 7), (u1 - 0.068, v - 0.02, 0.0038, 0.094, 0.0037, 7)], line=False)
            tick(p, f"field-line-{name}-{side}", "leaf", LEAF(4.3), [(u0 + 0.05, v + 0.078, 0.0), (u1 - 0.068, v + 0.076, 0.0), (u1 - 0.066, v - 0.05, 0.0)])
        along(p, f"recess-{name}", "leaf", "blue", LEAF(4.25), [(u1 - 0.03, -0.14, 0.006, 0.012, 0.002), (u1 - 0.022, -0.22, 0.006, 0.06, 0.002), (u1 - 0.012, -0.3, 0.006, 0.09, 0.002), (u1 - 0.004, -0.36, 0.006, 0.03, 0.002)], line=False, views=(E_,), flow=1)
    brush(p, "scuff", "leaf", "grey", LEAF(4.3), [(0.05, -0.04, -0.0085, 0.022, 0.003), (0.068, -0.25, -0.0085, 0.04, 0.003), (0.055, -0.48, -0.0085, 0.03, 0.003), (0.078, -0.7, -0.0085, 0.055, 0.003), (0.066, -0.875, -0.0085, 0.036, 0.003)], line=False)
    along(p, "scuff-core", "leaf", "dark", LEAF(4.35), [(0.016, -0.8, -0.0095, 0.07, 0.003), (0.04, -0.83, -0.0095, 0.045, 0.003), (0.075, -0.862, -0.0095, 0.016, 0.003)], line=False, views=(E_,), flow=1)
    along(p, "lock-edge", "leaf", "blue", LEAF(4.3), [(0.16, -0.868, -0.0085, 0.019, 0.003), (0.5, -0.874, -0.0085, 0.013, 0.003), (0.85, -0.88, -0.0085, 0.007, 0.003), (1.25, -0.884, -0.0085, 0.003, 0.002)], line=False, views=(E_,))
    for k, (u, v, r, wide) in enumerate(((1.21, -0.845, 0.02, 0.8), (0.845, -0.86, 0.016, 1.3), (1.065, -0.33, 0.018, 1.5), (0.56, -0.058, 0.022, 0.7), (1.953, -0.6, 0.016, 1.6))):
        spot(p, f"flake-{k}", "leaf", "green", LEAF(4.4), (u, v, -0.0075), r, wide=wide, views=(E_,))
        spot(p, f"flake-wood-{k}", "leaf", "bare2", LEAF(4.45), (u - 0.004, v - 0.004, -0.0085), 0.008, views=(E_,))
    for k, (u, v) in enumerate(((1.42, -0.45), (1.52, -0.456))):
        spot(p, f"screw-hole-{k}", "leaf", "hole", LEAF(4.4), (u, v, -0.0075), 0.008, views=(E_,))
    tick(p, "joint-lock-rail", "leaf", LEAF(4.3), [(1.12, -0.012, -0.0065), (1.122, -0.06, -0.0065), (1.12, -0.115, -0.0065)])
    tick(p, "joint-bottom-rail", "leaf", LEAF(4.3), [(0.2, -0.785, -0.0065), (0.202, -0.84, -0.0065), (0.2, -0.888, -0.0065)])
    tick(p, "joint-top-rail", "leaf", LEAF(4.3), [(1.9, -0.012, -0.0065), (1.898, -0.07, -0.0065), (1.9, -0.115, -0.0065)])
    for name, w, views in (("pull", -0.0105, ALL), ("push", 0.0375, ())):
        along(p, f"plate-{name}", "leaf", "brass", LEAF(4.5), [(0.894, -0.8245, w, 0.021, 0.004, 5), (1.01, -0.8255, w, 0.022, 0.004, 5), (1.124, -0.8245, w, 0.021, 0.004, 5)], views=views)
    spot(p, "keyhole", "leaf", "brass-core", LEAF(4.55), (0.935, -0.8245, -0.0145), 0.009, flat=0.3, views=(E_,))
    for name, w, views in (("pull", -1, ALL), ("push", 1, (F_, P_))):
        brush(p, f"lever-neck-{name}", "lever", "lever", LEAF(4.6), [(0.0, 0.0, w * 0.022, 0.009, 0.009), (0.0, 0.001, w * 0.045, 0.009, 0.009), (0.0, 0.0, w * 0.068, 0.009, 0.009)], line=False, views=(F_, P_))
        along(p, f"lever-grip-{name}", "lever", "lever", LEAF(4.6), [(-0.008, 0.0, w * 0.068, 0.009, 0.009), (0.055, 0.002, w * 0.068, 0.0095, 0.009), (0.115, 0.0, w * 0.068, 0.009, 0.009)], line=False, views=views, flow=1)
    spot(p, "lever-core", "lever", "brass-core", LEAF(4.65), (0.004, 0.0, -0.076), 0.008, flat=0.4, views=(E_,))


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.12, 0.0), (0.4, 0.013), (0.9, 0.005), (1.3, 0.0), (1.39, -0.03), (0.7, -0.054), (0.1, -0.047), (-0.07, -0.03)])
    s.ground(F_, "ground", ROOT, [(-0.53, 0.0), (0.0, 0.013), (0.53, 0.0), (0.62, -0.03), (0.1, -0.054), (-0.48, -0.035)])
    s.ground(P_, "ground", ROOT, [(0.2, -0.47), (0.7, -0.49), (1.14, -0.45), (1.16, 0.0), (1.17, 0.43), (1.26, 0.1), (1.29, -0.46), (1.14, -0.57), (0.6, -0.59), (0.25, -0.54)])
    for k, x, sway in ((1, 0.135, 0.004), (2, 1.065, -0.004)):
        brush(p, f"bearer-{k}", "rack", "rack", 1, [(x, 0.04, -0.45, 0.05, 0.04, 5), (x + sway, 0.042, 0.0, 0.052, 0.041, 5), (x, 0.04, 0.45, 0.05, 0.04, 5)])
        rise(p, f"strut-{k}", "rack", "rack2", 1.5, [(x, 0.08, 0.4, 0.03, 0.045, 4), (x + sway, 0.75, 0.23, 0.031, 0.043, 4), (x, 1.44, 0.058, 0.03, 0.03, 4)], line=False)
        rise(p, f"post-{k}", "rack", "rack", 2, [(x, 0.08, -0.18, 0.03, 0.04, 5), (x + sway, 1.05, -0.043, 0.032, 0.041, 5), (x, 2.05, 0.097, 0.03, 0.04, 5)])
    along(p, "stop-batten", "rack", "rack2", (5, 1.1, 1.1), [(0.085, 0.1, -0.43, 0.02, 0.02, 4), (0.6, 0.103, -0.43, 0.021, 0.02, 4), (1.115, 0.1, -0.43, 0.02, 0.02, 4)], line=False)
    along(p, "rack-rail-top", "rack", "rack", (1.8, 2.2, 1.8), [(0.0, 1.9, 0.129, 0.05, 0.015, 5), (0.6, 1.905, 0.129, 0.052, 0.015, 5), (1.2, 1.9, 0.129, 0.05, 0.015, 5)])
    along(p, "rack-rail-low", "rack", "rack2", (1.8, 2.2, 1.6), [(0.0, 0.65, -0.047, 0.05, 0.015, 5), (0.6, 0.645, -0.047, 0.052, 0.015, 5), (1.2, 0.65, -0.047, 0.05, 0.015, 5)], line=False)
    rise(p, "strut-warm", "rack", "warm", 1.55, [(1.099, 0.1, 0.396, 0.006, 0.038), (1.099, 0.35, 0.333, 0.006, 0.028), (1.099, 0.62, 0.265, 0.005, 0.008)], line=False, views=(F_,))
    hide(p, F_, "post-1", "strut-1", "bearer-1")
    tick(p, "post-grain", "rack", 2.1, [(1.099, 1.3, -0.005), (1.099, 1.6, 0.036), (1.099, 1.9, 0.078)], ink="pencil-wood", views=(F_,), thick=0.004)

    for name, side in (("hinge", 1), ("lock", -1)):
        bone, foot = f"jamb-{name}", 0.0 if side > 0 else 0.09
        along(p, f"jamb-{name}", bone, "white", (2.6, 3, 2.6), [(0.0, side * 0.027, 0.009, 0.039, 0.079, 6), (1.0, side * 0.029, 0.009, 0.04, 0.079, 6), (2.0, side * 0.027, 0.009, 0.039, 0.079, 6)])
        leg = [(foot, side * 0.041, -0.083, 0.04, 0.013, 6), (1.05, side * 0.043, -0.083, 0.041, 0.013, 6), (2.005, side * 0.041, -0.083, 0.04, 0.013, 6)]
        paper(p, f"architrave-{name}", bone, 2.9, leg)
        along(p, f"architrave-{name}", bone, "white", (3, 3.1, 3), leg)
    hide(p, F_, "jamb-hinge", "architrave-hinge")
    along(p, "head", "frame", "white", HEAD(3), [(-0.069, 2.0385, -0.092, 0.0465, 0.092, 6), (0.44, 2.042, -0.092, 0.048, 0.092, 6), (0.954, 2.0385, -0.092, 0.0465, 0.092, 6)])
    along(p, "leaf-shadow", "jamb-lock", "blue", 3.1, [(0.15, -0.027, -0.099, 0.015, 0.003), (1.0, -0.026, -0.099, 0.014, 0.003), (1.9, -0.027, -0.099, 0.009, 0.003)], line=False, views=(E_,))
    along(p, "sawn-foot", "jamb-lock", "bare", 3.1, [(0.09, -0.041, -0.083, 0.038, 0.015), (0.122, -0.041, -0.083, 0.036, 0.015)], line=False, views=(E_, P_))
    along(p, "jamb-shade", "jamb-lock", "grey", 3.2, [(0.1, -0.068, 0.05, 0.003, 0.034), (0.8, -0.068, 0.058, 0.003, 0.024), (1.5, -0.068, 0.07, 0.003, 0.009)], line=False, views=(F_,), flow=1)
    along(p, "plaster-lock", "jamb-lock", "plaster", 3.3, [(0.73, -0.074, -0.02, 0.008, 0.03), (0.8, -0.074, 0.0, 0.008, 0.05), (0.87, -0.074, -0.01, 0.008, 0.032)], line=False, views=(F_,), flow=1)
    along(p, "plaster-hinge", "jamb-hinge", "plaster", 3.3, [(1.35, 0.074, -0.01, 0.008, 0.03), (1.41, 0.074, 0.0, 0.008, 0.046), (1.47, 0.074, -0.01, 0.008, 0.032)], line=False, views=(), flow=1)
    for k, u in enumerate((0.186, 0.941, 1.696)):
        along(p, f"hinge-{k}", "jamb-hinge", "hinge", 4.4, [(u, 0.0195, -0.104, 0.015, 0.012), (u + 0.07, 0.019, -0.104, 0.016, 0.012), (u + 0.14, 0.0195, -0.104, 0.015, 0.012)], line=False, views=(E_,))

    slab = [(0.0, -0.45, 0.0135, 0.4315, 0.02, 10), (1.0, -0.454, 0.0135, 0.4335, 0.02, 10), (1.997, -0.45, 0.0135, 0.4315, 0.02, 10)]
    paper(p, "leaf", "leaf", LEAF(3.9), slab)
    along(p, "leaf", "leaf", "white", LEAF(4), slab, solid=False)
    for name, v in (("hinge", -0.067), ("lock", -0.833)):
        along(p, f"stile-{name}", "leaf", "white", 4, [(0.0, v, 0.0135, 0.0485, 0.02, 6), (1.997, v, 0.0135, 0.0485, 0.02, 6)], views=())
    for name, u, half in (("bottom", 0.1, 0.1), ("lock", 1.04, 0.08), ("top", 1.948, 0.049)):
        brush(p, f"rail-{name}", "leaf", "white", 4, [(u, -0.1155, 0.0135, half, 0.02, 6), (u, -0.7845, 0.0135, half, 0.02, 6)], views=())
    for name, u0, u1 in (("lower", 0.2, 0.96), ("upper", 1.12, 1.9)):
        along(p, f"muntin-{name}", "leaf", "white", 4, [(u0, -0.45, 0.0135, 0.05, 0.02, 6), (u1, -0.45, 0.0135, 0.05, 0.02, 6)], views=())
        for side, v, sway in (("hinge", -0.259, 0.005), ("lock", -0.641, -0.005)):
            along(p, f"panel-{name}-{side}", "leaf", "grey", LEAF(4.1), [(u0, v, 0.0135, 0.141, 0.006, 7), ((u0 + u1) / 2, v + sway, 0.0135, 0.143, 0.006, 7), (u1, v, 0.0135, 0.141, 0.006, 7)], line=False)
    along(p, "recess", "leaf", "blue", LEAF(4.25), [(1.83, -0.14, 0.005, 0.02, 0.003), (1.85, -0.25, 0.005, 0.1, 0.003), (1.87, -0.33, 0.005, 0.06, 0.003), (1.888, -0.37, 0.005, 0.02, 0.003)], line=False, views=(E_,), flow=1)
    brush(p, "scuff", "leaf", "grey", LEAF(4.3), [(0.07, -0.05, -0.0095, 0.035, 0.004), (0.09, -0.45, -0.0095, 0.06, 0.004), (0.08, -0.86, -0.0095, 0.05, 0.004)], line=False)
    along(p, "lock-edge", "leaf", "blue", LEAF(4.3), [(0.2, -0.855, -0.0095, 0.025, 0.004), (0.6, -0.865, -0.0095, 0.016, 0.004), (1.0, -0.872, -0.0095, 0.008, 0.003)], line=False, views=(E_,))
    for k, (u, v, wide) in enumerate(((1.22, -0.84, 0.9), (1.95, -0.6, 1.5))):
        spot(p, f"flake-{k}", "leaf", "green", LEAF(4.4), (u, v, -0.008), 0.022, wide=wide, views=(E_,))
    tick(p, "joint-lock-rail", "leaf", LEAF(4.3), [(1.12, -0.02, -0.0065), (1.124, -0.07, -0.0065), (1.12, -0.115, -0.0065)], thick=0.004)
    tick(p, "joint-bottom-rail", "leaf", LEAF(4.3), [(0.2, -0.785, -0.0065), (0.204, -0.83, -0.0065), (0.2, -0.88, -0.0065)], thick=0.004)
    along(p, "plate", "leaf", "brass", LEAF(4.5), [(0.894, -0.8245, -0.0115, 0.022, 0.005, 4), (1.01, -0.826, -0.0115, 0.024, 0.005, 4), (1.124, -0.8245, -0.0115, 0.022, 0.005, 4)], line=False)
    for name, w, views in (("pull", -0.055, ALL), ("push", 0.055, (F_, P_))):
        along(p, f"lever-{name}", "lever", "lever", LEAF(4.6), [(-0.012, 0.0, w, 0.015, 0.015), (0.055, 0.003, w, 0.016, 0.015), (0.118, 0.0, w, 0.015, 0.015)], line=False, views=views, flow=1)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.14, 0.0), (0.5, 0.03), (1.32, 0.0), (1.44, -0.06), (0.6, -0.11), (-0.09, -0.07)])
    s.ground(F_, "ground", ROOT, [(-0.55, 0.0), (0.0, 0.03), (0.55, 0.0), (0.66, -0.06), (0.1, -0.11), (-0.49, -0.07)])
    s.ground(P_, "ground", ROOT, [(0.25, -0.48), (0.8, -0.5), (1.15, -0.45), (1.18, 0.43), (1.33, 0.1), (1.36, -0.48), (1.14, -0.61), (0.5, -0.62)])
    for k, x in ((1, 0.135), (2, 1.065)):
        brush(p, f"bearer-{k}", "rack", "rack2", 1, [(x, 0.04, -0.45, 0.05, 0.04, 4), (x + 0.006, 0.043, 0.0, 0.053, 0.042, 4), (x, 0.04, 0.45, 0.05, 0.04, 4)], line=False)
        rise(p, f"strut-{k}", "rack", "rack2", 1.5, [(x, 0.08, 0.4, 0.03, 0.043), (x, 0.8, 0.22, 0.032, 0.044), (x, 1.45, 0.056, 0.03, 0.03)], line=False)
        rise(p, f"post-{k}", "rack", "rack", 2, [(x, 0.08, -0.18, 0.03, 0.04, 4), (x + 0.005 * (3 - 2 * k), 1.1, -0.036, 0.032, 0.042, 4), (x, 2.05, 0.097, 0.03, 0.04, 4)], line=False)
    along(p, "stop-batten", "rack", "rack2", (5, 1.1, 1.1), [(0.085, 0.108, -0.42, 0.028, 0.03, 3), (0.6, 0.112, -0.42, 0.03, 0.03, 3), (1.115, 0.108, -0.42, 0.028, 0.03, 3)], line=False)
    along(p, "rack-rail-top", "rack", "rack2", (1.8, 2.2, 1.8), [(0.0, 1.9, 0.132, 0.05, 0.018, 4), (0.6, 1.906, 0.132, 0.053, 0.018, 4), (1.2, 1.9, 0.132, 0.05, 0.018, 4)], line=False)
    along(p, "rack-rail-low", "rack", "rack2", (1.8, 2.2, 1.6), [(0.0, 0.65, -0.044, 0.05, 0.018, 4), (0.6, 0.644, -0.044, 0.053, 0.018, 4), (1.2, 0.65, -0.044, 0.05, 0.018, 4)], line=False)
    hide(p, F_, "post-1", "strut-1", "bearer-1")
    for name, side in (("hinge", 1), ("lock", -1)):
        post = [(0.0, side * 0.041, -0.004, 0.04, 0.092, 5), (1.0, side * 0.044, -0.004, 0.042, 0.092, 5), (2.005, side * 0.041, -0.004, 0.04, 0.092, 5)]
        paper(p, f"jamb-{name}", f"jamb-{name}", 2.9, post)
        along(p, f"jamb-{name}", f"jamb-{name}", "white", (3, 3, 3), post)
    hide(p, F_, "jamb-hinge")
    along(p, "head", "frame", "white", HEAD(3), [(-0.069, 2.045, -0.092, 0.04, 0.092, 5), (0.44, 2.049, -0.092, 0.042, 0.092, 5), (0.954, 2.045, -0.092, 0.04, 0.092, 5)])
    along(p, "jamb-shade", "jamb-lock", "grey", 3.2, [(0.1, -0.083, 0.03, 0.004, 0.055), (0.9, -0.083, 0.05, 0.004, 0.036), (1.7, -0.083, 0.072, 0.004, 0.012)], line=False, views=(F_,), flow=1)
    slab = [(0.0, -0.45, 0.0135, 0.4295, 0.02, 8), (1.0, -0.456, 0.0135, 0.433, 0.02, 8), (1.997, -0.45, 0.0135, 0.4295, 0.02, 8)]
    paper(p, "leaf", "leaf", LEAF(3.9), slab)
    along(p, "leaf", "leaf", "white", LEAF(4), slab)
    for name, mid, tall, v, lean, wide in (("lower-hinge", 0.585, 0.37, -0.262, 0.006, 0.134), ("lower-lock", 0.575, 0.382, -0.636, -0.007, 0.138), ("upper-hinge", 1.515, 0.38, -0.257, -0.005, 0.136), ("upper-lock", 1.505, 0.385, -0.641, 0.006, 0.132)):
        along(p, f"panel-{name}", "leaf", "grey", LEAF(4.1), [(mid - tall, v - lean, 0.0135, wide - 0.006, 0.035, 5), (mid + 0.05, v + lean, 0.0135, wide + 0.005, 0.036, 5), (mid + tall, v - lean / 2, 0.0135, wide - 0.004, 0.035, 5)], line=False)
    along(p, "panel-pool", "leaf", "blue", LEAF(4.15), [(0.225, -0.63, -0.026, 0.1, 0.012), (0.32, -0.675, -0.026, 0.07, 0.012), (0.5, -0.715, -0.026, 0.04, 0.012), (0.72, -0.738, -0.026, 0.014, 0.009)], line=False, views=(E_, P_), flow=1)
    along(p, "lock-edge", "leaf", "blue", LEAF(4.2), [(1.2, -0.845, -0.018, 0.012, 0.012), (1.5, -0.84, -0.018, 0.03, 0.012), (1.8, -0.848, -0.018, 0.014, 0.01)], line=False, views=(E_,), flow=1)
    spot(p, "flake", "leaf", "green", LEAF(4.4), (1.045, -0.36, -0.012), 0.035, flat=0.3, wide=1.3, views=(E_,))
    for name, w, views in (("pull", -0.035, ALL), ("push", 0.035, (F_, P_))):
        along(p, f"lever-{name}", "lever", "lever", LEAF(4.6), [(-0.015, 0.0, w, 0.03, 0.015), (0.05, 0.004, w, 0.032, 0.015), (0.11, 0.0, w, 0.03, 0.015)], line=False, views=views, flow=1)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.2, 0.0), (0.6, 0.05), (1.4, 0.0), (1.6, -0.13), (0.6, -0.2), (-0.12, -0.15)])
    s.ground(F_, "ground", ROOT, [(-0.6, 0.0), (0.0, 0.05), (0.6, 0.0), (0.78, -0.13), (0.1, -0.2), (-0.5, -0.14)])
    s.ground(P_, "ground", ROOT, [(0.3, -0.5), (1.16, -0.47), (1.2, 0.42), (1.5, 0.1), (1.48, -0.55), (0.7, -0.7)])
    for k, x in ((1, 0.135), (2, 1.065)):
        brush(p, f"bearer-{k}", "rack", "rack2", 1, [(x, 0.04, -0.45, 0.05, 0.04, 3), (x, 0.044, 0.0, 0.055, 0.043, 3), (x, 0.04, 0.45, 0.05, 0.04, 3)], line=False)
        rise(p, f"strut-{k}", "rack", "rack2", 1.5, [(x, 0.08, 0.4, 0.0375, 0.045), (x, 0.8, 0.22, 0.04, 0.047), (x, 1.46, 0.056, 0.0375, 0.035)], line=False)
        rise(p, f"post-{k}", "rack", "rack", 2, [(x, 0.08, -0.18, 0.0375, 0.04), (x, 1.1, -0.036, 0.04, 0.043), (x, 2.05, 0.097, 0.0375, 0.04)], line=False)
    along(p, "rack-rail-top", "rack", "rack2", (1.8, 2.2, 1.8), [(0.0, 1.9, 0.155, 0.06, 0.04, 3), (0.6, 1.91, 0.155, 0.064, 0.04, 3), (1.2, 1.9, 0.155, 0.06, 0.04, 3)], line=False)
    hide(p, F_, "post-1", "strut-1", "bearer-1")
    hide(p, E_, "strut-1", "strut-2")
    for name, side in (("hinge", 1), ("lock", -1)):
        along(p, f"jamb-{name}", f"jamb-{name}", "grey", (3, 3, 3), [(0.0, side * 0.021, -0.004, 0.06, 0.092, 4), (1.0, side * 0.024, -0.004, 0.062, 0.092, 4), (1.992, side * 0.021, -0.004, 0.06, 0.092, 4)], line=False)
    hide(p, F_, "jamb-hinge")
    along(p, "head", "frame", "grey", HEAD(3), [(-0.069, 2.025, -0.092, 0.06, 0.092, 4), (0.44, 2.03, -0.092, 0.062, 0.092, 4), (0.954, 2.025, -0.092, 0.06, 0.092, 4)], line=False)
    slab = [(0.0, -0.45, 0.031, 0.4185, 0.0375, 6), (1.0, -0.457, 0.031, 0.423, 0.0375, 6), (1.992, -0.45, 0.031, 0.4185, 0.0375, 6)]
    paper(p, "leaf", "leaf", LEAF(3.9), slab)
    along(p, "leaf", "leaf", "white", LEAF(4), slab)
    along(p, "drop", "leaf", "blue", LEAF(4.1), [(0.08, -0.74, -0.03, 0.03, 0.02), (0.2, -0.7, -0.03, 0.11, 0.028), (0.38, -0.72, -0.03, 0.1, 0.028), (0.55, -0.78, -0.03, 0.04, 0.022), (0.66, -0.8, -0.03, 0.012, 0.012)], line=False, views=(E_, P_), flow=2)
    for name, w, views in (("pull", -0.0575, ALL), ("push", 0.0925, (F_, P_))):
        along(p, f"lever-{name}", "lever", "lever", LEAF(4.6), [(-0.03, 0.0, w, 0.0375, 0.0375), (0.03, 0.005, w, 0.04, 0.0375), (0.09, 0.0, w, 0.0375, 0.0375)], line=False, views=views, flow=1)


SHEETS = [
    (50, s50,
     [("The leaf is one sheet of bare paper inside a swaying pencil line; the four sunk panels are pale neutral washes, their raised fields reserved low and right so the shadow of the recess lies upper left; architrave legs and head are paper bands round it, the grey rack shows only its bearers, the stop batten and the rail ends.",
       "Das Blatt ist ein Bogen blankes Papier in einer schwankenden Bleistiftlinie; die vier vertieften Füllungen sind helle neutrale Lavierungen, ihre Spiegel unten rechts ausgespart, so dass der Schatten der Vertiefung oben links liegt; Bekleidungsschenkel und Kopfstück sind Papierbänder darum, vom grauen Ständer zeigen sich nur Lagerhölzer, Anschlagleiste und Riegelenden."),
      ("True sizes; hinge knuckles painted 20 mm wide instead of 15 mm, lever 18 mm thick, holes 16 mm, the sawn end a band of 18 mm.", "Wahre Masse; Bandrollen 20 mm statt 15 mm breit gemalt, Drücker 18 mm dick, Löcher 16 mm, das Sägeende ein Band von 18 mm."),
      ("Stiles, rails and muntins merge into the one leaf wash, the joints are three short pencil strokes; each field has one open pencil corner.", "Friese und Mittelfriese gehen in der einen Lavierung des Blatts auf, die Fugen sind drei kurze Bleistiftstriche; jeder Spiegel hat eine offene Bleistiftecke."),
      ("Lock forend, hatches of end grain and plaster, the profile of the architraves.", "Schlossstulp, Schraffuren von Hirnholz und Putz, das Profil der Bekleidungen.")],
     [("The leaf is built from two stiles, three rails and two muntins with four thin sunk panels and their raised fields, so the recesses are real; scuff band, blue lock edge and flakes stand 3 to 5 mm proud of the pull face.",
       "Das Blatt ist aus zwei Längsfriesen, drei Querfriesen und zwei Mittelfriesen mit vier dünnen vertieften Füllungen und ihren Spiegeln gebaut, die Vertiefungen sind also echt; Schleifband, blaue Schlosskante und Abplatzer stehen 3 bis 5 mm vor der Bandseite."),
      ("As the drawing 1:50; flakes and holes are flat discs 3 to 6 mm thick.", "Wie die Zeichnung 1:50; Abplatzer und Löcher sind flache Scheiben von 3 bis 6 mm Dicke."),
      ("Architraves are soft boards without moulding; the hinge knuckles are short capsules.", "Bekleidungen sind weiche Bretter ohne Profil; die Bandrollen sind kurze Kapseln."),
      ("Ground wash, lock forend.", "Bodenlavierung, Schlossstulp.")]),
    (100, s100,
     [("Paper leaf with four pale neutral panels and one blue touch under the top rail; lining and push architrave are one board per side, the pull architrave stays its own band with the sawn foot.",
       "Papierblatt mit vier hellen neutralen Füllungen und einem blauen Tupfer unter dem oberen Querfries; Futter und hintere Bekleidung sind je Seite ein Brett, die vordere Bekleidung bleibt ein eigenes Band mit dem abgesägten Fuss."),
      ("Hinges painted 30 mm wide, lever 30 mm thick, the sawn end a band of 32 mm.", "Bänder 30 mm breit gemalt, Drücker 30 mm dick, das Sägeende ein Band von 32 mm."),
      ("The fields are gone, the panel is the wash; two of five flakes, two joint strokes, one plaster remnant per jamb.", "Die Spiegel fallen weg, die Füllung ist die Lavierung; zwei von fünf Abplatzern, zwei Fugenstriche, ein Putzrest je Seite."),
      ("Nail and screw holes, keyhole, plaster on the head, pencil on the fields.", "Nagel- und Schraubenlöcher, Schlüsselloch, Putz auf dem Kopfstück, Bleistift an den Spiegeln.")],
     [("Seven members and four sunk panels form the leaf; frame of five boards; scuff and lock edge 4 to 8 mm proud.", "Sieben Friese und vier vertiefte Füllungen bilden das Blatt; Zarge aus fünf Brettern; Schleifband und Schlosskante 4 bis 8 mm vorstehend."),
      ("As the drawing 1:100; the head is one block of 93 by 184 mm.", "Wie die Zeichnung 1:100; das Kopfstück ist ein Block von 93 auf 184 mm."),
      ("Each hinge is one capsule, each lever one stroke without neck.", "Jedes Band ist eine Kapsel, jeder Drücker ein Strich ohne Hals."),
      ("Ground wash, fields, holes.", "Bodenlavierung, Spiegel, Löcher.")]),
    (200, s200,
     [("One paper wash for the leaf with the four panels as loose neutral strokes and one blue pool in the lower right one; three paper bars for the frame, a blue stroke at the lock edge, the lever as a sienna dot, one green flake.",
       "Eine Papierlavierung für das Blatt mit den vier Füllungen als losen neutralen Strichen und einer blauen Lache in der unteren rechten; drei Papierbalken für die Zarge, ein blauer Strich an der Schlosskante, der Drücker als Sienapunkt, ein grüner Abplatzer."),
      ("Lever painted 60 mm thick, stop batten 60 mm, flake 70 mm.", "Drücker 60 mm dick gemalt, Anschlagleiste 60 mm, Abplatzer 70 mm."),
      ("Lining and architraves are one bar per side; the rack is line-less grey strokes.", "Futter und Bekleidungen sind je Seite ein Balken; der Ständer besteht aus grauen Strichen ohne Linie."),
      ("Fields and recess shadows of the panels, hinges, plate, plaster, sawn foot, all pencil details.", "Spiegel und Schatten der Füllungen, Bänder, Schild, Putz, abgesägter Fuss, alle Bleistiftdetails.")],
     [("Leaf slab, three frame bars, rack of nine strokes; four panel strokes stand 15 mm proud on both faces, the blue pool is its own thin lens on the pull face.", "Blattplatte, drei Zargenbalken, Ständer aus neun Strichen; vier Füllungsstriche stehen auf beiden Seiten 15 mm vor, die blaue Lache ist eine eigene dünne Linse auf der Bandseite."),
      ("As the drawing 1:200.", "Wie die Zeichnung 1:200."),
      ("The leaf is one board, the panels are laid on instead of sunk.", "Das Blatt ist ein Brett, die Füllungen liegen auf statt vertieft."),
      ("Ground wash, fields, hardware except the lever.", "Bodenlavierung, Spiegel, Beschläge ausser dem Drücker.")]),
    (500, s500,
     [("Only the leaf carries the pencil: a paper blot with a blue drop in the lower right third inside a pale neutral frame, the lever one sienna dot.", "Nur das Blatt trägt den Bleistift: ein Papierfleck mit einem blauen Tropfen im unteren rechten Drittel in einem hellen neutralen Rahmen, der Drücker ein Sienapunkt."),
      ("Frame bars painted 120 mm wide (the inner 40 mm lie under the leaf), lever 75 mm, rack members 75 mm.", "Zargenbalken 120 mm breit gemalt (die inneren 40 mm liegen unter dem Blatt), Drücker 75 mm, Ständerhölzer 75 mm."),
      ("The frame is painted in its shade swatch without a line so that it does not box the leaf.", "Die Zarge ist ohne Linie in ihrem Schattenton gemalt, damit sie das Blatt nicht einkastelt."),
      ("Stop batten, low rail, every trace of use.", "Anschlagleiste, unterer Riegel, alle Gebrauchsspuren.")],
     [("Leaf board, three frame bars, seven rack strokes; the blue drop is its own lens 30 to 60 mm proud.", "Blattbrett, drei Zargenbalken, sieben Ständerstriche; der blaue Tropfen ist eine eigene Linse, 30 bis 60 mm vorstehend."),
      ("As the drawing 1:500; the leaf is 75 mm thick.", "Wie die Zeichnung 1:500; das Blatt ist 75 mm dick."),
      ("Posts and struts are round strokes.", "Pfosten und Streben sind runde Striche."),
      ("Ground wash.", "Bodenlavierung.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
