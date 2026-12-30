"""🪟 Aquarell sheets of the reclaimed box window (🧱️components/reclaimed-box-window): four scales, each drawn for itself."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, text
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-box-window", "rack"
PINE, GLASS, IRON, MORTAR, RACK, WOOD = "painted-pine", "window-glass", "wrought-iron", "lime-mortar", "rack-steel", "bearer-softwood"
INK = {
    "paint": (PINE, "paper", .95), "paint2": (PINE, "neutral-tint-pale", .72), "paint3": (PINE, "neutral-tint", .6), "cool": (PINE, "shadow-blue", .75), "bare": (PINE, "burnt-sienna-pale", .8),
    "sky": (GLASS, "ultramarine-pale", .8), "deep": (GLASS, "ultramarine", .62),
    "iron": (IRON, "burnt-sienna-pale", .85), "iron2": (IRON, "burnt-sienna", .65), "mortar": (MORTAR, "yellow-ochre-pale", .88),
    "rack": (RACK, "neutral-tint-pale", .85), "rack2": (RACK, "neutral-tint", .6), "wood": (WOOD, "yellow-ochre-pale", .88), "wood2": (WOOD, "yellow-ochre", .68),
}
NOTES = text(
    "Reclaimed Gründerzeit box window standing in the A-frame rack of the component exchange, painted wet: the white linseed oil paint is bare paper inside a swaying pencil line, "
    "the two layers of sheet glass are two pale ultramarine washes that add up where both panes survive and stay light in the empty bay, the shadow side of the box is a neutral glaze, "
    "the espagnolette and the wall lugs are sienna brush lines, the rack a cool neutral stroke, the wedges ochre. Drawn by hand for every scale on the rig of the realistic asset.",
    "Wiederverwendetes Kastenfenster der Gründerzeit im A-Bock der Bauteilbörse, nass gemalt: die weiße Leinölfarbe ist blankes Papier in einer schwankenden Bleistiftlinie, "
    "die beiden Schichten Fensterglas sind zwei helle Lavierungen in Ultramarin, die sich addieren, wo beide Scheiben erhalten sind, und im leeren Feld hell bleiben, die Schattenseite des Kastens ist eine neutrale Lasur, "
    "Baskül und Bankeisen sind Pinselstriche in Siena, der Bock ein kühler neutraler Strich, die Keile Ocker. Für jeden Maßstab von Hand auf dem Rig des realistischen Assets gezeichnet.")
SOFT = set()


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers or doubles them."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def col(p, id, bone, ink, z, x, y0, y1, z0, hx, hz, sway=0.004, e=5, line=True, z1=None):
    """🪜 An upright member through three hand-placed sections, leaning from z0 to z1."""
    z1 = z0 if z1 is None else z1
    ym, zm = y0 + (y1 - y0) * .55, z0 + (z1 - z0) * .55
    tail = (e,) if e else ()
    p.cloud(id, bone, ink, z, (x, y0, z0, hx, hz, *tail), (x + sway, ym, zm, hx + sway / 2, hz + 0.001, *tail), (x - sway / 2, y1, z1, hx, hz, *tail))
    if not line: SOFT.add(id)


def lay(p, id, bone, ink, z, x0, x1, y0, y1, zc, hz, sway=0.004, e=6, line=True):
    """🧱 A level board or sheet between x0 and x1, three sections upward."""
    cx, hx = (x0 + x1) / 2, (x1 - x0) / 2
    p.cloud(id, bone, ink, z, (cx, y0, zc, hx, hz, e), (cx + sway, (y0 + y1) / 2, zc, hx + sway / 2, hz, e), (cx - sway / 2, y1, zc, hx - sway / 2, hz, e))
    if not line: SOFT.add(id)


def rod(p, id, bone, ink, z, *points, line=True):
    """🖌️ One brush line through world points (x, y, z, radius)."""
    p.branch(id, bone, ink, z, *points)
    if not line: SOFT.add(id)


def lens(p, id, bone, ink, z, *rings):
    """💧 A tapering touch without a line through world rings (x, y, z, half x, half z)."""
    p.cloud(id, bone, ink, z, *rings)
    SOFT.add(id)


def drop(p, id, bone, ink, z, centre, radii):
    """🫧 A round touch without a line."""
    p.dab(id, bone, ink, z, centre, radii)
    SOFT.add(id)


def run(p, id, bone, ink, z, points, line=True):
    """🛤️ A member running along z through bone-frame points (u, v, w, half u, half v, exponent)."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, points, swatch, material, tone, z, line=line, tips=False)


def mark(p, id, bone, z, material, *points):
    """✏️ A pencil stroke through world points, 6 mm thick in the model, drawn in the elevation."""
    p.tube(id, bone, [(*p.local(bone, q), 0.003, 0.003) for q in points], "graphite", material, .35, z, role="detail", tips=False, views=(E_,))


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.22, 0.0), (0.2, 0.007), (0.6, 0.003), (1.0, 0.008), (1.32, 0.0), (1.36, -0.016), (0.9, -0.03), (0.4, -0.025), (0.0, -0.031), (-0.19, -0.02)])
    s.ground(F_, "ground", ROOT, [(-0.36, 0.0), (0.0, 0.008), (0.35, 0.003), (0.72, 0.0), (0.77, -0.017), (0.4, -0.03), (0.0, -0.026), (-0.32, -0.02)])
    s.ground(P_, "ground", ROOT, [(0.2, -0.29), (0.7, -0.3), (1.21, -0.28), (1.22, 0.1), (1.23, 0.5), (1.3, 0.3), (1.33, -0.25), (1.24, -0.37), (0.8, -0.4), (0.3, -0.37)])
    for k, x, sw in (("a", 0.035, 0.004), ("b", 1.065, -0.003)):
        run(p, f"runner-{k}", "rack", "rack", 1, [(x, 0.03, -0.25, 0.03, 0.03, 5), (x + sw, 0.031, 0.2, 0.031, 0.03, 5), (x, 0.03, 0.62, 0.03, 0.03, 5)])
        col(p, f"leg-rear-{k}", "rack", "rack", 1.05, x, 0.06, 1.885, 0.56, 0.03, 0.03, sw, z1=0.336)
        run(p, f"cross-{k}", "rack", "rack2", 1.08, [(x, 0.75, 0.237, 0.02, 0.02, 5), (x + sw / 2, 0.753, 0.34, 0.021, 0.02, 5), (x, 0.75, 0.443, 0.02, 0.02, 5)], line=False)
        col(p, f"leg-front-{k}", "rack", "rack", 1.1, x, 0.06, 1.885, 0.145, 0.03, 0.03, -sw, z1=0.303)
        lens(p, f"leg-shade-{k}", "rack", "rack2", 1.15, (x + 0.02, 0.2, 0.157, 0.008, 0.02), (x + 0.021, 0.7, 0.2, 0.012, 0.022), (x + 0.02, 1.2, 0.244, 0.009, 0.02), (x + 0.018, 1.6, 0.278, 0.004, 0.015))
    lay(p, "ridge", "rack", "rack", 1.2, 0.065, 1.035, 1.835, 1.885, 0.318, 0.03)
    lay(p, "tie-front", "rack", "rack", 1.2, 0.065, 1.035, 0.0, 0.05, -0.2, 0.025)
    lay(p, "tie-rear", "rack", "rack", 1.0, 0.065, 1.035, 0.0, 0.05, 0.55, 0.025, sway=-0.003)
    for k in "ab":
        run(p, f"bearer-{k}", f"bearer-{k}", "wood", 1.5, [(0.05, 0.012, -0.112, 0.048, 0.012, 5), (0.053, 0.017, 0.0, 0.05, 0.017, 5), (0.05, 0.02, 0.112, 0.048, 0.02, 5)])
        drop(p, f"bearer-knot-{k}", f"bearer-{k}", "wood2", 1.55, ((0.06 if k == "a" else 1.07), 0.078, -0.117), (0.02, 0.012, 0.006))
    lay(p, "light-outer-a", "window", "sky", 2, 0.075, 0.525, 1.4, 1.83, 0.07, 0.004, e=8, line=False)
    lay(p, "light-outer-b", "window", "sky", 2, 0.575, 1.025, 1.4, 1.83, 0.07, 0.004, sway=-0.003, e=8, line=False)
    col(p, "mullion-outer", "window", "paint", 2.1, 0.55, 1.375, 1.855, 0.07, 0.025, 0.03, 0.003)
    for k, hinge, meet, x0, x1, sw in (("a", 0.0955, 0.5225, 0.123, 0.495, 0.004), ("b", 1.0045, 0.5775, 0.605, 0.977, -0.004)):
        bone = f"outer-{k}"
        lay(p, f"outer-{k}-pane-low", bone, "sky", 3, x0, x1, 0.23, 0.88, 0.045, 0.004, sway=sw, e=8, line=False)
        rod(p, f"outer-{k}-bar", bone, "paint", 5.07, (x0, 0.892, 0.045, 0.012), ((x0 + x1) / 2, 0.895, 0.045, 0.013), (x1, 0.892, 0.045, 0.012))
        col(p, f"outer-{k}-stile-hinge", bone, "paint", 3.2, hinge, 0.175, 1.315, 0.045, 0.0275, 0.02, sw)
        col(p, f"outer-{k}-stile-meet", bone, "paint", 3.2, meet, 0.175, 1.315, 0.045, 0.0275, 0.02, -sw)
        rod(p, f"outer-{k}-rail-low", bone, "paint", 3.3, (x0, 0.2025, 0.045, 0.0265), ((x0 + x1) / 2, 0.206, 0.045, 0.0275), (x1, 0.2025, 0.045, 0.0265))
        rod(p, f"outer-{k}-rail-top", bone, "paint", 3.3, (x0, 1.2875, 0.045, 0.0265), ((x0 + x1) / 2, 1.284, 0.045, 0.0275), (x1, 1.2875, 0.045, 0.0265))
    lay(p, "outer-b-pane-top", "outer-b", "sky", 3, 0.605, 0.977, 0.905, 1.26, 0.045, 0.004, sway=-0.003, e=8, line=False)
    lay(p, "bay-light", "outer-a", "paint", 5.05, 0.125, 0.493, 0.908, 1.258, 0.045, 0.003, e=8, line=False)
    lens(p, "shard-low", "outer-a", "deep", 5.06, (0.19, 0.906, 0.045, 0.064, 0.004, 8), (0.158, 0.955, 0.045, 0.032, 0.004, 8), (0.15, 0.995, 0.045, 0.024, 0.004, 8), (0.133, 1.05, 0.045, 0.007, 0.004, 8), (0.128, 1.1, 0.045, 0.002, 0.004, 8))
    lens(p, "shard-top", "outer-a", "deep", 5.06, (0.49, 1.06, 0.045, 0.002, 0.004, 8), (0.482, 1.12, 0.045, 0.01, 0.004, 8), (0.462, 1.18, 0.045, 0.03, 0.004, 8), (0.455, 1.215, 0.045, 0.037, 0.004, 8), (0.41, 1.26, 0.045, 0.082, 0.004, 8))
    mark(p, "shard-low-break", "outer-a", 5.065, GLASS, (0.254, 0.912, 0.049), (0.19, 0.955, 0.049), (0.174, 0.995, 0.049), (0.14, 1.05, 0.049), (0.128, 1.1, 0.049))
    mark(p, "shard-top-break", "outer-a", 5.065, GLASS, (0.49, 1.06, 0.049), (0.472, 1.12, 0.049), (0.432, 1.18, 0.049), (0.418, 1.215, 0.049), (0.328, 1.256, 0.049))
    rod(p, "drip", "outer-a", "paint", 3.4, (0.085, 0.196, 0.079, 0.013), (0.31, 0.199, 0.08, 0.014), (0.535, 0.196, 0.079, 0.013))
    col(p, "jamb-a", "window", "paint", 4, 0.0225, 0.145, 1.855, 0.0085, 0.0225, 0.1065, 0.003, e=6)
    col(p, "jamb-b", "window", "paint", 4, 1.0775, 0.145, 1.855, 0.0085, 0.0225, 0.1065, -0.003, e=6)
    lay(p, "head", "window", "paint", 4.1, 0.0, 1.1, 1.855, 1.9, 0.0085, 0.1065)
    lay(p, "sill", "window", "paint", 4.1, 0.0, 1.1, 0.1, 0.145, 0.0085, 0.1065, sway=-0.003)
    lay(p, "transom-outer", "window", "paint", 4.2, 0.045, 1.055, 1.315, 1.375, 0.07, 0.045)
    lay(p, "transom-inner", "window", "paint", 4.3, 0.045, 1.055, 1.335, 1.38, -0.076, 0.022, sway=-0.003)
    lens(p, "transom-cool", "window", "cool", 4.35, (0.56, 1.338, -0.1, 0.47, 0.004), (0.6, 1.345, -0.1, 0.44, 0.005), (0.66, 1.353, -0.1, 0.36, 0.004))
    lay(p, "light-inner-a", "window", "sky", 4.4, 0.07, 0.53, 1.405, 1.83, -0.076, 0.004, e=8, line=False)
    lay(p, "light-inner-b", "window", "sky", 4.4, 0.57, 1.03, 1.405, 1.83, -0.076, 0.004, sway=-0.003, e=8, line=False)
    col(p, "mullion-inner", "window", "paint", 4.5, 0.55, 1.38, 1.855, -0.076, 0.022, 0.02, -0.003)
    lens(p, "jamb-shade", "window", "paint2", 4.6, (1.098, 0.16, 0.05, 0.012, 0.055), (1.099, 0.55, 0.066, 0.012, 0.042), (1.098, 1.0, 0.084, 0.012, 0.024), (1.097, 1.35, 0.097, 0.011, 0.008))
    lens(p, "sill-pool", "window", "paint3", 4.7, (0.9, 0.105, -0.1, 0.17, 0.005), (0.93, 0.116, -0.1, 0.15, 0.006), (0.97, 0.128, -0.1, 0.09, 0.005))
    for k, hinge, meet, x0, x1, sw in (("a", 0.0535, 0.5225, 0.081, 0.495, -0.004), ("b", 1.0465, 0.5775, 0.605, 1.019, 0.004)):
        bone = f"inner-{k}"
        lay(p, f"inner-{k}-pane", bone, "sky", 5, x0, x1, 0.188, 1.28, -0.12, 0.004, sway=sw, e=8, line=False)
        col(p, f"inner-{k}-stile-hinge", bone, "paint", 5.2, hinge, 0.133, 1.3345, -0.12, 0.0275, 0.02, sw)
        col(p, f"inner-{k}-stile-meet", bone, "paint", 5.2, meet, 0.133, 1.3345, -0.12, 0.0275, 0.02, -sw)
        rod(p, f"inner-{k}-rail-low", bone, "paint", 5.3, (x0, 0.1605, -0.12, 0.0265), ((x0 + x1) / 2, 0.164, -0.12, 0.0275), (x1, 0.1605, -0.12, 0.0265))
        rod(p, f"inner-{k}-rail-top", bone, "paint", 5.3, (x0, 1.307, -0.12, 0.0265), ((x0 + x1) / 2, 1.304, -0.12, 0.0275), (x1, 1.307, -0.12, 0.0265))
    lens(p, "reflection", "inner-a", "deep", 5.1, (0.345, 0.42, -0.127, 0.005, 0.002), (0.315, 0.66, -0.127, 0.02, 0.003), (0.255, 0.93, -0.127, 0.026, 0.003), (0.2, 1.14, -0.127, 0.006, 0.002))
    lens(p, "stile-shade-a", "inner-a", "paint2", 5.4, (0.537, 0.16, -0.125, 0.011, 0.02), (0.539, 0.6, -0.125, 0.012, 0.02), (0.54, 1.02, -0.125, 0.004, 0.019))
    lens(p, "stile-shade-b", "inner-b", "paint2", 5.4, (1.06, 0.15, -0.125, 0.012, 0.02), (1.062, 0.66, -0.125, 0.012, 0.02), (1.065, 1.1, -0.125, 0.004, 0.019))
    drop(p, "flake-a-1", "inner-a", "bare", 5.5, (0.2, 0.156, -0.145), (0.04, 0.012, 0.004))
    drop(p, "flake-a-2", "inner-a", "bare", 5.5, (0.4, 0.168, -0.145), (0.025, 0.01, 0.004))
    drop(p, "flake-a-3", "inner-a", "bare", 5.5, (0.05, 0.42, -0.141), (0.011, 0.06, 0.004))
    drop(p, "flake-b-1", "inner-b", "bare", 5.5, (0.74, 0.158, -0.145), (0.045, 0.012, 0.004))
    drop(p, "flake-b-2", "inner-b", "bare", 5.5, (0.95, 0.166, -0.145), (0.022, 0.01, 0.004))
    col(p, "cover-strip", "inner-b", "paint", 5.6, 0.55, 0.14, 1.33, -0.146, 0.02, 0.006, 0.002)
    col(p, "bolt", "inner-b", "iron2", 5.7, 0.55, 0.16, 1.31, -0.157, 0.0075, 0.005, 0.002, e=0, line=False)
    drop(p, "gear-case", "inner-b", "iron", 5.8, (0.55, 0.72, -0.158), (0.017, 0.05, 0.007))
    rod(p, "lever-inner", "handle-inner", "iron2", 6, (0.55, 0.725, -0.17, 0.008), (0.552, 0.675, -0.171, 0.007), (0.553, 0.632, -0.172, 0.012), line=False)
    rod(p, "lever-outer", "handle-outer", "iron2", 3.6, (0.55, 0.725, 0.014, 0.008), (0.548, 0.675, 0.013, 0.007), (0.547, 0.632, 0.012, 0.012), line=False)
    for name, x0, x1, y in (("lug-a-low", -0.03, 0.0, 0.5), ("lug-a-top", -0.08, 0.0, 1.5), ("lug-b-low", 1.1, 1.18, 0.5), ("lug-b-top", 1.1, 1.18, 1.5)):
        rod(p, name, "window", "iron2", 4.8, (x0, y + 0.002, 0.07, 0.012), ((x0 + x1) / 2, y - 0.002, 0.07, 0.013), (x1, y, 0.07, 0.012), line=False)
    p.dab("mortar-a-top", "window", "mortar", 4.9, (-0.058, 1.502, 0.07), (0.022, 0.024, 0.022))
    p.dab("mortar-b-low", "window", "mortar", 4.9, (1.157, 0.498, 0.07), (0.023, 0.022, 0.022))
    p.dab("mortar-b-top", "window", "mortar", 4.9, (1.156, 1.503, 0.07), (0.022, 0.026, 0.023))
    lens(p, "smear-lining-top", "window", "mortar", 4.92, (1.104, 1.52, -0.05, 0.004, 0.004), (1.105, 1.56, -0.04, 0.006, 0.014), (1.105, 1.61, -0.022, 0.006, 0.02), (1.105, 1.66, 0.0, 0.006, 0.031), (1.105, 1.7, 0.026, 0.006, 0.015), (1.105, 1.74, 0.04, 0.005, 0.02), (1.104, 1.79, 0.056, 0.004, 0.005))
    lens(p, "smear-lining-mid", "window", "mortar", 4.92, (1.104, 0.84, -0.066, 0.004, 0.005), (1.105, 0.9, -0.05, 0.006, 0.022), (1.105, 0.96, -0.046, 0.006, 0.012), (1.105, 1.03, -0.03, 0.006, 0.034), (1.105, 1.09, -0.012, 0.006, 0.018), (1.104, 1.13, -0.004, 0.005, 0.022), (1.104, 1.18, 0.008, 0.004, 0.004))
    lens(p, "smear-lining-low", "window", "mortar", 4.92, (1.104, 0.2, -0.03, 0.004, 0.005), (1.105, 0.25, -0.04, 0.006, 0.02), (1.105, 0.3, -0.052, 0.006, 0.03), (1.105, 0.34, -0.056, 0.006, 0.014), (1.105, 0.39, -0.064, 0.005, 0.02), (1.104, 0.44, -0.07, 0.004, 0.004))
    for n, (x, z, rx, rz) in enumerate(((0.7, 0.03, 0.1, 0.03), (0.82, 0.0, 0.09, 0.02), (0.91, 0.04, 0.05, 0.017), (0.33, -0.03, 0.07, 0.022), (0.25, -0.05, 0.05, 0.03))):
        drop(p, f"smear-head-{n}", "window", "mortar", 6.1, (x, 1.902, z), (rx, 0.006, rz))
    for k, z, sw in (("room", -0.084, 0.004), ("street", 0.101, -0.004)):
        for n, y in enumerate((0.22, 0.56, 0.9, 1.24, 1.58, 1.8)):
            drop(p, f"nail-{k}-{n}", "window", "iron2", 4.94, (1.107, y + sw, z + sw * (n % 2)), (0.006, 0.008, 0.008))
    mark(p, "crack-stem", "inner-b", 5.9, GLASS, (0.7, 0.2, -0.127), (0.74, 0.4, -0.127), (0.79, 0.56, -0.127), (0.86, 0.78, -0.127), (0.96, 1.0, -0.127))
    mark(p, "crack-branch", "inner-b", 5.9, GLASS, (0.79, 0.56, -0.127), (0.72, 0.6, -0.127), (0.66, 0.7, -0.127))
    mark(p, "crack-twig", "inner-b", 5.9, GLASS, (0.86, 0.78, -0.127), (0.93, 0.74, -0.127))
    mark(p, "knuckle-a-low", "inner-a", 5.9, IRON, (0.027, 0.3, -0.143), (0.028, 0.37, -0.143))
    mark(p, "knuckle-a-top", "inner-a", 5.9, IRON, (0.027, 1.1, -0.143), (0.026, 1.17, -0.143))
    mark(p, "knuckle-b-low", "inner-b", 5.9, IRON, (1.073, 0.3, -0.143), (1.072, 0.37, -0.143))
    mark(p, "knuckle-b-top", "inner-b", 5.9, IRON, (1.073, 1.1, -0.143), (1.074, 1.17, -0.143))
    mark(p, "craze-head", "window", 4.95, PINE, (0.2, 1.88, -0.1), (0.29, 1.874, -0.1), (0.36, 1.882, -0.1))
    mark(p, "craze-sill", "window", 4.95, PINE, (0.3, 0.118, -0.1), (0.42, 0.124, -0.1), (0.5, 0.117, -0.1))
    raw = ("smear-lining-top", "smear-lining-mid", "smear-lining-low", *(f"nail-{k}-{n}" for k in ("room", "street") for n in range(6)))
    hide(p, E_, "leg-rear-a", "leg-rear-b", "tie-rear", "cross-a", "cross-b", *(f"smear-head-{n}" for n in range(5)), *raw)
    hide(p, F_, "leg-front-a", "leg-rear-a", "runner-a", "cross-a", "leg-shade-a", "bearer-a", "bearer-knot-a")
    hide(p, P_, *raw)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.24, 0.0), (0.3, 0.012), (0.9, 0.005), (1.34, 0.0), (1.4, -0.028), (0.7, -0.05), (0.1, -0.044), (-0.2, -0.03)])
    s.ground(F_, "ground", ROOT, [(-0.38, 0.0), (0.1, 0.012), (0.74, 0.0), (0.8, -0.028), (0.3, -0.05), (-0.33, -0.035)])
    s.ground(P_, "ground", ROOT, [(0.25, -0.3), (0.8, -0.32), (1.22, -0.29), (1.24, 0.2), (1.25, 0.52), (1.34, 0.3), (1.37, -0.27), (1.2, -0.42), (0.6, -0.43), (0.3, -0.38)])
    for k, x, sw in (("a", 0.035, 0.005), ("b", 1.065, -0.005)):
        run(p, f"runner-{k}", "rack", "rack", 1, [(x, 0.03, -0.25, 0.032, 0.03, 5), (x + sw, 0.032, 0.22, 0.033, 0.032, 5), (x, 0.03, 0.62, 0.032, 0.03, 5)])
        col(p, f"leg-rear-{k}", "rack", "rack2", 1.05, x, 0.06, 1.885, 0.558, 0.03, 0.03, sw, line=False, z1=0.338)
        run(p, f"cross-{k}", "rack", "rack2", 1.08, [(x, 0.75, 0.24, 0.02, 0.02, 5), (x, 0.754, 0.34, 0.021, 0.02, 5), (x, 0.75, 0.44, 0.02, 0.02, 5)], line=False)
        col(p, f"leg-front-{k}", "rack", "rack", 1.1, x, 0.06, 1.885, 0.147, 0.032, 0.03, -sw, z1=0.304)
    lay(p, "ridge", "rack", "rack", 1.2, 0.067, 1.033, 1.832, 1.885, 0.32, 0.03, sway=0.005)
    lay(p, "tie-front", "rack", "rack", 1.2, 0.067, 1.033, 0.0, 0.052, -0.2, 0.026, sway=-0.005)
    for k in "ab":
        run(p, f"bearer-{k}", f"bearer-{k}", "wood", 1.5, [(0.05, 0.013, -0.11, 0.05, 0.013, 5), (0.054, 0.018, 0.0, 0.052, 0.018, 5), (0.05, 0.02, 0.11, 0.05, 0.02, 5)])
    lay(p, "light-outer", "window", "sky", 2, 0.08, 1.02, 1.41, 1.82, 0.07, 0.005, sway=0.005, e=8, line=False)
    lay(p, "outer-a-pane", "outer-a", "sky", 3, 0.1, 0.5, 0.2, 0.88, 0.045, 0.005, sway=0.005, e=8, line=False)
    lay(p, "outer-b-pane", "outer-b", "sky", 3, 0.6, 1.0, 0.2, 1.29, 0.045, 0.005, sway=-0.005, e=8, line=False)
    lay(p, "bay-light", "outer-a", "paint", 5.05, 0.1, 0.5, 0.915, 1.28, 0.045, 0.004, sway=0.005, e=8, line=False)
    rod(p, "outer-a-bar", "outer-a", "paint", 5.07, (0.09, 0.896, 0.045, 0.015), (0.3, 0.902, 0.045, 0.016), (0.5, 0.896, 0.045, 0.015))
    rod(p, "outer-b-bar", "outer-b", "paint", 5.07, (0.6, 0.897, 0.045, 0.015), (0.8, 0.891, 0.045, 0.016), (1.01, 0.897, 0.045, 0.015))
    col(p, "outer-a-stile", "outer-a", "paint", 3.2, 0.522, 0.175, 1.315, 0.045, 0.028, 0.02, 0.005)
    col(p, "outer-b-stile", "outer-b", "paint", 3.2, 0.578, 0.175, 1.315, 0.045, 0.028, 0.02, -0.005)
    rod(p, "drip", "outer-a", "paint", 3.4, (0.085, 0.2, 0.08, 0.016), (0.3, 0.205, 0.081, 0.017), (0.535, 0.2, 0.08, 0.016))
    col(p, "jamb-a", "window", "paint", 4, 0.025, 0.15, 1.85, 0.009, 0.025, 0.106, 0.005, e=6)
    col(p, "jamb-b", "window", "paint", 4, 1.075, 0.15, 1.85, 0.009, 0.025, 0.106, -0.005, e=6)
    lay(p, "head", "window", "paint", 4.1, 0.0, 1.1, 1.85, 1.9, 0.009, 0.106, sway=0.006)
    lay(p, "sill", "window", "paint", 4.1, 0.0, 1.1, 0.1, 0.15, 0.009, 0.106, sway=-0.005)
    lay(p, "transom", "window", "paint", 4.2, 0.05, 1.05, 1.31, 1.38, 0.068, 0.047, sway=0.005)
    rod(p, "transom-inner", "window", "paint", 4.3, (0.05, 1.352, -0.078, 0.019), (0.55, 1.358, -0.078, 0.02), (1.05, 1.352, -0.078, 0.019))
    lay(p, "light-inner", "window", "sky", 4.4, 0.075, 1.025, 1.4, 1.825, -0.078, 0.005, sway=-0.005, e=8, line=False)
    col(p, "mullion", "window", "paint", 4.5, 0.55, 1.375, 1.85, -0.078, 0.026, 0.02, 0.004)
    lens(p, "jamb-shade", "window", "paint2", 4.6, (1.1, 0.17, 0.045, 0.015, 0.058), (1.101, 0.6, 0.065, 0.015, 0.04), (1.1, 1.1, 0.088, 0.014, 0.018))
    lens(p, "sill-pool", "window", "paint3", 4.7, (0.88, 0.108, -0.1, 0.19, 0.008), (0.93, 0.124, -0.1, 0.15, 0.009), (0.98, 0.14, -0.1, 0.08, 0.008))
    for k, hinge, meet, x0, x1, sw in (("a", 0.056, 0.52, 0.086, 0.49, -0.005), ("b", 1.044, 0.58, 0.61, 1.014, 0.005)):
        bone = f"inner-{k}"
        lay(p, f"inner-{k}-pane", bone, "sky", 5, x0, x1, 0.19, 1.28, -0.12, 0.005, sway=sw, e=8, line=False)
        col(p, f"inner-{k}-stile-hinge", bone, "paint", 5.2, hinge, 0.133, 1.334, -0.12, 0.03, 0.02, sw)
        col(p, f"inner-{k}-stile-meet", bone, "paint", 5.2, meet, 0.133, 1.334, -0.12, 0.03, 0.02, -sw)
        rod(p, f"inner-{k}-rail-low", bone, "paint", 5.3, (x0, 0.163, -0.12, 0.029), ((x0 + x1) / 2, 0.169, -0.12, 0.03), (x1, 0.163, -0.12, 0.029))
        rod(p, f"inner-{k}-rail-top", bone, "paint", 5.3, (x0, 1.304, -0.12, 0.029), ((x0 + x1) / 2, 1.299, -0.12, 0.03), (x1, 1.304, -0.12, 0.029))
    lens(p, "stile-shade", "inner-b", "paint2", 5.4, (1.058, 0.16, -0.126, 0.015, 0.02), (1.06, 0.6, -0.126, 0.016, 0.02), (1.064, 0.98, -0.126, 0.006, 0.019))
    drop(p, "flake-a", "inner-a", "bare", 5.5, (0.24, 0.162, -0.148), (0.06, 0.016, 0.005))
    drop(p, "flake-b", "inner-b", "bare", 5.5, (0.8, 0.166, -0.148), (0.05, 0.015, 0.005))
    col(p, "bolt", "inner-b", "iron2", 5.7, 0.55, 0.15, 1.32, -0.148, 0.015, 0.007, 0.003, e=0, line=False)
    rod(p, "lever-inner", "handle-inner", "iron2", 6, (0.55, 0.73, -0.17, 0.015), (0.553, 0.67, -0.171, 0.015), (0.554, 0.625, -0.172, 0.018), line=False)
    rod(p, "lever-outer", "handle-outer", "iron2", 3.6, (0.55, 0.73, 0.008, 0.015), (0.547, 0.67, 0.007, 0.015), (0.546, 0.625, 0.006, 0.018), line=False)
    for name, x0, x1, y in (("lug-a-low", -0.03, 0.0, 0.5), ("lug-a-top", -0.08, 0.0, 1.5), ("lug-b-low", 1.1, 1.18, 0.5), ("lug-b-top", 1.1, 1.18, 1.5)):
        rod(p, name, "window", "iron2", 4.8, (x0, y + 0.003, 0.07, 0.016), (x1, y - 0.002, 0.07, 0.017), line=False)
    mark(p, "crack", "inner-b", 5.9, GLASS, (0.7, 0.22, -0.128), (0.78, 0.56, -0.128), (0.95, 0.98, -0.128))
    mark(p, "crack-branch", "inner-b", 5.9, GLASS, (0.78, 0.56, -0.128), (0.67, 0.7, -0.128))
    hide(p, E_, "leg-rear-a", "leg-rear-b", "cross-a", "cross-b")
    hide(p, F_, "leg-front-a", "leg-rear-a", "runner-a", "cross-a", "bearer-a")


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.28, 0.0), (0.5, 0.025), (1.38, 0.0), (1.47, -0.06), (0.6, -0.1), (-0.22, -0.065)])
    s.ground(F_, "ground", ROOT, [(-0.42, 0.0), (0.2, 0.025), (0.78, 0.0), (0.86, -0.06), (0.2, -0.1), (-0.36, -0.065)])
    s.ground(P_, "ground", ROOT, [(0.3, -0.32), (0.9, -0.34), (1.25, -0.3), (1.27, 0.25), (1.29, 0.55), (1.42, 0.3), (1.45, -0.3), (1.2, -0.5), (0.5, -0.5)])
    for k, x, sw in (("a", 0.035, 0.008), ("b", 1.065, -0.007)):
        run(p, f"runner-{k}", "rack", "rack", 1, [(x, 0.03, -0.25, 0.03, 0.03, 4), (x + sw, 0.034, 0.2, 0.032, 0.032, 4), (x, 0.03, 0.62, 0.03, 0.03, 4)], line=False)
        col(p, f"leg-rear-{k}", "rack", "rack2", 1.05, x, 0.06, 1.885, 0.555, 0.03, 0.03, sw, e=4, line=False, z1=0.34)
        col(p, f"leg-front-{k}", "rack", "rack", 1.1, x, 0.06, 1.885, 0.15, 0.03, 0.03, -sw, e=4, line=False, z1=0.305)
    lay(p, "ridge", "rack", "rack2", 1.2, 0.07, 1.03, 1.825, 1.885, 0.322, 0.03, sway=0.008, e=4, line=False)
    lay(p, "tie-front", "rack", "rack2", 1.2, 0.07, 1.03, 0.0, 0.06, -0.2, 0.03, sway=-0.008, e=4, line=False)
    for k in "ab":
        run(p, f"bearer-{k}", f"bearer-{k}", "wood2", 1.5, [(0.05, 0.02, -0.11, 0.05, 0.02, 4), (0.056, 0.022, 0.0, 0.053, 0.022, 4), (0.05, 0.02, 0.11, 0.05, 0.02, 4)], line=False)
    lay(p, "light-outer", "window", "sky", 2, 0.08, 1.02, 1.4, 1.82, 0.07, 0.006, sway=0.008, e=8, line=False)
    lay(p, "outer-a-pane", "outer-a", "sky", 3, 0.09, 0.54, 0.2, 0.89, 0.045, 0.006, sway=0.008, e=8, line=False)
    lay(p, "outer-b-pane", "outer-b", "sky", 3, 0.56, 1.01, 0.2, 1.29, 0.045, 0.006, sway=-0.008, e=8, line=False)
    lay(p, "bay-light", "outer-a", "paint", 5.05, 0.09, 0.5, 0.92, 1.29, 0.045, 0.005, sway=0.008, e=8, line=False)
    rod(p, "drip", "outer-a", "paint2", 3.4, (0.1, 0.205, 0.09, 0.03), (0.32, 0.213, 0.091, 0.031), (0.53, 0.205, 0.09, 0.03), line=False)
    col(p, "jamb-a", "window", "paint", 4, 0.03, 0.16, 1.84, 0.009, 0.03, 0.106, 0.008, e=5)
    col(p, "jamb-b", "window", "paint", 4, 1.07, 0.16, 1.84, 0.009, 0.03, 0.106, -0.008, e=5)
    lay(p, "head", "window", "paint", 4.1, 0.0, 1.1, 1.84, 1.9, 0.009, 0.106, sway=0.008, e=5)
    lay(p, "sill", "window", "paint", 4.1, 0.0, 1.1, 0.1, 0.16, 0.009, 0.106, sway=-0.008, e=5)
    lay(p, "transom", "window", "paint", 4.2, 0.06, 1.04, 1.31, 1.38, 0.06, 0.055, sway=0.008, e=5)
    lay(p, "light-inner", "window", "sky", 4.4, 0.07, 1.03, 1.39, 1.83, -0.08, 0.006, sway=-0.008, e=8, line=False)
    lens(p, "jamb-shade", "window", "paint2", 4.6, (1.105, 0.18, 0.04, 0.022, 0.06), (1.107, 0.7, 0.062, 0.022, 0.04), (1.105, 1.2, 0.086, 0.02, 0.016))
    lay(p, "inner-a-pane", "inner-a", "sky", 5, 0.07, 0.5, 0.17, 1.3, -0.12, 0.006, sway=-0.008, e=8, line=False)
    lay(p, "inner-b-pane", "inner-b", "sky", 5, 0.6, 1.03, 0.17, 1.3, -0.12, 0.006, sway=0.008, e=8, line=False)
    col(p, "inner-a-stile", "inner-a", "paint", 5.2, 0.524, 0.14, 1.33, -0.12, 0.026, 0.02, 0.006)
    col(p, "inner-b-stile", "inner-b", "paint", 5.2, 0.576, 0.14, 1.33, -0.12, 0.026, 0.02, -0.006)
    drop(p, "lever-inner", "handle-inner", "iron2", 6, (0.55, 0.675, -0.152), (0.03, 0.06, 0.012))
    drop(p, "lever-outer", "handle-outer", "iron2", 3.6, (0.55, 0.675, 0.008), (0.03, 0.06, 0.012))
    for name, x0, x1, y in (("lug-a-low", -0.03, 0.01, 0.5), ("lug-a-top", -0.08, 0.0, 1.5), ("lug-b-low", 1.1, 1.18, 0.5), ("lug-b-top", 1.1, 1.18, 1.5)):
        rod(p, name, "window", "iron2", 4.8, (x0, y + 0.004, 0.07, 0.03), (x1, y - 0.003, 0.07, 0.031), line=False)
    hide(p, E_, "leg-rear-a", "leg-rear-b")
    hide(p, F_, "leg-front-a", "leg-rear-a", "runner-a", "bearer-a")


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.4, 0.0), (0.5, 0.05), (1.5, 0.0), (1.6, -0.14), (0.5, -0.2), (-0.3, -0.13)])
    s.ground(F_, "ground", ROOT, [(-0.5, 0.0), (0.2, 0.05), (0.88, 0.0), (0.98, -0.14), (0.2, -0.2), (-0.42, -0.13)])
    s.ground(P_, "ground", ROOT, [(0.5, -0.36), (1.28, -0.34), (1.3, 0.5), (1.6, 0.3), (1.62, -0.4), (1.0, -0.7)])
    for k, x, sw in (("a", 0.035, 0.015), ("b", 1.065, -0.015)):
        run(p, f"runner-{k}", "rack", "rack", 1, [(x, 0.0375, -0.25, 0.0375, 0.0375, 3), (x + sw, 0.04, 0.2, 0.04, 0.04, 3), (x, 0.0375, 0.62, 0.0375, 0.0375, 3)], line=False)
        col(p, f"leg-rear-{k}", "rack", "rack2", 1.05, x, 0.075, 1.885, 0.55, 0.0375, 0.0375, sw, e=3, line=False, z1=0.345)
        col(p, f"leg-front-{k}", "rack", "rack", 1.1, x, 0.075, 1.885, 0.155, 0.0375, 0.0375, -sw, e=3, line=False, z1=0.31)
    lay(p, "ridge", "rack", "rack2", 1.2, 0.075, 1.025, 1.81, 1.885, 0.328, 0.0375, sway=0.015, e=3, line=False)
    col(p, "box", "window", "paint", 4, 0.55, 0.1, 1.9, 0.008, 0.55, 0.107, 0.012, e=6)
    lay(p, "outer-a-pane", "outer-a", "sky", 3, 0.09, 0.53, 0.22, 0.86, 0.121, 0.006, sway=0.012, e=6, line=False)
    lay(p, "outer-b-pane", "outer-b", "sky", 3, 0.57, 1.01, 0.22, 1.3, 0.121, 0.006, sway=-0.012, e=6, line=False)
    lay(p, "light-outer", "window", "sky", 3, 0.09, 1.01, 1.43, 1.81, 0.121, 0.006, sway=0.012, e=6, line=False)
    lay(p, "inner-a-pane", "inner-a", "sky", 5, 0.08, 0.52, 0.2, 1.31, -0.105, 0.006, sway=-0.012, e=6, line=False)
    lay(p, "inner-b-pane", "inner-b", "sky", 5, 0.58, 1.02, 0.2, 1.31, -0.105, 0.006, sway=0.012, e=6, line=False)
    lay(p, "light-inner", "window", "sky", 5, 0.08, 1.02, 1.44, 1.82, -0.105, 0.006, sway=-0.012, e=6, line=False)
    lens(p, "box-shade", "window", "paint2", 5.5, (1.11, 0.16, 0.03, 0.04, 0.075), (1.115, 0.6, 0.05, 0.042, 0.055), (1.11, 1.05, 0.075, 0.035, 0.025))
    drop(p, "lever-inner", "handle-inner", "iron2", 6, (0.55, 0.66, -0.118), (0.045, 0.085, 0.012))
    drop(p, "lever-outer", "handle-outer", "iron2", 3.6, (0.55, 0.66, 0.134), (0.045, 0.085, 0.012))
    for name, x0, x1, y in (("lug-a-low", -0.09, 0.0, 0.5), ("lug-a-top", -0.09, 0.0, 1.5), ("lug-b-low", 1.1, 1.19, 0.5), ("lug-b-top", 1.1, 1.19, 1.5)):
        rod(p, name, "window", "iron2", 4.8, (x0, y + 0.006, 0.05, 0.0375), (x1, y - 0.005, 0.05, 0.04), line=False)
    hide(p, E_, "leg-rear-a", "leg-rear-b", "lever-outer")
    hide(p, F_, "leg-front-a", "leg-rear-a", "runner-a")


SHEETS = [
    (50, s50,
     [("Two windows one behind the other in one deep box: white paint as bare paper in pencil, each layer of sheet glass one pale ultramarine wash, the empty upper bay of the outer casement is a reserved paper light seen through the inner glass and holds two shards; the bolt with its hanging lever in the middle, the branched crack on the active inner pane, sienna paint flakes on the lower rails.",
       "Zwei Fenster hintereinander in einem tiefen Kasten: weiße Farbe als blankes Papier im Bleistift, jede Glasschicht eine helle Lavierung in Ultramarin, das leere obere Feld des Außenflügels ist ein ausgespartes Papierlicht hinter dem Innenglas und hält zwei Scherben; der Baskül mit hängendem Hebel in der Mitte, der verzweigte Sprung in der Scheibe des inneren Gehflügels, Farbschuppen in Siena auf den unteren Schenkeln."),
      ("Box 1.10 x 1.80 m and 0.23 m deep; casement members 55 mm; bolt rod painted 15 mm wide, lugs 25 mm, pencil cracks 6 mm; nail heads painted 16 mm, mortar smears 12 mm proud of the lining; the rack legs 60 mm.",
       "Kasten 1,10 x 1,80 m und 0,23 m tief; Flügelhölzer 55 mm; Baskülstange 15 mm breit gemalt, Bankeisen 25 mm, Sprünge im Bleistift 6 mm; Nagelköpfe 16 mm gemalt, Mörtelschmierer 12 mm vor dem Futter; Bockbeine 60 mm."),
      ("The frames of the four transom lights merge into box, transom and one mullion per layer; putty merges into the rails; rails are round brush lines; the two shards are pointed deep-blue slivers standing in the rebate corners with a pencil line along the broken edge; the raw back of lining b carries three dragged ochre smears and six sienna nail heads along each edge (front view), the head two smears (front view and plan).",
       "Die Rahmen der vier Oberlichter gehen in Kasten, Kämpfer und je einem Pfosten pro Schicht auf; der Kitt geht in den Schenkeln auf; die Schenkel sind runde Pinselstriche; die beiden Scherben sind spitze tiefblaue Splitter in den Falzecken mit einer Bleistiftlinie an der Bruchkante; die rohe Rückseite von Futter b trägt drei gezogene Schmierer in Ocker und sechs Nagelköpfe in Siena an jeder Kante (Vorderansicht), der Kopf zwei Schmierer (Vorderansicht und Grundriss)."),
      ("Cover strip and rod of the outer pair, keeps, turn buttons, screws; smears and nails of lining a, which no view shows.",
       "Schlagleiste und Stange des äußeren Paars, Schließbleche, Vorreiber, Schrauben; Schmierer und Nägel von Futter a, das keine Ansicht zeigt.")],
     [("The box is a ring of two jambs, head and sill with two transoms across it; eight thin glass sheets stand in two planes inside, every casement a frame of two stiles and two rails round its own sheet on its own hinge bone.",
       "Der Kasten ist ein Ring aus zwei Gewänden, Kopf und Sohle mit zwei Kämpfern darin; acht dünne Glasscheiben stehen in zwei Ebenen im Inneren, jeder Flügel ein Rahmen aus zwei aufrechten Hölzern und zwei Schenkeln um seine eigene Scheibe auf seinem eigenen Bandknochen."),
      ("Glass sheets 8 mm thick, second-touch bodies 4 to 12 mm proud of jamb b, sill and the stiles on the shadow side.",
       "Glasscheiben 8 mm dick, Körper der zweiten Lavierung 4 bis 12 mm vorstehend an Gewände b, Sohle und den aufrechten Hölzern der Schattenseite."),
      ("Rails and lugs are round strokes, the wedges tapered soft bars; the missing pane is left open with two pointed shard sheets in the rebate corners; mortar smears are thin shells on lining b and head, nail heads small dabs.",
       "Schenkel und Bankeisen sind runde Striche, die Keile verjüngte weiche Stäbe; die fehlende Scheibe bleibt offen mit zwei spitzen Scherbenplatten in den Falzecken; Mörtelschmierer sind dünne Schalen auf Futter b und Kopf, Nagelköpfe kleine Tupfer."),
      ("Ground wash; hinges only as pencil capsules; the cracked pane is whole under its three pencil capsules.",
       "Bodenlavierung; Bänder nur als Bleistiftkapseln; die gesprungene Scheibe ist unter ihren drei Bleistiftkapseln ganz.")]),
    (100, s100,
     [("The deep white box with two blue glass layers; bolt, lever, drip, crack and the shorter outer pane of the lost bay stay.",
       "Der tiefe weiße Kasten mit zwei blauen Glasschichten; Baskül, Hebel, Wetterschenkel, Sprung und die kürzere Außenscheibe des verlorenen Feldes bleiben."),
      ("Members painted 60 mm, bolt and lugs 30 mm (0.3 mm on paper), glazing bars 30 mm.",
       "Hölzer 60 mm gemalt, Baskül und Bankeisen 30 mm (0,3 mm auf dem Papier), Sprossen 30 mm."),
      ("Each transom light pair is one sheet per layer; the outer casements keep only meeting stile, bar and pane; two paint flakes; one crack with one branch.",
       "Jedes Oberlichtpaar ist eine Scheibe pro Schicht; die Außenflügel behalten nur Mittelholz, Sprosse und Scheibe; zwei Farbschuppen; ein Sprung mit einem Ast."),
      ("Shards, mortar crusts, cover strip, gear case, hinge knuckles, the deep reflection.",
       "Scherben, Mörtelkrusten, Schlagleiste, Getriebekasten, Bandrollen, die tiefe Spiegelung.")],
     [("Ring of jambs, head and sill, one transom board and one inner transom stroke, glass sheets in two planes, the inner casements framed, the outer ones a sheet with bar and meeting stile.",
       "Ring aus Gewänden, Kopf und Sohle, ein Kämpferbrett und ein innerer Kämpferstrich, Glasscheiben in zwei Ebenen, die Innenflügel gerahmt, die Außenflügel eine Scheibe mit Sprosse und Mittelholz."),
      ("Glass sheets 10 mm, shade shell 15 mm proud of jamb b, sill pool 8 mm proud.",
       "Glasscheiben 10 mm, Schattenschale 15 mm vor Gewände b, Lache an der Sohle 8 mm vorstehend."),
      ("The rear legs and cross ties of the rack carry the darker swatch instead of a shade body.",
       "Die hinteren Beine und Querriegel des Bocks tragen den dunkleren Farbton statt eines Schattenkörpers."),
      ("Ground wash, rear base tie, all fittings but bolt and levers.",
       "Bodenlavierung, hinterer Fußriegel, alle Beschläge außer Baskül und Hebeln.")]),
    (200, s200,
     [("One white ring with a transom, blue glass behind blue glass, the meeting stiles as the middle line; the empty bay is the shorter outer sheet, the drip one neutral stroke, the sawn lug the short one of four sienna strokes.",
       "Ein weißer Ring mit Kämpfer, blaues Glas hinter blauem Glas, die Mittelhölzer als Mittellinie; das leere Feld ist die kürzere Außenscheibe, der Wetterschenkel ein neutraler Strich, das abgesägte Bankeisen der kurze von vier Strichen in Siena."),
      ("Jambs, head, sill and lugs painted 60 mm (0.3 mm on paper), levers a dab of 60 x 120 mm.",
       "Gewände, Kopf, Sohle und Bankeisen 60 mm gemalt (0,3 mm auf dem Papier), Hebel ein Tupfer von 60 x 120 mm."),
      ("Each casement is its glass sheet, the inner ones with their meeting stile; the rack is line-less neutral strokes.",
       "Jeder Flügel ist seine Glasscheibe, die inneren mit ihrem Mittelholz; der Bock besteht aus neutralen Strichen ohne Linie."),
      ("Bolt, crack, flakes, glazing bars, inner transom, cross ties, pencil details.",
       "Baskül, Sprung, Farbschuppen, Sprossen, innerer Kämpfer, Querriegel, Bleistiftdetails.")],
     [("Hollow ring of four soft boards with one transom, six glass sheets in two planes, two meeting stiles, one shade shell on jamb b.",
       "Hohler Ring aus vier weichen Brettern mit einem Kämpfer, sechs Glasscheiben in zwei Ebenen, zwei Mittelhölzer, eine Schattenschale an Gewände b."),
      ("Glass sheets 12 mm thick, shade shell 22 mm proud.", "Glasscheiben 12 mm dick, Schattenschale 22 mm vorstehend."),
      ("Legs, ridge and tie of the rack are soft bars of 60 mm in two neutral tones.", "Beine, First und Riegel des Bocks sind weiche Stäbe von 60 mm in zwei neutralen Tönen."),
      ("Ground wash, rear base tie, cross ties.", "Bodenlavierung, hinterer Fußriegel, Querriegel.")]),
    (500, s500,
     [("A pale blot in one pencil ring with blue panes, a paper band where the transom is, a sienna dot in the middle and the open A of the rack beside it.",
       "Ein heller Fleck in einem Bleistiftring mit blauen Scheiben, ein Papierband an der Stelle des Kämpfers, ein Punkt in Siena in der Mitte und daneben das offene A des Bocks."),
      ("Rack members and lugs painted 75 mm (0.15 mm on paper), lever dab 90 x 170 mm.", "Bockstäbe und Bankeisen 75 mm gemalt (0,15 mm auf dem Papier), Hebeltupfer 90 x 170 mm."),
      ("The box is one mass; frames, transom and mullions are the paper left between the washes; the lost pane is the shorter outer sheet.",
       "Der Kasten ist eine Masse; Rahmen, Kämpfer und Pfosten sind das zwischen den Lavierungen stehengelassene Papier; die verlorene Scheibe ist die kürzere Außenscheibe."),
      ("Wedges, base ties, drip, bolt, every pencil detail; the sawn lug is as long as the others.", "Keile, Fußriegel, Wetterschenkel, Baskül, jedes Bleistiftdetail; das abgesägte Bankeisen ist so lang wie die anderen.")],
     [("One soft block with glass sheets on both faces, each casement sheet on its own hinge bone, a neutral shade shell on side b, the rack as an open A of soft bars.",
       "Ein weicher Block mit Glasscheiben auf beiden Seiten, jede Flügelscheibe auf ihrem eigenen Bandknochen, eine neutrale Schattenschale auf Seite b, der Bock als offenes A aus weichen Stäben."),
      ("Sheets 12 mm proud of the block, shade shell 40 mm proud.", "Scheiben 12 mm vor dem Block, Schattenschale 40 mm vorstehend."),
      ("The box is solid at this scale; the outer lever sits on the street face.", "Der Kasten ist in diesem Maßstab massiv; der äußere Hebel sitzt auf der Straßenseite."),
      ("Ground wash, wedges, base ties.", "Bodenlavierung, Keile, Fußriegel.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    SOFT.clear()
    page = Garden(PATH, scale, INK)
    artist(page)
    pool(page, set(SOFT))
    page.solids = [solid for solid in page.solids if solid["id"] != "bay-light"]
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
