"""🧇 Reclaimed raised floor panels in aquarell at 1:50, 1:100, 1:200 and 1:500: the ragged stack of zinc-blue trays with a dark carpet line on each, strapped in green on an ochre pallet, beside it the low crate with twelve rusty pedestal heads above its rim. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text, ring, slab, lathe, cut
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-raised-floor-panels", "yard"
TS, CW, PT, PS, ST = "tray-steel", "carpet-worn", "pallet-timber", "pedestal-steel", "pet-strap"
NT, NP, BS, YO, YP, UP, SB, SG, SE = "neutral-tint", "neutral-tint-pale", "burnt-sienna", "yellow-ochre", "yellow-ochre-pale", "ultramarine-pale", "shadow-blue", "sap-green", "sepia"
NOTES = text("Reclaimed raised floor panels on their pallet, painted wet: the galvanised trays are a pale ultramarine wash with a ragged edge, every carpet tile a dark neutral brush line, the shadow side of the stack a neutral touch with sienna runs at the cut tray corners; pallet and crate are pale ochre softwood with a full ochre touch low on the right, the pedestals rusty sienna strokes whose heads stand above the crate rim, the PET straps two sap-green lines (the green of the strap is taken as its hue).",
             "Gebrauchte Doppelbodenplatten auf ihrer Palette, nass gemalt: die verzinkten Wannen sind eine helle Ultramarinlavierung mit unruhigem Rand, jede Teppichfliese ein dunkler neutraler Pinselstrich, die Schattenseite des Stapels ein neutraler Tupfer mit Siena-Läufen an den geschnittenen Wannenecken; Palette und Kiste sind helles Ockerholz mit vollem Ocker unten rechts, die Stützen rostige Siena-Striche, deren Köpfe über den Kistenrand ragen, die PET-Bänder zwei saftgrüne Linien (das Grün des Bands gilt als sein Farbton).")
AX = {E_: (0, 1, 2), F_: (2, 1, 0), P_: (0, 2, 1)}
PED = [(n + 1, (0.825, 0.95, 1.075)[n // 4], (-0.21, -0.07, 0.07, 0.21)[n % 4]) for n in range(12)]
RUST = (.62, .7, .58, .66, .72, .6, .68, .56, .64, .7, .6, .66)
WORN = (.6, .72, .55, .68, .62, .75, .58, .7, .64, .56, .73, .6, .67, .57)
BASE = {E_: 0.05, F_: -0.3}


def rounded(outline, steps=3):
    """🪢 The outline of a second wash for its plate: the curve of the brush laid through the placed points, lifted corners kept."""
    out, count = [], len(outline)
    for i in range(count):
        a, b, c, d = (outline[(i + j) % count] for j in (-1, 0, 1, 2))
        for step in range(steps):
            t = step / steps
            hard = len(b) > 2 or len(c) > 2
            out.append(tuple(b[m] + (c[m] - b[m]) * t if hard else 0.5 * (2 * b[m] + (c[m] - a[m]) * t + (2 * a[m] - 5 * b[m] + 4 * c[m] - d[m]) * t * t + (3 * b[m] - a[m] - 3 * c[m] + d[m]) * t ** 3) for m in (0, 1)))
    return out


def shift(points, da, db=0.0):
    """↔️ A hand outline carried to its place."""
    return [(q[0] + da, q[1] + db, *q[2:]) for q in points]


def rect(a0, b0, a1, b1, sway=(0, 0, 0, 0), bow=0.0):
    """▭ A member with four lifted-brush corners, each shifted by hand, and bowed long edges."""
    mid = (a0 + a1) / 2
    return [(a0 + sway[0], b0, K), (a0 + sway[1], b1, K), (mid, b1 + bow), (a1 + sway[2], b1, K), (a1 + sway[3], b0, K), (mid, b0 - bow / 2)]


def tee(c, y0, y1, base, hb, shaft, head, hh, lean=0.0):
    """🔩 A pedestal seen from the side: base plate, stem and head as one brush figure."""
    return [(c - base, y0, K), (c - base, y0 + hb, K), (c - shaft, y0 + hb, K), (c - shaft + lean, y1 - hh, K), (c - head, y1 - hh, K), (c - head, y1, K), (c + head, y1, K), (c + head, y1 - hh, K), (c + shaft + lean, y1 - hh, K), (c + shaft, y0 + hb, K), (c + base, y0 + hb, K), (c + base, y0, K)]


def ragged(o, y0, pitch, offs):
    """🪜 The contour of a stack of plates, each pushed sideways by its own offset."""
    left, right = [], []
    for i, d in enumerate(offs):
        y = y0 + pitch * i
        left += [(o + d, y, K), (o + d, y + pitch, K)]
        right += [(o + 0.6 + d, y, K), (o + 0.6 + d, y + pitch, K)]
    return left + right[::-1]


def box(p, id, bone, material, swatch, x, y, z, role="body", tone=.7, soften=0.005, step=None, count=0):
    """📦 A softened box between world extents, written in the frame of its bone; `step` repeats it."""
    f = p.s.bones[bone]["frame"]
    lo, hi = (x[0], y[0], z[0]), (x[1], y[1], z[1])
    size = [abs(sum(f[a][m] * (hi[m] - lo[m]) for m in range(3))) for a in "uvw"]
    extra = {"repeat": {"count": count, "translation": [round(sum(f[a][m] * step[m] for m in range(3)), 5) for a in "uvw"]}} if count else {}
    p.add(slab(id, bone, material, swatch, size, p.local(bone, [(a + b) / 2 for a, b in zip(lo, hi)]), role=role, tone=tone, round=min(soften, min(size) / 2.5), **extra))


def plate(p, id, bone, material, swatch, view, outline, lo, hi, role="texture", tone=.5, smooth=True):
    """🍂 A hand outline of one view pushed through from `lo` to `hi` along the axis that view looks along (world metres)."""
    i, j, k = AX[view]
    f = p.s.bones[bone]["frame"]
    n = next(m for m in range(3) if abs(f["uvw"[m]][k]) > .5)
    c, d = ((1, 2), (2, 0), (0, 1))[n]
    local = []
    for q in (rounded(outline) if smooth else outline):
        w = [0.0, 0.0, 0.0]
        w[i], w[j] = q[0], q[1]
        local.append(p.local(bone, w))
    ends = []
    for h in (lo, hi):
        w = [0.0, 0.0, 0.0]
        w[k] = h
        ends.append(p.local(bone, w)[n])
    p.add(cut(id, bone, material, swatch, [(q[c], q[d]) for q in local], ("yz", "zx", "xy")[n], min(ends), max(ends), role=role, tone=tone))


def pedestals3(p, profile, head=None):
    """🔩 Twelve pedestals, each turned about its own upright bone; a square head plate where the scale shows it."""
    for n, x, z in PED:
        bone = f"pedestal-{n:02d}"
        p.add(lathe(f"pedestal-{n:02d}", bone, PS, BS, profile, [1, 0, 0], (0, 0, 0), tone=RUST[n - 1] - .1))
        if head: p.add(slab(f"pedestal-{n:02d}-head", bone, PS, BS, (head[0], head[1], head[1]), (0.2 - head[0] / 2, 0, 0), tone=RUST[n - 1] - .15, round=0.003))


def straps3(p, wide, thick):
    """🎗️ Both straps: the lower sides on the pallet, the upper loops on their sliding bones."""
    for name, x in (("rear", 0.215), ("front", 0.485)):
        box(p, f"strap-{name}-lower", "pallet", ST, SG, (x - wide / 2, x + wide / 2), (0.184, 0.624), (-0.3 - thick, -0.3), role="texture", tone=.55, soften=0.002, step=(0, 0, 0.6 + thick), count=2)
        loop = [(-0.3 - thick, 0.624), (-0.3 - thick, 1.064 + thick), (0.3 + thick, 1.064 + thick), (0.3 + thick, 0.624), (0.3, 0.624), (0.3, 1.064), (-0.3, 1.064), (-0.3, 0.624)]
        plate(p, f"strap-{name}-upper", f"strap-{name}-top", ST, SG, F_, loop, x - wide / 2, x + wide / 2, tone=.55, smooth=False)


def straps2(s, wide, thick, z, top=True):
    """🎗️ The straps on the paper: two green lines up the side, one loop round the face, two lines across the top tile."""
    for name, x in (("rear", 0.215), ("front", 0.485)):
        s.wash(E_, f"strap-{name}-lower", "pallet", [(x - wide / 2, 0.184, K), (x - wide / 2 + 0.003, 0.4), (x - wide / 2, 0.624, K), (x + wide / 2, 0.624, K), (x + wide / 2 + 0.003, 0.4), (x + wide / 2, 0.184, K)], SG, .7, z, role="texture", curve=False)
        s.wash(E_, f"strap-{name}-upper", f"strap-{name}-top", [(x - wide / 2, 0.624, K), (x - wide / 2 - 0.003, 0.85), (x - wide / 2, 1.064 + thick, K), (x + wide / 2, 1.064 + thick, K), (x + wide / 2 - 0.003, 0.85), (x + wide / 2, 0.624, K)], SG, .7, z, role="texture", curve=False)
        if top: s.wash(P_, f"strap-{name}-upper", f"strap-{name}-top", [(x - wide / 2, -0.3 - thick, K), (x - wide / 2 + 0.003, 0.0), (x - wide / 2, 0.3 + thick, K), (x + wide / 2, 0.3 + thick, K), (x + wide / 2 + 0.003, 0.0), (x + wide / 2, -0.3 - thick, K)], SG, .7, z, role="texture", curve=False)
    for a, b, sign in ((-0.3 - thick, -0.3, 1), (0.3, 0.3 + thick, -1)):
        s.wash(F_, f"strap-front-lower-{'r' if sign > 0 else 'l'}", "pallet", [(a, 0.33, K), (a - 0.002 * sign, 0.5), (a, 0.624, K), (b, 0.624, K), (b - 0.002 * sign, 0.5), (b, 0.33, K)], SG, .7, z, role="texture", curve=False)
    s.wash(F_, "strap-front-upper", "strap-front-top", [(-0.3 - thick, 0.624, K), (-0.303 - thick, 0.85), (-0.3 - thick, 1.064 + thick, K), (0.0, 1.066 + thick), (0.3 + thick, 1.064 + thick, K), (0.303 + thick, 0.85), (0.3 + thick, 0.624, K), (0.3, 0.624, K), (0.3, 1.064, K), (-0.3, 1.064, K), (-0.3, 0.624, K)], SG, .7, z, role="texture", curve=False)


def lshade(x0, sway):
    """🌒 The second touch of a tile in plan: a loose L hugging its lower right edges (+x, -z)."""
    a, b, c = sway
    return [(x0 + 0.2 + a, -0.283), (x0 + 0.583, -0.286, K), (x0 + 0.586, 0.17 + b), (x0 + 0.542 + c, 0.24 + b), (x0 + 0.515, -0.06 + a), (x0 + 0.45 + c, -0.2), (x0 + 0.3 + a, -0.228 + c / 2)]


LSWAY = ((0.0, 0.0, 0.0), (0.03, -0.05, 0.01), (-0.02, 0.03, -0.02), (0.05, -0.02, 0.02), (-0.03, -0.06, 0.0), (0.02, 0.02, -0.01), (0.0, -0.03, 0.02))


def tiles(p, k, x0, y0, plan, lit, shade, body=False, paper=1, z=4.0, top3=None, tones=(.85, .65)):
    """🟫 One carpet tile from above on its own bone: paper under it, the pale wash, the dark L on the shadow side; in 3D the pale tile top and the dark touch as thin plates."""
    s = p.s
    bone = "stack" if k == 0 else f"panel-{k}"
    name = "stock" if k == 0 else f"panel-{k}"
    for n in range(paper): s.glaze(P_, f"{name}-paper-{n}", bone, plan, "paper", .95, z - 0.03 + 0.01 * n, curve=False)
    s.wash(P_, name, bone, plan, lit, tones[0], z, role="body" if body else "texture", curve=False)
    s.glaze(P_, f"{name}-shade", bone, shade, NT, tones[1], z + 0.02)
    if top3:
        lo, mid, hi = top3
        if lit == NP: plate(p, f"{name}-top", bone, CW, NP, P_, shift([(0.012, -0.288, K), (0.01, 0.289, K), (0.3, 0.291), (0.589, 0.288, K), (0.59, -0.289, K), (0.3, -0.287)], x0), lo, mid, role="body", tone=.65, smooth=False)
        plate(p, f"{name}-shade", bone, CW, NT, P_, shade, mid if lit == NP else lo, hi, tone=.45)


def s50(p):
    s = p.s
    offs = (0.0, -0.009, 0.006, -0.012, 0.002, 0.011, -0.005, -0.014, 0.004, 0.0, -0.008, 0.009, -0.003, 0.013)
    poff = (0.008, -0.006, 0.012, -0.01, 0.009, 0.0)
    s.ground(E_, "ground", ROOT, [(-0.1, 0.0), (0.5, 0.008), (1.3, 0.0), (1.34, -0.018), (0.6, -0.03), (-0.08, -0.022)])
    s.ground(F_, "ground", ROOT, [(-0.5, 0.0), (0.0, 0.008), (0.5, 0.0), (0.54, -0.018), (0.0, -0.03), (-0.48, -0.022)])
    s.ground(P_, "ground", ROOT, [(0.7, -0.43), (1.22, -0.425), (1.235, 0.25), (1.3, -0.1), (1.29, -0.47), (0.95, -0.5)])
    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (-0.003, 0.07), (0.001, 0.144, K), (0.4, 0.147), (0.8, 0.142), (1.2, 0.144, K), (1.203, 0.07), (1.2, 0.0, K), (0.6, -0.002)], YP, .9, 1, curve=False,
           holes=[[(0.147, 0.022, K), (0.145, 0.1, K), (0.34, 0.103), (0.527, 0.1, K), (0.525, 0.022, K)], [(0.674, 0.022, K), (0.672, 0.1, K), (0.86, 0.097), (1.055, 0.1, K), (1.053, 0.023, K)]])
    for j, a in enumerate((0.0, 0.527, 1.055)):
        s.glaze(E_, f"block-shade-{j}", "pallet", [(a + 0.07, 0.028), (a + 0.138, 0.027, K), (a + 0.138, 0.096, K), (a + 0.1, 0.08), (a + 0.085, 0.05)], YO, .65, 1.1)
        s.glaze(E_, f"end-grain-{j}", "pallet", [(a + 0.02, 0.104), (a + 0.125, 0.103), (a + 0.13, 0.118), (a + 0.06, 0.12), (a + 0.018, 0.117)], BS, .6, 1.2)
    s.glaze(E_, "deck-shade", "pallet", [(0.68, 0.126), (1.19, 0.125, K), (1.19, 0.14, K), (0.9, 0.139), (0.72, 0.137)], YO, .65, 1.1)
    s.glaze(E_, "pallet-cool", "pallet", [(0.16, 0.008), (0.5, 0.007), (0.46, 0.018), (0.2, 0.019)], SB, .75, 1.1)
    s.pencil(E_, "deck-line", "pallet", [(0.02, 0.122), (0.5, 0.123), (0.9, 0.121)], 1.3)
    s.pencil(E_, "bottom-line", "pallet", [(0.3, 0.022), (0.8, 0.021), (1.18, 0.023)], 1.3)
    s.wash(F_, "pallet", "pallet", [(-0.4, 0.0, K), (-0.402, 0.144, K), (0.0, 0.146), (0.4, 0.144, K), (0.402, 0.0, K), (0.3, 0.0, K), (0.298, 0.1, K), (0.074, 0.101, K), (0.072, 0.0, K), (-0.072, 0.0, K), (-0.074, 0.099, K), (-0.3, 0.1, K), (-0.302, 0.0, K)], YP, .9, 1, curve=False)
    for j, (a, b) in enumerate(((-0.4, -0.3), (-0.072, 0.072), (0.3, 0.4))):
        s.glaze(F_, f"block-shade-{j}", "pallet", [(b - 0.05, 0.028), (b - 0.008, 0.027, K), (b - 0.008, 0.094, K), (b - 0.03, 0.07)], YO, .65, 1.1)
        s.pencil(F_, f"foot-line-{j}", "pallet", [(a + 0.006, 0.022), (b - 0.006, 0.023)], 1.3)
    s.glaze(F_, "deck-shade", "pallet", [(0.1, 0.106), (0.392, 0.105, K), (0.392, 0.138, K), (0.25, 0.135), (0.14, 0.122)], YO, .65, 1.1)
    for j, a in enumerate((-0.2348, -0.093, 0.093, 0.2348)):
        s.glaze(F_, f"deck-gap-{j}", "pallet", [(a - 0.019, 0.124, K), (a - 0.02, 0.142, K), (a + 0.02, 0.142, K), (a + 0.019, 0.124, K)], SE, .5, 1.2, curve=False)
    s.pencil(F_, "deck-line", "pallet", [(-0.39, 0.122), (0.0, 0.123), (0.39, 0.121)], 1.3)
    slits = [[(0.676, a, K), (0.675, a + 0.04, K), (0.748, a + 0.041, K), (0.75, a + 0.001, K)] for a in (-0.255, -0.114, 0.073, 0.214)]
    s.wash(P_, "pallet", "pallet", [(0.0, -0.4, K), (-0.003, 0.0), (0.0, 0.4, K), (0.6, 0.403), (1.2, 0.4, K), (1.203, 0.0), (1.2, -0.4, K), (0.6, -0.402)], YP, .9, 1, curve=False, holes=slits)
    s.glaze(P_, "pallet-shade", "pallet", [(0.3, -0.392), (1.192, -0.393, K), (1.193, 0.2), (1.165, 0.3), (1.16, -0.2), (1.12, -0.318), (0.7, -0.33), (0.4, -0.35)], YO, .65, 1.1)
    for j, (a, b) in enumerate(((0.02, 0.33), (0.66, -0.36), (0.3, -0.34))):
        s.pencil(P_, f"grain-{j}", "pallet", [(a, b), (a + 0.14, b + 0.004), (a + 0.3, b - 0.003)], 1.3)
    for j, a in enumerate((0.05, 0.32, 0.59)):
        s.wash(E_, f"batten-{j}", "pallet", rect(a, 0.144, a + 0.06, 0.184, (0, -0.002, 0.002, 0)), YP, .9, 1.5, curve=False)
        s.glaze(E_, f"batten-grain-{j}", "pallet", [(a + 0.03, 0.15), (a + 0.054, 0.15, K), (a + 0.054, 0.178, K), (a + 0.04, 0.17)], YO, .65, 1.6)
    for n, x, z in PED:
        bone, lean = f"pedestal-{n:02d}", (0.002, -0.002, 0.001)[n % 3]
        s.wash(E_, f"pedestal-{n:02d}", bone, tee(x, 0.162, 0.362, 0.05, 0.014, 0.0125, 0.045, 0.022, lean), BS, RUST[n - 1], 2 + 0.01 * (n % 4), role="texture", curve=False)
        s.wash(F_, f"pedestal-{n:02d}", bone, tee(z, 0.162, 0.362, 0.05, 0.014, 0.0125, 0.045, 0.022, -lean), BS, RUST[n - 1], 2 + 0.01 * (n // 4), role="texture", curve=False)
        s.wash(P_, f"pedestal-{n:02d}", bone, [(x - 0.045, z - 0.044, K), (x - 0.046, z + 0.045, K), (x + 0.044, z + 0.046, K), (x + 0.045, z - 0.045, K)], BS, RUST[n - 1], 6.5, role="texture", curve=False)
    shade = {E_: [(0.4, 0.196), (0.626, 0.194, K), (0.627, 0.5), (0.618, 0.74), (0.585, 0.6), (0.54, 0.36), (0.47, 0.25)], F_: [(0.02, 0.34), (0.288, 0.338, K), (0.289, 0.6), (0.28, 0.76), (0.24, 0.6), (0.19, 0.44), (0.1, 0.37)]}
    for V in (E_, F_):
        o, flat = BASE[V], 1.0 if V == E_ else 0.25
        s.wash(V, "stock", "stack", ragged(o, 0.184, 0.044, [d * flat for d in offs]), UP, .9, 3, curve=False)
        for i, d in enumerate(offs):
            y, d = 0.184 + 0.044 * i, d * flat
            s.wash(V, f"tile-{i:02d}", "stack", [(o + d + 0.005, y + 0.03, K), (o + d + 0.004, y + 0.043, K), (o + d + 0.3, y + 0.0445), (o + d + 0.596, y + 0.043, K), (o + d + 0.595, y + 0.031, K), (o + d + 0.3, y + 0.029)], NT, WORN[i], 3.2, role="texture", curve=False)
        s.glaze(V, "stock-shade", "stack", shade[V], NT, .65, 3.4)
        for k in range(1, 7):
            y, d = 0.8 + 0.044 * (k - 1), poff[k - 1] * flat
            short = 0.08 if k in (2, 5) else 0.0
            s.wash(V, f"panel-{k}", f"panel-{k}", [(o + d, y, K), (o + d - 0.001, y + 0.031, K), (o + d + 0.3, y + 0.032), (o + d + 0.6, y + 0.031, K), (o + d + 0.601, y, K)], UP, .9, 4 + 0.1 * k, role="texture", curve=False)
            s.wash(V, f"panel-{k}-carpet", f"panel-{k}", [(o + d + 0.004, y + 0.03, K), (o + d + 0.004, y + 0.043, K), (o + d + 0.3, y + 0.0445), (o + d + 0.596 - short, y + 0.043, K), (o + d + 0.596 - short, y + 0.031, K)], NT, WORN[(k * 5) % 14], 4.05 + 0.1 * k, role="texture", curve=False)
        s.pencil(V, "top-line", "panel-6", [(o + 0.02, 1.066), (o + 0.3, 1.068), (o + 0.52, 1.065)], 5.5)
    s.glaze(E_, "stock-cool", "stack", [(0.066, 0.196), (0.3, 0.198), (0.2, 0.27), (0.068, 0.32)], SB, .75, 3.4)
    for j, (a, b) in enumerate(((0.596, 0.37), (0.6, 0.63), (0.07, 0.5), (0.612, 0.9))):
        s.glaze(E_, f"rust-run-{j}", "stack" if b < 0.8 else "panel-3", [(a, b), (a + 0.026, b + 0.004), (a + 0.03, b - 0.012), (a + 0.02, b - 0.034), (a + 0.008, b - 0.016), (a - 0.004, b - 0.008)], BS, .6, 5.3)
    for j, (a, b) in enumerate(((0.12, 0.6), (0.3, 0.33))):
        s.glaze(E_, f"white-rust-{j}", "stack", [(a, b), (a + 0.05, b + 0.004), (a + 0.056, b + 0.022), (a + 0.01, b + 0.024)], "paper", .95, 3.3)
    for j, (a, b) in enumerate(((0.06, 0.316), (0.07, 0.448), (0.055, 0.668), (0.33, 0.756))):
        s.pencil(E_, f"tray-line-{j}", "stack", [(a, b), (a + 0.12, b + 0.002), (a + 0.25, b - 0.001)], 3.5)
    s.glaze(F_, "rust-run", "stack", [(0.25, 0.51), (0.28, 0.512), (0.283, 0.49), (0.27, 0.47), (0.258, 0.492)], BS, .6, 5.3)
    for j, b in enumerate((0.404, 0.58, 0.712)):
        s.pencil(F_, f"tray-line-{j}", "stack", [(-0.29, b), (-0.15, b + 0.002), (-0.04, b - 0.001)], 3.5)
    straps2(s, 0.016, 0.01, 5.2)
    stockplan = [(0.057, -0.3, K), (0.055, 0.0), (0.058, 0.3, K), (0.36, 0.302), (0.663, 0.3, K), (0.665, 0.0), (0.662, -0.3, K), (0.36, -0.302)]
    tiles(p, 0, 0.063, 0.184, stockplan, NP, lshade(0.063, LSWAY[6]), paper=2, z=3.0, top3=(0.794, 0.797, 0.8))
    for k in range(1, 7):
        x0, y = 0.05 + poff[k - 1], 0.8 + 0.044 * (k - 1)
        plan = [(x0, -0.3, K), (x0 - 0.002, 0.0), (x0 + 0.001, 0.3, K), (x0 + 0.3, 0.302), (x0 + 0.6, 0.3, K), (x0 + 0.602, 0.0), (x0 + 0.6, -0.3, K), (x0 + 0.3, -0.302)]
        tiles(p, k, x0, y, plan, NP, lshade(x0, LSWAY[k - 1]), body=k == 6, paper=2 if k == 6 else 1, z=4 + 0.1 * k, top3=(y + 0.04, y + 0.042, y + 0.044))
        a, b = ((0.2, 0.05), (0.16, -0.02), (0.3, 0.0), (0.12, 0.04), (0.17, -0.05), (0.13, 0.02))[k - 1]
        s.glaze(P_, f"panel-{k}-wear", f"panel-{k}", [(x0 + a, b - 0.1), (x0 + a - 0.03, b + 0.03), (x0 + a + 0.05, b + 0.14), (x0 + a + 0.17, b + 0.1), (x0 + a + 0.2, b - 0.02), (x0 + a + 0.1, b - 0.06)], "paper", .95, 4.03 + 0.1 * k)
        if k in (3, 6):
            a, b = (x0 + 0.15, -0.1) if k == 3 else (x0 + 0.42, 0.12)
            s.wash(P_, f"panel-{k}-grommet", f"panel-{k}", ring(a, b, [0.04, 0.042, 0.039, 0.041, 0.04, 0.038, 0.041]), SE, .5, 4.06 + 0.1 * k, role="texture")
            s.pencil(P_, f"panel-{k}-grommet-ring", f"panel-{k}", ring(a, b, [0.05, 0.052, 0.049, 0.051, 0.05, 0.048, 0.051]), 4.07 + 0.1 * k, closed=True)
            p.add(lathe(f"panel-{k}-grommet", f"panel-{k}", CW, SE, [(0.03, 0.0), (0.03, 0.04), (0.0445, 0.04), (0.0445, 0.0)], [0, 1, 0], p.local(f"panel-{k}", (a, y, b)), role="texture", tone=.35))
        if k in (2, 5):
            s.wash(P_, f"panel-{k}-cut", f"panel-{k}", [(x0 + 0.5, 0.296, K), (x0 + 0.596, 0.296, K), (x0 + 0.596, 0.2, K)], UP, .9, 4.06 + 0.1 * k, role="texture", curve=False)
    for V, a, b in ((E_, 0.75, 1.15), (F_, -0.3, 0.3)):
        crate = [(a, 0.144, K), (a - 0.003, 0.24), (a + 0.001, 0.324, K), ((a + b) / 2, 0.327), (b, 0.324, K), (b + 0.003, 0.24), (b, 0.144, K), ((a + b) / 2, 0.142)]
        for n in range(2): s.glaze(V, f"crate-paper-{n}", "crate", crate, "paper", .95, 5.9 + 0.01 * n, curve=False)
        s.wash(V, "crate", "crate", crate, YP, .9, 6, curve=False)
        s.glaze(V, "crate-shade", "crate", [((a + b) / 2, 0.154), (b - 0.01, 0.153, K), (b - 0.01, 0.31, K), (b - 0.05, 0.26), (b - 0.08, 0.19)], YO, .65, 6.1)
        s.glaze(V, "crate-cool", "crate", [(a + 0.012, 0.152), (a + 0.14, 0.153), (a + 0.1, 0.17), (a + 0.014, 0.176)], SB, .75, 6.1)
        s.pencil(V, "crate-joint", "crate", [(a + 0.01, 0.243), ((a + b) / 2, 0.245), (b - 0.06, 0.242)], 6.3)
        s.glaze(V, "crate-knot", "crate", ring(a + 0.09, 0.285, [0.011, 0.012, 0.01, 0.012, 0.011]), SE, .5, 6.3)
    s.wash(E_, "crate-cleat", "crate", rect(0.85, 0.26, 1.05, 0.3, (0, 0.002, -0.002, 0), 0.002), YO, .7, 6.2, role="texture", curve=False)
    s.pencil(E_, "cleat-line", "crate", [(0.852, 0.258), (0.95, 0.256), (1.05, 0.258)], 6.3)
    for j, a in enumerate((0.768, 1.132)):
        s.pencil(E_, f"wall-line-{j}", "crate", [(a, 0.15), (a + 0.001, 0.23), (a - 0.001, 0.318)], 6.3)
    for j, (a, b) in enumerate(((-0.318, -0.3), (0.3, 0.318))):
        s.wash(F_, f"crate-cleat-{j}", "crate", rect(a, 0.26, b, 0.3), YO, .7, 6.2, role="texture", curve=False)
    crateplan = [(0.75, -0.3, K), (0.748, 0.0), (0.751, 0.3, K), (0.95, 0.302), (1.15, 0.3, K), (1.152, 0.0), (1.15, -0.3, K), (0.95, -0.302)]
    s.glaze(P_, "crate-paper", "crate", crateplan, "paper", .95, 5.9, curve=False)
    s.wash(P_, "crate", "crate", crateplan, YP, .9, 6, curve=False)
    inside = [(0.772, -0.1), (0.771, 0.279, K), (1.128, 0.28, K), (1.1, 0.25), (0.9, 0.24), (0.81, 0.2), (0.8, 0.0)]
    s.glaze(P_, "crate-inside", "crate", inside, YO, .65, 6.1)
    s.glaze(P_, "crate-deep", "crate", [(0.774, 0.14), (0.773, 0.277, K), (0.9, 0.276), (0.82, 0.255)], SB, .75, 6.15)
    for j, pts in enumerate(([(0.769, -0.28), (0.768, 0.0), (0.77, 0.281), (0.95, 0.283), (1.131, 0.281)], [(0.77, -0.282), (0.95, -0.281), (1.132, -0.283), (1.131, 0.0), (1.132, 0.2)])):
        s.pencil(P_, f"crate-wall-{j}", "crate", pts, 6.3, curve=False)
    for j, a in enumerate((-0.318, 0.3)):
        s.wash(P_, f"crate-cleat-{j}", "crate", rect(0.85, a, 1.05, a + 0.018), YO, .7, 6.2, role="texture", curve=False)
    for j, (z0, z1) in enumerate(((-0.4, -0.3), (-0.0725, 0.0725), (0.3, 0.4))):
        box(p, f"bottom-board-{j}", "pallet", PT, YP, (0.0, 1.2), (0.0, 0.022), (z0, z1))
        box(p, f"blocks-{j}", "pallet", PT, YP, (0.0, 0.145), (0.022, 0.1), (z0, z1), step=(0.5275, 0, 0), count=3, soften=0.008)
    box(p, "cross-boards", "pallet", PT, YP, (0.0, 0.145), (0.1, 0.122), (-0.4, 0.4), step=(0.5275, 0, 0), count=3)
    box(p, "deck-wide", "pallet", PT, YP, (0.0, 1.2), (0.122, 0.144), (-0.4, -0.255), step=(0, 0, 0.3275), count=3)
    box(p, "deck-narrow", "pallet", PT, YP, (0.0, 1.2), (0.122, 0.144), (-0.214, -0.114), step=(0, 0, 0.328), count=2)
    plate(p, "deck-shade", "pallet", PT, YO, E_, [(0.68, 0.126), (1.19, 0.125, K), (1.19, 0.14, K), (0.9, 0.139), (0.72, 0.137)], -0.405, -0.4, tone=.5)
    box(p, "block-shade", "pallet", PT, YO, (0.07, 0.14), (0.028, 0.095), (-0.405, -0.4), role="texture", tone=.5, step=(0.5275, 0, 0), count=3)
    plate(p, "pallet-shade", "pallet", PT, YO, P_, [(0.3, -0.392), (1.192, -0.393, K), (1.193, 0.2), (1.165, 0.3), (1.16, -0.2), (1.12, -0.318), (0.7, -0.33), (0.4, -0.35)], 0.144, 0.148, tone=.5)
    box(p, "battens", "pallet", PT, YP, (0.05, 0.11), (0.144, 0.184), (-0.3, 0.3), step=(0.27, 0, 0), count=3)
    for i, d in enumerate(offs):
        y = 0.184 + 0.044 * i
        box(p, f"stock-{i:02d}", "stack", TS, UP, (0.05 + d, 0.65 + d), (y, y + 0.036), (-0.3, 0.3), tone=.72)
    box(p, "stock-tiles", "stack", CW, NT, (0.056, 0.644), (0.22, 0.228), (-0.297, 0.297), role="texture", tone=.45, soften=0.002, step=(0, 0.044, 0), count=13)
    box(p, "stock-tile-top", "stack", CW, NT, (0.063, 0.663), (0.792, 0.794), (-0.3, 0.3), role="texture", tone=.45, soften=0.001)
    plate(p, "stock-shade-side", "stack", TS, NT, E_, shade[E_], -0.307, -0.3, tone=.5)
    plate(p, "stock-shade-face", "stack", TS, NT, F_, shade[F_], 0.636, 0.668, tone=.5)
    for k in range(1, 7):
        x0, y = 0.05 + poff[k - 1], 0.8 + 0.044 * (k - 1)
        box(p, f"panel-{k}", f"panel-{k}", TS, UP, (x0, x0 + 0.6), (y, y + 0.034), (-0.3, 0.3), tone=.72)
        box(p, f"panel-{k}-carpet", f"panel-{k}", CW, NT, (x0 + 0.004, x0 + 0.596), (y + 0.034, y + 0.04), (-0.297, 0.297), role="texture", tone=.45, soften=0.002)
    box(p, "crate-bottom", "crate", PT, YP, (0.75, 1.15), (0.144, 0.162), (-0.3, 0.3))
    box(p, "crate-walls", "crate", PT, YP, (0.75, 0.768), (0.162, 0.324), (-0.3, 0.3), step=(0.382, 0, 0), count=2)
    box(p, "crate-ends", "crate", PT, YP, (0.768, 1.132), (0.162, 0.324), (-0.3, -0.282), step=(0, 0, 0.582), count=2)
    box(p, "crate-cleats", "crate", PT, YO, (0.85, 1.05), (0.26, 0.3), (-0.318, -0.3), role="texture", tone=.5, step=(0, 0, 0.618), count=2)
    plate(p, "crate-shade-end", "crate", PT, YO, E_, [(0.95, 0.154), (1.14, 0.153, K), (1.14, 0.31, K), (1.1, 0.26), (1.07, 0.19)], -0.305, -0.3, tone=.5)
    plate(p, "crate-shade-wall", "crate", PT, YO, F_, [(0.0, 0.154), (0.29, 0.153, K), (0.29, 0.31, K), (0.25, 0.26), (0.22, 0.19)], 1.15, 1.155, tone=.5)
    plate(p, "crate-inside", "crate", PT, YO, P_, inside, 0.162, 0.166, tone=.5)
    pedestals3(p, [(0.0, 0.0), (0.0, 0.05), (0.012, 0.05), (0.014, 0.0125), (0.11, 0.0125), (0.112, 0.018), (0.126, 0.018), (0.128, 0.008), (0.19, 0.008), (0.19, 0.0)], head=(0.012, 0.09))
    straps3(p, 0.016, 0.01)


def s100(p):
    s = p.s
    offs = (0.0, -0.012, 0.008, -0.014, 0.01, -0.006, 0.014)
    poff = (0.01, -0.008, 0.014, -0.01, 0.008, 0.0)
    s.ground(E_, "ground", ROOT, [(-0.12, 0.0), (0.5, 0.012), (1.32, 0.0), (1.38, -0.03), (0.6, -0.05), (-0.1, -0.036)])
    s.ground(F_, "ground", ROOT, [(-0.52, 0.0), (0.0, 0.012), (0.52, 0.0), (0.58, -0.03), (0.0, -0.05), (-0.5, -0.036)])
    s.ground(P_, "ground", ROOT, [(0.7, -0.44), (1.23, -0.43), (1.245, 0.2), (1.33, -0.12), (1.31, -0.5), (0.95, -0.54)])
    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (-0.004, 0.144, K), (0.6, 0.148), (1.2, 0.144, K), (1.204, 0.0, K), (0.6, -0.003)], YP, .9, 1, curve=False,
           holes=[[(0.15, 0.03, K), (0.148, 0.1, K), (0.34, 0.104), (0.524, 0.1, K), (0.522, 0.03, K)], [(0.677, 0.03, K), (0.675, 0.1, K), (0.86, 0.096), (1.052, 0.1, K), (1.05, 0.031, K)]])
    s.glaze(E_, "pallet-shade", "pallet", [(1.09, 0.012), (1.186, 0.012, K), (1.186, 0.132, K), (0.72, 0.134), (0.74, 0.112), (1.07, 0.106), (1.076, 0.05)], YO, .65, 1.1)
    s.pencil(E_, "deck-line", "pallet", [(0.03, 0.118), (0.4, 0.12), (0.66, 0.117)], 1.3)
    s.wash(F_, "pallet", "pallet", [(-0.4, 0.0, K), (-0.403, 0.144, K), (0.0, 0.147), (0.4, 0.144, K), (0.403, 0.0, K), (0.298, 0.0, K), (0.296, 0.1, K), (0.076, 0.102, K), (0.074, 0.0, K), (-0.074, 0.0, K), (-0.076, 0.098, K), (-0.298, 0.1, K), (-0.3, 0.0, K)], YP, .9, 1, curve=False)
    s.glaze(F_, "pallet-shade", "pallet", [(0.33, 0.012), (0.388, 0.012, K), (0.388, 0.132, K), (0.08, 0.134), (0.1, 0.112), (0.31, 0.108), (0.318, 0.05)], YO, .65, 1.1)
    s.wash(P_, "pallet", "pallet", [(0.0, -0.4, K), (-0.004, 0.0), (0.0, 0.4, K), (0.6, 0.404), (1.2, 0.4, K), (1.204, 0.0), (1.2, -0.4, K), (0.6, -0.403)], YP, .9, 1, curve=False,
           holes=[[(0.678, a, K), (0.677, a + 0.042, K), (0.747, a + 0.043, K), (0.748, a + 0.001, K)] for a in (-0.255, 0.214)])
    s.glaze(P_, "pallet-shade", "pallet", [(0.4, -0.388), (1.188, -0.39, K), (1.19, 0.22), (1.164, 0.28), (1.158, -0.25), (0.8, -0.325), (0.5, -0.34)], YO, .65, 1.1)
    for j, a in enumerate((0.05, 0.32, 0.59)):
        s.wash(E_, f"batten-{j}", "pallet", rect(a, 0.144, a + 0.06, 0.184, (0, -0.003, 0.003, 0)), YP, .9, 1.5, role="texture", curve=False)
    for n, x, z in PED:
        bone = f"pedestal-{n:02d}"
        s.wash(E_, f"pedestal-{n:02d}", bone, tee(x, 0.162, 0.362, 0.05, 0.03, 0.015, 0.045, 0.03), BS, RUST[n - 1], 2 + 0.01 * (n % 4), role="texture", curve=False)
        s.wash(F_, f"pedestal-{n:02d}", bone, tee(z, 0.162, 0.362, 0.05, 0.03, 0.015, 0.045, 0.03), BS, RUST[n - 1], 2 + 0.01 * (n // 4), role="texture", curve=False)
        s.wash(P_, f"pedestal-{n:02d}", bone, ring(x, z, [0.046, 0.044, 0.047, 0.045, 0.044, 0.046]), BS, RUST[n - 1], 6.5, role="texture")
    shade = {E_: [(0.42, 0.2), (0.622, 0.198, K), (0.624, 0.5), (0.612, 0.74), (0.575, 0.56), (0.5, 0.3)], F_: [(0.04, 0.35), (0.284, 0.346, K), (0.285, 0.6), (0.274, 0.75), (0.23, 0.56), (0.13, 0.4)]}
    for V in (E_, F_):
        o, flat = BASE[V], 1.0 if V == E_ else 0.25
        s.wash(V, "stock", "stack", ragged(o, 0.184, 0.088, [d * flat for d in offs]), UP, .9, 3, curve=False)
        for i, d in enumerate(offs):
            y, d = 0.184 + 0.088 * i, d * flat
            s.wash(V, f"tile-{i}", "stack", [(o + d + 0.008, y + 0.058, K), (o + d + 0.006, y + 0.087, K), (o + d + 0.3, y + 0.089), (o + d + 0.593, y + 0.087, K), (o + d + 0.592, y + 0.059, K)], NT, WORN[i * 2], 3.2, role="texture", curve=False)
        s.glaze(V, "stock-shade", "stack", shade[V], NT, .65, 3.4)
        for k in range(1, 7):
            y, d = 0.8 + 0.044 * (k - 1), poff[k - 1] * flat
            s.wash(V, f"panel-{k}", f"panel-{k}", [(o + d, y, K), (o + d - 0.002, y + 0.031, K), (o + d + 0.601, y + 0.031, K), (o + d + 0.6, y, K)], UP, .9, 4 + 0.1 * k, role="texture", curve=False)
            s.wash(V, f"panel-{k}-carpet", f"panel-{k}", [(o + d + 0.006, y + 0.028, K), (o + d + 0.005, y + 0.044, K), (o + d + 0.595, y + 0.044, K), (o + d + 0.594, y + 0.029, K)], NT, WORN[(k * 5) % 14], 4.05 + 0.1 * k, role="texture", curve=False)
        s.pencil(V, "top-line", "panel-6", [(o + 0.03, 1.068), (o + 0.3, 1.071), (o + 0.5, 1.067)], 5.5)
    s.glaze(E_, "stock-cool", "stack", [(0.07, 0.2), (0.3, 0.203), (0.18, 0.29), (0.072, 0.34)], SB, .75, 3.4)
    for j, (a, b) in enumerate(((0.59, 0.4), (0.08, 0.6))):
        s.glaze(E_, f"rust-run-{j}", "stack", [(a, b), (a + 0.04, b + 0.006), (a + 0.044, b - 0.02), (a + 0.026, b - 0.055), (a + 0.008, b - 0.024)], BS, .6, 5.3)
    s.pencil(E_, "tray-line", "stack", [(0.06, 0.448), (0.2, 0.451), (0.34, 0.447)], 3.5)
    straps2(s, 0.02, 0.012, 5.2)
    stockplan = [(0.064, -0.3, K), (0.061, 0.3, K), (0.36, 0.303), (0.664, 0.3, K), (0.666, -0.3, K), (0.36, -0.303)]
    tiles(p, 0, 0.064, 0.184, stockplan, NP, lshade(0.064, LSWAY[6]), paper=2, z=3.0, top3=(0.792, 0.796, 0.8))
    for k in range(1, 7):
        x0, y = 0.05 + poff[k - 1], 0.8 + 0.044 * (k - 1)
        plan = [(x0, -0.3, K), (x0 - 0.003, 0.3, K), (x0 + 0.3, 0.303), (x0 + 0.6, 0.3, K), (x0 + 0.603, -0.3, K), (x0 + 0.3, -0.303)]
        tiles(p, k, x0, y, plan, NP, lshade(x0, LSWAY[(k + 2) % 6]), body=k == 6, paper=2 if k == 6 else 1, z=4 + 0.1 * k, top3=(y + 0.038, y + 0.041, y + 0.044))
        if k in (3, 6):
            a, b = (x0 + 0.15, -0.1) if k == 3 else (x0 + 0.42, 0.12)
            s.wash(P_, f"panel-{k}-grommet", f"panel-{k}", ring(a, b, [0.042, 0.045, 0.041, 0.044, 0.043]), SE, .5, 4.06 + 0.1 * k, role="texture")
            p.add(lathe(f"panel-{k}-grommet", f"panel-{k}", CW, SE, [(0.03, 0.0), (0.03, 0.043), (0.0445, 0.043), (0.0445, 0.0)], [0, 1, 0], p.local(f"panel-{k}", (a, y, b)), role="texture", tone=.35))
    s.glaze(P_, "panel-6-wear", "panel-6", [(0.2, -0.06), (0.17, 0.06), (0.25, 0.16), (0.36, 0.12), (0.38, -0.01), (0.29, -0.04)], "paper", .95, 4.63)
    for V, a, b in ((E_, 0.75, 1.15), (F_, -0.3, 0.3)):
        crate = [(a, 0.144, K), (a - 0.004, 0.324, K), ((a + b) / 2, 0.328), (b, 0.324, K), (b + 0.004, 0.144, K), ((a + b) / 2, 0.141)]
        for n in range(2): s.glaze(V, f"crate-paper-{n}", "crate", crate, "paper", .95, 5.9 + 0.01 * n, curve=False)
        s.wash(V, "crate", "crate", crate, YP, .9, 6, curve=False)
        s.glaze(V, "crate-shade", "crate", [((a + b) / 2 + 0.02, 0.158), (b - 0.015, 0.156, K), (b - 0.015, 0.305, K), (b - 0.07, 0.25), (b - 0.1, 0.19)], YO, .65, 6.1)
        s.pencil(V, "crate-joint", "crate", [(a + 0.02, 0.243), ((a + b) / 2, 0.247), (b - 0.1, 0.242)], 6.3)
    s.wash(E_, "crate-cleat", "crate", rect(0.85, 0.258, 1.05, 0.3, (0, 0.003, -0.003, 0), 0.003), YO, .7, 6.2, role="texture", curve=False)
    crateplan = [(0.75, -0.3, K), (0.747, 0.3, K), (0.95, 0.303), (1.15, 0.3, K), (1.153, -0.3, K), (0.95, -0.303)]
    s.glaze(P_, "crate-paper", "crate", crateplan, "paper", .95, 5.9, curve=False)
    s.wash(P_, "crate", "crate", crateplan, YP, .9, 6, curve=False)
    inside = [(0.778, -0.06), (0.777, 0.272, K), (1.12, 0.273, K), (1.08, 0.235), (0.9, 0.225), (0.82, 0.17)]
    s.glaze(P_, "crate-inside", "crate", inside, YO, .65, 6.1)
    box(p, "bottom-boards", "pallet", PT, YP, (0.0, 1.2), (0.0, 0.03), (-0.4, -0.3), step=(0, 0, 0.35), count=3)
    for j, (z0, z1) in enumerate(((-0.4, -0.3), (-0.074, 0.074), (0.3, 0.4))):
        box(p, f"blocks-{j}", "pallet", PT, YP, (0.0, 0.148), (0.03, 0.1), (z0, z1), step=(0.526, 0, 0), count=3, soften=0.01)
    box(p, "deck", "pallet", PT, YP, (0.0, 1.2), (0.1, 0.144), (-0.4, 0.4), soften=0.008)
    plate(p, "pallet-shade-side", "pallet", PT, YO, E_, [(0.72, 0.134), (1.186, 0.132, K), (1.186, 0.106, K), (0.74, 0.112)], -0.408, -0.4, tone=.5)
    plate(p, "pallet-shade", "pallet", PT, YO, P_, [(0.4, -0.388), (1.188, -0.39, K), (1.19, 0.22), (1.164, 0.28), (1.158, -0.25), (0.8, -0.325), (0.5, -0.34)], 0.144, 0.152, tone=.5)
    box(p, "battens", "pallet", PT, YP, (0.05, 0.11), (0.144, 0.184), (-0.3, 0.3), step=(0.27, 0, 0), count=3, soften=0.008)
    for i, d in enumerate(offs):
        y = 0.184 + 0.088 * i
        box(p, f"stock-{i}", "stack", TS, UP, (0.05 + d, 0.65 + d), (y, y + 0.074), (-0.3, 0.3), tone=.72, soften=0.008)
    box(p, "stock-tiles", "stack", CW, NT, (0.058, 0.642), (0.258, 0.272), (-0.296, 0.296), role="texture", tone=.45, soften=0.003, step=(0, 0.088, 0), count=6)
    box(p, "stock-tile-top", "stack", CW, NT, (0.064, 0.664), (0.786, 0.792), (-0.3, 0.3), role="texture", tone=.45, soften=0.002)
    plate(p, "stock-shade-side", "stack", TS, NT, E_, shade[E_], -0.312, -0.3, tone=.5)
    plate(p, "stock-shade-face", "stack", TS, NT, F_, shade[F_], 0.636, 0.676, tone=.5)
    for k in range(1, 7):
        x0, y = 0.05 + poff[k - 1], 0.8 + 0.044 * (k - 1)
        box(p, f"panel-{k}", f"panel-{k}", TS, UP, (x0, x0 + 0.6), (y, y + 0.03), (-0.3, 0.3), tone=.72, soften=0.006)
        box(p, f"panel-{k}-carpet", f"panel-{k}", CW, NT, (x0 + 0.005, x0 + 0.595), (y + 0.03, y + 0.038), (-0.296, 0.296), role="texture", tone=.45, soften=0.003)
    box(p, "crate-bottom", "crate", PT, YP, (0.75, 1.15), (0.144, 0.166), (-0.3, 0.3), soften=0.006)
    box(p, "crate-walls", "crate", PT, YP, (0.75, 0.775), (0.166, 0.324), (-0.3, 0.3), step=(0.375, 0, 0), count=2, soften=0.006)
    box(p, "crate-ends", "crate", PT, YP, (0.775, 1.125), (0.166, 0.324), (-0.3, -0.275), step=(0, 0, 0.575), count=2, soften=0.006)
    plate(p, "crate-shade-end", "crate", PT, YO, E_, [(0.97, 0.158), (1.135, 0.156, K), (1.135, 0.305, K), (1.08, 0.25), (1.05, 0.19)], -0.308, -0.3, tone=.5)
    plate(p, "crate-shade-wall", "crate", PT, YO, F_, [(0.02, 0.158), (0.285, 0.156, K), (0.285, 0.305, K), (0.23, 0.25), (0.2, 0.19)], 1.15, 1.158, tone=.5)
    plate(p, "crate-inside", "crate", PT, YO, P_, inside, 0.166, 0.174, tone=.5)
    pedestals3(p, [(0.0, 0.0), (0.0, 0.05), (0.03, 0.05), (0.032, 0.015), (0.168, 0.015), (0.17, 0.045), (0.2, 0.045), (0.2, 0.0)])
    straps3(p, 0.02, 0.012)


def s200(p):
    s = p.s
    poff = (0.012, -0.01, 0.016, -0.012, 0.01, 0.0)
    s.ground(E_, "ground", ROOT, [(-0.14, 0.0), (0.5, 0.02), (1.34, 0.0), (1.44, -0.06), (0.6, -0.1), (-0.1, -0.07)])
    s.ground(F_, "ground", ROOT, [(-0.54, 0.0), (0.0, 0.02), (0.54, 0.0), (0.64, -0.06), (0.0, -0.1), (-0.5, -0.07)])
    s.ground(P_, "ground", ROOT, [(0.7, -0.45), (1.25, -0.44), (1.26, 0.15), (1.4, -0.15), (1.36, -0.55), (0.95, -0.6)])
    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (-0.006, 0.144, K), (0.6, 0.15), (1.2, 0.144, K), (1.206, 0.0, K), (1.055, 0.0, K), (1.05, 0.084, K), (0.68, 0.09, K), (0.674, 0.0, K), (0.527, 0.0, K), (0.52, 0.088, K), (0.152, 0.084, K), (0.146, 0.0, K)], YP, .9, 1, curve=False)
    s.glaze(E_, "pallet-shade", "pallet", [(1.08, 0.014), (1.186, 0.014, K), (1.186, 0.13, K), (0.66, 0.132), (0.7, 0.104), (1.064, 0.098)], YO, .65, 1.1)
    s.wash(F_, "pallet", "pallet", [(-0.4, 0.0, K), (-0.405, 0.144, K), (0.0, 0.149), (0.4, 0.144, K), (0.405, 0.0, K), (0.296, 0.0, K), (0.292, 0.086, K), (0.08, 0.09, K), (0.076, 0.0, K), (-0.076, 0.0, K), (-0.08, 0.086, K), (-0.294, 0.09, K), (-0.3, 0.0, K)], YP, .9, 1, curve=False)
    s.glaze(F_, "pallet-shade", "pallet", [(0.32, 0.014), (0.388, 0.014, K), (0.388, 0.13, K), (0.06, 0.132), (0.1, 0.104), (0.306, 0.1)], YO, .65, 1.1)
    s.wash(P_, "pallet", "pallet", [(0.0, -0.4, K), (-0.006, 0.4, K), (0.6, 0.406), (1.2, 0.4, K), (1.206, -0.4, K), (0.6, -0.405)], YP, .9, 1, curve=False)
    s.glaze(P_, "pallet-shade", "pallet", [(0.5, -0.384), (1.184, -0.386, K), (1.186, 0.2), (1.16, 0.1), (1.15, -0.3), (0.8, -0.325)], YO, .65, 1.1)
    for j, a in enumerate((0.046, 0.318, 0.59)):
        s.wash(E_, f"batten-{j}", "pallet", rect(a, 0.144, a + 0.064, 0.19), YP, .9, 1.5, role="texture", curve=False)
    for n, x, z in PED:
        bone = f"pedestal-{n:02d}"
        s.wash(E_, f"pedestal-{n:02d}", bone, tee(x, 0.162, 0.362, 0.03, 0.03, 0.03, 0.045, 0.05), BS, RUST[n - 1], 2 + 0.01 * (n % 4), role="texture", curve=False)
        s.wash(F_, f"pedestal-{n:02d}", bone, tee(z, 0.162, 0.362, 0.03, 0.03, 0.03, 0.045, 0.05), BS, RUST[n - 1], 2 + 0.01 * (n // 4), role="texture", curve=False)
        s.wash(P_, f"pedestal-{n:02d}", bone, ring(x, z, [0.046, 0.044, 0.047, 0.045, 0.046]), BS, RUST[n - 1], 6.5, role="texture")
    shade = {E_: [(0.47, 0.21), (0.616, 0.206, K), (0.62, 0.5), (0.606, 0.72), (0.56, 0.48)], F_: [(0.08, 0.36), (0.276, 0.356, K), (0.28, 0.6), (0.266, 0.73), (0.2, 0.5)]}
    stock = {E_: [(0.05, 0.184, K), (0.042, 0.4), (0.056, 0.62), (0.05, 0.8, K), (0.35, 0.804), (0.65, 0.8, K), (0.658, 0.6), (0.644, 0.4), (0.65, 0.184, K), (0.35, 0.18)], F_: [(-0.3, 0.184, K), (-0.305, 0.5), (-0.3, 0.8, K), (0.0, 0.804), (0.3, 0.8, K), (0.304, 0.5), (0.3, 0.184, K), (0.0, 0.18)]}
    for V in (E_, F_):
        o = BASE[V]
        s.wash(V, "stock", "stack", stock[V], UP, .9, 3, curve=False)
        for i, y in enumerate((0.286, 0.44, 0.594, 0.748)):
            s.wash(V, f"tile-{i}", "stack", [(o + 0.012, y, K), (o + 0.01, y + 0.05, K), (o + 0.3, y + 0.053), (o + 0.59, y + 0.05, K), (o + 0.588, y + 0.002, K)], NT, WORN[i * 3], 3.2, role="texture", curve=False)
        s.glaze(V, "stock-shade", "stack", shade[V], NT, .65, 3.4)
        for k in range(1, 7):
            y, d = 0.8 + 0.044 * (k - 1), poff[k - 1] * (1.0 if V == E_ else 0.25)
            s.wash(V, f"panel-{k}", f"panel-{k}", [(o + d, y, K), (o + d - 0.003, y + 0.044, K), (o + d + 0.603, y + 0.044, K), (o + d + 0.6, y, K)], NT if k % 2 == 0 else UP, .7 if k % 2 == 0 else .9, 4 + 0.1 * k, role="texture", curve=False)
    s.glaze(E_, "rust-run", "stack", [(0.575, 0.42), (0.635, 0.428), (0.64, 0.38), (0.615, 0.33), (0.585, 0.37)], BS, .6, 5.3)
    for name, x in (("rear", 0.215), ("front", 0.485)):
        s.wash(E_, f"strap-{name}-lower", "pallet", [(x - 0.01, 0.184, K), (x - 0.008, 0.4), (x - 0.01, 0.624, K), (x + 0.01, 0.624, K), (x + 0.012, 0.4), (x + 0.01, 0.184, K)], SG, .7, 5.2, role="texture", curve=False)
        s.wash(E_, f"strap-{name}-upper", f"strap-{name}-top", [(x - 0.01, 0.624, K), (x - 0.012, 0.85), (x - 0.01, 1.076, K), (x + 0.01, 1.076, K), (x + 0.008, 0.85), (x + 0.01, 0.624, K)], SG, .7, 5.2, role="texture", curve=False)
        s.wash(P_, f"strap-{name}-upper", f"strap-{name}-top", [(x - 0.01, -0.312, K), (x - 0.008, 0.0), (x - 0.01, 0.312, K), (x + 0.01, 0.312, K), (x + 0.012, 0.0), (x + 0.01, -0.312, K)], SG, .7, 5.2, role="texture", curve=False)
    s.wash(F_, "strap-front-upper", "strap-front-top", [(-0.312, 0.624, K), (-0.315, 0.85), (-0.312, 1.076, K), (0.0, 1.079), (0.312, 1.076, K), (0.315, 0.85), (0.312, 0.624, K), (0.298, 0.624, K), (0.297, 1.062, K), (-0.297, 1.062, K), (-0.298, 0.624, K)], SG, .7, 5.2, role="texture", curve=False)
    stockplan = [(0.066, -0.3, K), (0.06, 0.3, K), (0.36, 0.305), (0.666, 0.3, K), (0.67, -0.3, K), (0.36, -0.304)]
    tiles(p, 0, 0.066, 0.184, stockplan, NP, lshade(0.066, LSWAY[6]), paper=2, z=3.0, top3=(0.785, 0.792, 0.8))
    for k in range(1, 7):
        x0, y = 0.05 + poff[k - 1], 0.8 + 0.044 * (k - 1)
        plan = [(x0, -0.3, K), (x0 - 0.005, 0.3, K), (x0 + 0.3, 0.305), (x0 + 0.6, 0.3, K), (x0 + 0.605, -0.3, K), (x0 + 0.3, -0.304)]
        tiles(p, k, x0, y, plan, NP, lshade(x0, LSWAY[(k + 4) % 6]), body=k == 6, paper=2 if k == 6 else 1, z=4 + 0.1 * k, top3=(y + 0.03, y + 0.037, y + 0.044))
    for V, a, b in ((E_, 0.75, 1.15), (F_, -0.3, 0.3)):
        crate = [(a, 0.144, K), (a - 0.006, 0.324, K), ((a + b) / 2, 0.33), (b, 0.324, K), (b + 0.006, 0.144, K)]
        for n in range(2): s.glaze(V, f"crate-paper-{n}", "crate", crate, "paper", .95, 5.9 + 0.01 * n, curve=False)
        s.wash(V, "crate", "crate", crate, YP, .9, 6, curve=False)
        s.glaze(V, "crate-shade", "crate", [((a + b) / 2 + 0.04, 0.164), (b - 0.02, 0.16, K), (b - 0.02, 0.3, K), (b - 0.1, 0.24)], YO, .65, 6.1)
    crateplan = [(0.75, -0.3, K), (0.744, 0.3, K), (0.95, 0.305), (1.15, 0.3, K), (1.156, -0.3, K), (0.95, -0.304)]
    s.glaze(P_, "crate-paper", "crate", crateplan, "paper", .95, 5.9, curve=False)
    s.wash(P_, "crate", "crate", crateplan, YP, .9, 6, curve=False)
    crateshade = [(0.86, -0.284), (1.134, -0.286, K), (1.136, 0.2), (1.1, 0.0), (1.02, -0.2)]
    s.glaze(P_, "crate-shade", "crate", crateshade, YO, .65, 6.1)
    box(p, "deck", "pallet", PT, YP, (0.0, 1.2), (0.088, 0.144), (-0.4, 0.4), soften=0.012)
    for j, (z0, z1) in enumerate(((-0.4, -0.3), (-0.076, 0.076), (0.3, 0.4))):
        box(p, f"feet-{j}", "pallet", PT, YP, (0.0, 0.148), (0.0, 0.088), (z0, z1), step=(0.526, 0, 0), count=3, soften=0.014)
    plate(p, "pallet-shade-side", "pallet", PT, YO, E_, [(0.66, 0.132), (1.186, 0.13, K), (1.186, 0.098, K), (0.7, 0.104)], -0.415, -0.4, tone=.5)
    plate(p, "pallet-shade", "pallet", PT, YO, P_, [(0.5, -0.384), (1.184, -0.386, K), (1.186, 0.2), (1.16, 0.1), (1.15, -0.3), (0.8, -0.325)], 0.144, 0.159, tone=.5)
    box(p, "battens", "pallet", PT, YP, (0.046, 0.11), (0.144, 0.19), (-0.3, 0.3), step=(0.272, 0, 0), count=3, soften=0.012)
    box(p, "stock", "stack", TS, UP, (0.05, 0.65), (0.184, 0.785), (-0.3, 0.3), tone=.72, soften=0.014)
    box(p, "stock-tiles", "stack", CW, NT, (0.045, 0.655), (0.286, 0.336), (-0.305, 0.305), role="texture", tone=.45, soften=0.012, step=(0, 0.154, 0), count=4)
    plate(p, "stock-shade-side", "stack", TS, NT, E_, shade[E_], -0.322, -0.3, tone=.5)
    plate(p, "stock-shade-face", "stack", TS, NT, F_, shade[F_], 0.64, 0.672, tone=.5)
    for k in range(1, 7):
        x0, y = 0.05 + poff[k - 1], 0.8 + 0.044 * (k - 1)
        box(p, f"panel-{k}", f"panel-{k}", CW if k % 2 == 0 else TS, NT if k % 2 == 0 else UP, (x0, x0 + 0.6), (y, y + 0.03), (-0.3, 0.3), role="texture" if k % 2 == 0 else "body", tone=.5 if k % 2 == 0 else .72, soften=0.01)
    box(p, "crate", "crate", PT, YP, (0.75, 1.15), (0.144, 0.324), (-0.3, 0.3), soften=0.016)
    plate(p, "crate-shade-end", "crate", PT, YO, E_, [(0.99, 0.164), (1.13, 0.16, K), (1.13, 0.3, K), (1.05, 0.24)], -0.316, -0.3, tone=.5)
    plate(p, "crate-shade-wall", "crate", PT, YO, F_, [(0.04, 0.164), (0.28, 0.16, K), (0.28, 0.3, K), (0.2, 0.24)], 1.15, 1.166, tone=.5)
    plate(p, "crate-shade", "crate", PT, YO, P_, crateshade, 0.324, 0.336, tone=.5)
    pedestals3(p, [(0.0, 0.0), (0.0, 0.03), (0.148, 0.03), (0.15, 0.045), (0.2, 0.045), (0.2, 0.0)])
    for name, x in (("rear", 0.215), ("front", 0.485)):
        box(p, f"strap-{name}-lower", "pallet", ST, SG, (x - 0.01, x + 0.01), (0.184, 0.624), (-0.312, -0.3), role="texture", tone=.55, soften=0.004, step=(0, 0, 0.612), count=2)
        plate(p, f"strap-{name}-upper", f"strap-{name}-top", ST, SG, F_, [(-0.312, 0.624), (-0.312, 1.076), (0.312, 1.076), (0.312, 0.624), (0.3, 0.624), (0.3, 1.064), (-0.3, 1.064), (-0.3, 0.624)], x - 0.01, x + 0.01, tone=.55, smooth=False)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.2, 0.0), (0.5, 0.04), (1.4, 0.0), (1.56, -0.12), (0.6, -0.2), (-0.14, -0.14)])
    s.ground(F_, "ground", ROOT, [(-0.6, 0.0), (0.0, 0.04), (0.6, 0.0), (0.76, -0.12), (0.0, -0.2), (-0.54, -0.14)])
    s.ground(P_, "ground", ROOT, [(0.7, -0.48), (1.28, -0.46), (1.3, 0.1), (1.56, -0.2), (1.5, -0.68), (0.95, -0.72)])
    s.wash(E_, "pallet", "pallet", [(0.0, 0.0, K), (-0.012, 0.144, K), (0.6, 0.156), (1.2, 0.144, K), (1.212, 0.0, K), (0.6, -0.008)], YP, .9, 1, role="texture", curve=False)
    s.wash(F_, "pallet", "pallet", [(-0.4, 0.0, K), (-0.41, 0.144, K), (0.0, 0.156), (0.4, 0.144, K), (0.41, 0.0, K), (0.0, -0.008)], YP, .9, 1, role="texture", curve=False)
    s.wash(P_, "pallet", "pallet", [(0.0, -0.4, K), (-0.012, 0.4, K), (0.6, 0.41), (1.2, 0.4, K), (1.212, -0.4, K), (0.6, -0.41)], YP, .9, 1, role="texture", curve=False)
    for n, x, z in PED:
        bone = f"pedestal-{n:02d}"
        s.wash(E_, f"pedestal-{n:02d}", bone, [(x - 0.045, 0.162, K), (x - 0.045, 0.362, K), (x + 0.045, 0.362, K), (x + 0.045, 0.162, K)], BS, RUST[n - 1], 2 + 0.01 * (n % 4), role="texture", curve=False)
        s.wash(F_, f"pedestal-{n:02d}", bone, [(z - 0.045, 0.162, K), (z - 0.045, 0.362, K), (z + 0.045, 0.362, K), (z + 0.045, 0.162, K)], BS, RUST[n - 1], 2 + 0.01 * (n // 4), role="texture", curve=False)
        s.wash(P_, f"pedestal-{n:02d}", bone, ring(x, z, [0.046, 0.044, 0.047, 0.045, 0.046]), BS, RUST[n - 1], 6.5, role="texture")
    shade = {E_: [(0.44, 0.2), (0.6, 0.19, K), (0.61, 0.46), (0.58, 0.66), (0.5, 0.42)], F_: [(0.1, 0.37), (0.256, 0.36, K), (0.264, 0.56), (0.236, 0.7), (0.17, 0.52)]}
    stock = {E_: [(0.05, 0.144, K), (0.036, 0.5), (0.05, 0.8, K), (0.35, 0.81), (0.65, 0.8, K), (0.664, 0.45), (0.65, 0.144, K)], F_: [(-0.3, 0.144, K), (-0.312, 0.5), (-0.3, 0.8, K), (0.0, 0.81), (0.3, 0.8, K), (0.31, 0.45), (0.3, 0.144, K)]}
    for V in (E_, F_):
        o = BASE[V]
        s.wash(V, "stock", "stack", stock[V], UP, .9, 3, curve=False)
        s.glaze(V, "stock-shade", "stack", shade[V], NT, .65, 3.4)
        for k in range(1, 7):
            y = 0.8 + 0.044 * (k - 1)
            s.wash(V, f"panel-{k}", f"panel-{k}", [(o, y - 0.031, K), (o - 0.006, y + 0.044, K), (o + 0.606, y + 0.044, K), (o + 0.6, y - 0.031, K)], NT if k % 2 == 0 else UP, .7 if k % 2 == 0 else .9, 4 + 0.1 * k, role="texture", curve=False)
    stockplan = [(0.05, -0.3, K), (0.04, 0.3, K), (0.35, 0.31), (0.65, 0.3, K), (0.66, -0.3, K), (0.35, -0.31)]
    drop = [(0.33, -0.27), (0.62, -0.274, K), (0.626, 0.1), (0.56, 0.2), (0.52, -0.08), (0.42, -0.2)]
    for n in range(2): s.glaze(P_, f"stock-paper-{n}", "stack", stockplan, "paper", .95, 2.9 + 0.01 * n, curve=False)
    s.wash(P_, "stock", "stack", stockplan, UP, .9, 3, curve=False)
    for k in range(1, 7):
        y = 0.8 + 0.044 * (k - 1)
        tiles(p, k, 0.05, y, stockplan, NP if k % 2 == 0 else UP, drop, paper=2 if k == 6 else 1, z=4 + 0.1 * k, top3=(y + 0.02, y + 0.03, y + 0.044))
    for V, a, b in ((E_, 0.75, 1.15), (F_, -0.3, 0.3)):
        crate = [(a, 0.144, K), (a - 0.01, 0.324, K), ((a + b) / 2, 0.334), (b, 0.324, K), (b + 0.01, 0.144, K)]
        for n in range(2): s.glaze(V, f"crate-paper-{n}", "crate", crate, "paper", .95, 5.9 + 0.01 * n, curve=False)
        s.wash(V, "crate", "crate", crate, YO, .7, 6, role="texture", curve=False)
    crateplan = [(0.75, -0.3, K), (0.74, 0.3, K), (0.95, 0.31), (1.15, 0.3, K), (1.16, -0.3, K), (0.95, -0.31)]
    s.glaze(P_, "crate-paper", "crate", crateplan, "paper", .95, 5.9, curve=False)
    s.wash(P_, "crate", "crate", crateplan, YO, .7, 6, role="texture", curve=False)
    box(p, "pallet", "pallet", PT, YP, (0.0, 1.2), (0.0, 0.144), (-0.4, 0.4), soften=0.03)
    box(p, "stock", "stack", TS, UP, (0.05, 0.65), (0.144, 0.8), (-0.3, 0.3), tone=.72, soften=0.03)
    plate(p, "stock-shade-side", "stack", TS, NT, E_, shade[E_], -0.35, -0.3, tone=.5)
    plate(p, "stock-shade-face", "stack", TS, NT, F_, shade[F_], 0.65, 0.7, tone=.5)
    for k in range(1, 7):
        y = 0.8 + 0.044 * (k - 1)
        box(p, f"panel-{k}", f"panel-{k}", CW if k % 2 == 0 else TS, NT if k % 2 == 0 else UP, (0.05, 0.65), (y - 0.031, y + 0.02), (-0.3, 0.3), role="texture" if k % 2 == 0 else "body", tone=.5 if k % 2 == 0 else .72, soften=0.02)
    box(p, "crate", "crate", PT, YO, (0.75, 1.15), (0.144, 0.324), (-0.3, 0.3), tone=.55, soften=0.03)
    pedestals3(p, [(0.0, 0.0), (0.0, 0.045), (0.2, 0.045), (0.2, 0.0)])


SHEETS = [
    (50, s50,
     [("The load as it stands, plate by plate: fourteen stock panels as one pale ultramarine wash with a stepped, ragged contour and a dark carpet line on each, the six field panels as their own tray strips with carpet lines, a neutral touch low on the right with sienna runs at cut tray corners and two paper patches of white rust; the pallet with its fork openings as paper, end grain in sienna, battens, two green straps, the crate with board joint, cleat and knot, twelve pedestals as sienna figures whose heads stand above the rim; in plan the top tile pale with a dark L on the shadow side, the worn patch as paper, the grommet hole in sepia.",
       "Die Ladung, wie sie steht, Platte für Platte: vierzehn Lagerplatten als eine helle Ultramarinlavierung mit gestuftem, unruhigem Umriss und einer dunklen Teppichlinie je Platte, die sechs Feldplatten als eigene Wannenstreifen mit Teppichlinie, ein neutraler Tupfer unten rechts mit Siena-Läufen an geschnittenen Wannenecken und zwei Papierflecken Weissrost; die Palette mit Gabelöffnungen als Papier, Hirnholz in Siena, Kanthölzer, zwei grüne Bänder, die Kiste mit Brettfuge, Griffleiste und Ast,"
       " zwölf Stützen als Siena-Figuren, deren Köpfe über den Rand ragen; im Grundriss die oberste Fliese hell mit dunklem L auf der Schattenseite, der abgetretene Fleck als Papier, das Kabelloch in Sepia."),
      ("True sizes; stacking offsets painted up to 14 mm instead of 5 mm, carpet lines 14 mm instead of 6 mm, pedestal base plates 14 mm and heads 22 mm high, straps 10 mm thick where they are seen on edge.",
       "Wahre Masse; Stapelversatz bis 14 mm gemalt statt 5 mm, Teppichlinien 14 mm statt 6 mm, Fussplatten der Stützen 14 mm und Köpfe 22 mm hoch, Bänder 10 mm dick, wo sie auf der Kante gesehen werden."),
      ("Tray and core are one strip; nut and stud of the pedestal merge into its stem; the deck boards are one wash with four paper slits between stack and crate.",
       "Wanne und Kern sind ein Streifen; Mutter und Gewindestift der Stütze gehen im Schaft auf; die Deckbretter sind eine Lavierung mit vier Papierschlitzen zwischen Stapel und Kiste."),
      ("Gasket crosses, adhesive residue, nails, the rear strap in the front view (it lies behind the front one).",
       "Dichtungskreuze, Kleberreste, Nägel, das hintere Band in der Vorderansicht (es liegt hinter dem vorderen).")],
     [("Fourteen soft tray plates, each pushed sideways by its own offset, with dark tile bands between, six field panels of tray, dark tile band, pale tile top and a dark L-shaped touch 2 mm proud on the shadow side, two grommet rings; the stack carries a neutral touch on its right side and on its face; pallet of boards and blocks with ochre touches, three battens, crate of five boards with cleats and a shaded floor, twelve turned pedestals with square heads, strap sides and loops.",
       "Vierzehn weiche Wannenplatten, jede um ihren eigenen Versatz verschoben, mit dunklen Fliesenbändern dazwischen, sechs Feldplatten aus Wanne, dunklem Fliesenband, heller Fliesenoberseite und einem dunklen L-förmigen Tupfer, 2 mm vorstehend auf der Schattenseite, zwei Kabellochringe; der Stapel trägt einen neutralen Tupfer an der rechten Seite und an der Stirn; Palette aus Brettern und Klötzen mit Ockertupfern, drei Kanthölzer, Kiste aus fünf Brettern mit Griffleisten und beschattetem Boden,"
       " zwölf gedrehte Stützen mit quadratischen Köpfen, Bandseiten und Bandschlaufen."),
      ("Tray plates 36 mm, tile bands 6 to 8 mm, touches 5 to 7 mm proud, straps 10 mm thick.", "Wannenplatten 36 mm, Fliesenbänder 6 bis 8 mm, Tupfer 5 bis 7 mm vorstehend, Bänder 10 mm dick."),
      ("The pedestal is one turned body with a head plate; the worn patches stay paint on the paper.", "Die Stütze ist ein Drehkörper mit Kopfplatte; die abgetretenen Flecken bleiben Farbe auf dem Papier."),
      ("Ground wash, rust runs, white rust, pencil lines, knot.", "Bodenlavierung, Rostläufe, Weissrost, Bleistiftlinien, Ast.")]),
    (100, s100,
     [("Panels in pairs: the stock as one ragged wash of seven steps with seven dark tile lines, the six field panels still singly, one neutral touch, one cool corner, two rust runs; the pallet with two paper openings and one ochre touch, battens without a line, the crate with joint and cleat, pedestals as figures with a thick foot and head, the top tile with its dark L, one worn patch and two grommet dots.",
       "Platten paarweise: das Lager als eine unruhige Lavierung aus sieben Stufen mit sieben dunklen Fliesenlinien, die sechs Feldplatten noch einzeln, ein neutraler Tupfer, eine kühle Ecke, zwei Rostläufe; die Palette mit zwei Papieröffnungen und einem Ockertupfer, Kanthölzer ohne Linie, die Kiste mit Fuge und Griffleiste, Stützen als Figuren mit dickem Fuss und Kopf, die oberste Fliese mit dunklem L, ein abgetretener Fleck und zwei Kabellochpunkte."),
      ("Tile lines 30 mm in the stock and 16 mm on the field panels, bottom board 30 mm, pedestal stem 30 mm, straps 20 mm wide.", "Fliesenlinien 30 mm im Lager und 16 mm an den Feldplatten, Bodenbrett 30 mm, Stützenschaft 30 mm, Bänder 20 mm breit."),
      ("Deck and cross boards are one plate; the crate walls are 25 mm; the pedestal head is round.", "Deck- und Querbretter sind eine Platte; die Kistenwände sind 25 mm; der Stützenkopf ist rund."),
      ("Cut carpet corners, white rust, knot, end grain, wall lines of the crate, worn patches but one.", "Geschnittene Teppichecken, Weissrost, Ast, Hirnholz, Wandlinien der Kiste, abgetretene Flecken bis auf einen.")],
     [("Seven double tray plates with six tile bands, six field panels with tile band, tile top and dark touch 3 mm proud, two grommet rings, the stack touches 12 and 26 mm proud, pallet of bottom boards, nine blocks and one deck plate, battens, crate of five boards, twelve pedestals turned in one piece, straps.",
       "Sieben doppelte Wannenplatten mit sechs Fliesenbändern, sechs Feldplatten mit Fliesenband, Fliesenoberseite und dunklem Tupfer, 3 mm vorstehend, zwei Kabellochringe, die Stapeltupfer 12 und 26 mm vorstehend, Palette aus Bodenbrettern, neun Klötzen und einer Deckplatte, Kanthölzer, Kiste aus fünf Brettern, zwölf Stützen aus einem Stück gedreht, Bänder."),
      ("Double plates 74 mm with a 14 mm band, crate walls 25 mm, pedestal stem 30 mm, head 90 mm round.", "Doppelplatten 74 mm mit 14 mm Band, Kistenwände 25 mm, Stützenschaft 30 mm, Kopf 90 mm rund."),
      ("Base plate, stem and head of the pedestal are one profile.", "Fussplatte, Schaft und Kopf der Stütze sind ein Profil."),
      ("Cleats, nut, cut corners, ground wash, rust runs.", "Griffleisten, Mutter, geschnittene Ecken, Bodenlavierung, Rostläufe.")]),
    (200, s200,
     [("One wash per mass: the pallet on three feet, the stock as one swaying block with four dark tile lines and a slim neutral touch on the right, six field panels as strips that alternate pale tray and dark carpet, the crate with an ochre touch, pedestal heads as a sienna line above its rim, two green strap lines, one rust run.",
       "Eine Lavierung je Masse: die Palette auf drei Füssen, das Lager als ein schwankender Block mit vier dunklen Fliesenlinien und einem schmalen neutralen Tupfer rechts, sechs Feldplatten als Streifen, abwechselnd helle Wanne und dunkler Teppich, die Kiste mit einem Ockertupfer, Stützenköpfe als Siena-Linie über ihrem Rand, zwei grüne Bandlinien, ein Rostlauf."),
      ("Tile lines 50 mm, field panels one 44 mm strip each, straps 20 mm, pedestal stems 60 mm.", "Fliesenlinien 50 mm, Feldplatten je ein Streifen von 44 mm, Bänder 20 mm, Stützenschäfte 60 mm."),
      ("Fourteen stock panels are one block; the pallet is a plate on feet; the crate is a filled mass.", "Vierzehn Lagerplatten sind ein Block; die Palette ist eine Platte auf Füssen; die Kiste ist eine gefüllte Masse."),
      ("Grommet holes, worn patches, crate joint and cleats, pencil details, base plates.", "Kabellöcher, abgetretene Flecken, Kistenfuge und Griffleisten, Bleistiftdetails, Fussplatten.")],
     [("A stock block with four dark belts 5 mm proud and two neutral touches 22 and 32 mm proud, six field plates alternating pale and dark, each with a pale tile top and a dark L touch, a pallet plate on nine feet with ochre touches, battens, the crate as one block with three ochre touches, twelve pedestals of stem and head, straps.",
       "Ein Lagerblock mit vier dunklen Gurten, 5 mm vorstehend, und zwei neutralen Tupfern, 22 und 32 mm vorstehend, sechs Feldplatten abwechselnd hell und dunkel, jede mit heller Fliesenoberseite und dunklem L-Tupfer, eine Palettenplatte auf neun Füssen mit Ockertupfern, Kanthölzer, die Kiste als ein Block mit drei Ockertupfern, zwölf Stützen aus Schaft und Kopf, Bänder."),
      ("Field plates 30 mm with a 14 mm top, feet 88 mm high, pedestal stems 60 mm, straps 20 by 12 mm.", "Feldplatten 30 mm mit 14 mm Oberseite, Füsse 88 mm hoch, Stützenschäfte 60 mm, Bänder 20 auf 12 mm."),
      ("The crate is solid; the pedestals stand inside it.", "Die Kiste ist massiv; die Stützen stecken in ihr."),
      ("Grommets, cleats, ground wash, rust run.", "Kabellöcher, Griffleisten, Bodenlavierung, Rostlauf.")]),
    (500, s500,
     [("The sign of the load: the stock as the one pale ultramarine block in pencil with a neutral drop low on the right, six brush strokes for the field panels alternating pale and dark on top of it, the pallet as a pale ochre dash without a line, the crate as a full ochre blot with a sienna line of pedestal heads.",
       "Das Zeichen der Ladung: das Lager als der eine helle Ultramarinblock in Bleistift mit einem neutralen Tropfen unten rechts, darauf sechs Pinselstriche für die Feldplatten, abwechselnd hell und dunkel, die Palette als heller Ockerstrich ohne Linie, die Kiste als voller Ockerfleck mit einer Siena-Linie aus Stützenköpfen."),
      ("Field panel strokes 75 mm, each reaching 31 mm into the one below; pedestals 90 mm strokes.", "Feldplattenstriche 75 mm, jeder 31 mm in den unteren reichend; Stützen als Striche von 90 mm."),
      ("Battens and stock are one block; the pallet is one mass.", "Kanthölzer und Lager sind ein Block; die Palette ist eine Masse."),
      ("Straps, tile lines of the stock, fork openings, every pencil detail.", "Bänder, Fliesenlinien des Lagers, Gabelöffnungen, jedes Bleistiftdetail.")],
     [("A pallet block, the stock block with two neutral touches 50 mm proud, six field plates alternating pale and dark with a tile top and a dark drop each, the crate as a full ochre block, twelve pedestals as cylinders.",
       "Ein Palettenblock, der Lagerblock mit zwei neutralen Tupfern, 50 mm vorstehend, sechs Feldplatten abwechselnd hell und dunkel, jede mit Fliesenoberseite und dunklem Tropfen, die Kiste als voller Ockerblock, zwölf Stützen als Zylinder."),
      ("Field plates 51 mm with 24 mm tops, pedestals 90 mm round.", "Feldplatten 51 mm mit 24 mm Oberseite, Stützen 90 mm rund."),
      ("Battens merge into the stock block.", "Die Kanthölzer gehen im Lagerblock auf."),
      ("Straps, ground wash.", "Bänder, Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, {})
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
