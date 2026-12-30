"""🌧️ Aquarell sheet of the reclaimed zinc gutter bundle: nested hollow half-round troughs, two round downpipes, long swaying strokes."""
import os, sys
from math import cos, sin, radians, pi
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text, ring, stroke, cut
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-zinc-gutter-bundle", "bearer-a"
ZN, GS, SW = "titanium-zinc-patinated", "galvanised-steel", "yard-softwood"
Z, N, PA, SB, SI, OP, OC, SE = "ultramarine-pale", "neutral-tint", "paper", "shadow-blue", "burnt-sienna", "yellow-ochre-pale", "yellow-ochre", "sepia"
INK = {"zinc": (ZN, Z, .85), "zinc2": (ZN, N, .65), "light": (ZN, PA, .95), "solder": (ZN, SB, .75), "rust": (ZN, SI, .65),
       "steel": (GS, N, .6), "wood": (SW, OP, .85), "wood2": (SW, OC, .65)}
WA, WB, OUT = 0.75, 2.25, 2.6
NOTES = text("Reclaimed zinc gutters painted wet: pale ultramarine troughs open to the sky, neutral sheen in the hollows, paper lights and white-rust patches along the zinc, each scale drawn for itself with fewer and bolder shells.",
             "Gebrauchte Zinkrinnen nass gemalt: helle ultramarine Tröge, nach oben offen, neutraler Glanz in den Höhlungen, "
             "Papierlichter und Weissrostflecken entlang des Zinks, jeder Massstab für sich gezeichnet mit weniger und kräftigeren Schalen.")


def arcp(cz, cy, radii, a0, a1, sub=5):
    """🌙 Points (z, y) on an arc through hand radii, eased between them."""
    n, out = len(radii), []
    steps = (n - 1) * sub
    for i in range(steps + 1):
        f = i / sub
        j = min(int(f), n - 2)
        u = f - j
        r = radii[j] + (radii[j + 1] - radii[j]) * u * u * (3 - 2 * u)
        a = radians(a0 + (a1 - a0) * i / steps)
        out.append((round(cz + r * cos(a), 4), round(cy + r * sin(a), 4)))
    return out


def band(cz, cy, radii, a0, a1, t, sub=5):
    """🥐 Closed curved shell profile of thickness t."""
    return arcp(cz, cy, radii, a0, a1, sub) + arcp(cz, cy, [r - t for r in radii], a0, a1, sub)[::-1]


def trough(cz, cy, radii, t, bead, back, a0=180, a1=360, bw=0.02, fold=0.01, lips=True, sub=5):
    """🛶 Half-round gutter shell open upwards: bead on the -z rim, higher back edge with water fold on the +z rim."""
    o = arcp(cz, cy, radii, a0, a1, sub)
    i = arcp(cz, cy, [r - t for r in radii], a0, a1, sub)[::-1]
    zr, zl = cz + radii[-1], cz - radii[0]
    right = left = []
    if a1 == 360:
        right = [(zr + fold * .3, cy + back * .6), (zr + fold, cy + back - .003), (zr + fold - .002, cy + back), (zr - t, cy + back - .001)] if lips else [(zr, cy + back), (zr - t, cy + back)]
    if a0 == 180:
        left = [(zl + t, cy + bead * .5), (zl + t * .5, cy + bead), (zl - bw * .6, cy + bead + .001), (zl - bw, cy + bead - .007), (zl - bw + .001, cy + bead - .016), (zl - bw * .45, cy + bead - .022)] if lips else [(zl + t, cy + bead), (zl, cy + bead)]
    return o + right + i + left


def shell(p, name, bone, ink, prof, x0, x1, role="body"):
    """🧊 A (z, y) profile pushed along x in the frame of its bone."""
    m, sw, tone = INK[ink]
    pts = [list(p.local(bone, (x0, y, z)))[1:3] for z, y in prof]
    p.add(cut(name, bone, m, sw, pts, "yz", p.local(bone, (x0, 0, 0))[0], p.local(bone, (x1, 0, 0))[0], role=role, tone=tone))


def beam(p, name, bone, ink, prof, z0, z1, role="body"):
    """🪵 An (x, y) profile pushed along z."""
    m, sw, tone = INK[ink]
    pts = [list(p.local(bone, (x, y, z0)))[0:2] for x, y in prof]
    p.add(cut(name, bone, m, sw, pts, "xy", p.local(bone, (0, 0, z0))[2], p.local(bone, (0, 0, z1))[2], role=role, tone=tone))


def wire(p, name, x, pts, r):
    """🧵 A tie wire as brush strokes through (z, y) points."""
    for k in range(len(pts) - 1):
        a, b = pts[k], pts[k + 1]
        p.add(stroke("%s-%d" % (name, k), "bundle", GS, N, list(p.local("bundle", (x, a[1], a[0]))), list(p.local("bundle", (x + .004 * (k % 2), b[1], b[0]))), r, r, role="detail", tone=.6))


def sweep(x0, x1, y, w, sway):
    """🖌️ A long tapering brush stroke swaying by hand offsets."""
    n, top, bot = len(sway), [], []
    for i, d in enumerate(sway):
        f = i / (n - 1)
        h = w * (.25 + .75 * sin(pi * f) ** .6)
        top.append((x0 + (x1 - x0) * f, y + d + h))
        bot.append((x0 + (x1 - x0) * f, y + d - h))
    return top + bot[::-1]


def vsweep(y0, y1, x, w, sway):
    """🖍️ The same stroke upright."""
    return [(b, a) for a, b in sweep(y0, y1, x, w, sway)]


def csweep(cz, cy, radii, a0, a1, w):
    """🌘 A tapering stroke that follows a curve."""
    n, o, i = len(radii), [], []
    for k, r in enumerate(radii):
        f = k / (n - 1)
        h = w * (.25 + .75 * sin(pi * f) ** .6)
        a = radians(a0 + (a1 - a0) * f)
        o.append((cz + (r + h) * cos(a), cy + (r + h) * sin(a)))
        i.append((cz + (r - h) * cos(a), cy + (r - h) * sin(a)))
    return o + i[::-1]


def bar(x0, x1, lo, hi, up, dn):
    """📏 A long first wash with hand-bowed edges and lifted-brush corners."""
    top = [(x0 + (x1 - x0) * i / (len(up) - 1), hi + d) for i, d in enumerate(up)]
    bot = [(x0 + (x1 - x0) * i / (len(dn) - 1), lo + d) for i, d in enumerate(dn)]
    for e in (top, bot):
        e[0], e[-1] = e[0] + (K,), e[-1] + (K,)
    return top + bot[::-1]


def hookp(ro, ri, top, zs=(-.1035, -.102, -.11, -.1105), cy=.168):
    """🪝 Bracket: a band under the trough and the nailing arm up the back."""
    return arcp(-.194, cy, ro, 184, 360) + [(zs[0], cy + .022), (zs[1], top), (zs[2], top - .0005), (zs[3], cy + .017)] + arcp(-.194, cy, ri, 360, 184)


def s50(p):
    s = p.s
    print(s.ruler[str(s.scale)]["views"])
    beam(p, "bearer-a", "bearer-a", "wood", [(.26, 0), (.262, .079), (.3, .081), (.339, .08), (.34, .001), (.3, 0)], -.34, .26)
    beam(p, "bearer-b", "bearer-b", "wood", [(2.66, .001), (2.661, .08), (2.7, .079), (2.74, .0805), (2.739, 0), (2.7, .001)], -.34, .26)
    shell(p, "bearer-a-shade", "bearer-a", "wood2", [(-.05, .004), (.1, .022), (.2, .04), (.255, .05), (.256, .004)], .338, .345, "texture")
    shell(p, "bearer-b-shade", "bearer-b", "wood2", [(-.12, .005), (.06, .018), (.21, .046), (.254, .056), (.255, .005)], 2.738, 2.745, "texture")
    s.wash(E_, "bearer-a", "bearer-a", [(.26, 0, K), (.262, .079, K), (.3, .081), (.339, .08, K), (.34, .001, K)], OP, .85, 1)
    s.wash(E_, "bearer-b", "bearer-b", [(2.66, .001, K), (2.661, .08, K), (2.7, .079), (2.74, .0805, K), (2.739, 0, K)], OP, .85, 1)
    s.glaze(E_, "bearer-a-shade", "bearer-a", [(.298, .005), (.334, .052), (.336, .005, K)], OC, .65, 1.1)
    s.glaze(E_, "bearer-b-shade", "bearer-b", [(2.695, .006), (2.735, .058), (2.736, .005, K)], OC, .65, 1.1)
    s.wash(F_, "bearer-b", "bearer-b", bar(-.34, .26, 0, .08, (0, .002, -.001, .001, 0), (0, .001, 0, .001, 0)), OP, .85, 1)
    s.glaze(F_, "bearer-b-shade", "bearer-b", [(-.02, .006), (.12, .03), (.25, .055), (.254, .006, K)], OC, .65, 1.1)
    s.glaze(F_, "bearer-b-check", "bearer-b", [(-.22, .02), (-.17, .031), (-.12, .022), (-.17, .013)], SE, .5, 1.2)
    s.pencil(F_, "bearer-b-grain", "bearer-b", [(-.31, .052), (-.16, .047), (-.01, .053)], 1.3)
    s.wash(P_, "bearer-a", "bearer-a", [(.26, -.34, K), (.263, -.05), (.26, .26, K), (.34, .26, K), (.338, -.05), (.34, -.34, K)], OP, .85, 1)
    s.wash(P_, "bearer-b", "bearer-b", [(2.66, -.34, K), (2.658, -.02), (2.661, .26, K), (2.74, .26, K), (2.742, -.02), (2.739, -.34, K)], OP, .85, 1)
    s.glaze(P_, "bearer-a-shade", "bearer-a", [(.3, -.33), (.335, -.332, K), (.336, -.3), (.318, -.305)], OC, .65, 1.1)
    s.glaze(P_, "bearer-b-shade", "bearer-b", [(2.7, -.332), (2.736, -.33, K), (2.735, -.298), (2.715, -.3)], OC, .65, 1.1)
    # nested four, really hollow
    R1 = [.077, .0765, .078, .0772, .0768, .0775, .077]
    shell(p, "stack-gutter-1", "bundle", "zinc", trough(0, .158, R1, .007, .019, .025), 0, 3)
    shell(p, "stack-gutter-2", "bundle", "zinc", trough(.001, .1785, [.077, .0775, .0765, .077, .0778, .0768, .077], .007, .019, .025), .004, 2.994)
    shell(p, "stack-gutter-3", "bundle", "zinc", trough(-.001, .199, [.077, .0768, .0772, .078, .0766, .0772, .077], .007, .019, .025), 0, 3)
    shell(p, "stack-gutter-4", "bundle", "zinc", trough(0, .219, [.077, .0772, .0765, .0775, .077, .0766, .077], .007, .019, .025), 0, 2.8)
    shell(p, "pipe-in-trough", "bundle", "zinc", band(0, .197, [.048, .0475, .049, .048, .0472], 20, 280, .01), .5, 2.5)
    shell(p, "pipe-in-trough-turn", "bundle", "zinc2", band(0, .197, [.0485, .049, .0495, .049], 280, 380, .0105), .5, 2.5, "texture")
    shell(p, "pipe-in-trough-shade", "bundle", "zinc2", band(0, .197, [.052, .0525, .052], 4, 52, .006), 1.2, 2.46, "texture")
    shell(p, "pipe-in-trough-light", "bundle", "light", band(0, .197, [.0515, .052, .0515], 104, 140, .005), .75, 1.8, "texture")
    shell(p, "pipe-in-trough-rust", "bundle", "light", band(0, .197, [.0512, .0518, .0512], 62, 96, .005), 2.05, 2.3, "texture")
    shell(p, "pipe-beside", "bundle", "zinc", band(.126, .13, [.049, .0485, .0495, .049, .0482], 20, 280, .01), .5, 2.5)
    shell(p, "pipe-beside-shade", "bundle", "zinc2", band(.126, .13, [.0495, .05, .0505, .05], 280, 380, .0115), .5, 2.5, "texture")
    shell(p, "pipe-beside-light", "bundle", "light", band(.126, .13, [.0525, .053, .0525], 98, 132, .005), .62, 1.5, "texture")
    shell(p, "trough-sheen-a", "bundle", "zinc2", band(0, .219, [.071, .0705, .071], 195, 255, .005), .04, .47, "texture")
    shell(p, "trough-sheen-b", "bundle", "zinc2", band(0, .219, [.0705, .071, .0712], 202, 246, .005), 2.53, 2.78, "texture")
    shell(p, "stack-shade", "bundle", "zinc2", band(0, .158, [.081, .0815, .082, .081], 292, 345, .006), 2.52, 2.96, "texture")
    shell(p, "sawn-rust", "bundle", "rust", band(0, .219, [.0712, .0708, .0712], 255, 300, .004), 2.768, 2.802, "texture")
    shell(p, "stack-solder", "bundle", "solder", band(0, .158, [.0805, .081, .0805], 200, 340, .005), -.001, .028, "texture")
    wire(p, "wire-a", WA, [(-.099, .2), (-.092, .241), (0, .2455), (.087, .2445), (.172, .16), (.15, .084), (0, .076), (-.08, .108), (-.099, .2)], .004)
    wire(p, "wire-b", WB, [(-.098, .195), (-.09, .241), (.004, .245), (.088, .244), (.173, .155), (.148, .083), (.002, .0765), (-.082, .11), (-.098, .195)], .004)
    # front: the pack as one U with a thick crescent, gaps as dark sheen
    pack = arcp(0, .158, R1, 180, 360) + [(.079, .17), (.088, .183), (.08, .192), (.088, .204), (.08, .212), (.088, .224), (.08, .232), (.087, .244), (.071, .243)] \
        + arcp(0, .219, [.07, .0695, .071, .07, .0705, .07, .0695], 360, 180) \
        + [(-.07, .236), (-.085, .239), (-.097, .232), (-.086, .224), (-.097, .212), (-.086, .204), (-.097, .191), (-.086, .183), (-.097, .171), (-.09, .158)]
    s.wash(F_, "stack", "bundle", pack, Z, .85, 2)
    s.glaze(F_, "gap-1", "bundle", csweep(0, .168, [.0735, .074, .0732, .0738, .0735], 230, 335, .0065), N, .6, 2.1)
    s.glaze(F_, "gap-2", "bundle", csweep(0, .189, [.0738, .0733, .074, .0735, .0736], 214, 330, .0065), N, .6, 2.1)
    s.glaze(F_, "gap-3", "bundle", csweep(0, .209, [.0733, .0738, .0735, .074], 250, 342, .0065), N, .6, 2.1)
    s.glaze(F_, "stack-light", "bundle", csweep(0, .185, [.074, .0745, .074, .0738], 186, 220, .0115), PA, .95, 2.2)
    s.wash(F_, "pipe-in-trough", "bundle", ring(0, .197, [.048, .0475, .049, .048, .0472, .0485, .048, .0478]), Z, .85, 3.2, holes=[ring(.001, .197, [.036, .0355, .037, .036, .0352, .0365, .036, .0358])])
    s.glaze(F_, "pipe-in-trough-bore", "bundle", csweep(.001, .197, [.029, .03, .0295, .03, .029], 96, 214, .0065), N, .6, 3.3)
    s.glaze(F_, "pipe-in-trough-turn", "bundle", csweep(0, .197, [.042, .0425, .042, .0418], -68, 12, .0055), N, .65, 3.3)
    s.wash(F_, "pipe-beside", "bundle", ring(.126, .13, [.049, .0485, .0495, .049, .0482, .049, .0495, .0488]), Z, .85, 3.1, holes=[ring(.125, .131, [.037, .0365, .0375, .037, .036, .037, .0372, .0366])])
    s.glaze(F_, "pipe-beside-bore", "bundle", csweep(.125, .131, [.03, .0305, .03, .031, .03], 104, 222, .0065), N, .6, 3.3)
    s.glaze(F_, "pipe-beside-shade", "bundle", csweep(.126, .13, [.043, .0432, .0428, .043], -80, 22, .0058), N, .65, 3.3)
    s.pencil(F_, "wire-a", "bundle", [(-.099, .2), (-.092, .241), (0, .2455), (.087, .2445), (.172, .16)], 3.6)
    # elevation: the ladder of beads in long swaying strokes
    s.wash(E_, "stack", "bundle", [(0, .081, K), (.6, .079), (1.5, .0815), (2.3, .0795), (3.0, .081, K), (3.001, .15), (3.0, .223, K), (2.9, .2245), (2.803, .224, K), (2.8, .244, K), (2.1, .2455), (1.4, .2435), (.7, .245), (0, .244, K), (-.001, .16)], Z, .85, 2)
    s.glaze(E_, "bead-1", "bundle", sweep(.05, 2.9, .16, .007, (0, .002, -.001, .0015, 0, -.002, .001)), N, .66, 2.1)
    s.glaze(E_, "bead-2", "bundle", sweep(.3, 1.62, .181, .007, (.001, -.0015, .001, 0)), N, .68, 2.1)
    s.glaze(E_, "bead-3a", "bundle", sweep(.02, 2.2, .201, .007, (0, .0015, -.001, .001, 0)), N, .6, 2.1)
    s.glaze(E_, "bead-3b", "bundle", sweep(2.36, 2.97, .202, .007, (0, .001, 0)), N, .6, 2.1)
    s.glaze(E_, "bead-4", "bundle", sweep(1.1, 2.76, .222, .007, (.001, -.001, .0015, 0)), N, .68, 2.1)
    s.glaze(E_, "bead-light", "bundle", sweep(.2, 1.5, .234, .0085, (0, .001, -.001, .001, 0)), PA, .95, 2.2)
    s.glaze(E_, "belly-light", "bundle", sweep(.9, 2.3, .127, .0125, (0, -.002, .001, .002, 0)), PA, .95, 2.2)
    s.glaze(E_, "stack-shade", "bundle", sweep(1.5, 2.96, .096, .011, (.003, .001, -.001, 0, .002)), N, .65, 2.2)
    s.glaze(E_, "white-rust-a", "bundle", ring(.62, .206, [.07, .05, .08, .055, .07, .045], .28), PA, .95, 2.3)
    s.glaze(E_, "white-rust-b", "bundle", ring(2.08, .213, [.06, .075, .05, .065, .05, .07], .3), PA, .95, 2.3)
    s.glaze(E_, "sawn-rust", "bundle", [(2.79, .243), (2.815, .238), (2.81, .222), (2.798, .206), (2.786, .22), (2.782, .236)], SI, .65, 2.4)
    s.glaze(E_, "stack-solder", "bundle", vsweep(.085, .22, .03, .009, (0, .003, -.002, .001)), SB, .75, 2.4)
    s.pencil(E_, "bead-line-2", "bundle", [(.1, .197), (1.0, .199), (1.9, .1965)], 2.5)
    s.pencil(E_, "bead-line-4", "bundle", [(1.2, .2385), (2.0, .2365), (2.78, .238)], 2.5)
    s.pencil(E_, "pipe-crown", "bundle", [(.52, .2455), (1.5, .247), (2.48, .2455)], 2.5)
    s.pencil(E_, "sawn-end", "bundle", [(2.8, .226), (2.797, .243)], 2.5)
    s.wash(E_, "wire-a", "bundle", vsweep(.076, .246, WA, .008, (0, .003, -.002, .002, 0)), N, .6, 2.9, role="texture")
    s.wash(E_, "wire-b", "bundle", vsweep(.0765, .2455, WB, .008, (0, -.003, .002, -.001, 0)), N, .6, 2.9, role="texture")
    # the lone gutter with its stop end, outlet and brackets
    RG = [.078, .0775, .0785, .078, .0772, .0782, .078]
    G = dict(t=.007, bead=.015, back=.021, fold=.006)
    shell(p, "gutter", "gutter", "zinc", trough(-.194, .166, RG, **G), 0, OUT - .045)
    shell(p, "gutter-outlet-bead", "gutter", "zinc", trough(-.194, .166, [.078, .0775, .0785], a1=243, **G), OUT - .045, OUT + .045)
    shell(p, "gutter-outlet-back", "gutter", "zinc", trough(-.194, .166, [.0772, .0782, .078], a0=297, **G), OUT - .045, OUT + .045)
    shell(p, "gutter-far", "gutter", "zinc", trough(-.194, .166, RG, **G), OUT + .045, 3)
    shell(p, "stop-end", "gutter", "zinc", arcp(-.194, .166, [.076, .0755, .0765, .076, .0755], 180, 360) + [(-.118, .18), (-.19, .182), (-.27, .179)], 2.984, 3)
    shell(p, "stop-end-shade", "gutter", "zinc2", arcp(-.194, .166, [.07, .071, .07], 285, 352) + [(-.14, .15), (-.165, .115)], 2.998, 3.004, "texture")
    shell(p, "stop-end-solder", "gutter", "solder", band(-.194, .166, [.0815, .081, .082, .0815], 185, 355, .005), 2.95, 2.982, "texture")
    shell(p, "joint-solder", "gutter", "solder", band(-.194, .166, [.081, .0815, .081], 192, 350, .005), -.001, .027, "texture")
    shell(p, "gutter-sheen-a", "gutter", "zinc2", band(-.194, .166, [.0715, .071, .072], 195, 252, .005), .95, 1.9, "texture")
    shell(p, "gutter-sheen-b", "gutter", "zinc2", band(-.194, .166, [.0712, .0718, .0712], 202, 240, .005), 2.1, 2.9, "texture")
    shell(p, "gutter-shade", "gutter", "zinc2", band(-.194, .166, [.082, .0825, .083, .082], 292, 348, .006), 1.2, 2.94, "texture")
    shell(p, "gutter-light", "gutter", "light", band(-.194, .166, [.0712, .0716, .0712], 258, 284, .004), 1.0, 1.8, "texture")
    shell(p, "gutter-white-rust", "gutter", "light", band(-.194, .166, [.0714, .0718, .0714], 300, 332, .004), 2.25, 2.5, "texture")
    HK = {"hook-1": (.3, hookp([.088, .0875, .0885, .088, .089, .0895], [.0815, .0812, .081, .0815, .081, .0815], .241)),
          "hook-2": (.325, hookp([.0878, .088, .0882, .0885, .0888, .0895], [.0815, .081, .0812, .0815, .0812, .0815], .24)),
          "hook-3": (2.675, hookp([.088, .0882, .0878, .0884, .089, .0895], [.0815, .0812, .0815, .081, .081, .0815], .2405)),
          "hook-4": (2.7, hookp([.0882, .0878, .0885, .0882, .0892, .0895], [.0815, .081, .0815, .0812, .081, .0815], .241))}
    for k, (x, prof) in HK.items():
        shell(p, k, k, "steel", prof, x - .013, x + .013)
        s.wash(E_, k, k, [(x - .014, .08), (x - .013, .165), (x + .013, .166), (x + .014, .08)], N, .6, 7, role="texture", curve=False)
        s.wash(E_, k + "-arm", k, [(x - .013, .187), (x - .012, .241), (x + .013, .2405), (x + .012, .187)], N, .6, 7, role="texture", curve=False)
        s.wash(P_, k, k, [(x - .014, -.118), (x - .013, -.099), (x + .014, -.1), (x + .013, -.118)], N, .6, 7, role="texture", curve=False)
    s.wash(F_, "hook-4", "hook-4", HK["hook-4"][1], N, .6, 4, role="texture")
    s.pencil(F_, "nail-holes", "hook-4", [(-.106, .2), (-.1065, .232)], 4.5)
    s.pencil(E_, "nail-holes", "hook-1", [(.3, .196), (.3005, .233)], 7.5)
    lone = [(0, .089, K), (.8, .0875), (1.6, .0895), (2.4, .088), (3.0, .089, K), (3.001, .14), (3.0, .187, K), (2.2, .1885), (1.4, .1865), (.6, .188), (0, .187, K), (-.001, .135)]
    s.glaze(E_, "gutter-under-a", "gutter", lone, PA, .95, 5)
    s.glaze(E_, "gutter-under-b", "gutter", lone, PA, .95, 5.05)
    s.wash(E_, "gutter", "gutter", lone, Z, .85, 5.2)
    s.glaze(E_, "gutter-bead-a", "gutter", sweep(.05, 1.7, .1625, .0075, (0, .0015, -.001, .001, 0)), N, .6, 5.3)
    s.glaze(E_, "gutter-bead-b", "gutter", sweep(1.86, 2.93, .163, .0075, (.001, -.001, .001, 0)), N, .6, 5.3)
    s.glaze(E_, "gutter-bead-light", "gutter", sweep(.4, 1.3, .1755, .0065, (0, .001, -.0005, 0)), PA, .95, 5.4)
    s.glaze(E_, "gutter-belly-light", "gutter", sweep(1.6, 2.45, .132, .0125, (0, .002, -.001, 0)), PA, .95, 5.4)
    s.glaze(E_, "gutter-shade", "gutter", sweep(1.0, 2.95, .1, .0095, (.002, 0, -.001, .001, .003)), N, .65, 5.4)
    s.glaze(E_, "gutter-cool", "gutter", [(2.7, .093), (2.93, .094), (2.985, .12), (2.9, .108)], SB, .75, 5.5)
    s.glaze(E_, "stop-end-solder", "gutter", vsweep(.092, .184, 2.966, .009, (0, -.002, .002, 0)), SB, .75, 5.5)
    s.glaze(E_, "joint-solder", "gutter", vsweep(.093, .183, .026, .008, (0, .002, -.001, 0)), SB, .75, 5.5)
    s.glaze(E_, "gutter-white-rust", "gutter", ring(1.45, .142, [.065, .045, .07, .05, .06, .04], .3), PA, .95, 5.6)
    s.pencil(E_, "stop-end-seam", "gutter", [(2.984, .095), (2.986, .14), (2.984, .182)], 5.7)
    stop = arcp(-.194, .166, RG, 180, 360) + [(-.113, .178), (-.108, .184), (-.11, .187), (-.123, .186), (-.19, .182), (-.265, .181), (-.28, .182), (-.292, .175), (-.291, .165), (-.283, .16)]
    s.wash(F_, "gutter", "gutter", stop, Z, .85, 5.2)
    s.glaze(F_, "stop-end-solder", "gutter", csweep(-.194, .166, [.071, .0715, .0708, .0712, .071, .0715], 196, 344, .0075), SB, .75, 5.3)
    s.glaze(F_, "stop-end-shade", "gutter", arcp(-.194, .166, [.062, .063, .062], 285, 352) + [(-.15, .152), (-.17, .12)], N, .65, 5.4)
    s.glaze(F_, "stop-end-light", "gutter", ring(-.225, .158, [.024, .018, .026, .02, .024, .017], .6), PA, .95, 5.4)
    s.pencil(F_, "stop-end-top", "gutter", [(-.262, .1765), (-.19, .1785), (-.122, .1765)], 5.6)
    # plan: open troughs seen from above
    s.wash(P_, "pipe-beside", "bundle", bar(.5, 2.5, .077, .175, (0, .001, -.001, .0015, 0), (0, .001, 0, -.001, 0)), Z, .85, 2)
    s.glaze(P_, "pipe-beside-light", "bundle", sweep(.62, 1.5, .14, .0125, (0, .001, -.001, 0)), PA, .95, 2.1)
    s.glaze(P_, "pipe-beside-shade", "bundle", sweep(1.2, 2.46, .104, .0085, (0, -.001, .001, 0)), N, .65, 2.1)
    s.wash(P_, "stack", "bundle", bar(0, 3, -.097, .087, (0, .001, -.001, .0015, -.001, 0), (0, -.001, .001, 0, .0015, 0)), Z, .85, 3)
    s.glaze(P_, "trough-sheen", "bundle", sweep(.05, 2.76, .06, .009, (0, .002, -.001, .0015, 0, -.001, 0)), N, .6, 3.1)
    s.glaze(P_, "trough-sheen-low", "bundle", sweep(1.4, 2.75, -.06, .0085, (0, -.001, .001, 0)), N, .6, 3.1)
    s.glaze(P_, "bead-light", "bundle", sweep(.3, 1.6, -.087, .0095, (0, .001, -.001, 0)), PA, .95, 3.2)
    s.glaze(P_, "sawn-rust", "bundle", [(2.785, -.02), (2.81, -.03), (2.822, 0), (2.808, .03), (2.788, .022)], SI, .65, 3.3)
    s.pencil(P_, "sawn-end", "bundle", [(2.8, -.074), (2.803, 0), (2.8, .075)], 3.4)
    s.pencil(P_, "bead-line", "bundle", [(1.7, -.0765), (2.3, -.078), (2.95, -.0768)], 3.4)
    s.wash(P_, "pipe-in-trough", "bundle", bar(.5, 2.5, -.048, .048, (0, -.001, .001, .001, 0), (0, .001, -.001, 0, 0)), Z, .85, 4)
    s.glaze(P_, "pipe-in-trough-light", "bundle", sweep(.75, 1.8, .013, .0125, (0, .001, -.001, .001, 0)), PA, .95, 4.1)
    s.glaze(P_, "pipe-in-trough-shade", "bundle", sweep(1.2, 2.46, -.03, .009, (0, -.001, .001, 0)), N, .65, 4.1)
    s.glaze(P_, "pipe-in-trough-rust", "bundle", ring(2.17, .012, [.11, .08, .12, .09, .1, .07], .22), PA, .95, 4.2)
    s.wash(P_, "wire-a", "bundle", vsweep(-.1, .176, WA, .008, (0, .002, -.002, 0)), N, .6, 5, role="texture")
    s.wash(P_, "wire-b", "bundle", vsweep(-.1, .177, WB, .008, (0, -.002, .002, 0)), N, .6, 5, role="texture")
    s.wash(P_, "gutter", "gutter", bar(0, 3, -.292, -.108, (0, .001, -.001, .001, 0, 0), (0, -.001, .001, 0, .001, 0)), Z, .85, 3, holes=[ring(OUT, -.194, [.036, .034, .037, .035, .036, .034])])
    s.glaze(P_, "gutter-sheen-a", "gutter", sweep(.1, 1.45, -.136, .009, (0, .0015, -.001, .001, 0)), N, .6, 3.1)
    s.glaze(P_, "gutter-sheen-b", "gutter", sweep(1.6, 2.92, -.137, .009, (0, -.001, .001, 0)), N, .6, 3.1)
    s.glaze(P_, "gutter-light", "gutter", sweep(1.0, 1.8, -.212, .0125, (0, .001, -.001, 0)), PA, .95, 3.2)
    s.glaze(P_, "gutter-white-rust", "gutter", ring(2.36, -.2, [.1, .07, .11, .08, .1, .065], .25), PA, .95, 3.2)
    s.glaze(P_, "stop-end-solder", "gutter", vsweep(-.27, -.12, 2.968, .009, (0, .002, -.001, 0)), SB, .75, 3.3)
    s.glaze(P_, "outlet-rust", "gutter", [(OUT + .03, -.215), (OUT + .07, -.225), (OUT + .085, -.2), (OUT + .06, -.18), (OUT + .035, -.185)], SI, .65, 3.3)
    s.pencil(P_, "outlet", "gutter", ring(OUT, -.194, [.037, .035, .038, .036, .037, .035]), 3.4, closed=True)
    s.pencil(P_, "gutter-bead-line", "gutter", [(.1, -.2715), (.9, -.273), (1.7, -.2718)], 3.4)
    s.pencil(P_, "stop-end-seam", "gutter", [(2.985, -.268), (2.987, -.19), (2.985, -.12)], 3.4)
    s.ground(E_, "ground", ROOT, [(-.15, 0), (1.4, .004), (3.15, 0), (3.3, -.018), (1.6, -.03), (-.05, -.026)])
    s.ground(F_, "ground", ROOT, [(-.42, 0), (0, .003), (.34, 0), (.44, -.016), (.05, -.03), (-.36, -.024)])
    s.ground(P_, "ground", ROOT, [(.5, -.36), (2.0, -.37), (3.04, -.3), (3.1, -.05), (3.2, -.36), (2.6, -.46), (1.0, -.44)])


def s100(p):
    s = p.s
    beam(p, "bearer-a", "bearer-a", "wood", [(.26, 0), (.261, .08), (.34, .0795), (.3395, 0)], -.34, .26)
    beam(p, "bearer-b", "bearer-b", "wood", [(2.66, 0), (2.6605, .0795), (2.74, .08), (2.739, 0)], -.34, .26)
    shell(p, "bearer-b-shade", "bearer-b", "wood2", [(-.06, .006), (.12, .03), (.252, .058), (.254, .006)], 2.738, 2.748, "texture")
    s.wash(E_, "bearer-a", "bearer-a", [(.26, 0, K), (.261, .08, K), (.34, .0795, K), (.3395, 0, K)], OP, .85, 1)
    s.wash(E_, "bearer-b", "bearer-b", [(2.66, 0, K), (2.6605, .0795, K), (2.74, .08, K), (2.739, 0, K)], OP, .85, 1)
    s.wash(F_, "bearer-b", "bearer-b", bar(-.34, .26, 0, .08, (0, .002, 0), (0, .001, 0)), OP, .85, 1)
    s.glaze(F_, "bearer-b-shade", "bearer-b", [(-.06, .006), (.12, .03), (.252, .058), (.254, .006, K)], OC, .65, 1.1)
    s.wash(P_, "bearer-a", "bearer-a", [(.26, -.34, K), (.262, .26, K), (.34, .26, K), (.339, -.34, K)], OP, .85, 1)
    s.wash(P_, "bearer-b", "bearer-b", [(2.66, -.34, K), (2.659, .26, K), (2.74, .26, K), (2.741, -.34, K)], OP, .85, 1)
    s.glaze(P_, "bearer-b-shade", "bearer-b", [(2.69, -.335), (2.737, -.333, K), (2.736, -.29), (2.71, -.3)], OC, .65, 1.1)
    # three bolder shells
    RA = [.077, .0762, .0782, .077, .0765]
    shell(p, "stack-gutter-1", "bundle", "zinc", trough(0, .158, RA, .012, .019, .025), 0, 3)
    shell(p, "stack-gutter-2", "bundle", "zinc", trough(.001, .189, [.077, .078, .0765, .0775, .077], .012, .019, .025), .006, 2.995)
    shell(p, "stack-gutter-4", "bundle", "zinc", trough(0, .219, [.077, .0768, .0778, .0765, .077], .012, .019, .025), 0, 2.8)
    shell(p, "pipe-in-trough", "bundle", "zinc", band(0, .199, [.046, .0455, .047, .046], 20, 280, .012), .5, 2.5)
    shell(p, "pipe-in-trough-turn", "bundle", "zinc2", band(0, .199, [.0465, .047, .0465], 280, 380, .0125), .5, 2.5, "texture")
    shell(p, "pipe-in-trough-shade", "bundle", "zinc2", band(0, .199, [.054, .055, .054], 2, 50, .009), 1.3, 2.44, "texture")
    shell(p, "pipe-in-trough-light", "bundle", "light", band(0, .199, [.0475, .048, .0475], 100, 140, .005), .8, 1.7, "texture")
    shell(p, "pipe-beside", "bundle", "zinc", band(.126, .129, [.049, .0482, .0495, .049], 20, 280, .012), .5, 2.5)
    shell(p, "pipe-beside-shade", "bundle", "zinc2", band(.126, .129, [.05, .051, .0505], 280, 380, .014), .5, 2.5, "texture")
    shell(p, "trough-sheen", "bundle", "zinc2", band(0, .219, [.066, .0655, .066], 198, 256, .008), .05, .46, "texture")
    shell(p, "sawn-rust", "bundle", "rust", band(0, .219, [.0665, .066, .0665], 250, 300, .007), 2.76, 2.806, "texture")
    wire(p, "wire-a", WA, [(-.099, .2), (-.09, .237), (.088, .24), (.174, .16), (.15, .084)], .008)
    wire(p, "wire-b", WB, [(-.098, .19), (-.088, .238), (.089, .2395), (.175, .15), (.147, .085)], .008)
    pack = arcp(0, .158, RA, 180, 360) + [(.08, .172), (.088, .184), (.079, .2), (.088, .214), (.08, .23), (.087, .244), (.066, .243)] \
        + arcp(0, .219, [.065, .0645, .066, .065, .0655], 360, 180) + [(-.066, .236), (-.084, .239), (-.097, .23), (-.084, .219), (-.097, .2), (-.085, .19), (-.097, .17), (-.089, .158)]
    s.wash(F_, "stack", "bundle", pack, Z, .85, 2)
    s.glaze(F_, "gap-1", "bundle", csweep(0, .1735, [.071, .0715, .0708, .0712], 226, 336, .009), N, .6, 2.1)
    s.glaze(F_, "gap-2", "bundle", csweep(0, .204, [.0712, .0708, .0715, .071], 244, 340, .009), N, .6, 2.1)
    s.glaze(F_, "stack-light", "bundle", csweep(0, .188, [.072, .0725, .072], 186, 226, .013), PA, .95, 2.2)
    s.wash(F_, "pipe-in-trough", "bundle", ring(0, .199, [.046, .0455, .047, .046, .0452, .0465]), Z, .85, 3.2, holes=[ring(.001, .199, [.032, .0315, .033, .032, .031, .0325])])
    s.glaze(F_, "pipe-in-trough-bore", "bundle", csweep(.001, .199, [.024, .025, .0245, .025], 92, 210, .0085), N, .6, 3.3)
    s.wash(F_, "pipe-beside", "bundle", ring(.126, .129, [.049, .0482, .0495, .049, .048, .0492]), Z, .85, 3.1, holes=[ring(.125, .13, [.034, .0335, .035, .034, .033, .0345])])
    s.glaze(F_, "pipe-beside-bore", "bundle", csweep(.125, .13, [.026, .0265, .026, .027], 100, 220, .0085), N, .6, 3.3)
    s.glaze(F_, "pipe-beside-shade", "bundle", csweep(.126, .129, [.0415, .042, .0415], -78, 20, .0075), N, .65, 3.3)
    s.pencil(F_, "wire-a", "bundle", [(-.099, .2), (-.09, .241), (.088, .244), (.174, .16)], 3.6)
    s.wash(E_, "stack", "bundle", [(0, .08, K), (1.0, .0815), (2.1, .079), (3.0, .0805, K), (3.0, .214, K), (2.804, .2145, K), (2.8, .244, K), (1.8, .2455), (.9, .2435), (0, .244, K)], Z, .85, 2)
    s.glaze(E_, "bead-1", "bundle", sweep(.08, 2.92, .162, .0125, (0, .002, -.0015, .001, -.002, 0)), N, .6, 2.1)
    s.glaze(E_, "bead-2", "bundle", sweep(.35, 2.96, .194, .0125, (.001, -.002, .0015, 0, .001)), N, .6, 2.1)
    s.glaze(E_, "bead-4", "bundle", sweep(.05, 2.74, .224, .0115, (0, .0015, -.001, .0015, 0)), N, .6, 2.1)
    s.glaze(E_, "belly-light", "bundle", sweep(.8, 2.0, .122, .02, (0, .002, -.002, 0)), PA, .95, 2.2)
    s.glaze(E_, "white-rust", "bundle", ring(1.95, .21, [.11, .08, .12, .09, .1], .2), PA, .95, 2.3)
    s.glaze(E_, "sawn-rust", "bundle", [(2.78, .243), (2.825, .236), (2.815, .21), (2.785, .215)], SI, .65, 2.4)
    s.pencil(E_, "bead-line", "bundle", [(.2, .2385), (1.4, .2365), (2.78, .238)], 2.5)
    s.wash(E_, "wire-a", "bundle", vsweep(.08, .246, WA, .015, (0, .004, -.003, 0)), N, .6, 2.9, role="texture")
    s.wash(E_, "wire-b", "bundle", vsweep(.081, .2455, WB, .015, (0, -.004, .003, 0)), N, .6, 2.9, role="texture")
    RG = [.078, .0772, .0788, .078, .0775]
    G = dict(t=.012, bead=.015, back=.021, fold=.006)
    shell(p, "gutter", "gutter", "zinc", trough(-.194, .166, RG, **G), 0, OUT - .05)
    shell(p, "gutter-outlet-bead", "gutter", "zinc", trough(-.194, .166, [.078, .0772, .0785], a1=240, **G), OUT - .05, OUT + .05)
    shell(p, "gutter-outlet-back", "gutter", "zinc", trough(-.194, .166, [.0785, .078, .0775], a0=300, **G), OUT - .05, OUT + .05)
    shell(p, "gutter-far", "gutter", "zinc", trough(-.194, .166, RG, **G), OUT + .05, 3)
    shell(p, "stop-end", "gutter", "zinc", arcp(-.194, .166, [.074, .0735, .0745, .074], 180, 360) + [(-.12, .18), (-.268, .179)], 2.98, 3)
    shell(p, "stop-end-solder", "gutter", "solder", band(-.194, .166, [.084, .0835, .0845, .084], 186, 354, .008), 2.935, 2.976, "texture")
    shell(p, "gutter-sheen", "gutter", "zinc2", band(-.194, .166, [.0665, .066, .067], 196, 256, .008), 1.0, 2.6, "texture")
    shell(p, "gutter-shade", "gutter", "zinc2", band(-.194, .166, [.086, .087, .086], 294, 346, .01), 1.5, 2.92, "texture")
    shell(p, "gutter-light", "gutter", "light", band(-.194, .166, [.0665, .067, .0665], 262, 292, .006), 1.2, 2.2, "texture")
    HK = {"hook-1": (.3, hookp([.09, .0895, .09, .0905, .0915], [.0815, .081, .0815, .081, .0815], .241, zs=(-.1015, -.1, -.11, -.1105))),
          "hook-2": (.33, hookp([.0895, .09, .0905, .09, .0915], [.0815, .0812, .081, .0815, .0815], .24, zs=(-.1015, -.1005, -.11, -.1105))),
          "hook-3": (2.67, hookp([.09, .0905, .0895, .0905, .0915], [.0815, .081, .0812, .081, .0815], .241, zs=(-.1015, -.1, -.1102, -.1105))),
          "hook-4": (2.7, hookp([.0902, .0895, .0905, .09, .0915], [.0815, .0812, .0815, .081, .0815], .2405, zs=(-.1015, -.1002, -.11, -.1105)))}
    for k, (x, prof) in HK.items():
        shell(p, k, k, "steel", prof, x - .015, x + .015)
        s.wash(E_, k, k, [(x - .015, .078), (x - .014, .241), (x + .015, .2405), (x + .014, .078)], N, .6, 7, role="texture", curve=False)
        s.wash(P_, k, k, [(x - .015, -.125), (x - .014, -.097), (x + .015, -.098), (x + .014, -.125)], N, .6, 7, role="texture", curve=False)
    s.wash(F_, "hook-4", "hook-4", HK["hook-4"][1], N, .6, 4, role="texture")
    lone = [(0, .088, K), (1.1, .0895), (2.2, .0875), (3.0, .0885, K), (3.0, .187, K), (1.9, .1885), (.8, .1865), (0, .187, K)]
    s.glaze(E_, "gutter-under-a", "gutter", lone, PA, .95, 5)
    s.glaze(E_, "gutter-under-b", "gutter", lone, PA, .95, 5.05)
    s.wash(E_, "gutter", "gutter", lone, Z, .85, 5.2)
    s.glaze(E_, "gutter-bead", "gutter", sweep(.1, 2.9, .158, .0125, (0, .002, -.0015, .001, 0)), N, .6, 5.3)
    s.glaze(E_, "gutter-shade", "gutter", sweep(1.5, 2.96, .104, .013, (.002, -.001, .001, .003)), N, .65, 5.4)
    s.glaze(E_, "gutter-light", "gutter", sweep(.5, 1.5, .127, .02, (0, .002, -.001, 0)), PA, .95, 5.4)
    s.glaze(E_, "stop-end-solder", "gutter", vsweep(.092, .184, 2.955, .015, (0, -.003, .002, 0)), SB, .75, 5.5)
    stop = arcp(-.194, .166, RG, 180, 360) + [(-.112, .18), (-.11, .187), (-.125, .186), (-.19, .182), (-.265, .181), (-.292, .176), (-.29, .163)]
    s.wash(F_, "gutter", "gutter", stop, Z, .85, 5.2)
    s.glaze(F_, "stop-end-solder", "gutter", csweep(-.194, .166, [.066, .067, .0665, .066], 200, 340, .011), SB, .75, 5.3)
    s.glaze(F_, "stop-end-shade", "gutter", arcp(-.194, .166, [.06, .062, .06], 290, 352) + [(-.155, .14)], N, .65, 5.4)
    s.wash(P_, "pipe-beside", "bundle", bar(.5, 2.5, .077, .175, (0, .0015, 0), (0, -.001, 0)), Z, .85, 2)
    s.glaze(P_, "pipe-beside-shade", "bundle", sweep(1.3, 2.45, .112, .015, (0, -.002, .001, 0)), N, .65, 2.1)
    s.wash(P_, "stack", "bundle", bar(0, 3, -.097, .087, (0, .0015, -.001, 0), (0, -.001, .0015, 0)), Z, .85, 3)
    s.glaze(P_, "trough-sheen", "bundle", sweep(.06, 2.74, .062, .0125, (0, .002, -.002, .001, 0)), N, .6, 3.1)
    s.glaze(P_, "sawn-rust", "bundle", [(2.78, -.03), (2.83, -.02), (2.835, .03), (2.785, .035)], SI, .65, 3.3)
    s.wash(P_, "pipe-in-trough", "bundle", bar(.5, 2.5, -.046, .046, (0, .001, -.001, 0), (0, -.001, .001, 0)), Z, .85, 4)
    s.glaze(P_, "pipe-in-trough-light", "bundle", sweep(.8, 1.7, .012, .02, (0, .002, -.001, 0)), PA, .95, 4.1)
    s.glaze(P_, "pipe-in-trough-shade", "bundle", sweep(1.3, 2.44, -.03, .013, (0, -.001, .001, 0)), N, .65, 4.1)
    s.wash(P_, "wire-a", "bundle", vsweep(-.1, .176, WA, .015, (0, .003, -.002, 0)), N, .6, 5, role="texture")
    s.wash(P_, "wire-b", "bundle", vsweep(-.1, .177, WB, .015, (0, -.003, .002, 0)), N, .6, 5, role="texture")
    s.wash(P_, "gutter", "gutter", bar(0, 3, -.292, -.108, (0, .001, -.001, 0), (0, -.001, .001, 0)), Z, .85, 3, holes=[ring(OUT, -.194, [.04, .037, .041, .038, .04])])
    s.glaze(P_, "gutter-sheen", "gutter", sweep(.9, 2.9, -.138, .0125, (0, .002, -.001, .001, 0)), N, .6, 3.1)
    s.glaze(P_, "gutter-light", "gutter", sweep(1.2, 2.2, -.212, .02, (0, .002, -.001, 0)), PA, .95, 3.2)
    s.glaze(P_, "stop-end-solder", "gutter", vsweep(-.27, -.12, 2.955, .015, (0, .003, -.002, 0)), SB, .75, 3.3)
    s.pencil(P_, "gutter-bead-line", "gutter", [(.2, -.2715), (1.3, -.273), (2.6, -.2718)], 3.4)
    s.ground(E_, "ground", ROOT, [(-.2, 0), (1.5, .006), (3.2, 0), (3.36, -.03), (1.6, -.05), (-.08, -.044)])
    s.ground(F_, "ground", ROOT, [(-.44, 0), (0, .005), (.36, 0), (.47, -.03), (.05, -.05), (-.38, -.04)])
    s.ground(P_, "ground", ROOT, [(.6, -.37), (2.1, -.38), (3.06, -.3), (3.12, -.05), (3.24, -.38), (2.6, -.5), (1.1, -.47)])


def s200(p):
    s = p.s
    beam(p, "bearer-a", "bearer-a", "wood", [(.25, 0), (.252, .08), (.35, .079), (.349, 0)], -.34, .26)
    beam(p, "bearer-b", "bearer-b", "wood", [(2.65, 0), (2.651, .079), (2.75, .08), (2.748, 0)], -.34, .26)
    s.wash(E_, "bearer-a", "bearer-a", [(.25, 0, K), (.252, .08, K), (.35, .079, K), (.349, 0, K)], OP, .85, 1, role="texture")
    s.wash(E_, "bearer-b", "bearer-b", [(2.65, 0, K), (2.651, .079, K), (2.75, .08, K), (2.748, 0, K)], OP, .85, 1, role="texture")
    s.wash(F_, "bearer-b", "bearer-b", bar(-.34, .26, 0, .08, (0, .003, 0), (0, .001, 0)), OP, .85, 1)
    s.wash(P_, "bearer-a", "bearer-a", [(.25, -.34, K), (.252, .26, K), (.35, .26, K), (.349, -.34, K)], OP, .85, 1, role="texture")
    s.wash(P_, "bearer-b", "bearer-b", [(2.65, -.34, K), (2.651, .26, K), (2.75, .26, K), (2.748, -.34, K)], OP, .85, 1, role="texture")
    # two bold shells with a real hollow between them
    RA, RB = [.077, .0785, .0765, .077], [.077, .076, .078, .077]
    shell(p, "pack", "bundle", "zinc", trough(0, .158, RA, .022, .02, .026), 0, 3)
    shell(p, "pack-top", "bundle", "zinc", trough(0, .219, RB, .022, .019, .025), 0, 2.8)
    shell(p, "pack-shade", "bundle", "zinc2", band(0, .219, [.058, .057, .058], 200, 262, .014), 2.5, 2.76, "texture")
    shell(p, "pipe-in-trough", "bundle", "zinc", band(0, .201, [.044, .045, .044], 20, 280, .016), .5, 2.5)
    shell(p, "pipe-in-trough-turn", "bundle", "zinc2", band(0, .201, [.045, .046, .045], 280, 380, .017), .5, 2.5, "texture")
    shell(p, "pipe-in-trough-light", "bundle", "light", band(0, .201, [.046, .047, .046], 98, 142, .008), .8, 1.8, "texture")
    shell(p, "pipe-in-trough-shade", "bundle", "zinc2", band(0, .201, [.058, .06, .058], 0, 48, .016), 1.5, 2.42, "texture")
    shell(p, "pipe-beside", "bundle", "zinc", band(.126, .129, [.049, .048, .0495], 20, 280, .016), .5, 2.5)
    shell(p, "pipe-beside-shade", "bundle", "zinc2", band(.126, .129, [.052, .054, .052], 280, 380, .02), .5, 2.5, "texture")
    wire(p, "wire-a", WA, [(-.097, .2), (-.085, .235), (.09, .236)], .011)
    wire(p, "wire-b", WB, [(-.096, .19), (-.086, .2355), (.091, .235)], .011)
    RG = [.078, .0768, .079, .078]
    shell(p, "gutter", "gutter", "zinc", trough(-.194, .166, RG, .022, .015, .021, fold=.006), 0, 3)
    shell(p, "stop-end", "gutter", "zinc", arcp(-.194, .166, [.07, .069, .07], 180, 360) + [(-.124, .18), (-.264, .179)], 2.968, 3)
    shell(p, "gutter-sheen", "gutter", "zinc2", band(-.194, .166, [.059, .058, .059], 198, 268, .016), .9, 2.7, "texture")
    shell(p, "gutter-shade", "gutter", "zinc2", band(-.194, .166, [.095, .097, .095], 296, 344, .02), 1.6, 2.9, "texture")
    HK = {"hook-1": (.27, hookp([.094, .093, .0945, .096], [.08, .0795, .08, .08], .241, zs=(-.097, -.096, -.111, -.112), cy=.174)),
          "hook-2": (.33, hookp([.0935, .094, .0945, .096], [.08, .08, .0795, .08], .24, zs=(-.097, -.0965, -.111, -.112), cy=.174)),
          "hook-3": (2.67, hookp([.094, .0945, .0935, .096], [.08, .0795, .08, .08], .241, zs=(-.097, -.096, -.1112, -.112), cy=.174)),
          "hook-4": (2.73, hookp([.0942, .0935, .0945, .096], [.08, .08, .0795, .08], .2405, zs=(-.097, -.0962, -.111, -.112), cy=.174))}
    for k, (x, prof) in HK.items():
        shell(p, k, k, "steel", prof, x - .03, x + .03)
        s.wash(E_, k, k, [(x - .03, .08, K), (x - .028, .241, K), (x + .03, .24, K), (x + .029, .08, K)], N, .72, 7, role="texture")
        s.wash(P_, k, k, [(x - .03, -.14, K), (x - .028, -.097, K), (x + .03, -.098, K), (x + .029, -.14, K)], N, .6, 7, role="texture")
    s.wash(F_, "hook-4", "hook-4", HK["hook-4"][1], N, .6, 4, role="texture")
    s.wash(F_, "pack", "bundle", trough(0, .158, RA, .022, .02, .026), Z, .85, 2)
    s.wash(F_, "pack-top", "bundle", trough(0, .219, RB, .022, .019, .025), Z, .85, 2.2, role="texture")
    s.glaze(F_, "pack-gap", "bundle", csweep(0, .1885, [.062, .063, .0625, .062], 222, 338, .014), N, .6, 2.1)
    s.wash(F_, "pipe-in-trough", "bundle", ring(0, .201, [.044, .045, .0435, .0445, .044]), Z, .85, 3.2, role="texture", holes=[ring(.001, .201, [.027, .028, .0265, .0275, .027])])
    s.wash(F_, "pipe-beside", "bundle", ring(.126, .129, [.049, .048, .0495, .0485, .049]), Z, .85, 3.1, holes=[ring(.125, .13, [.031, .03, .032, .0305, .031])])
    s.glaze(F_, "pipe-beside-shade", "bundle", csweep(.126, .129, [.04, .041, .04], -80, 24, .0085), N, .65, 3.3)
    s.wash(E_, "stack", "bundle", [(0, .08, K), (1.5, .082), (3.0, .08, K), (3.0, .184, K), (2.805, .185, K), (2.8, .244, K), (1.4, .2455), (0, .244, K)], Z, .85, 2)
    s.glaze(E_, "hollow", "bundle", sweep(.2, 2.6, .208, .02, (0, .003, -.002, .002, 0)), N, .6, 2.1)
    s.glaze(E_, "sawn-rust", "bundle", [(2.76, .24), (2.84, .23), (2.83, .19), (2.77, .2)], SI, .65, 2.4)
    s.wash(E_, "wire-a", "bundle", vsweep(.1, .245, WA, .02, (0, .004, 0)), N, .6, 2.9, role="texture")
    s.wash(E_, "wire-b", "bundle", vsweep(.1, .2455, WB, .02, (0, -.004, 0)), N, .6, 2.9, role="texture")
    lone = [(0, .088, K), (1.5, .09), (3.0, .088, K), (3.0, .187, K), (1.5, .189), (0, .187, K)]
    s.glaze(E_, "gutter-under-a", "gutter", lone, PA, .95, 5)
    s.glaze(E_, "gutter-under-b", "gutter", lone, PA, .95, 5.05)
    s.wash(E_, "gutter", "gutter", lone, Z, .85, 5.2)
    s.glaze(E_, "gutter-shade", "gutter", sweep(1.5, 2.96, .112, .018, (.004, -.002, .002, .005)), N, .65, 5.4)
    s.glaze(E_, "gutter-light", "gutter", sweep(.45, 1.4, .15, .03, (0, .003, 0)), PA, .95, 5.4)
    s.wash(F_, "gutter", "gutter", arcp(-.194, .166, RG, 180, 360) + [(-.11, .186), (-.19, .182), (-.27, .182), (-.292, .174)], Z, .85, 5.2)
    s.glaze(F_, "stop-end-shade", "gutter", arcp(-.194, .166, [.058, .06, .058], 288, 352) + [(-.16, .135)], N, .65, 5.4)
    s.wash(P_, "pipe-beside", "bundle", bar(.5, 2.5, .08, .175, (0, .002, 0), (0, -.001, 0)), Z, .85, 2, role="texture")
    s.wash(P_, "stack", "bundle", bar(0, 3, -.097, .087, (0, .002, 0), (0, -.002, 0)), Z, .85, 3)
    s.wash(P_, "pipe-in-trough", "bundle", bar(.5, 2.5, -.044, .044, (0, .002, 0), (0, -.001, 0)), Z, .85, 4, role="texture")
    s.glaze(P_, "trough-sheen", "bundle", sweep(1.3, 2.74, -.035, .018, (0, .003, -.002, 0)), N, .6, 4.1)
    s.glaze(P_, "pipe-in-trough-light", "bundle", sweep(.75, 1.75, .014, .03, (0, .003, 0)), PA, .95, 4.2)
    s.wash(P_, "wire-a", "bundle", vsweep(-.1, .176, WA, .02, (0, .004, 0)), N, .6, 5, role="texture")
    s.wash(P_, "wire-b", "bundle", vsweep(-.1, .177, WB, .02, (0, -.004, 0)), N, .6, 5, role="texture")
    s.wash(P_, "gutter", "gutter", bar(0, 3, -.292, -.108, (0, .002, 0), (0, -.002, 0)), Z, .85, 3)
    s.glaze(P_, "gutter-sheen", "gutter", sweep(.9, 2.7, -.15, .018, (0, .003, -.002, 0)), N, .6, 3.1)
    s.ground(E_, "ground", ROOT, [(-.3, 0), (1.5, .01), (3.3, 0), (3.5, -.06), (1.6, -.1), (-.15, -.08)])
    s.ground(F_, "ground", ROOT, [(-.48, 0), (0, .008), (.4, 0), (.52, -.06), (.05, -.1), (-.4, -.08)])
    s.ground(P_, "ground", ROOT, [(.8, -.38), (2.2, -.4), (3.08, -.3), (3.14, -.05), (3.3, -.4), (2.6, -.56), (1.3, -.52)])


def s500(p):
    s = p.s
    beam(p, "bearer-a", "bearer-a", "wood", [(.225, 0), (.228, .08), (.375, .079), (.373, 0)], -.34, .26)
    beam(p, "bearer-b", "bearer-b", "wood", [(2.625, 0), (2.627, .079), (2.775, .08), (2.772, 0)], -.34, .26)
    s.wash(E_, "bearer-a", "bearer-a", [(.225, 0, K), (.228, .08, K), (.375, .079, K), (.373, 0, K)], OP, .85, 1, role="texture")
    s.wash(E_, "bearer-b", "bearer-b", [(2.625, 0, K), (2.627, .079, K), (2.775, .08, K), (2.772, 0, K)], OP, .85, 1, role="texture")
    s.wash(F_, "bearer-b", "bearer-b", [(-.34, 0, K), (-.338, .08, K), (-.04, .083), (.26, .08, K), (.258, 0, K)], OP, .85, 1, role="texture")
    s.wash(P_, "bearer-a", "bearer-a", [(.225, -.34, K), (.228, .26, K), (.375, .26, K), (.373, -.34, K)], OP, .85, 1, role="texture")
    s.wash(P_, "bearer-b", "bearer-b", [(2.625, -.34, K), (2.627, .26, K), (2.775, .26, K), (2.772, -.34, K)], OP, .85, 1, role="texture")
    # one bold deep trough with the dark pipe in its hollow, one pipe beside
    U = trough(0, .158, [.079, .078, .08, .079], .036, .08, .086, lips=False)
    shell(p, "block", "bundle", "zinc", U, 0, 3)
    shell(p, "pipe-in-trough", "bundle", "zinc2", band(.002, .19, [.05, .049, .051, .05], 118, 424, .02), .5, 2.5, "texture")
    shell(p, "pipe-beside", "bundle", "zinc", band(.124, .13, [.05, .049, .0505], 20, 280, .02), .5, 2.5)
    shell(p, "pipe-beside-shade", "bundle", "zinc2", band(.124, .13, [.056, .058, .056], 280, 380, .026), .5, 2.5, "texture")
    GU = trough(-.194, .166, [.078, .077, .079, .078], .034, .015, .021, lips=False)
    shell(p, "gutter", "gutter", "zinc", GU, 0, 3)
    shell(p, "gutter-sheen", "gutter", "zinc2", band(-.194, .166, [.047, .046, .047], 204, 286, .02), 1.3, 2.9, "texture")
    HK = {"hook-1": (.26, hookp([.096, .095, .097], [.075, .074, .075], .241, zs=(-.097, -.096, -.118, -.119), cy=.176)),
          "hook-2": (.34, hookp([.095, .096, .097], [.075, .075, .074], .24, zs=(-.097, -.0965, -.118, -.119), cy=.176)),
          "hook-3": (2.66, hookp([.096, .0955, .097], [.074, .075, .075], .241, zs=(-.097, -.096, -.1185, -.119), cy=.176)),
          "hook-4": (2.74, hookp([.0955, .096, .097], [.075, .074, .075], .2405, zs=(-.097, -.0962, -.118, -.119), cy=.176))}
    for k, (x, prof) in HK.items():
        shell(p, k, k, "steel", prof, x - .04, x + .04)
        s.wash(E_, k, k, [(x - .04, .08, K), (x - .037, .241, K), (x + .04, .24, K), (x + .038, .08, K)], N, .74, 7, role="texture")
        s.wash(P_, k, k, [(x - .04, -.17, K), (x - .037, -.097, K), (x + .04, -.098, K), (x + .038, -.17, K)], N, .6, 7, role="texture")
    s.wash(F_, "hook-4", "hook-4", HK["hook-4"][1], N, .74, 4, role="texture")
    s.wash(F_, "block", "bundle", U, Z, .85, 2)
    s.wash(F_, "pipe-in-trough", "bundle", ring(.002, .185, [.038, .036, .04, .037, .038]), N, .66, 3.2, role="texture")
    s.wash(F_, "pipe-beside", "bundle", ring(.124, .13, [.05, .049, .0505, .05, .049]), Z, .85, 3.1, role="texture", holes=[ring(.124, .13, [.03, .029, .031, .03, .029])])
    s.wash(F_, "gutter", "gutter", GU, Z, .85, 5.2, role="texture")
    s.wash(E_, "block", "bundle", [(0, .08, K), (1.5, .082), (3.0, .08, K), (3.0, .244, K), (1.5, .2445), (0, .244, K)], Z, .85, 2)
    s.wash(E_, "gutter", "gutter", [(0, .088, K), (1.5, .092), (3.0, .088, K), (3.0, .187, K), (1.5, .19), (0, .187, K)], Z, .85, 5.2, role="texture")
    s.glaze(E_, "gutter-drop", "gutter", [(1.9, .1), (2.5, .094), (2.95, .1), (2.9, .165), (2.3, .15)], N, .65, 5.4)
    s.wash(P_, "block", "bundle", [(0, -.079, K), (1.5, -.083), (3.0, -.079, K), (3.0, .175, K), (1.5, .178), (0, .175, K)], Z, .85, 3)
    s.wash(P_, "gutter", "gutter", [(0, -.272, K), (1.5, -.276), (3.0, -.272, K), (3.0, -.116, K), (1.5, -.113), (0, -.116, K)], Z, .85, 3, role="texture")
    s.glaze(P_, "pipe-in-trough", "bundle", sweep(1.2, 2.6, -.01, .03, (0, .006, -.004, 0)), N, .66, 4.1)
    s.ground(E_, "ground", ROOT, [(-.5, 0), (1.5, .02), (3.5, 0), (3.9, -.12), (1.6, -.2), (-.3, -.16)])
    s.ground(F_, "ground", ROOT, [(-.6, 0), (0, .015), (.5, 0), (.7, -.12), (.05, -.2), (-.5, -.16)])
    s.ground(P_, "ground", ROOT, [(1.2, -.4), (2.4, -.42), (3.1, -.3), (3.2, -.05), (3.5, -.45), (2.6, -.7), (1.5, -.62)])


SHEETS = [
    (50, s50,
     [("Four nested half-round troughs open to the sky, a ladder of beads at the front, a round pipe in the top trough and one under the water folds, the lone gutter with stop end on four dark brackets; long swaying strokes, paper lights, white-rust patches.",
       "Vier geschachtelte Halbrundrinnen, nach oben offen, vorn die Leiter der Wulste, ein rundes Rohr im obersten Trog und eines unter den Wasserfalzen, "
       "die einzelne Rinne mit Rinnenboden auf vier dunklen Haltern; lange schwingende Striche, Papierlichter, Weissrostflecken."),
      ("Sheet painted 7 mm thick, pipe walls 12 mm, wires 16 mm, brackets 28 mm wide; beads 20 mm.", "Blech 7 mm stark gemalt, Rohrwand 12 mm, Drähte 16 mm, Halter 28 mm breit; Wulste 20 mm."),
      ("In the end view the pack is one U wash; the gaps between the shells are three neutral strokes that follow the curve.",
       "In der Stirnansicht ist das Paket eine U-Lavierung; die Fugen zwischen den Schalen sind drei neutrale Striche, die der Rundung folgen."),
      ("Seams of the pipes, hidden pipe beside in the side view, nail holes except one tick.", "Rohrnähte, das verdeckte Rohr daneben in der Seitenansicht, Nagellöcher bis auf einen Strich.")],
     [("Every gutter is a thin shell pushed along its length, every pipe two curved half shells, the outlet is a real gap in the lone gutter; second touches are curved shells 4 to 6 mm proud.",
       "Jede Rinne ist eine dünne, längs geschobene Schale, jedes Rohr zwei gebogene Halbschalen, der Ablauf eine echte Lücke in der einzelnen Rinne; "
       "zweite Tupfer sind gebogene Schalen, 4 bis 6 mm vorstehend."),
      ("Shells 7 mm, pipes 10 mm wall, wires as 8 mm strokes.", "Schalen 7 mm, Rohre 10 mm Wand, Drähte als 8-mm-Striche."),
      ("Top gutter sawn 200 mm short with a sienna run at the cut; solder as shadow-blue bands.", "Oberste Rinne 200 mm kürzer gesägt mit Siena-Lauf am Schnitt; Lot als schattenblaue Bänder."),
      ("Ground wash, pencil lines, nail holes.", "Bodenlavierung, Bleistiftlinien, Nagellöcher.")]),
    (100, s100,
     [("Three bolder shells stand for the nested four, both pipes as rings with bores, the lone gutter closed by its stop end, four bracket strokes.",
       "Drei kräftigere Schalen stehen für die vier geschachtelten, beide Rohre als Ringe mit Bohrung, die einzelne Rinne vom Rinnenboden geschlossen, vier Halterstriche."),
      ("Sheet 12 mm, wires and brackets 30 mm (0.3 mm on paper).", "Blech 12 mm, Drähte und Halter 30 mm (0,3 mm auf dem Papier)."),
      ("Bead shadows merge to three strokes; one light, one white-rust patch, the sienna at the sawn end.", "Wulstschatten zu drei Strichen vereint; ein Licht, ein Weissrostfleck, das Siena am Sägeschnitt."),
      ("Old joint solder, bearer grain, nail holes.", "Lot der alten Stösse, Holzmaserung, Nagellöcher.")],
     [("Three hollow shells of 12 mm, hollow pipes, outlet gap kept; fewer touches, 8 to 10 mm proud.", "Drei hohle Schalen von 12 mm, hohle Rohre, Ablauflücke bleibt; weniger Tupfer, 8 bis 10 mm vorstehend."),
      ("Wires as 16 mm strokes over the top only.", "Drähte als 16-mm-Striche nur über die Oberseite."),
      ("One sheen in the top trough, one in the lone gutter.", "Ein Glanz im obersten Trog, einer in der einzelnen Rinne."),
      ("White-rust patches, joint solder at the near end.", "Weissrostflecken, Lot am vorderen Ende.")]),
    (200, s200,
     [("Two bold shells with one dark hollow between them, two pipe rings, the lone gutter as a closed half round.", "Zwei kräftige Schalen mit einer dunklen Höhlung dazwischen, zwei Rohrringe, die einzelne Rinne als geschlossenes Halbrund."),
      ("Sheet 22 mm, brackets 60 mm, wires 40 mm.", "Blech 22 mm, Halter 60 mm, Drähte 40 mm."),
      ("One wash per mass, one loose neutral touch, one paper light, the sawn end as a sienna dot.", "Eine Lavierung je Masse, ein lockerer neutraler Tupfer, ein Papierlicht, der Sägeschnitt als Siena-Punkt."),
      ("Outlet, solder, white rust, all pencil details.", "Ablauf, Lot, Weissrost, alle Bleistiftdetails.")],
     [("Two hollow shells of 22 mm, hollow pipes of 16 mm wall; dark shells in the hollows and on the turn of the pipes.", "Zwei hohle Schalen von 22 mm, hohle Rohre mit 16 mm Wand; dunkle Schalen in den Höhlungen und an der Rundung der Rohre."),
      ("Brackets 60 mm wide in pairs.", "Halter 60 mm breit, paarweise."),
      ("Wires are one stroke across the top each.", "Drähte je ein Strich über die Oberseite."),
      ("Outlet, solder bands, lights except one.", "Ablauf, Lotbänder, Lichter bis auf eines.")]),
    (500, s500,
     [("A pale blot: one deep trough with a dark drop in its hollow, a second pale band for the lone gutter, two dark bracket dots.", "Ein heller Fleck: ein tiefer Trog mit dunklem Tropfen in der Höhlung, ein zweites helles Band für die einzelne Rinne, zwei dunkle Halterpunkte."),
      ("Sheet 35 mm, brackets 80 mm each, bearers 150 mm.", "Blech 35 mm, Halter je 80 mm, Unterleger 150 mm."),
      ("Only the pack carries the pencil; everything else is a wash without line.", "Nur das Paket trägt den Bleistift; alles andere ist Lavierung ohne Linie."),
      ("Beads, folds, wires, stop end, all traces.", "Wulste, Falze, Drähte, Rinnenboden, alle Spuren.")],
     [("One bold hollow trough, the pipe in it as the dark second touch, a hollow pipe beside, the lone gutter as one thick shell with a dark shell inside.", "Ein kräftiger hohler Trog, das Rohr darin als dunkler zweiter Tupfer, ein hohles Rohr daneben, die einzelne Rinne als dicke Schale mit dunkler Schale innen."),
      ("Shells 35 mm, pipe walls 20 mm.", "Schalen 35 mm, Rohrwände 20 mm."),
      ("Four brackets stay on their own bones as 80 mm bands.", "Vier Halter bleiben auf eigenen Knochen als 80-mm-Bänder."),
      ("Beads, wires, stop end, lights.", "Wulste, Drähte, Rinnenboden, Lichter.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
