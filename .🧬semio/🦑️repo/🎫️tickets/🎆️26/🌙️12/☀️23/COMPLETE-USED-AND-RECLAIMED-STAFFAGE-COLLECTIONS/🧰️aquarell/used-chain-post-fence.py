"""⛓️ Used cast-iron chain post fence in aquarell at 1:50, 1:100, 1:200 and 1:500: four turned posts as pale neutral washes with a neutral touch on the side away from the light and a sienna rust film at the foot, two old chains as strings of sienna brush beads and the galvanised replacement as a pale ultramarine one, concrete footings as pale washes under the blue ground stroke with moss in sap green. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, cut, lathe

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
from garden import Garden

PATH, ROOT = "🧱️components/used-chain-post-fence", "ground"
INK = {
    "iron": ("cast-iron", "neutral-tint-pale", .86), "iron2": ("cast-iron", "neutral-tint", .62), "rust": ("cast-iron", "burnt-sienna", .68), "paper": ("cast-iron", "paper", .95),
    "old": ("chain-old", "burnt-sienna", .7), "galv": ("chain-galv", "ultramarine-pale", .82),
    "stone": ("concrete", "neutral-tint-pale", .9), "stone2": ("concrete", "neutral-tint", .66), "moss": ("concrete", "sap-green", .72),
}
NOTES = text("Used cast-iron chain post fence along a lawn, painted wet: the four turned posts are pale neutral washes with a neutral touch on the side away from the light, a sienna rust film at the foot and rust runs below the eyes, the two old chains are strings of sienna brush beads, the galvanised replacement between them a pale ultramarine one, the concrete footings pale washes under the blue ground stroke with moss in sap green; post 1 ends in its broken neck, posts 2 and 4 lean.", "Gebrauchte gusseiserne Kettenabsperrung an einem Rasen, nass gemalt: die vier gedrehten Pfosten sind helle Neutraltinte mit einem neutralen Tupfer auf der lichtabgewandten Seite, einem Rostfilm in Siena am Fuss und Rostläufen unter den Ösen, die zwei alten Ketten sind Schnüre aus Pinselperlen in Siena, die verzinkte Ersatzkette dazwischen eine in hellem Ultramarin, die Betonfundamente helle Lavierungen unter dem blauen Bodenstrich mit Moos in Saftgrün; Pfosten 1 endet in seinem abgebrochenen Hals, die Pfosten 2 und 4 neigen sich.")
CHAINS = ((1, "old"), (2, "galv"), (3, "old"))
SWAY = ((0.0, 0.002, -0.002, 0.001), (0.001, -0.002, 0.002, 0.0), (-0.001, 0.002, 0.001, -0.002), (0.002, 0.0, -0.002, 0.002))


def body(p, id, bone, ink, z, sections, **how):
    """🫧 A soft body along its bone: sections (u, v, w, half depth, half width[, exponent])."""
    material, swatch, tone = INK[ink]
    p.soft(id, bone, sections, swatch, material, tone, z, **how)


def lug(p, id, bone, v, reach, radius, **how):
    """🪝 One eye as a short brush line across the post axis at the height of the chain."""
    material, swatch, tone = INK["old"]
    p.tube(id, bone, [(1.2, v - reach, 0, radius, radius), (1.2, v + reach, 0, radius, radius)], swatch, material, tone, 4, line=False, tips=False, **how)


def at(p, bone, points):
    """📍 Points (u up the post, v towards the light) of a post carried to the side elevation, so a leaning post takes its strokes along."""
    return [(*p.world(bone, (q[0], q[1], 0))[:2], *q[2:]) for q in points]


def rounded(outline, steps=3):
    """🪢 The curve of the brush through the placed points of a wash, lifted corners kept, for the plate that carries it."""
    out, count = [], len(outline)
    for i in range(count):
        a, b, c, d = (outline[(i + j) % count] for j in (-1, 0, 1, 2))
        for step in range(steps):
            t = step / steps
            hard = len(b) > 2 or len(c) > 2
            out.append(tuple(b[m] + (c[m] - b[m]) * t if hard else 0.5 * (2 * b[m] + (c[m] - a[m]) * t + (2 * a[m] - 5 * b[m] + 4 * c[m] - d[m]) * t * t + (3 * b[m] - a[m] - 3 * c[m] + d[m]) * t ** 3) for m in (0, 1)))
    return out


def touch(p, id, bone, ink, z, outline, half):
    """💧 A second touch on the face of a footing (u, v): the glaze in the side elevation and a thin plate of its curve standing proud on both faces."""
    material, swatch, tone = INK[ink]
    p.s.glaze(E_, id, bone, at(p, bone, outline), swatch, tone, z)
    p.add(cut(id, bone, material, swatch, [q[:2] for q in rounded(outline)], "xy", -half, half, role="texture", tone=tone - .12))


def post(p, k, profile, cap, line=True):
    """🗼 One turned post as a soft body: (height above the footing base, radius), each ring shifted by a hand-chosen sway; post 1 ends at its broken neck."""
    sway = SWAY[k - 1]
    body(p, f"post-{k}", f"post-{k}", "iron", 3, [(u, sway[i % 4], sway[(i + 1) % 4], r, r * (1 + sway[(i + 2) % 4])) for i, (u, r) in enumerate(profile)], cap=cap, line=line)


def footing(p, k, half, low=0.006, line=True):
    """🧱 One footing block as a pillow body under the ground line."""
    sway = SWAY[k - 1]
    body(p, f"footing-{k}", f"post-{k}", "stone", 1, [(low, sway[0], 0, half - 0.004, half - 0.002, 6), (0.25, sway[1], 0, half + sway[2], half, 6), (0.496, sway[3], 0, half - 0.002, half - 0.001, 6)], cap=(0.004, 0.004), line=line)


def chain(p, link, last, cap, lift=0.0):
    """⛓️ The three chains piece by piece, each a line-less brush bead on its own bone: (along, half height, half width); `lift` sets a stroke painted fatter than the links off towards its upper side, so that the unhooked chain lies on the lawn."""
    for n, ink in CHAINS:
        for j in range(1, 14):
            bone = f"chain-{n}-{j:02d}"
            body(p, bone, bone, ink, (5, 2, 5), [(u, lift, 0, a, b) for u, a, b in (last if j == 13 else link)], line=False, cap=cap, flow=0)


def moss3(p, k, outline, proud):
    """🌿 The moss on the top of a footing as a thin plate of its hand-drawn outline (v towards the light, w to the left)."""
    p.add(cut(f"moss-{k}", f"post-{k}", "concrete", "sap-green", rounded(outline), "yz", 0.49, 0.5 + proud, role="texture", tone=.6))


def front(p):
    """🙈 The front view shows the nearest post and the chain that swings; the three posts and two chains exactly behind would double every wash."""
    keep = lambda shape: shape["bone"] in ("ground", "post-4") or shape["bone"].startswith("chain-1")
    p.s.views[F_] = [shape for shape in p.s.views[F_] if keep(shape)]


def veil(p, sections, cap):
    """📄 Two layers of paper under the nearest post in the front view, so the chain behind it does not show through its pale wash."""
    for name in ("a", "b"):
        body(p, f"post-4-paper-{name}", "post-4", "paper", 2.5, [(u, 0, 0, r, r) for u, r in sections], cap=cap, line=False, views=(F_,), solid=False)


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-2.95, 0.0), (-1.5, 0.004), (0.5, 0.002), (2.98, 0.0), (3.0, -0.016), (1.0, -0.03), (-1.2, -0.027), (-2.93, -0.014)])
    s.ground(F_, "ground", ROOT, [(-0.34, 0.0), (0.0, 0.004), (0.36, 0.0), (0.38, -0.016), (0.1, -0.03), (-0.32, -0.018)])
    s.ground(P_, "ground", ROOT, [(-2.4, -0.17), (0.0, -0.2), (2.72, -0.17), (2.8, 0.05), (2.86, -0.12), (2.6, -0.3), (0.0, -0.33), (-2.2, -0.27)])
    profile = [(0.502, 0.073), (0.555, 0.075), (0.572, 0.066), (0.625, 0.066), (0.642, 0.046), (0.665, 0.042), (0.9, 0.039), (1.15, 0.035), (1.248, 0.034), (1.262, 0.044), (1.276, 0.044), (1.287, 0.03), (1.302, 0.028), (1.316, 0.043), (1.35, 0.05), (1.384, 0.04), (1.398, 0.014)]
    veil(p, profile, (0.004, 0.004))
    for k in (1, 2, 3, 4):
        bone = f"post-{k}"
        footing(p, k, 0.15)
        touch(p, f"footing-shade-{k}", bone, "stone2", 1.1, [(0.02, -0.02), (0.018, -0.138, K), (0.3, -0.14), (0.44, -0.137), (0.33, -0.112), (0.14, -0.085)], 0.154)
        post(p, k, profile[:13] if k == 1 else profile, (0.004, 0.003 if k == 1 else 0.004))
        body(p, f"rust-film-{k}", bone, "rust", (3.2, 3.2, 2.9), [(0.503, 0, 0, 0.079, 0.079), (0.516, 0, 0, 0.08, 0.08), (0.53, 0, 0, 0.078, 0.078)], line=False, cap=(0.003, 0.003), flow=0)
        shade = [(0.54, -0.03, -0.012, 0.03, 0.045), (0.62, -0.026, -0.012, 0.028, 0.04), (0.66, -0.014, -0.008, 0.018, 0.026), (0.9, -0.013, -0.008, 0.017, 0.025), (1.2, -0.012, -0.007, 0.015, 0.022), (1.268, -0.018, -0.008, 0.018, 0.028), (1.295, -0.01, -0.006, 0.012, 0.018)]
        if k > 1: shade += [(1.33, -0.02, -0.01, 0.018, 0.028), (1.365, -0.02, -0.01, 0.02, 0.03), (1.388, -0.012, -0.006, 0.01, 0.016)]
        body(p, f"post-shade-{k}", bone, "iron2", 3.3, shade, line=False, proud=(-0.018, -0.012), views=(E_, P_), cap=(0.008, 0.006))
        s.glaze(E_, f"plinth-core-{k}", bone, at(p, bone, [(0.535, -0.068), (0.56, -0.068), (0.585, -0.06), (0.615, -0.06), (0.6, -0.046), (0.56, -0.05)]), "sepia", .5, 3.4)
        s.pencil(E_, f"plinth-line-{k}", bone, at(p, bone, [(0.574, 0.063), (0.569, 0.02), (0.57, -0.02), (0.574, -0.062)]), 3.6)
        s.pencil(E_, f"collar-line-{k}", bone, at(p, bone, [(1.27, 0.041), (1.266, 0.0), (1.27, -0.041)]), 3.6)
        for name, v in (("a", 0.084), ("b", -0.084)):
            if (k, name) in ((1, "a"), (4, "b")): continue
            s.wash(E_, f"eye-{k}-{name}", bone, at(p, bone, ring(1.2, v, [0.028, 0.026, 0.029, 0.027, 0.028, 0.026, 0.029])), "burnt-sienna", .7, 4, role="texture", holes=[at(p, bone, ring(1.2, v, [0.014, 0.013, 0.015, 0.013, 0.014]))])
            p.add(lathe(f"eye-{k}-{name}", bone, "chain-old", "burnt-sienna", [(-0.006, 0.021), (0.0, 0.028), (0.006, 0.021), (0.0, 0.014), (-0.006, 0.021)], [0, 0, 1], (1.2, v, 0), role="texture", tone=.55))
            lug(p, f"eye-{k}-{name}", bone, v, 0.027, 0.006, views=(P_,), solid=False)
            run = -1 if name == "b" else 1
            s.glaze(E_, f"rust-run-{k}-{name}", bone, at(p, bone, [(1.19, run * 0.034), (1.186, run * 0.016), (1.1, run * 0.014), (1.03, run * 0.02), (1.0, run * 0.026), (1.08, run * 0.032)]), "burnt-sienna", .68, 3.5)
        if k == 1:
            s.glaze(E_, "stub-rust", bone, at(p, bone, [(1.288, 0.024), (1.304, 0.02), (1.307, -0.016), (1.292, -0.024), (1.282, 0.0)]), "burnt-sienna", .68, 3.5)
            s.pencil(E_, "stub-break", bone, at(p, bone, [(1.3, 0.028), (1.312, 0.012), (1.298, 0.0), (1.313, -0.013), (1.302, -0.027)]), 3.6, curve=False)
        else:
            s.glaze(E_, f"lichen-{k}", bone, at(p, bone, [(1.386, 0.03), (1.397, 0.008), (1.38, -0.004), (1.364, 0.02), (1.37, 0.036)]), "sap-green", .72, 3.5)
        if k != 2:
            s.glaze(E_, f"moss-{k}", bone, at(p, bone, [(0.496, 0.142), (0.498, 0.03), (0.476, 0.05), (0.468, 0.12)]), "sap-green", .72, 1.2)
            s.glaze(P_, f"moss-{k}", bone, [(q[0] + (-2.55, -0.85, 0.85, 2.55)[k - 1], q[1]) for q in ((-0.14, 0.04), (-0.13, 0.135), (-0.03, 0.14), (-0.07, 0.09), (-0.1, 0.06))], "sap-green", .72, 1.2)
            moss3(p, k, [(0.14, 0.04), (0.13, 0.135), (0.03, 0.14), (0.07, 0.09), (0.1, 0.06)], 0.006)
    for k, flake in ((2, 0.94), (3, 0.8)):
        bone = f"post-{k}"
        s.glaze(E_, f"flake-{k}", bone, at(p, bone, [(flake, 0.03), (flake + 0.05, 0.033), (flake + 0.09, 0.02), (flake + 0.04, 0.008)]), "paper", .95, 3.45)
        s.glaze(E_, f"flake-rust-{k}", bone, at(p, bone, [(flake + 0.03, 0.026), (flake + 0.055, 0.026), (flake + 0.045, 0.014)]), "burnt-sienna", .68, 3.5)
    s.pencil(E_, "mower-scuff", "post-3", at(p, "post-3", [(0.545, 0.07), (0.538, 0.03), (0.546, -0.01)]), 3.6)
    s.glaze(E_, "footing-cool", "post-1", at(p, "post-1", [(0.3, 0.14), (0.47, 0.138), (0.46, 0.06), (0.36, 0.1)]), "shadow-blue", .75, 1.15)
    body(p, "post-shade-front", "post-4", "iron2", 3.3, [(0.54, 0, 0.034, 0.02, 0.026), (0.63, 0, 0.03, 0.02, 0.024), (0.67, 0, 0.016, 0.012, 0.016), (1.2, 0, 0.013, 0.012, 0.014), (1.27, 0, 0.02, 0.012, 0.018), (1.3, 0, 0.012, 0.01, 0.012), (1.35, 0, 0.022, 0.014, 0.02), (1.385, 0, 0.014, 0.01, 0.012)], line=False, views=(F_,), solid=False, cap=(0.008, 0.006))
    chain(p, [(0.0, 0.007, 0.007), (0.014, 0.018, 0.006), (0.05, 0.019, 0.006), (0.064, 0.007, 0.009), (0.078, 0.006, 0.018), (0.116, 0.006, 0.019), (0.13, 0.006, 0.007)], [(0.0, 0.007, 0.007), (0.014, 0.018, 0.006), (0.046, 0.019, 0.006), (0.059, 0.007, 0.007)], (0.003, 0.003))
    front(p)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-2.96, 0.0), (-1.0, 0.006), (1.0, 0.004), (2.99, 0.0), (3.02, -0.026), (0.8, -0.05), (-1.4, -0.046), (-2.94, -0.024)])
    s.ground(F_, "ground", ROOT, [(-0.34, 0.0), (0.0, 0.006), (0.36, 0.0), (0.4, -0.026), (0.1, -0.05), (-0.32, -0.03)])
    s.ground(P_, "ground", ROOT, [(-2.4, -0.17), (0.0, -0.21), (2.72, -0.17), (2.8, 0.06), (2.88, -0.12), (2.6, -0.32), (0.0, -0.36), (-2.2, -0.28)])
    profile = [(0.502, 0.074), (0.6, 0.072), (0.63, 0.048), (0.9, 0.041), (1.24, 0.036), (1.265, 0.046), (1.29, 0.031), (1.312, 0.042), (1.35, 0.051), (1.386, 0.038), (1.398, 0.016)]
    veil(p, profile, (0.004, 0.004))
    for k in (1, 2, 3, 4):
        bone = f"post-{k}"
        footing(p, k, 0.15)
        touch(p, f"footing-shade-{k}", bone, "stone2", 1.1, [(0.03, -0.03), (0.026, -0.134, K), (0.42, -0.134), (0.26, -0.1)], 0.156)
        post(p, k, profile[:7] if k == 1 else profile, (0.004, 0.004))
        body(p, f"rust-film-{k}", bone, "rust", (3.2, 3.2, 2.9), [(0.504, 0, 0, 0.08, 0.08), (0.522, 0, 0, 0.082, 0.082), (0.54, 0, 0, 0.079, 0.079)], line=False, cap=(0.004, 0.004), flow=0)
        shade = [(0.56, -0.03, -0.012, 0.03, 0.044), (0.63, -0.018, -0.01, 0.022, 0.03), (0.9, -0.014, -0.008, 0.018, 0.026), (1.22, -0.013, -0.008, 0.016, 0.024), (1.28, -0.014, -0.008, 0.014, 0.022)]
        if k > 1: shade += [(1.33, -0.02, -0.01, 0.02, 0.03), (1.38, -0.014, -0.008, 0.012, 0.018)]
        body(p, f"post-shade-{k}", bone, "iron2", 3.3, shade, line=False, proud=(-0.02, -0.012), views=(E_, P_), cap=(0.01, 0.008))
        for name, v in (("a", 0.07), ("b", -0.07)):
            if (k, name) in ((1, "a"), (4, "b")): continue
            lug(p, f"eye-{k}-{name}", bone, v, 0.032, 0.015)
        if k in (1, 3):
            s.glaze(E_, f"rust-run-{k}", bone, at(p, bone, [(1.18, -0.036), (1.176, -0.014), (1.06, -0.014), (0.98, -0.024), (1.06, -0.034)]), "burnt-sienna", .68, 3.5)
        if k == 1:
            s.glaze(E_, "stub-rust", bone, at(p, bone, [(1.282, 0.026), (1.306, 0.02), (1.308, -0.018), (1.286, -0.026)]), "burnt-sienna", .68, 3.5)
        if k in (1, 4):
            s.glaze(E_, f"moss-{k}", bone, at(p, bone, [(0.496, 0.142), (0.498, 0.02), (0.468, 0.05), (0.462, 0.12)]), "sap-green", .72, 1.2)
            s.glaze(P_, f"moss-{k}", bone, [(q[0] + (-2.55, 0, 0, 2.55)[k - 1], q[1]) for q in ((-0.14, 0.03), (-0.13, 0.136), (-0.02, 0.14), (-0.08, 0.08))], "sap-green", .72, 1.2)
            moss3(p, k, [(0.14, 0.03), (0.13, 0.136), (0.02, 0.14), (0.08, 0.08)], 0.01)
    s.glaze(E_, "lichen-3", "post-3", at(p, "post-3", [(1.385, 0.032), (1.398, 0.006), (1.374, -0.004), (1.36, 0.03)]), "sap-green", .72, 3.5)
    s.pencil(E_, "plinth-line-2", "post-2", at(p, "post-2", [(0.606, 0.07), (0.6, 0.0), (0.606, -0.07)]), 3.6)
    s.pencil(E_, "plinth-line-4", "post-4", at(p, "post-4", [(0.606, 0.07), (0.6, 0.0), (0.606, -0.07)]), 3.6)
    body(p, "post-shade-front", "post-4", "iron2", 3.3, [(0.56, 0, 0.034, 0.02, 0.026), (0.64, 0, 0.018, 0.014, 0.018), (1.22, 0, 0.014, 0.012, 0.015), (1.3, 0, 0.012, 0.01, 0.012), (1.35, 0, 0.022, 0.014, 0.02), (1.385, 0, 0.014, 0.01, 0.012)], line=False, views=(F_,), solid=False, cap=(0.008, 0.006))
    chain(p, [(0.0, 0.012, 0.012), (0.034, 0.02, 0.015), (0.066, 0.014, 0.015), (0.098, 0.02, 0.015), (0.13, 0.012, 0.012)], [(0.0, 0.012, 0.012), (0.03, 0.02, 0.015), (0.059, 0.012, 0.012)], (0.005, 0.005))
    front(p)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-2.98, 0.0), (-0.6, 0.012), (1.4, 0.008), (3.0, 0.0), (3.06, -0.05), (0.8, -0.1), (-1.6, -0.09), (-2.95, -0.05)])
    s.ground(F_, "ground", ROOT, [(-0.36, 0.0), (0.0, 0.01), (0.38, 0.0), (0.44, -0.05), (0.1, -0.1), (-0.33, -0.06)])
    s.ground(P_, "ground", ROOT, [(-2.3, -0.18), (0.2, -0.23), (2.74, -0.18), (2.82, 0.08), (2.94, -0.12), (2.6, -0.36), (0.0, -0.42), (-2.1, -0.32)])
    profile = [(0.504, 0.076), (0.61, 0.072), (0.66, 0.046), (1.0, 0.041), (1.27, 0.04), (1.3, 0.042), (1.35, 0.054), (1.394, 0.03)]
    veil(p, profile, (0.006, 0.006))
    for k in (1, 2, 3, 4):
        bone = f"post-{k}"
        footing(p, k, 0.15)
        post(p, k, profile[:5] + [(1.3, 0.036)] if k == 1 else profile, (0.006, 0.006))
        shade = [(0.58, -0.034, -0.012, 0.034, 0.05), (0.68, -0.02, -0.01, 0.024, 0.034), (1.0, -0.018, -0.01, 0.022, 0.03), (1.28, -0.018, -0.01, 0.02, 0.03)]
        if k > 1: shade += [(1.35, -0.026, -0.012, 0.026, 0.036)]
        body(p, f"post-shade-{k}", bone, "iron2", 3.3, shade, line=False, proud=(-0.03, -0.016), views=(E_, P_), cap=(0.014, 0.012))
        for name, v in (("a", 0.066), ("b", -0.066)):
            if (k, name) in ((1, "a"), (4, "b")): continue
            lug(p, f"eye-{k}-{name}", bone, v, 0.032, 0.025)
    touch(p, "footing-shade-2", "post-2", "stone2", 1.1, [(0.04, -0.03), (0.03, -0.13, K), (0.42, -0.13), (0.24, -0.09)], 0.158)
    touch(p, "footing-shade-4", "post-4", "stone2", 1.1, [(0.04, -0.03), (0.03, -0.13, K), (0.42, -0.13), (0.24, -0.09)], 0.158)
    s.glaze(E_, "stub-rust", "post-1", at(p, "post-1", [(1.26, 0.03), (1.306, 0.024), (1.308, -0.024), (1.264, -0.03)]), "burnt-sienna", .68, 3.5)
    body(p, "rust-film-3", "post-3", "rust", (3.2, 3.2, 2.9), [(0.506, 0, 0, 0.083, 0.083), (0.535, 0, 0, 0.086, 0.086), (0.565, 0, 0, 0.082, 0.082)], line=False, cap=(0.006, 0.006), flow=0)
    s.glaze(E_, "moss-1", "post-1", at(p, "post-1", [(0.494, 0.14), (0.496, 0.0), (0.44, 0.04), (0.43, 0.12)]), "sap-green", .72, 1.2)
    s.glaze(P_, "moss-1", "post-1", [(-2.69, 0.02), (-2.68, 0.134), (-2.56, 0.14), (-2.63, 0.07)], "sap-green", .72, 1.2)
    moss3(p, 1, [(0.14, 0.02), (0.13, 0.134), (0.01, 0.14), (0.08, 0.07)], 0.016)
    body(p, "post-shade-front", "post-4", "iron2", 3.3, [(0.58, 0, 0.036, 0.022, 0.028), (0.68, 0, 0.02, 0.016, 0.02), (1.26, 0, 0.018, 0.016, 0.018), (1.35, 0, 0.026, 0.018, 0.022)], line=False, views=(F_,), solid=False, cap=(0.01, 0.01))
    chain(p, [(0.0, 0.022, 0.024), (0.065, 0.03, 0.028), (0.13, 0.022, 0.024)], [(0.0, 0.022, 0.024), (0.03, 0.03, 0.028), (0.059, 0.022, 0.024)], (0.01, 0.01), 0.01)
    front(p)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-3.0, 0.0), (0.2, 0.03), (3.04, 0.0), (3.14, -0.12), (0.4, -0.2), (-2.95, -0.12)])
    s.ground(F_, "ground", ROOT, [(-0.4, 0.0), (0.02, 0.03), (0.42, 0.0), (0.5, -0.12), (0.05, -0.2), (-0.36, -0.12)])
    s.ground(P_, "ground", ROOT, [(-2.2, -0.2), (0.4, -0.27), (2.76, -0.2), (2.84, 0.1), (3.04, -0.14), (2.6, -0.46), (-0.2, -0.52), (-2.0, -0.4)])
    profile = [(0.506, 0.082), (0.63, 0.07), (0.72, 0.052), (1.24, 0.05), (1.34, 0.066), (1.392, 0.034)]
    veil(p, profile, (0.008, 0.008))
    for k in (1, 2, 3, 4):
        bone = f"post-{k}"
        footing(p, k, 0.15, low=0.01, line=False)
        post(p, k, profile[:3] + [(1.2, 0.05), (1.3, 0.044)] if k == 1 else profile, (0.008, 0.008), line=False)
    for k in (2, 4):
        body(p, f"post-shade-{k}", f"post-{k}", "iron2", 3.3, [(0.56, -0.05, -0.014, 0.03, 0.05), (0.7, -0.034, -0.012, 0.022, 0.036), (0.9, -0.03, -0.012, 0.018, 0.03)], line=False, proud=(-0.03, -0.02), views=(E_, P_), cap=(0.02, 0.02))
    chain(p, [(0.0, 0.03, 0.032), (0.065, 0.038, 0.036), (0.13, 0.03, 0.032)], [(0.0, 0.03, 0.032), (0.03, 0.038, 0.036), (0.059, 0.03, 0.032)], (0.014, 0.014), 0.018)
    front(p)


SHEETS = [
    (50, s50,
     [("The fence as built: four turned posts with stepped plinth, tapered shaft, collar and ball, each with a neutral touch on the side away from the light, a sepia core in the plinth and a sienna rust film at the foot; the eyes as sienna rings with a paper hole; the chains link by link as brush beads, face-on links tall and edge-on links thin; the footings as pale pillows under the ground stroke with a neutral touch and moss.", "Die Absperrung wie gebaut: vier gedrehte Pfosten mit gestuftem Sockel, verjüngtem Schaft, Bund und Kugel, jeder mit einem neutralen Tupfer auf der lichtabgewandten Seite, einem Sepia-Kern im Sockel und einem Rostfilm in Siena am Fuss; die Ösen als Siena-Ringe mit Papierloch; die Ketten Glied für Glied als Pinselperlen, flach gesehene Glieder hoch und hochkant gesehene dünn; die Fundamente als helle Kissen unter dem Bodenstrich mit neutralem Tupfer und Moos."),
      ("True sizes: plinth 150 mm, shaft 84 to 68 mm, ball 100 mm, links 38 mm wide and 12 mm seen edge-on (10 mm bar), eyes 56 mm, footings 0.30 by 0.50 m.", "Wahre Masse: Sockel 150 mm, Schaft 84 bis 68 mm, Kugel 100 mm, Glieder 38 mm breit und hochkant 12 mm (Stab 10 mm), Ösen 56 mm, Fundamente 0,30 auf 0,50 m."),
      ("Traces as touches: the broken neck of post 1 in sienna with a pencil break, rust runs below the eyes, two flakes of paint as paper with a sienna touch, lichen on the three balls and moss on three footings in sap green, one mower scuff in pencil; the leans of posts 2 and 4 come from the bones. Each chain piece of two links is one bead body.", "Spuren als Tupfer: der abgebrochene Hals von Pfosten 1 in Siena mit Bleistiftbruch, Rostläufe unter den Ösen, zwei Farbabplatzer als Papier mit Siena-Tupfer, Flechten auf den drei Kugeln und Moos auf drei Fundamenten in Saftgrün, eine Mäherschramme in Bleistift; die Neigungen der Pfosten 2 und 4 kommen von den Knochen. Jedes Kettenstück aus zwei Gliedern ist ein Perlenkörper."),
      ("Link holes, welds, the hollow casting; in the front view the three posts and two chains exactly behind the nearest post (they would double every wash).", "Gliedöffnungen, Schweissnähte, der Hohlguss; in der Vorderansicht die drei Pfosten und zwei Ketten genau hinter dem nächsten Pfosten (sie würden jede Lavierung verdoppeln).")],
     [("Four post bodies of seventeen rings, each with a neutral shell 18 mm proud on the side away from the light and a sienna ring at the foot, six eye rings, 39 chain beads, four footing pillows with a neutral plate 4 mm proud on both faces and three moss plates.", "Vier Pfostenkörper aus siebzehn Ringen, jeder mit einer 18 mm vorstehenden neutralen Schale auf der lichtabgewandten Seite und einem Siena-Ring am Fuss, sechs Ösenringe, 39 Kettenperlen, vier Fundamentkissen mit einer 4 mm vorstehenden neutralen Platte auf beiden Flächen und drei Moosplatten."),
      ("As the 1:50 drawing.", "Wie die Zeichnung 1:50."),
      ("Each chain piece is one loft that swells flat for the face-on link and across for the edge-on link; the post is one continuous turned body.", "Jedes Kettenstück ist ein Loft, der für das flach gesehene Glied in der Höhe und für das hochkant gesehene in der Breite anschwillt; der Pfosten ist ein durchgehender Drehkörper."),
      ("Ground wash, rust runs, flakes, lichen, pencil lines (paint and pencil on the paper).", "Bodenlavierung, Rostläufe, Abplatzer, Flechten, Bleistiftlinien (Farbe und Bleistift auf dem Papier).")]),
    (100, s100,
     [("Posts of eleven rings with one neutral touch and the rust film, eyes as short sienna lugs, chains as swelling brush lines piece by piece, footings with a neutral touch; rust runs on posts 1 and 3, the sienna stub, lichen on one ball, moss on the end footings, two plinth lines in pencil.", "Pfosten aus elf Ringen mit einem neutralen Tupfer und dem Rostfilm, Ösen als kurze Siena-Nasen, Ketten als schwellende Pinsellinien Stück für Stück, Fundamente mit neutralem Tupfer; Rostläufe an den Pfosten 1 und 3, der Siena-Stumpf, Flechte auf einer Kugel, Moos auf den Endfundamenten, zwei Sockellinien in Bleistift."),
      ("Chains painted 40 mm high and 30 mm wide, eyes 30 mm, shaft 82 to 72 mm.", "Ketten 40 mm hoch und 30 mm breit gemalt, Ösen 30 mm, Schaft 82 bis 72 mm."),
      ("The plinth has one step; collar and neck are one pinch below the ball.", "Der Sockel hat eine Stufe; Bund und Hals sind eine Einschnürung unter der Kugel."),
      ("Single links, sepia cores, flakes, mower scuff, collar lines.", "Einzelne Glieder, Sepia-Kerne, Abplatzer, Mäherschramme, Bundlinien.")],
     [("Four post bodies with a neutral shell 20 mm proud and a sienna ring, six lug strokes, 39 chain strokes, footing pillows with a neutral plate 6 mm proud, two moss plates.", "Vier Pfostenkörper mit einer 20 mm vorstehenden neutralen Schale und einem Siena-Ring, sechs Nasenstriche, 39 Kettenstriche, Fundamentkissen mit einer 6 mm vorstehenden neutralen Platte, zwei Moosplatten."),
      ("Chain strokes 40 by 30 mm, lugs 30 mm round.", "Kettenstriche 40 auf 30 mm, Nasen 30 mm rund."),
      ("The eyes are solid lugs across the post axis.", "Die Ösen sind volle Nasen quer zur Pfostenachse."),
      ("Ground wash, rust runs, lichen, pencil lines.", "Bodenlavierung, Rostläufe, Flechte, Bleistiftlinien.")]),
    (200, s200,
     [("One wash per mass: each post a turned body of eight rings with a neutral touch, the chains as sienna and pale ultramarine brush lines, the footings as pale blocks under the ground stroke; the sienna stub of post 1, one rust film at post 3, moss on the first footing, a neutral touch on the two leaning footings.", "Eine Lavierung je Masse: jeder Pfosten ein Drehkörper aus acht Ringen mit neutralem Tupfer, die Ketten als Pinsellinien in Siena und hellem Ultramarin, die Fundamente als helle Blöcke unter dem Bodenstrich; der Siena-Stumpf von Pfosten 1, ein Rostfilm an Pfosten 3, Moos auf dem ersten Fundament, ein neutraler Tupfer an den zwei geneigten Fundamenten."),
      ("Chains painted 60 mm (0.3 mm on paper), shaft 82 mm, eyes as lugs 50 mm.", "Ketten 60 mm gemalt (0,3 mm auf dem Papier), Schaft 82 mm, Ösen als Nasen 50 mm."),
      ("Plinth, shaft and ball are one body; collar and neck are gone.", "Sockel, Schaft und Kugel sind ein Körper; Bund und Hals entfallen."),
      ("Rust runs, lichen, flakes, every pencil detail.", "Rostläufe, Flechten, Abplatzer, alle Bleistiftdetails.")],
     [("Four post bodies with a neutral shell 30 mm proud, six lugs, 39 chain strokes of 60 mm, four footing pillows, two neutral plates 8 mm proud, one sienna ring, one moss plate.", "Vier Pfostenkörper mit einer 30 mm vorstehenden neutralen Schale, sechs Nasen, 39 Kettenstriche von 60 mm, vier Fundamentkissen, zwei 8 mm vorstehende neutrale Platten, ein Siena-Ring, eine Moosplatte."),
      ("Chain strokes 60 by 56 mm, lugs 50 mm.", "Kettenstriche 60 auf 56 mm, Nasen 50 mm."),
      ("One stroke per chain bone, because every piece moves alone.", "Ein Strich je Kettenknochen, weil jedes Stück allein bewegt."),
      ("Ground wash, stub rust (paint on the paper).", "Bodenlavierung, Stumpfrost (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the fence: four pale sticks with a head, the first without, three swags as brush lines, two sienna and the middle one pale ultramarine, pale footing blots under the blue dash and a neutral drop low on the two leaning posts; nothing carries pencil, a ring round a 0.2 mm stick would be all line.", "Das Zeichen der Absperrung: vier helle Stäbe mit Kopf, der erste ohne, drei Girlanden als Pinsellinien, zwei in Siena und die mittlere in hellem Ultramarin, helle Fundamentflecken unter dem blauen Strich und ein neutraler Tropfen unten an den zwei geneigten Pfosten; nichts trägt Bleistift, ein Ring um einen Stab von 0,2 mm wäre nur Linie."),
      ("Shaft painted 100 mm, head 132 mm, chains 76 mm (twice the link width).", "Schaft 100 mm gemalt, Kopf 132 mm, Ketten 76 mm (doppelte Gliedbreite)."),
      ("The post is one body of six rings; the chains run into the shafts.", "Der Pfosten ist ein Körper aus sechs Ringen; die Ketten laufen in die Schäfte."),
      ("Eyes, rust, moss, footing touches, pencil.", "Ösen, Rost, Moos, Fundamenttupfer, Bleistift.")],
     [("Four post bodies, two of them with a neutral shell 30 mm proud low on the shaft, 39 chain strokes of 76 mm, four footing pillows.", "Vier Pfostenkörper, zwei davon mit einer 30 mm vorstehenden neutralen Schale unten am Schaft, 39 Kettenstriche von 76 mm, vier Fundamentkissen."),
      ("Shaft 100 mm, head 132 mm, chain strokes 76 by 72 mm.", "Schaft 100 mm, Kopf 132 mm, Kettenstriche 76 auf 72 mm."),
      ("One stroke per chain bone so that every pose and clip still moves the chains.", "Ein Strich je Kettenknochen, damit jede Pose und jeder Clip die Ketten weiter bewegt."),
      ("Eyes, ground wash.", "Ösen, Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
