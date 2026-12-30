"""🪟 Aquarell sheets of the reclaimed industrial steel window (🧱️components/reclaimed-steel-window): four scales, each drawn for itself."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, FLAT, text, soft, cut
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-steel-window", "rack"
RUST, GLASS, PUTTY, RACK, WOOD = "rusted-window-steel", "sheet-glass", "linseed-putty", "rack-steel", "bearer-softwood"
INK = {
    "rust": (RUST, "burnt-sienna-pale", .85), "rust2": (RUST, "burnt-sienna", .65), "pit": (RUST, "sepia", .5), "mortar": (RUST, "paper", .95), "bare": (RUST, "shadow-blue", .7), "pencil": (RUST, "graphite", .35), "pencil-wood": (WOOD, "graphite", .35),
    "glass": (GLASS, "paper", .95), "sky": (GLASS, "ultramarine-pale", .75), "deep": (GLASS, "ultramarine", .6),
    "putty": (PUTTY, "yellow-ochre-pale", .85), "rack": (RACK, "neutral-tint-pale", .85), "rack2": (RACK, "neutral-tint", .6),
    "wood": (WOOD, "yellow-ochre-pale", .88), "wood2": (WOOD, "yellow-ochre", .68),
}
NOTES = text(
    "Reclaimed industrial steel window leaning in the rack of the component exchange, painted wet: the sheet glass is bare paper with one ultramarine reflection, the rolled bars are sienna brush lines over it, "
    "the frame a pale rust wash that pools dark in the lower right corner, the rack a cool neutral stroke behind the glass, the two bearers fresh ochre. "
    "The empty bay with the rack post showing through, the cracked pane, the putty remnants, the flame-cut lug and the mortar crusts stay as touches of the brush.",
    "Wiederverwendetes Industriestahlfenster, angelehnt im Fensterbock der Bauteilbörse, nass gemalt: das Fensterglas ist blankes Papier mit einer Spiegelung in Ultramarin, die Walzprofile sind Pinselstriche in Siena darüber, "
    "der Rahmen eine helle Rostlavierung, die sich in der unteren rechten Ecke dunkel sammelt, der Bock ein kühler neutraler Strich hinter dem Glas, die beiden Kanthölzer frisches Ocker. "
    "Das leere Feld, durch das der Bockpfosten zu sehen ist, die gesprungene Scheibe, die Kittreste, die abgebrannte Maueranker-Lasche und die Mörtelkrusten bleiben als Pinseltupfer.")


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers them completely."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def along(p, id, bone, ink, z, sections, **more):
    """🫧 A soft body running along u: sections (u, v, w, half v, half w[, exponent]), the same in drawing and model."""
    material, swatch, tone = INK[ink]
    p.soft(id, bone, sections, swatch, material, tone, z, **{"flow": 2, "cap": (0.003, 0.003), **more})


def up(p, id, bone, ink, z, sections, line=True, views=ALL, solid=True, proud=(0, 0), flow=0):
    """🪜 A soft body rising along v: sections (u, v, w, half u, half w[, exponent]) in order upward; `proud` (du, dw) moves the model body only."""
    material, swatch, tone = INK[ink]
    role = "body" if line else "texture"
    if flow: sections = [(q[1], q[0], *q[2:]) for q in board.flowing([(q[1], q[0], *q[2:]) for q in sections], flow)]
    if views: p._loft(id, bone, sections, FLAT, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, [(q[0] + proud[0], q[1], q[2] + proud[1], *q[3:]) for q in sections], rot=FLAT, role=role, tone=tone))


def across(p, id, bone, ink, z, points, line=True, **more):
    """🖌️ One brush line through bone-frame points (u, v, w, half u, half v[, exponent]) running along w."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, points, swatch, material, tone, z, line=line, tips=False, **more)


def pane(p, id, bone, outline, holes, lo, hi):
    """🧊 The glass of the model alone: a swayed sheet with its openings."""
    p.add(cut(id, bone, GLASS, "paper", outline, "xy", lo, hi, role="texture", tone=.95, holes=holes))


def mark(p, id, bone, z, points, ink="pencil", views=(E_,)):
    """✏️ A pencil stroke through bone-frame points (u, v, w), 6 mm thick in the model."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, [(*q, 0.003, 0.003) for q in points], swatch, material, tone, z, role="detail", tips=False, views=views)


def rack(p, x, k, half, ink, shade, sway, strut=False):
    """🛠️ One trestle of the rack at x: runner, leaning post and strut through hand-placed centres."""
    h = half
    across(p, f"runner-{k}", "rack", ink, 1, [(x, 0.04, -0.2, 0.04, 0.04, 5), (x + sway, 0.041, 0.15, 0.041, 0.04, 5), (x - sway, 0.04, 0.5, 0.04, 0.041, 5), (x, 0.04, 0.8, 0.04, 0.04, 5)])
    up(p, f"strut-{k}", "rack", shade, 1.05, [(x, 0.07, 0.72, h, h + 0.002, 5), (x - sway, 0.55, 0.534, h + 0.001, h + 0.003, 5), (x + sway, 1.05, 0.34, h, h + 0.002, 5), (x, 1.5, 0.2, h, h - 0.004, 5)], line=strut)
    up(p, f"post-{k}", "rack", ink, 1.1, [(x, 0.07, 0.036, h, h, 5), (x + sway, 0.75, 0.098, h + 0.001, h, 5), (x - sway, 1.45, 0.158, h, h, 5), (x, 2.15, 0.217, h, h, 5)])


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.2, 0.0), (0.3, 0.008), (1.0, 0.004), (1.7, 0.009), (2.2, 0.0), (2.27, -0.018), (1.6, -0.03), (0.8, -0.026), (0.1, -0.031), (-0.16, -0.02)])
    s.ground(F_, "ground", ROOT, [(-0.28, 0.0), (0.0, 0.008), (0.4, 0.004), (0.86, 0.0), (0.92, -0.018), (0.5, -0.03), (0.1, -0.026), (-0.24, -0.02)])
    s.ground(P_, "ground", ROOT, [(0.35, -0.23), (1.0, -0.245), (1.7, -0.225), (2.12, -0.21), (2.14, 0.3), (2.16, 0.78), (2.22, 0.5), (2.25, -0.2), (2.16, -0.3), (1.4, -0.33), (0.7, -0.32), (0.4, -0.29)])
    rack(p, 0.45, "a", 0.025, "rack", "rack", 0.004, strut=True)
    rack(p, 1.55, "b", 0.025, "rack", "rack", -0.003, strut=True)
    for k, x in (("a", 0.45), ("b", 1.55)):
        up(p, f"post-shade-{k}", "rack", "rack2", 1.15, [(x + 0.012, 0.1, 0.05, 0.011, 0.012), (x + 0.013, 0.6, 0.094, 0.013, 0.013), (x + 0.012, 1.15, 0.142, 0.009, 0.012), (x + 0.01, 1.6, 0.181, 0.004, 0.008)], line=False, proud=(0.004, 0.004))
        up(p, f"strut-shade-{k}", "rack", "rack2", 1.07, [(x + 0.01, 0.1, 0.716, 0.013, 0.016), (x + 0.011, 0.45, 0.58, 0.015, 0.018), (x + 0.01, 0.8, 0.445, 0.011, 0.014), (x + 0.008, 1.1, 0.33, 0.004, 0.008)], line=False, proud=(0.004, 0.006))
    along(p, "rail", "rack", "rack", 1.2, [(0.475, 1.575, 0.166, 0.025, 0.025, 5), (0.85, 1.579, 0.167, 0.026, 0.025, 5), (1.2, 1.573, 0.166, 0.025, 0.025, 5), (1.525, 1.575, 0.166, 0.025, 0.025, 5)])
    along(p, "tie-front", "rack", "rack", 1.2, [(0.49, 0.025, -0.1, 0.025, 0.025, 5), (0.85, 0.027, -0.099, 0.025, 0.025, 5), (1.2, 0.024, -0.1, 0.026, 0.025, 5), (1.51, 0.025, -0.1, 0.025, 0.025, 5)])
    along(p, "tie-rear", "rack", "rack", 1.2, [(0.49, 0.025, 0.65, 0.025, 0.025, 5), (1.0, 0.027, 0.652, 0.026, 0.025, 5), (1.51, 0.025, 0.65, 0.025, 0.025, 5)])
    along(p, "tie-shade", "rack", "rack2", 1.25, [(0.9, 0.012, -0.1, 0.006, 0.02), (1.2, 0.014, -0.1, 0.012, 0.022), (1.49, 0.013, -0.1, 0.01, 0.02)], line=False, proud=(0, -0.008), views=(E_,))
    hide(p, E_, "strut-a", "strut-b", "strut-shade-a", "strut-shade-b", "tie-rear")
    hide(p, F_, "post-a", "runner-a", "strut-a", "post-shade-a", "strut-shade-a")
    hide(p, P_, "post-shade-a", "post-shade-b", "strut-shade-a", "strut-shade-b")
    for k in "ab":
        up(p, f"bearer-{k}", f"bearer-{k}", "wood", 1.5, [(0.05, 0.0, -0.09, 0.048, 0.098, 6), (0.052, 0.04, -0.088, 0.05, 0.1, 6), (0.049, 0.08, -0.09, 0.049, 0.099, 6)])
        up(p, f"bearer-touch-{k}", f"bearer-{k}", "wood2", 1.55, [(0.076, 0.008, -0.1, 0.018, 0.08, 3), (0.079, 0.04, -0.105, 0.019, 0.082, 3), (0.08, 0.07, -0.1, 0.012, 0.08, 3)], line=False, proud=(0.004, -0.008))
    hide(p, F_, "bearer-a", "bearer-touch-a")
    mark(p, "bearer-grain", "bearer-a", 1.6, [(0.012, 0.03, -0.19), (0.04, 0.045, -0.19), (0.07, 0.036, -0.19)], ink="pencil-wood")
    mark(p, "bearer-ring", "bearer-b", 1.6, [(0.02, 0.05, -0.19), (0.04, 0.062, -0.19), (0.06, 0.048, -0.19)], ink="pencil-wood")

    along(p, "glass", "window", "glass", 2, [(0.012, 0.0, 0.004, 1.236, 0.003, 10), (0.7, 0.003, 0.004, 1.24, 0.003, 10), (1.4, -0.002, 0.004, 1.237, 0.003, 10), (1.988, 0.0, 0.004, 1.236, 0.003, 10)], line=False, views=(E_,), solid=False, flow=0, cap=(0, 0))
    pane(p, "glass", "window", [(0.012, -1.236), (0.7, -1.233), (1.4, -1.238), (1.988, -1.236), (1.99, -0.3), (1.987, 0.5), (1.988, 1.236), (1.3, 1.24), (0.6, 1.235), (0.012, 1.237), (0.01, 0.4), (0.013, -0.5)],
         [[(0.52, -0.23), (1.48, -0.23), (1.48, 0.73), (0.52, 0.73)], [(1.52, -1.21), (1.96, -1.21), (1.96, -0.77), (1.52, -0.77)]], -0.012, -0.008)
    up(p, "reflection", "window", "sky", 2.1, [(0.452, -0.68, -0.017, 0.01, 0.004), (0.435, -0.3, -0.017, 0.05, 0.005), (0.375, 0.15, -0.017, 0.078, 0.005), (0.285, 0.6, -0.017, 0.07, 0.005), (0.2, 0.95, -0.017, 0.04, 0.005), (0.16, 1.16, -0.017, 0.01, 0.004)], line=False, views=(E_,), flow=2)
    up(p, "reflection-deep", "window", "deep", 2.12, [(1.875, 0.31, -0.017, 0.005, 0.004), (1.845, 0.42, -0.017, 0.016, 0.005), (1.785, 0.54, -0.017, 0.021, 0.005), (1.715, 0.64, -0.017, 0.014, 0.005), (1.665, 0.705, -0.017, 0.004, 0.004)], line=False, views=(E_,), flow=2)
    up(p, "bay-post", "rack", "rack2", 2.15, [(1.548, 0.2, 0.05, 0.027, 0.02, 4), (1.551, 0.42, 0.068, 0.028, 0.02, 4), (1.549, 0.64, 0.086, 0.027, 0.02, 4)], line=False, views=(E_,), solid=False)
    for name, ink, u, sway, levels in (("bar-v05", "rust2", 0.5, 0.004, (-1.21, -0.4, 0.4, 1.21)), ("bar-v10-low", "rust2", 1.0, -0.003, (-1.21, -0.9, -0.6, -0.285)), ("bar-v10-top", "rust", 1.0, 0.003, (0.785, 0.93, 1.08, 1.21)), ("bar-v15", "rust2", 1.5, -0.004, (-1.21, -0.5, 0.3, 1.21))):
        up(p, name, "window", ink, 2.3, [(u, levels[0], -0.012, 0.017, 0.0175, 4), (u + sway, levels[1], -0.012, 0.0185, 0.0175, 4), (u - sway, levels[2], -0.012, 0.0165, 0.0175, 4), (u, levels[3], -0.012, 0.0175, 0.0175, 4)], line=False, views=(E_,))
    for name, ink, v, sway, stops in (("bar-h05", "rust2", -0.75, 0.004, (0.04, 0.6, 1.3, 1.96)), ("bar-h10", "rust2", -0.25, -0.004, (0.04, 0.7, 1.4, 1.96)), ("bar-h15-left", "rust", 0.25, 0.003, (0.04, 0.2, 0.36, 0.485)),
                                     ("bar-h15-right", "rust2", 0.25, -0.003, (1.515, 1.66, 1.82, 1.96)), ("bar-h20", "rust", 0.75, 0.004, (0.04, 0.5, 1.2, 1.96))):
        along(p, name, "window", ink, 2.3, [(stops[0], v, -0.012, 0.017, 0.0175, 4), (stops[1], v + sway, -0.012, 0.0185, 0.0175, 4), (stops[2], v - sway, -0.012, 0.0165, 0.0175, 4), (stops[3], v, -0.012, 0.0175, 0.0175, 4)], line=False, views=(E_,), flow=0, cap=(0, 0))
    for k, (u0, u1, u2, v) in enumerate(((0.07, 0.25, 0.4, 0.28), (1.56, 1.72, 1.9, 0.278), (0.6, 0.95, 1.3, -0.72), (1.05, 1.25, 1.42, 0.78))):
        along(p, f"putty-{k}", "window", "putty", 2.35, [(u0, v, -0.008, 0.007, 0.005), (u1, v + 0.002, -0.008, 0.009, 0.006), (u2, v, -0.008, 0.007, 0.005)], line=False, views=(E_,), flow=0)
    for k, (u, v0, v1, v2) in enumerate(((0.529, -0.7, -0.52, -0.33), (1.471, 0.82, 0.98, 1.15))):
        up(p, f"putty-up-{k}", "window", "putty", 2.35, [(u, v0, -0.008, 0.007, 0.005), (u + 0.002, v1, -0.008, 0.009, 0.006), (u, v2, -0.008, 0.007, 0.005)], line=False, views=(E_,))
    for name, u, sway, views in (("jamb-left", 0.02, 0.004, (E_,)), ("jamb-right", 1.98, -0.003, (E_, F_))):
        up(p, name, "window", "rust", 2.4, [(u, -1.25, -0.01, 0.02, 0.02, 5), (u + sway, -0.4, -0.01, 0.0205, 0.02, 5), (u - sway, 0.5, -0.01, 0.0195, 0.02, 5), (u, 1.25, -0.01, 0.02, 0.02, 5)], views=views)
    for name, v, sway, views in (("sill", -1.23, 0.003, (E_,)), ("head", 1.23, -0.003, (E_, P_))):
        along(p, name, "window", "rust", 2.4, [(0.0, v, -0.01, 0.02, 0.02, 5), (0.7, v + sway, -0.01, 0.0205, 0.02, 5), (1.4, v - sway, -0.01, 0.0195, 0.02, 5), (2.0, v, -0.01, 0.02, 0.02, 5)], views=views, flow=0, cap=(0, 0))
    up(p, "jamb-shade", "window", "rust2", 2.5, [(1.985, -1.2, -0.022, 0.012, 0.008), (1.984, -0.7, -0.022, 0.014, 0.009), (1.986, -0.2, -0.022, 0.011, 0.008), (1.99, 0.25, -0.022, 0.005, 0.006)], line=False, proud=(0, -0.006), views=(E_, F_))
    along(p, "sill-shade", "window", "rust2", 2.5, [(1.05, -1.236, -0.022, 0.005, 0.008), (1.4, -1.237, -0.022, 0.011, 0.009), (1.75, -1.238, -0.022, 0.014, 0.009), (1.975, -1.237, -0.022, 0.012, 0.008)], line=False, proud=(0, -0.006), views=(E_,))
    along(p, "corner-pool", "window", "pit", 2.55, [(1.88, -1.24, -0.03, 0.004, 0.005), (1.94, -1.241, -0.03, 0.008, 0.006), (1.985, -1.238, -0.03, 0.007, 0.005)], line=False, proud=(0, -0.004), views=(E_,), flow=0)
    along(p, "sill-scrape", "window", "bare", 2.55, [(0.28, -1.226, -0.03, 0.004, 0.004), (0.42, -1.224, -0.03, 0.007, 0.005), (0.56, -1.227, -0.03, 0.004, 0.004)], line=False, proud=(0, -0.003), views=(E_,), flow=0)
    for k, (u, v) in enumerate(((1.5, -0.75), (1.0, -0.75), (1.5, -0.25))):
        p.dot(f"pit-{k}", "window", (u + 0.003, v - 0.004, -0.03), 0.012, "sepia", RUST, .5, 2.55, views=(E_,))
    for k, (root, tip, v, views) in enumerate(((0.0, -0.05, -0.9, (E_, P_)), (0.0, -0.09, 0.0, (E_, P_)), (0.0, -0.09, 0.9, (E_, P_)), (2.0, 2.09, -0.9, ALL), (2.0, 2.09, 0.0, ALL), (2.0, 2.09, 0.9, ALL))):
        along(p, f"lug-{k}", "window", "rust2", 2.6, sorted([(root, v, -0.013, 0.014, 0.0075, 3), ((root + tip) / 2, v + 0.002, -0.013, 0.016, 0.0075, 3), (tip, v, -0.013, 0.021, 0.0075, 3)]), line=False, views=views, flow=0, cap=(0.002, 0.002))
    p.dot("lug-burn", "window", (-0.048, -0.9, -0.022), 0.011, "sepia", RUST, .5, 2.65, views=(E_,))
    for k, (u, v) in enumerate(((-0.06, 0.012), (2.062, 0.91), (2.058, -0.888))):
        p.dot(f"mortar-{k}", "window", (u, v, -0.022), 0.016, "paper", RUST, .95, 2.65, views=(E_,), squash=(0.8, 1))
    mark(p, "crack", "window", 2.7, [(0.08, 0.82, -0.002), (0.25, 0.97, -0.002), (0.33, 1.08, -0.002), (0.47, 1.2, -0.002)])
    mark(p, "crack-branch", "window", 2.7, [(0.25, 0.97, -0.002), (0.2, 1.1, -0.002), (0.22, 1.2, -0.002)])
    mark(p, "crack-twig", "window", 2.7, [(0.33, 1.08, -0.002), (0.38, 1.03, -0.002), (0.43, 1.01, -0.002)])
    mark(p, "sill-weld", "window", 2.7, [(0.99, -1.25, -0.03), (1.0, -1.23, -0.03), (1.012, -1.212, -0.03)])
    mark(p, "head-weld", "window", 2.7, [(0.49, 1.25, -0.03), (0.5, 1.23, -0.03), (0.511, 1.212, -0.03)])

    along(p, "vent-glass", "vent", "glass", 3, [(0.007, 0.0, 0.009, 0.484, 0.003, 10), (0.5, 0.002, 0.009, 0.486, 0.003, 10), (0.977, 0.0, 0.009, 0.484, 0.003, 10)], line=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "vent-cross", "vent", "rust2", 3.05, [(0.03, 0.0, 0.0, 0.015, 0.015, 4), (0.35, 0.003, 0.0, 0.016, 0.015, 4), (0.7, -0.002, 0.0, 0.0145, 0.015, 4), (0.954, 0.0, 0.0, 0.015, 0.015, 4)], line=False, views=(E_,), flow=0, cap=(0, 0))
    up(p, "vent-upright", "vent", "rust2", 3.05, [(0.492, -0.462, 0.0, 0.015, 0.015, 4), (0.495, -0.1, 0.0, 0.016, 0.015, 4), (0.49, 0.25, 0.0, 0.0145, 0.015, 4), (0.492, 0.462, 0.0, 0.015, 0.015, 4)], line=False, views=(E_,))
    for name, u, sway, views in (("vent-stile-left", 0.015, 0.003, (E_,)), ("vent-stile-right", 0.969, -0.003, (E_, F_))):
        up(p, name, "vent", "rust", 3.1, [(u, -0.492, 0.0, 0.015, 0.015, 5), (u + sway, -0.1, 0.0, 0.0155, 0.015, 5), (u - sway, 0.25, 0.0, 0.0148, 0.015, 5), (u, 0.492, 0.0, 0.015, 0.015, 5)], views=views)
    for name, v, sway, views in (("vent-rail-bottom", -0.477, 0.003, (E_,)), ("vent-rail-top", 0.477, -0.003, (E_, P_))):
        along(p, name, "vent", "rust", 3.1, [(0.0, v, 0.0, 0.015, 0.015, 5), (0.35, v + sway, 0.0, 0.0155, 0.015, 5), (0.7, v - sway, 0.0, 0.0148, 0.015, 5), (0.984, v, 0.0, 0.015, 0.015, 5)], views=views, flow=0, cap=(0, 0))
    up(p, "vent-shade", "vent", "rust2", 3.2, [(0.972, -0.47, -0.015, 0.01, 0.006), (0.971, -0.25, -0.015, 0.012, 0.007), (0.973, 0.0, -0.015, 0.009, 0.006), (0.976, 0.2, -0.015, 0.004, 0.005)], line=False, proud=(0, -0.004), views=(E_, F_))
    along(p, "vent-rail-shade", "vent", "rust2", 3.2, [(0.5, -0.481, -0.015, 0.004, 0.005), (0.72, -0.482, -0.015, 0.01, 0.007), (0.96, -0.481, -0.015, 0.011, 0.006)], line=False, proud=(0, -0.004), views=(E_,), flow=0)
    for k, u in enumerate((0.0, 0.984)):
        p.dot(f"pin-{k}", "vent", (u, 0.0, 0.0), 0.012, "sepia", RUST, .5, 3.25, views=(E_,))
    along(p, "latch", "latch", "pit", 3.02, [(-0.01, 0.0, -0.002, 0.01, 0.007), (0.04, 0.001, -0.002, 0.009, 0.007), (0.085, 0.0, -0.002, 0.013, 0.008)], line=False, views=(E_, F_), flow=0, cap=(0.004, 0.004))


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.2, 0.0), (0.5, 0.014), (1.5, 0.006), (2.2, 0.0), (2.28, -0.03), (1.2, -0.055), (0.2, -0.048), (-0.16, -0.03)])
    s.ground(F_, "ground", ROOT, [(-0.28, 0.0), (0.3, 0.014), (0.86, 0.0), (0.93, -0.03), (0.3, -0.055), (-0.24, -0.035)])
    s.ground(P_, "ground", ROOT, [(0.35, -0.23), (1.2, -0.25), (2.12, -0.21), (2.15, 0.35), (2.17, 0.78), (2.26, 0.45), (2.28, -0.22), (2.1, -0.33), (1.1, -0.35), (0.4, -0.3)])
    rack(p, 0.45, "a", 0.026, "rack", "rack2", 0.006)
    rack(p, 1.55, "b", 0.026, "rack", "rack2", -0.005)
    along(p, "rail", "rack", "rack2", 1.2, [(0.475, 1.575, 0.166, 0.025, 0.025, 4), (1.0, 1.581, 0.168, 0.027, 0.025, 4), (1.525, 1.575, 0.166, 0.025, 0.025, 4)], line=False)
    along(p, "tie-front", "rack", "rack", 1.2, [(0.49, 0.026, -0.1, 0.026, 0.026, 4), (1.0, 0.029, -0.098, 0.027, 0.026, 4), (1.51, 0.026, -0.1, 0.026, 0.026, 4)])
    along(p, "tie-rear", "rack", "rack2", 1.2, [(0.49, 0.026, 0.65, 0.026, 0.026, 4), (1.0, 0.028, 0.653, 0.027, 0.026, 4), (1.51, 0.026, 0.65, 0.026, 0.026, 4)], line=False)
    hide(p, E_, "strut-a", "strut-b", "tie-rear")
    hide(p, F_, "post-a", "runner-a", "strut-a")
    for k in "ab":
        up(p, f"bearer-{k}", f"bearer-{k}", "wood", 1.5, [(0.05, 0.0, -0.09, 0.047, 0.097, 5), (0.053, 0.04, -0.087, 0.05, 0.1, 5), (0.05, 0.08, -0.09, 0.048, 0.098, 5)])
    up(p, "bearer-touch", "bearer-b", "wood2", 1.55, [(0.074, 0.008, -0.1, 0.02, 0.08, 3), (0.078, 0.04, -0.105, 0.022, 0.084, 3), (0.08, 0.072, -0.1, 0.014, 0.08, 3)], line=False, proud=(0.008, -0.012))
    hide(p, F_, "bearer-a")

    along(p, "glass", "window", "glass", 2, [(0.012, 0.0, 0.004, 1.235, 0.003, 9), (1.0, 0.004, 0.004, 1.24, 0.003, 9), (1.988, 0.0, 0.004, 1.235, 0.003, 9)], line=False, views=(E_,), solid=False, flow=0, cap=(0, 0))
    pane(p, "glass", "window", [(0.012, -1.235), (1.0, -1.231), (1.988, -1.236), (1.991, 0.1), (1.988, 1.235), (0.9, 1.24), (0.012, 1.236), (0.009, 0.0)],
         [[(0.52, -0.23), (1.48, -0.23), (1.48, 0.73), (0.52, 0.73)], [(1.52, -1.21), (1.96, -1.21), (1.96, -0.77), (1.52, -0.77)]], -0.013, -0.008)
    up(p, "reflection", "window", "sky", 2.1, [(0.445, -0.66, -0.019, 0.012, 0.005), (0.415, -0.15, -0.019, 0.06, 0.006), (0.31, 0.5, -0.019, 0.085, 0.006), (0.2, 0.98, -0.019, 0.045, 0.006), (0.155, 1.16, -0.019, 0.012, 0.005)], line=False, views=(E_,), flow=2)
    up(p, "bay-post", "rack", "rack2", 2.15, [(1.55, 0.2, 0.05, 0.03, 0.02, 4), (1.553, 0.42, 0.068, 0.031, 0.02, 4), (1.55, 0.64, 0.086, 0.03, 0.02, 4)], line=False, views=(E_,), solid=False)
    for name, ink, u, sway, levels in (("bar-v05", "rust2", 0.5, 0.006, (-1.21, 0.1, 1.21)), ("bar-v10-low", "rust2", 1.0, -0.004, (-1.21, -0.7, -0.285)), ("bar-v10-top", "rust", 1.0, 0.004, (0.785, 1.0, 1.21)), ("bar-v15", "rust2", 1.5, -0.006, (-1.21, -0.2, 1.21))):
        up(p, name, "window", ink, 2.3, [(u, levels[0], -0.012, 0.0175, 0.0175, 3), (u + sway, levels[1], -0.012, 0.019, 0.0175, 3), (u, levels[2], -0.012, 0.0175, 0.0175, 3)], line=False, views=(E_,))
    for name, ink, v, sway, stops in (("bar-h05", "rust2", -0.75, 0.006, (0.04, 0.9, 1.96)), ("bar-h10", "rust2", -0.25, -0.005, (0.04, 1.1, 1.96)), ("bar-h15-left", "rust", 0.25, 0.004, (0.04, 0.27, 0.485)),
                                     ("bar-h15-right", "rust2", 0.25, -0.004, (1.515, 1.74, 1.96)), ("bar-h20", "rust", 0.75, 0.006, (0.04, 0.8, 1.96))):
        along(p, name, "window", ink, 2.3, [(stops[0], v, -0.012, 0.0175, 0.0175, 3), (stops[1], v + sway, -0.012, 0.019, 0.0175, 3), (stops[2], v, -0.012, 0.0175, 0.0175, 3)], line=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "putty-0", "window", "putty", 2.35, [(0.08, 0.288, -0.008, 0.013, 0.006), (0.26, 0.291, -0.008, 0.016, 0.007), (0.42, 0.288, -0.008, 0.013, 0.006)], line=False, views=(E_,), flow=0)
    along(p, "putty-1", "window", "putty", 2.35, [(0.62, -0.712, -0.008, 0.013, 0.006), (0.95, -0.709, -0.008, 0.016, 0.007), (1.3, -0.712, -0.008, 0.013, 0.006)], line=False, views=(E_,), flow=0)
    for name, u, sway, views in (("jamb-left", 0.02, 0.006, (E_,)), ("jamb-right", 1.98, -0.005, (E_, F_))):
        up(p, name, "window", "rust", 2.4, [(u, -1.25, -0.01, 0.02, 0.02, 4), (u + sway, 0.15, -0.01, 0.021, 0.02, 4), (u, 1.25, -0.01, 0.02, 0.02, 4)], views=views)
    for name, v, sway, views in (("sill", -1.23, 0.004, (E_,)), ("head", 1.23, -0.005, (E_, P_))):
        along(p, name, "window", "rust", 2.4, [(0.0, v, -0.01, 0.02, 0.02, 4), (1.1, v + sway, -0.01, 0.021, 0.02, 4), (2.0, v, -0.01, 0.02, 0.02, 4)], views=views, flow=0, cap=(0, 0))
    up(p, "jamb-shade", "window", "rust2", 2.5, [(1.982, -1.2, -0.024, 0.016, 0.009), (1.98, -0.6, -0.024, 0.019, 0.01), (1.985, 0.0, -0.024, 0.012, 0.009), (1.99, 0.35, -0.024, 0.005, 0.006)], line=False, proud=(0, -0.01), views=(E_, F_))
    along(p, "sill-shade", "window", "rust2", 2.5, [(1.1, -1.234, -0.024, 0.006, 0.009), (1.55, -1.236, -0.024, 0.016, 0.01), (1.97, -1.235, -0.024, 0.017, 0.009)], line=False, proud=(0, -0.01), views=(E_,))
    p.dot("corner-pool", "window", (1.955, -1.215, -0.034), 0.022, "sepia", RUST, .5, 2.55, views=(E_,), squash=(0.7, 1))
    for k, (root, tip, v, views) in enumerate(((0.0, -0.05, -0.9, (E_, P_)), (0.0, -0.09, 0.0, (E_, P_)), (0.0, -0.09, 0.9, (E_, P_)), (2.0, 2.09, -0.9, ALL), (2.0, 2.09, 0.0, ALL), (2.0, 2.09, 0.9, ALL))):
        along(p, f"lug-{k}", "window", "rust2", 2.6, sorted([(root, v, -0.013, 0.016, 0.015, 3), (tip, v + 0.003, -0.013, 0.021, 0.015, 3)]), line=False, views=views, flow=0, cap=(0.003, 0.003))
    p.dot("mortar", "window", (2.06, 0.912, -0.03), 0.024, "paper", RUST, .95, 2.65, views=(E_,), squash=(0.8, 1))
    mark(p, "crack", "window", 2.7, [(0.08, 0.82, -0.002), (0.27, 0.99, -0.002), (0.33, 1.09, -0.002), (0.47, 1.2, -0.002)])
    mark(p, "crack-branch", "window", 2.7, [(0.27, 0.99, -0.002), (0.21, 1.1, -0.002), (0.23, 1.2, -0.002)])

    along(p, "vent-glass", "vent", "glass", 3, [(0.007, 0.0, 0.009, 0.484, 0.003, 9), (0.977, 0.0, 0.009, 0.484, 0.003, 9)], line=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "vent-cross", "vent", "rust2", 3.05, [(0.03, 0.0, 0.0, 0.015, 0.015, 3), (0.5, 0.004, 0.0, 0.0165, 0.015, 3), (0.954, 0.0, 0.0, 0.015, 0.015, 3)], line=False, views=(E_,), flow=0, cap=(0, 0))
    up(p, "vent-upright", "vent", "rust2", 3.05, [(0.492, -0.462, 0.0, 0.015, 0.015, 3), (0.496, 0.0, 0.0, 0.0165, 0.015, 3), (0.492, 0.462, 0.0, 0.015, 0.015, 3)], line=False, views=(E_,))
    up(p, "vent-stile-left", "vent", "rust", 3.1, [(0.015, -0.492, 0.0, 0.015, 0.015, 4), (0.019, 0.0, 0.0, 0.016, 0.015, 4), (0.015, 0.492, 0.0, 0.015, 0.015, 4)], views=(E_,))
    up(p, "vent-stile-right", "vent", "rust2", 3.1, [(0.969, -0.492, 0.0, 0.016, 0.015, 4), (0.965, 0.0, 0.0, 0.018, 0.015, 4), (0.969, 0.492, 0.0, 0.016, 0.015, 4)], line=False, views=(E_, F_))
    along(p, "vent-rail-bottom", "vent", "rust2", 3.1, [(0.0, -0.477, 0.0, 0.016, 0.015, 4), (0.5, -0.473, 0.0, 0.018, 0.015, 4), (0.984, -0.477, 0.0, 0.016, 0.015, 4)], line=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "vent-rail-top", "vent", "rust", 3.1, [(0.0, 0.477, 0.0, 0.015, 0.015, 4), (0.5, 0.481, 0.0, 0.016, 0.015, 4), (0.984, 0.477, 0.0, 0.015, 0.015, 4)], views=(E_, P_), flow=0, cap=(0, 0))
    along(p, "latch", "latch", "pit", 3.02, [(-0.01, 0.0, -0.002, 0.015, 0.008), (0.085, 0.0, -0.002, 0.016, 0.008)], line=False, views=(E_, F_), flow=0, cap=(0.005, 0.005))


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.2, 0.0), (0.6, 0.03), (1.6, 0.01), (2.2, 0.0), (2.32, -0.06), (1.3, -0.11), (0.2, -0.09), (-0.14, -0.06)])
    s.ground(F_, "ground", ROOT, [(-0.3, 0.0), (0.3, 0.03), (0.86, 0.0), (0.95, -0.06), (0.3, -0.11), (-0.24, -0.07)])
    s.ground(P_, "ground", ROOT, [(0.3, -0.24), (1.4, -0.27), (2.15, -0.22), (2.2, 0.3), (2.24, 0.75), (2.36, 0.4), (2.38, -0.26), (2.1, -0.4), (1.0, -0.42), (0.36, -0.36)])
    rack(p, 0.45, "a", 0.03, "rack", "rack2", 0.008)
    rack(p, 1.55, "b", 0.03, "rack", "rack2", -0.007)
    along(p, "rail", "rack", "rack2", 1.2, [(0.48, 1.575, 0.166, 0.03, 0.03, 4), (1.0, 1.583, 0.168, 0.031, 0.03, 4), (1.52, 1.575, 0.166, 0.03, 0.03, 4)], line=False)
    along(p, "tie", "rack", "rack2", 1.2, [(0.48, 0.03, 0.65, 0.03, 0.03, 4), (1.0, 0.034, 0.652, 0.03, 0.03, 4), (1.52, 0.03, 0.65, 0.03, 0.03, 4)], line=False)
    hide(p, E_, "strut-a", "strut-b")
    hide(p, F_, "post-a", "runner-a", "strut-a", "rail", "tie")
    for k in "ab":
        up(p, f"bearer-{k}", f"bearer-{k}", "wood2", 1.5, [(0.05, 0.0, -0.09, 0.047, 0.097, 4), (0.054, 0.04, -0.086, 0.05, 0.1, 4), (0.05, 0.08, -0.09, 0.047, 0.097, 4)], line=False)
    hide(p, F_, "bearer-a")
    along(p, "glass", "window", "glass", 2, [(0.01, 0.0, 0.004, 1.237, 0.004, 8), (1.1, 0.005, 0.004, 1.241, 0.004, 8), (1.99, 0.0, 0.004, 1.237, 0.004, 8)], line=False, views=(E_,), solid=False, flow=0, cap=(0, 0))
    pane(p, "glass", "window", [(0.03, -1.22), (1.0, -1.215), (1.97, -1.22), (1.972, 0.1), (1.968, 1.22), (0.9, 1.224), (0.03, 1.218), (0.027, 0.0)], [[(0.53, -0.22), (1.47, -0.22), (1.47, 0.72), (0.53, 0.72)], [(1.53, -1.2), (1.95, -1.2), (1.95, -0.78), (1.53, -0.78)]], -0.014, -0.006)
    up(p, "reflection", "window", "sky", 2.1, [(0.44, -0.62, -0.022, 0.015, 0.006), (0.4, -0.1, -0.022, 0.07, 0.008), (0.29, 0.5, -0.022, 0.095, 0.008), (0.19, 0.95, -0.022, 0.05, 0.008), (0.15, 1.14, -0.022, 0.015, 0.006)], line=False, views=(E_,), flow=2)
    up(p, "bay-post", "rack", "rack2", 2.15, [(1.56, 0.21, 0.05, 0.034, 0.02, 3), (1.564, 0.42, 0.068, 0.036, 0.02, 3), (1.56, 0.63, 0.086, 0.034, 0.02, 3)], line=False, views=(E_,), solid=False)
    for name, ink, u, sway, lo, hi in (("bar-v05", "rust2", 0.5, 0.008, -1.2, 1.2), ("bar-v10-low", "rust2", 1.0, -0.006, -1.2, -0.29), ("bar-v10-top", "rust", 1.0, 0.005, 0.79, 1.2), ("bar-v15", "rust2", 1.5, -0.008, -1.2, 1.2)):
        up(p, name, "window", ink, 2.3, [(u, lo, -0.01, 0.028, 0.025, 3), (u + sway, lo * 0.45 + hi * 0.55, -0.01, 0.031, 0.025, 3), (u, hi, -0.01, 0.028, 0.025, 3)], line=False, views=(E_,))
    for name, ink, v, sway, lo, hi in (("bar-h05", "rust2", -0.75, 0.008, 0.05, 1.95), ("bar-h10", "rust2", -0.25, -0.007, 0.05, 1.95), ("bar-h15-left", "rust", 0.25, 0.005, 0.05, 0.47), ("bar-h15-right", "rust2", 0.25, -0.005, 1.53, 1.95), ("bar-h20", "rust", 0.75, 0.008, 0.05, 1.95)):
        along(p, name, "window", ink, 2.3, [(lo, v, -0.01, 0.028, 0.025, 3), (lo * 0.55 + hi * 0.45, v + sway, -0.01, 0.031, 0.025, 3), (hi, v, -0.01, 0.028, 0.025, 3)], line=False, views=(E_,), flow=0, cap=(0, 0))
    up(p, "jamb-left", "window", "rust", 2.4, [(0.03, -1.25, -0.01, 0.03, 0.03, 4), (0.038, 0.2, -0.01, 0.032, 0.03, 4), (0.03, 1.25, -0.01, 0.03, 0.03, 4)], views=(E_,))
    up(p, "jamb-right", "window", "rust2", 2.4, [(1.97, -1.25, -0.01, 0.03, 0.03, 4), (1.963, -0.1, -0.01, 0.033, 0.03, 4), (1.97, 1.25, -0.01, 0.03, 0.03, 4)], line=False, views=(E_,))
    up(p, "jamb-right", "window", "rust", 2.4, [(1.97, -1.25, -0.01, 0.03, 0.03, 4), (1.963, -0.1, -0.01, 0.033, 0.03, 4), (1.97, 1.25, -0.01, 0.03, 0.03, 4)], views=(F_,), solid=False)
    along(p, "sill", "window", "rust2", 2.45, [(0.0, -1.22, -0.01, 0.03, 0.03, 4), (1.1, -1.213, -0.01, 0.033, 0.03, 4), (2.0, -1.22, -0.01, 0.03, 0.03, 4)], line=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "head", "window", "rust", 2.45, [(0.0, 1.22, -0.01, 0.03, 0.03, 4), (0.9, 1.226, -0.01, 0.031, 0.03, 4), (2.0, 1.22, -0.01, 0.03, 0.03, 4)], views=(E_, P_), flow=0, cap=(0, 0))
    up(p, "corner", "window", "pit", 2.5, [(1.955, -1.18, -0.04, 0.012, 0.01), (1.945, -1.08, -0.04, 0.03, 0.013), (1.94, -0.9, -0.04, 0.036, 0.014), (1.95, -0.7, -0.04, 0.026, 0.013), (1.962, -0.5, -0.04, 0.008, 0.009)], line=False, proud=(0, -0.01), views=(E_, F_), flow=2)
    for k, (root, tip, v, views) in enumerate(((0.0, -0.05, -0.9, (E_,)), (0.0, -0.09, 0.0, (E_, P_)), (0.0, -0.09, 0.9, (E_,)), (2.0, 2.09, -0.9, (E_, F_)), (2.0, 2.09, 0.0, ALL), (2.0, 2.09, 0.9, (E_, F_)))):
        along(p, f"lug-{k}", "window", "rust2", 2.6, sorted([(root, v, -0.012, 0.028, 0.025, 3), (tip, v + 0.004, -0.012, 0.031, 0.025, 3)]), line=False, views=views, flow=0, cap=(0.004, 0.004))
    along(p, "vent-glass", "vent", "glass", 3, [(0.02, 0.0, 0.009, 0.47, 0.004, 8), (0.964, 0.0, 0.009, 0.47, 0.004, 8)], line=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "vent-cross", "vent", "rust", 3.05, [(0.06, 0.0, 0.0, 0.028, 0.02, 3), (0.5, 0.006, 0.0, 0.03, 0.02, 3), (0.924, 0.0, 0.0, 0.028, 0.02, 3)], line=False, views=(E_,), flow=0, cap=(0, 0))
    up(p, "vent-upright", "vent", "rust", 3.05, [(0.492, -0.43, 0.0, 0.028, 0.02, 3), (0.498, 0.0, 0.0, 0.03, 0.02, 3), (0.492, 0.43, 0.0, 0.028, 0.02, 3)], line=False, views=(E_,))
    for name, u, sway, views in (("vent-stile-left", 0.032, 0.005, (E_,)), ("vent-stile-right", 0.952, -0.005, (E_, F_))):
        up(p, name, "vent", "rust2", 3.1, [(u, -0.49, 0.0, 0.032, 0.03, 3), (u + sway, 0.05, 0.0, 0.035, 0.03, 3), (u, 0.49, 0.0, 0.032, 0.03, 3)], line=False, views=views)
    for name, v, sway, views in (("vent-rail-bottom", -0.46, 0.005, (E_,)), ("vent-rail-top", 0.46, -0.004, (E_, P_))):
        along(p, name, "vent", "rust2", 3.1, [(0.0, v, 0.0, 0.032, 0.03, 3), (0.45, v + sway, 0.0, 0.035, 0.03, 3), (0.984, v, 0.0, 0.032, 0.03, 3)], line=False, views=views, flow=0, cap=(0, 0))


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.3, 0.0), (1.0, 0.05), (2.3, 0.0), (2.5, -0.13), (1.0, -0.2), (-0.2, -0.15)])
    s.ground(F_, "ground", ROOT, [(-0.4, 0.0), (0.3, 0.05), (0.9, 0.0), (1.05, -0.13), (0.3, -0.2), (-0.3, -0.14)])
    s.ground(P_, "ground", ROOT, [(0.4, -0.3), (2.15, -0.28), (2.2, 0.75), (2.5, 0.3), (2.45, -0.4), (1.2, -0.52)])
    for k, x in (("a", 0.475), ("b", 1.525)):
        across(p, f"runner-{k}", "rack", "rack2", 1, [(x, 0.075, -0.2, 0.075, 0.075, 3), (x + 0.01, 0.078, 0.3, 0.078, 0.075, 3), (x, 0.075, 0.8, 0.075, 0.075, 3)], line=False)
        up(p, f"post-{k}", "rack", "rack", 1.1, [(x, 0.14, 0.06, 0.05, 0.05), (x, 1.1, 0.135, 0.055, 0.052), (x, 2.15, 0.205, 0.05, 0.05)], line=False, views=(F_, P_) if k == "b" else (P_,))
        up(p, f"strut-{k}", "rack", "rack2", 1.05, [(x, 0.14, 0.69, 0.05, 0.055), (x, 0.8, 0.47, 0.054, 0.058), (x, 1.5, 0.25, 0.05, 0.05)], line=False, views=(F_, P_) if k == "b" else (P_,))
    hide(p, F_, "runner-a")
    along(p, "tie", "rack", "rack2", 1.2, [(0.5, 0.06, 0.62, 0.06, 0.06, 3), (1.0, 0.065, 0.625, 0.062, 0.06, 3), (1.5, 0.06, 0.62, 0.06, 0.06, 3)], line=False, views=(P_,))
    sheet = [(0.0, 0.0, -0.01, 1.243, 0.035, 6), (1.1, 0.008, -0.01, 1.25, 0.037, 6), (2.0, 0.0, -0.01, 1.243, 0.035, 6)]
    along(p, "glass", "window", "glass", 2, sheet, views=(E_,), solid=False, flow=0, cap=(0, 0))
    pane(p, "glass", "window", [(0.05, -1.2), (1.95, -1.2), (1.955, 0.1), (1.95, 1.2), (0.05, 1.2), (0.045, 0.0)], [], -0.018, -0.002)
    up(p, "jamb-left", "window", "rust", 2.4, [(0.06, -1.25, -0.01, 0.06, 0.0375, 3), (0.07, 0.2, -0.01, 0.064, 0.0375, 3), (0.06, 1.25, -0.01, 0.06, 0.0375, 3)], line=False, views=(E_,))
    right = [(1.94, -1.25, -0.01, 0.06, 0.0375, 3), (1.93, -0.1, -0.01, 0.065, 0.0375, 3), (1.94, 1.25, -0.01, 0.06, 0.0375, 3)]
    up(p, "jamb-right", "window", "rust2", 2.4, right, line=False, views=(E_,))
    up(p, "jamb-right", "window", "rust", 2.4, right, views=(F_,), solid=False)
    along(p, "sill", "window", "rust2", 2.45, [(0.0, -1.19, -0.01, 0.06, 0.0375, 3), (1.1, -1.18, -0.01, 0.066, 0.0375, 3), (2.0, -1.19, -0.01, 0.06, 0.0375, 3)], line=False, views=(E_,), flow=0, cap=(0, 0))
    top = [(0.0, 1.19, -0.01, 0.06, 0.0375, 3), (0.9, 1.2, -0.01, 0.062, 0.0375, 3), (2.0, 1.19, -0.01, 0.06, 0.0375, 3)]
    along(p, "head", "window", "rust", 2.45, top, line=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "head", "window", "rust", 2.45, top, views=(P_,), solid=False, flow=0, cap=(0, 0))
    up(p, "bar-low", "window", "rust2", 2.3, [(1.0, -1.14, -0.01, 0.05, 0.03), (1.012, -0.75, -0.01, 0.056, 0.03), (1.0, -0.3, -0.01, 0.05, 0.03)], line=False, views=(E_,))
    up(p, "bar-top", "window", "rust", 2.3, [(1.0, 0.8, -0.01, 0.05, 0.03), (0.99, 0.97, -0.01, 0.055, 0.03), (1.0, 1.14, -0.01, 0.05, 0.03)], line=False, views=(E_,))
    along(p, "bar-h10", "window", "rust2", 2.3, [(0.1, -0.25, -0.01, 0.05, 0.03), (1.1, -0.238, -0.01, 0.056, 0.03), (1.9, -0.25, -0.01, 0.05, 0.03)], line=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "bar-h20", "window", "rust", 2.3, [(0.1, 0.75, -0.01, 0.05, 0.03), (0.9, 0.762, -0.01, 0.055, 0.03), (1.9, 0.75, -0.01, 0.05, 0.03)], line=False, views=(E_,), flow=0, cap=(0, 0))
    up(p, "drop", "window", "pit", 2.5, [(1.84, -1.1, -0.05, 0.02, 0.018), (1.8, -0.98, -0.05, 0.07, 0.024), (1.79, -0.82, -0.05, 0.085, 0.025), (1.83, -0.66, -0.05, 0.055, 0.022), (1.87, -0.52, -0.05, 0.015, 0.015)], line=False, proud=(0, -0.025), views=(E_, F_), flow=2)
    for k, (root, tip, views) in enumerate(((0.0, -0.09, (E_, P_)), (2.0, 2.09, ALL))):
        along(p, f"lug-{k}", "window", "rust2", 2.6, sorted([(root, 0.0, -0.012, 0.06, 0.03), (tip, 0.01, -0.012, 0.065, 0.03)]), line=False, views=views, flow=0, cap=(0.006, 0.006))
    along(p, "vent-glass", "vent", "glass", 3, [(0.03, 0.0, 0.0, 0.46, 0.008, 6), (0.5, 0.006, 0.0, 0.465, 0.008, 6), (0.954, 0.0, 0.0, 0.46, 0.008, 6)], line=False, views=(E_,), flow=0, cap=(0, 0))
    for name, ink, u, sway, views in (("vent-stile-left", "rust", 0.06, 0.008, (E_,)), ("vent-stile-right", "rust2", 0.924, -0.008, (E_, F_))):
        up(p, name, "vent", ink, 3.1, [(u, -0.49, 0.0, 0.06, 0.035, 3), (u + sway, 0.05, 0.0, 0.066, 0.035, 3), (u, 0.49, 0.0, 0.06, 0.035, 3)], line=False, views=views)
    for name, ink, v, sway, views in (("vent-rail-bottom", "rust2", -0.43, 0.008, (E_,)), ("vent-rail-top", "rust", 0.43, -0.006, (E_, P_))):
        along(p, name, "vent", ink, 3.1, [(0.0, v, 0.0, 0.06, 0.035, 3), (0.45, v + sway, 0.0, 0.066, 0.035, 3), (0.984, v, 0.0, 0.06, 0.035, 3)], line=False, views=views, flow=0, cap=(0, 0))


def words(*pairs):
    return [tuple(pair) for pair in pairs]


SHEETS = [
    (50, s50,
     words(("The window as it leans in the rack, putty side to the viewer, painted wet: twenty bays of bare paper behind sienna bars, the frame a pale rust wash in pencil that turns dark down the right jamb and along the sill and pools sepia in the corner; "
            "one pale and one slim deep ultramarine reflection lie on the glass, ochre putty remnants along a few bars; the vent in the middle has its own pencilled frame and a dark cross; the rack is a cool grey stroke behind the glass, the bearers ochre.",
            "Das Fenster, wie es im Bock lehnt, die Kittseite zum Betrachter, nass gemalt: zwanzig Felder aus blankem Papier hinter Sprossen in Siena, der Rahmen eine helle Rostlavierung in Bleistift, "
            "die am rechten Schenkel und an der Sohle dunkel wird und sich in der Ecke in Sepia sammelt; eine helle und eine schmale tiefe Spiegelung in Ultramarin liegen auf dem Glas, ockerfarbene Kittreste an einigen Sprossen; "
            "der Flügel in der Mitte hat seinen eigenen Rahmen in Bleistift und ein dunkles Kreuz; der Bock ist ein kühler grauer Strich hinter dem Glas, die Kanthölzer sind ocker."),
           ("Window 2.00 x 2.50 m with lugs to 2.18 m, leaning 5 degrees, 2.65 m high on rack and bearers. Frame 40 mm, bars 35 mm and vent members 30 mm at true width; putty remnants are painted 16 mm instead of 10 mm, lugs 15 mm thick instead of 8 mm, pencil 6 mm.",
            "Fenster 2,00 x 2,50 m, mit Laschen 2,18 m, 5 Grad geneigt, 2,65 m hoch auf Bock und Kanthölzern. Rahmen 40 mm, Sprossen 35 mm und Flügelstäbe 30 mm in wahrer Breite; Kittreste sind 16 mm gemalt statt 10 mm, Laschen 15 mm dick statt 8 mm, Bleistift 6 mm."),
           ("The fourteen fixed panes are one sheet of paper under the bars; angle and T sections are plain soft bars; six putty strokes stand for 34 remnants; the empty bay is the rack post painted dark and clear instead of veiled; the crack is three pencil strokes.",
            "Die vierzehn festen Scheiben sind ein Blatt Papier unter den Sprossen; Winkel- und T-Profile sind schlichte weiche Stäbe; sechs Kittstriche stehen für 34 Reste; "
            "das leere Feld ist der Bockpfosten, dunkel und klar gemalt statt verschleiert; der Sprung sind drei Bleistiftstriche."),
           ("Weather stops, the notched flange round the vent, root radii, the latch stud and knob, the putty fillets of the vent.", "Wetterschenkel, der ausgeklinkte Flansch um den Flügel, Ausrundungen, Bolzen und Knopf des Riegels, die Kittfasen des Flügels.")),
     words(("About ninety soft bodies: two trestles with runner, post and strut, rail and two ties, two bearers, the frame of four members, nine bar pieces, a glass sheet of paper with the vent opening and the empty bay cut out, "
            "six fishtail lugs, the vent as frame, cross and pane, the latch; second washes are bodies of their own in sienna, neutral tint, ochre and sepia.",
            "Rund neunzig weiche Körper: zwei Böcke mit Kufe, Pfosten und Strebe, Riegel und zwei Fussriegel, zwei Kanthölzer, der Rahmen aus vier Stäben, neun Sprossenstücke, "
            "eine Glastafel aus Papier mit ausgeschnittener Flügelöffnung und leerem Feld, sechs Schwalbenschwanzlaschen, der Flügel als Rahmen, Kreuz und Scheibe, der Riegel; "
            "die zweiten Lavierungen sind eigene Körper in Siena, Neutraltinte, Ocker und Sepia."),
           ("As the 1:50 drawing; the sienna shade bodies stand 6 mm proud of jamb, sill and vent, the reflections are lenses of 8 to 10 mm on the glass, pencil strokes graphite of 6 mm.",
            "Wie die Zeichnung 1:50; die Schattenkörper in Siena stehen 6 mm vor Schenkel, Sohle und Flügel, die Spiegelungen sind Linsen von 8 bis 10 mm auf dem Glas, Bleistiftstriche Graphit von 6 mm."),
           ("The glass is one sheet 4 mm thick with two openings; sections are solid bars without flange and stem; mortar crusts are paper drops on the lugs.",
            "Das Glas ist eine Tafel von 4 mm mit zwei Öffnungen; die Profile sind volle Stäbe ohne Flansch und Steg; Mörtelkrusten sind Papiertropfen auf den Laschen."),
           ("The rack post seen through the empty bay (it is the post body itself) and the ground wash.", "Der Bockpfosten im leeren Feld (er ist der Pfostenkörper selbst) und die Bodenlavierung."))),
    (100, s100,
     words(("Half the size, a bigger brush: the frame stays in pencil, the bars are sienna strokes, pale where the light comes from, the shadow turns round the lower right corner into one sepia drop; one reflection, two putty strokes, "
            "the crack as a forked pencil line; the vent shows a pencilled left and top member and a dark right and bottom one; rail, struts and rear tie of the rack are dark strokes without a line.",
            "Halbe Grösse, grösserer Pinsel: der Rahmen bleibt in Bleistift, die Sprossen sind Striche in Siena, hell auf der Lichtseite, der Schatten biegt um die untere rechte Ecke in einen Sepiatropfen; eine Spiegelung, zwei Kittstriche, "
            "der Sprung als gegabelte Bleistiftlinie; der Flügel zeigt links und oben einen Stab in Bleistift, rechts und unten einen dunklen; Riegel, Streben und hinterer Fussriegel des Bocks sind dunkle Striche ohne Linie."),
           ("Envelope 2.18 x 2.65 x 1.00 m. Frame 40 mm, bars 35 mm, vent members 30 to 36 mm; putty strokes are painted 30 mm wide, lugs 32 to 42 mm high and 30 mm thick, the latch 30 mm, rack members 52 mm.",
            "Hülle 2,18 x 2,65 x 1,00 m. Rahmen 40 mm, Sprossen 35 mm, Flügelstäbe 30 bis 36 mm; Kittstriche sind 30 mm breit gemalt, Laschen 32 bis 42 mm hoch und 30 mm dick, der Riegel 30 mm, Bockstäbe 52 mm."),
           ("All panes are one sheet of paper; the shade of post and strut is the dark strut itself; one bearer carries the ochre touch for both; one mortar crust stands for three.",
            "Alle Scheiben sind ein Blatt Papier; der Schatten von Pfosten und Strebe ist die dunkle Strebe selbst; ein Kantholz trägt den Ockertupfer für beide; eine Mörtelkruste steht für drei."),
           ("The deep reflection, four putty strokes, pits at the crossings, the bare scrape on the sill, pivot pins, weld marks, the burnt end of the short lug, grain on the bearers.",
            "Die tiefe Spiegelung, vier Kittstriche, Rostnarben an den Kreuzungen, die blanke Schürfstelle an der Sohle, Drehzapfen, Schweissmarken, das verbrannte Ende der kurzen Lasche, Maserung der Kanthölzer.")),
     words(("About fifty soft bodies: the trestles with dark struts, rail and ties, two bearers, four frame members, nine bar pieces, the glass sheet with its two openings, six lug tabs, the vent with a dark shadow stile and rail, the latch.",
            "Rund fünfzig weiche Körper: die Böcke mit dunklen Streben, Riegel und Fussriegeln, zwei Kanthölzer, vier Rahmenstäbe, neun Sprossenstücke, die Glastafel mit ihren zwei Öffnungen, sechs Laschen, "
            "der Flügel mit dunklem Schattenschenkel und -riegel, der Riegel."),
           ("As the 1:100 drawing; the sienna shade bodies stand 10 mm proud, the sepia drop 12 mm, the reflection is a lens of 12 mm.", "Wie die Zeichnung 1:100; die Schattenkörper in Siena stehen 10 mm vor, der Sepiatropfen 12 mm, die Spiegelung ist eine Linse von 12 mm."),
           ("Lugs are plain tabs without fishtail; the glass is 5 mm thick.", "Die Laschen sind schlichte Zungen ohne Schwalbenschwanz; das Glas ist 5 mm dick."),
           ("The rack post in the empty bay (the post body itself) and the ground wash.", "Der Bockpfosten im leeren Feld (der Pfostenkörper selbst) und die Bodenlavierung."))),
    (200, s200,
     words(("One wash per mass: the glass is one sheet of paper, the grid seven brush lines of 60 mm, dark on the shadow side; left jamb and head keep the pencil, right jamb and sill are dark strokes without a line with one sepia drop above the corner; "
            "the vent is a heavier dark square with a pale cross; the rack stands behind as two grey posts, the bearers are two ochre dots.",
            "Eine Lavierung je Masse: das Glas ist ein Blatt Papier, das Gitter sieben Pinselstriche von 60 mm, dunkel auf der Schattenseite; linker Schenkel und Kopf behalten den Bleistift, rechter Schenkel und Sohle sind dunkle Striche ohne Linie "
            "mit einem Sepiatropfen über der Ecke; der Flügel ist ein schwereres dunkles Quadrat mit hellem Kreuz; der Bock steht dahinter als zwei graue Pfosten, die Kanthölzer sind zwei Ockerpunkte."),
           ("Envelope 2.18 x 2.65 x 1.00 m. Frame, bars, vent members, lugs and rack members are painted 60 mm wide (0.3 mm on paper) instead of 30 to 50 mm.",
            "Hülle 2,18 x 2,65 x 1,00 m. Rahmen, Sprossen, Flügelstäbe, Laschen und Bockstäbe sind 60 mm breit gemalt (0,3 mm auf dem Papier) statt 30 bis 50 mm."),
           ("Shade of frame and glass merge into the one sepia drop; the empty bay is only the post beside the bar; one tie stands for two.", "Schatten von Rahmen und Glas gehen im einen Sepiatropfen auf; das leere Feld ist nur der Pfosten neben der Sprosse; ein Fussriegel steht für zwei."),
           ("Putty, crack, latch, mortar, every pencil detail.", "Kitt, Sprung, Riegel, Mörtel, jedes Bleistiftdetail.")),
     words(("Forty-odd soft bodies: the trestles, rail and tie, two bearers, four frame members, nine bar pieces, the glass sheet with its openings and a blue reflection lens, six lugs, the vent as four dark members with a pale cross and a pane, the sepia drop.",
            "Gut vierzig weiche Körper: die Böcke, Riegel und Fussriegel, zwei Kanthölzer, vier Rahmenstäbe, neun Sprossenstücke, die Glastafel mit ihren Öffnungen und einer blauen Spiegelungslinse, sechs Laschen, "
            "der Flügel als vier dunkle Stäbe mit hellem Kreuz und Scheibe, der Sepiatropfen."),
           ("As the 1:200 drawing; the sepia drop stands 20 mm proud of the frame, the reflection is a lens of 16 mm.", "Wie die Zeichnung 1:200; der Sepiatropfen steht 20 mm vor dem Rahmen, die Spiegelung ist eine Linse von 16 mm."),
           ("Members are bars of 60 x 50 to 60 mm; the glass is 8 mm thick.", "Die Stäbe messen 60 x 50 bis 60 mm; das Glas ist 8 mm dick."),
           ("The post in the empty bay (the post body itself) and the ground wash.", "Der Pfosten im leeren Feld (der Pfostenkörper selbst) und die Bodenlavierung."))),
    (500, s500,
     words(("The sign of the object, five millimetres on the paper: a pencilled sheet of paper with a rust edge, pale on the lit side and dark on the shadow side, a cross of four bar strokes, the vent as a square of four rust strokes round its own paper pane, "
            "a sepia drop in the lower right, on a blue dash; from the side one leaning stroke against a grey A.",
            "Das Zeichen des Gegenstands, fünf Millimeter auf dem Papier: ein Blatt Papier in Bleistift mit Rostrand, hell auf der Lichtseite und dunkel auf der Schattenseite, ein Kreuz aus vier Sprossenstrichen, "
            "der Flügel als Quadrat aus vier Roststrichen um seine eigene Papierscheibe, ein Sepiatropfen unten rechts, auf einem blauen Strich; von der Seite ein schräger Strich an einem grauen A."),
           ("Envelope 2.18 x 2.65 x 1.00 m. Frame members are painted 120 mm wide instead of 40 mm, bars 100 mm instead of 35 mm, the vent frame 130 mm, lugs 120 mm high, runners 150 mm, posts and struts 100 mm, the window 75 mm thick.",
            "Hülle 2,18 x 2,65 x 1,00 m. Rahmenstäbe sind 120 mm breit gemalt statt 40 mm, Sprossen 100 mm statt 35 mm, der Flügelrahmen 130 mm, Laschen 120 mm hoch, Kufen 150 mm, Pfosten und Streben 100 mm, das Fenster 75 mm dick."),
           ("Three upright and four level bars are one upright in two pieces and two level strokes; the vent is four strokes and a pane; one lug per side stands for three; runner and bearer are one stroke.",
            "Drei stehende und vier liegende Sprossen sind eine stehende in zwei Stücken und zwei liegende Striche; der Flügel sind vier Striche und eine Scheibe; eine Lasche je Seite steht für drei; Kufe und Kantholz sind ein Strich."),
           ("The empty bay, rail, front tie, bearers, reflection, every trace of use and every pencil line but the contour of the sheet.", "Das leere Feld, Riegel, vorderer Fussriegel, Kanthölzer, Spiegelung, jede Gebrauchsspur und jede Bleistiftlinie ausser der Kontur des Blatts.")),
     words(("Twenty-four bodies: two runners, two posts, two struts and a tie, the paper sheet, four frame strokes, four bar strokes, the vent as four rust strokes round a paper pane, two lugs and the sepia drop proud on the lower shadow corner.",
            "Vierundzwanzig Körper: zwei Kufen, zwei Pfosten, zwei Streben und ein Fussriegel, das Papierblatt, vier Rahmenstriche, vier Sprossenstriche, der Flügel als vier Roststriche um eine Papierscheibe, zwei Laschen und der Sepiatropfen, der an der unteren Schattenecke vorsteht."),
           ("As the 1:500 drawing; the sepia drop stands 45 mm proud of the frame.", "Wie die Zeichnung 1:500; der Sepiatropfen steht 45 mm vor dem Rahmen."),
           ("The glass is a closed sheet of 15 mm; the vent pane is 16 mm thick.", "Das Glas ist eine geschlossene Tafel von 15 mm; die Flügelscheibe ist 16 mm dick."),
           ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier)."))),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
