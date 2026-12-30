"""🪘 Used hammered dulcimer on its folding scissor stand in aquarell at 1:50, 1:100, 1:200 and 1:500: the ambered birch top in pale ochre with a full ochre touch toward the near right corner, maple frame and beech stand in pale sienna, the two oblique bridges as dark sienna strokes, the worn strips beside them and the scuffed rail bare paper, handle and hammer pads in sepia. Every number is placed by hand, in the frame of the bone that carries the part."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import math
import board
from board import E_, F_, P_, ALL, LIMB, text, soft, cut
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-hammered-dulcimer", "floor"
EF, EP, FP = (E_, F_), (E_, P_), (F_, P_)
AXIS = {"u": LIMB, "v": orient([[1, 0, 0], [0, 0, 1], [0, -1, 0]]), "w": [0, 0, 0, 1]}
INK = {"frame": ("maple-lacquered", "burnt-sienna-pale", .85), "frame2": ("maple-lacquered", "burnt-sienna", .65), "paper": ("maple-lacquered", "paper", .95),
       "top": ("birch-top-aged", "yellow-ochre-pale", .9), "top2": ("birch-top-aged", "yellow-ochre", .7), "hole": ("birch-top-aged", "sepia", .5),
       "back": ("birch-plywood", "yellow-ochre-pale", .9), "back2": ("birch-plywood", "yellow-ochre", .7),
       "bare": ("bare-worn", "paper", .95), "bridge": ("maple-bridge", "burnt-sienna", .6),
       "nickel": ("nickel-steel", "neutral-tint-pale", .8), "nickel2": ("nickel-steel", "neutral-tint", .6), "gs": ("string-steel", "graphite", .35), "g": ("birch-top-aged", "graphite", .35),
       "leather": ("leather-worn", "sepia", .5), "hammer": ("maple-hammer", "burnt-sienna-pale", .85),
       "stand": ("beech-oiled", "burnt-sienna-pale", .85), "stand2": ("beech-oiled", "burnt-sienna", .65), "web": ("cotton-webbing", "neutral-tint-pale", .8)}
NOTES = text("Used hammered dulcimer with its two hammers on a folding beech scissor stand, painted wet: the ambered birch top is a pale ochre wash with a full ochre touch toward the near right corner, maple frame and stand are pale sienna with a full sienna touch on the shadow side, the two oblique bridges dark sienna strokes, the strips worn bare beside them, the scuffed long rail and the scuffed feet bare paper, the leather handle and the hammer pads sepia, pins a pale neutral band, strings a few pencil strokes.",
             "Gebrauchtes Hackbrett mit seinen zwei Schlägeln auf einem klappbaren Scherenständer aus Buche, nass gemalt: "
             "die nachgedunkelte Birkendecke ist eine helle Ockerlavierung mit einem vollen Ockertupfer zur vorderen rechten Ecke, "
             "Ahornrahmen und Ständer sind helle Siena mit einem vollen Sienatupfer auf der Schattenseite, die zwei schrägen Stege dunkle Sienastriche, "
             "die blank gescheuerten Streifen daneben, die gescheuerte lange Zarge und die abgestossenen Füsse blankes Papier, "
             "Ledergriff und Schlägelpolster Sepia, die Wirbel ein hellneutrales Band, die Saiten ein paar Bleistiftstriche.")


def part(p, id, bone, ink, z, axis, *sections, views=ALL, solid=True, role="body"):
    """🧩 A soft body through hand-placed sections in the frame of its bone, set one behind the other along `axis`: along u (u, v, w, half v, half w), along v (u, v, w, half u, half w), along w (u, v, w, half u, half v), each with an optional exponent."""
    material, swatch, tone = p.palette[ink]
    if views: p._loft(id, bone, sections, AXIS[axis], swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=AXIS[axis], tone=tone, role=role))


def body(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body"):
    """☁️ A soft body through hand-placed world rings (x, y, z, half x, half z[, exponent]) stacked upward."""
    material, swatch, tone = p.palette[ink]
    f = p.s.bones[bone]["frame"]
    q = orient([[f[a][0], -f[a][2], f[a][1]] for a in "uvw"])
    sections = [(*p.local(bone, r[:3]), *r[3:]) for r in rings]
    if views: p._loft(id, bone, sections, q, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=q, tone=tone, role=role))


def line(p, id, bone, ink, z, *points, views=ALL, solid=True, role="body"):
    """🖌️ One brush line through world points (x, y, z, half width)."""
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, [(*p.local(bone, q[:3]), q[3], q[3]) for q in points], swatch, material, tone, z, views=views, solid=solid, role=role, tips=False)


def drop(p, id, bone, ink, z, at, radii, role="texture", n=7, **more):
    """🫧 A round touch of the brush at a world point."""
    (x, y, h), (rx, ry, rh) = at, radii
    turns = [math.radians(-88 + 176 * i / (n - 1)) for i in range(n)]
    body(p, id, bone, ink, z, *[(x, y + ry * math.sin(a), h, max(.001, rx * math.cos(a)), max(.001, rh * math.cos(a))) for a in turns], role=role, **more)


def under(p, bone, z, *sections, role="texture"):
    """📄 Two layers of bare paper under the box, so that stand, back and cleats do not show through its washes; with role body it carries the one pencil contour of the box."""
    part(p, "box-paper", bone, "paper", z, "u", *sections, solid=False, role=role)
    part(p, "box-paper-2", bone, "paper", z, "u", *sections, solid=False, role="texture")


def hole(w, u, radii):
    """🕳️ A sound hole drawn by hand: one radius per point, in the plane (w, u) of the soundboard."""
    return [[round(w + r * math.cos(2 * math.pi * i / len(radii)), 5), round(u + r * math.sin(2 * math.pi * i / len(radii)), 5)] for i, r in enumerate(radii)]


def board_with_holes(p, profile, lo, hi, *holes):
    """🪵 The soundboard of the model: a thin plate cut to the hand-drawn outline (w, u) with open sound holes."""
    material, swatch, tone = p.palette["top"]
    p.add(cut("soundboard", "dulcimer", material, swatch, profile, "zx", lo, hi, tone=tone, holes=list(holes)))


def grounds(s, e, f, pl):
    """🌫️ The ultramarine stroke under the feet in both elevations and the puddle to the lower right in plan."""
    s.ground(E_, "ground", ROOT, e)
    s.ground(F_, "ground", ROOT, f)
    s.ground(P_, "ground", ROOT, pl)


def s50(p):
    D = lambda id, ink, z, axis, *sec, **more: part(p, id, "dulcimer", ink, z, axis, *sec, **more)
    body(p, "leg-a-r", "frame-a", "stand", (1.0, 1.4, .5), (0.27, 0.0, 0.3, .011, .0225, 6), (0.272, 0.44, 0.0725, .0115, .0225, 6), (0.27, 0.874, -0.152, .011, .0225, 6))
    body(p, "leg-a-l", "frame-a", "stand", (1.0, 1.4, .5), (-0.27, 0.0, 0.3, .011, .0225, 6), (-0.2715, 0.42, 0.0835, .0115, .0225, 6), (-0.27, 0.874, -0.152, .011, .0225, 6), views=EP)
    body(p, "leg-b-r", "frame-b", "stand", (1.1, 1.2, .5), (0.248, 0.0, -0.3, .011, .0225, 6), (0.2465, 0.47, -0.073, .0115, .0225, 6), (0.248, 0.953, 0.16, .011, .0225, 6))
    body(p, "leg-b-l", "frame-b", "stand", (1.1, 1.2, .5), (-0.248, 0.0, -0.3, .011, .0225, 6), (-0.2465, 0.5, -0.0585, .0115, .0225, 6), (-0.248, 0.953, 0.16, .011, .0225, 6), views=EP)
    line(p, "rest-a", "frame-a", "stand", (1.3, 1.0, 1.0), (-0.27, 0.8607, -0.145, .016), (0.0, 0.8615, -0.1455, .016), (0.27, 0.8607, -0.145, .016), role="texture")
    line(p, "rest-b", "frame-b", "stand", (0.4, 1.0, 1.0), (-0.248, 0.941, 0.1544, .016), (0.0, 0.9418, 0.1548, .016), (0.248, 0.941, 0.1544, .016), role="texture")
    line(p, "stretcher-a", "frame-a", "stand", (0.4, 1.0, .3), (-0.27, 0.227, 0.183, .012), (0.0, 0.2288, 0.1836, .012), (0.27, 0.227, 0.183, .012), views=FP, role="texture")
    line(p, "stretcher-b", "frame-b", "stand", (1.5, 1.0, .3), (-0.248, 0.2216, -0.193, .012), (0.0, 0.2232, -0.1935, .012), (0.248, 0.2216, -0.193, .012), role="texture")
    drop(p, "bolt-r", "frame-a", "nickel2", (1.6, 1.6, .9), (0.259, 0.6, -0.0103), (.027, .008, .008))
    drop(p, "bolt-l", "frame-a", "nickel2", (1.6, 1.6, .9), (-0.259, 0.6, -0.0103), (.027, .008, .008), views=EP)
    part(p, "strap-a-r", "strap-a", "web", (0, 1.5, 1.2), "w", (0.12, .0155, 0.0, .0225, .0025, 4), (0.121, .0158, 0.078, .0225, .0025, 4), (0.12, .0155, 0.155, .0225, .0025, 4), views=FP)
    part(p, "strap-a-l", "strap-a", "web", (0, 1.5, 1.2), "w", (-0.12, .0155, 0.0, .0225, .0025, 4), (-0.1212, .0158, 0.07, .0225, .0025, 4), (-0.12, .0155, 0.155, .0225, .0025, 4), views=(P_,))
    part(p, "strap-b-r", "strap-b", "web", (0, 1.5, 1.2), "w", (0.12, .0155, -0.155, .0225, .0025, 4), (0.119, .0158, -0.08, .0225, .0025, 4), (0.12, .0155, 0.0, .0225, .0025, 4), views=FP)
    part(p, "strap-b-l", "strap-b", "web", (0, 1.5, 1.2), "w", (-0.12, .0155, -0.155, .0225, .0025, 4), (-0.1188, .0158, -0.075, .0225, .0025, 4), (-0.12, .0155, 0.0, .0225, .0025, 4), views=(P_,))
    body(p, "foot-wear-a-r", "frame-a", "bare", 1.7, (0.2818, 0.0, 0.3, .0012, .02), (0.2818, 0.028, 0.2855, .0012, .019), (0.2818, 0.052, 0.273, .0012, .012), views=(F_,), role="texture")
    body(p, "foot-wear-b-r", "frame-b", "bare", 1.7, (0.2598, 0.0, -0.3, .0012, .02), (0.2598, 0.03, -0.2855, .0012, .018), (0.2598, 0.055, -0.2735, .0012, .011), views=(F_,), role="texture")
    body(p, "foot-wear-a-l", "frame-a", "bare", 1.7, (-0.2818, 0.0, 0.3, .0012, .02), (-0.2818, 0.05, 0.274, .0012, .013), views=(), role="texture")
    body(p, "foot-wear-b-l", "frame-b", "bare", 1.7, (-0.2598, 0.0, -0.3, .0012, .02), (-0.2598, 0.048, -0.277, .0012, .012), views=(), role="texture")
    body(p, "leg-shade", "frame-a", "stand2", 1.75, (0.2822, 0.09, 0.2585, .0012, .01, 2.5), (0.2822, 0.22, 0.191, .0012, .015, 2.5), (0.2822, 0.38, 0.108, .0012, .012, 2.5), (0.2822, 0.52, 0.036, .0012, .005, 2.5), views=(F_,), role="texture")
    body(p, "leg-shade-b", "frame-b", "stand2", 1.3, (0.2602, 0.62, 0.004, .0012, .006, 2.5), (0.2602, 0.74, 0.064, .0012, .014, 2.5), (0.2602, 0.86, 0.121, .0012, .011, 2.5), (0.2602, 0.93, 0.153, .0012, .005, 2.5), views=(F_,), role="texture")

    D("back", "back", (3.0, 3.0, 2.2), "u", (0.006, .003, -0.22, .003, .005, 9), (0.28, .003, 0.0, .003, .225, 9), (0.77, .003, 0.0, .003, .225, 9), (1.02, .003, -0.2009, .003, .0241, 9), (1.036, .003, -0.2048, .003, .0023, 9))
    D("back-touch", "back2", (3.05, 3.05, 2.25), "u", (0.5, -.003, 0.19, .003, .012, 2.5), (0.62, -.003, 0.16, .003, .04, 2.5), (0.72, -.003, 0.13, .003, .07, 2.5), (0.78, -.003, 0.11, .003, .05, 2.5), (0.86, -.003, 0.0, .003, .02, 2.5), (0.93, -.003, -0.1, .003, .008, 2.5), role="texture")
    D("cleat-1", "frame", (3.1, 3.1, 2.0), "u", (0.295, -.009, -0.125, .009, .011, 8), (0.326, -.0092, -0.1255, .009, .011, 8), (0.355, -.009, -0.125, .009, .011, 8))
    D("cleat-2", "frame", (3.1, 3.1, 2.0), "u", (0.695, -.009, -0.125, .009, .011, 8), (0.724, -.0092, -0.1245, .009, .011, 8), (0.755, -.009, -0.125, .009, .011, 8), views=EP)
    under(p, "dulcimer", (3.4, 3.4, 2.5), (0.006, .04, -0.22, .04, .005, 9), (0.28, .04, 0.0, .04, .225, 9), (0.77, .04, 0.0, .04, .225, 9), (1.02, .04, -0.2009, .04, .0241, 9), (1.036, .04, -0.2048, .04, .0023, 9))
    D("short-rail", "frame", (4.0, 4.0, 3.0), "u", (0.275, .043, 0.214, .037, .011, 9), (0.52, .0435, 0.2146, .037, .011, 9), (0.775, .043, 0.214, .037, .011, 9))
    D("pin-block-l", "frame", (4.2, 0, 3.0), "w", (0.055, .043, -0.203, .041, .037, 9), (0.1825, .0435, 0.0, .041, .037, 9), (0.307, .043, 0.203, .041, .037, 9), views=EP)
    D("pin-block-r", "frame", (4.2, 5.0, 3.0), "w", (0.995, .043, -0.203, .041, .037, 9), (0.8675, .0435, 0.0, .041, .037, 9), (0.743, .043, 0.203, .041, .037, 9))
    D("block-touch", "frame2", (4.3, 0, 3.1), "w", (1.012, .0815, -0.19, .014, .0015, 2.5), (0.975, .0815, -0.14, .02, .0015, 2.5), (0.935, .0815, -0.08, .018, .0015, 2.5), (0.893, .0815, -0.02, .011, .0015, 2.5), (0.868, .0815, 0.02, .004, .0015, 2.5), views=EP, role="texture")
    D("block-end-touch", "frame2", (0, 5.1, 0), "w", (0.9115, .03, 0.0, .0012, .006, 2.5), (0.8495, .035, 0.1, .0012, .022, 2.5), (0.7995, .04, 0.18, .0012, .03, 2.5), (0.787, .043, 0.2, .0012, .012, 2.5), views=(F_,), role="texture")
    D("soundboard", "top", (4.4, 0, 3.3), "u", (0.096, .075, -0.2025, .003, .001, 9), (0.348, .075, 0.0, .003, .203, 9), (0.702, .075, 0.0, .003, .203, 9), (0.954, .075, -0.2025, .003, .001, 9), views=EP, solid=False)
    board_with_holes(p, [(-0.203, 0.096), (-0.203, 0.954), (0.203, 0.702), (0.203, 0.348)], .072, .078,
                     hole(-0.02, 0.335, [.035, .036, .0345, .035, .0355, .035, .034, .035, .036, .035, .0345, .035, .0355, .035, .0345, .035]),
                     hole(-0.02, 0.6, [.035, .0345, .0355, .035, .036, .035, .0345, .035, .035, .0355, .035, .034, .035, .0355, .035, .0345]))
    D("top-touch", "top2", (4.5, 0, 3.4), "u", (0.56, .0805, -0.193, .002, .006, 2.5), (0.68, .0805, -0.176, .002, .024, 2.5), (0.8, .0805, -0.155, .002, .046, 2.5), (0.88, .0805, -0.145, .002, .055, 2.5), (0.925, .0805, -0.181, .002, .02, 2.5), (0.948, .0805, -0.198, .002, .004, 2.5), views=EP, role="texture")
    D("worn-treble", "bare", (4.6, 0, 3.5), "w", (0.395, .0788, -0.17, .014, .0008, 3), (0.412, .0788, -0.02, .0155, .0008, 3), (0.436, .0788, 0.15, .012, .0008, 3), views=EP, role="texture")
    D("worn-bass", "bare", (4.6, 0, 3.5), "w", (0.734, .0788, -0.18, .012, .0008, 3), (0.697, .0788, -0.06, .013, .0008, 3), (0.655, .0788, 0.05, .01, .0008, 3), views=EP, role="texture")
    D("sound-hole-1", "hole", (4.65, 0, 3.55), "v", (0.335, .0782, -0.02, .035, .035), (0.335, .0788, -0.02, .035, .035), views=EP, solid=False, role="texture")
    D("sound-hole-2", "hole", (4.65, 0, 3.55), "v", (0.6, .0782, -0.02, .035, .034), (0.6, .0788, -0.02, .035, .034), views=EP, solid=False, role="texture")
    D("side-bridge-l", "frame2", (4.8, 0, 3.7), "w", (0.0916, .086, -0.2, .0075, .006, 4), (0.217, .0862, 0.0, .0075, .006, 4), (0.34, .086, 0.2, .0075, .006, 4), views=EP, role="texture")
    D("side-bridge-r", "frame2", (4.8, 0, 3.7), "w", (0.958, .086, -0.2, .0075, .006, 4), (0.8325, .0862, 0.0, .0075, .006, 4), (0.71, .086, 0.2, .0075, .006, 4), views=EP, role="texture")
    D("tuning-pins", "nickel", (4.9, 0, 3.75), "w", (0.994, .087, -0.19, .016, .007, 4), (0.877, .0872, 0.0, .016, .007, 4), (0.758, .087, 0.19, .016, .007, 4), views=EP)
    D("hitch-pins", "nickel2", (0, 0, 3.6), "w", (0.054, .082, -0.19, .0075, .002, 3), (0.171, .082, 0.0, .0075, .002, 3), (0.29, .082, 0.19, .0075, .002, 3), views=(P_,), role="texture")
    D("treble-bridge", "bridge", (5.0, 4.3, 4.0), "w", (0.44, .091, -0.184, .008, .013, 5), (0.4645, .0912, 0.0, .008, .013, 5), (0.486, .091, 0.192, .008, .013, 5), role="texture")
    D("bass-bridge", "bridge", (5.0, 0, 4.0), "w", (0.783, .091, -0.192, .008, .013, 5), (0.7125, .0912, 0.0, .008, .013, 5), (0.647, .091, 0.18, .008, .013, 5), views=EP, role="texture")
    for k, (w, u0, u1, dw) in enumerate(((-0.17, 0.064, 0.986, .0015), (-0.09, 0.114, 0.936, -.0015), (-0.01, 0.164, 0.886, .002), (0.07, 0.214, 0.836, -.001), (0.15, 0.263, 0.787, .0015))):
        D(f"string-{k + 1}", "gs", (5.2, 0, 4.2), "u", (u0, .1025, w, .0025, .0025), ((u0 + u1) / 2, .1025, w + dw, .0025, .0025), (u1, .1025, w, .0025, .0025), views=EP, role="detail")
    D("craze-1", "g", (4.7, 0, 3.6), "u", (0.5, .0795, 0.085, .0015, .0025), (0.57, .0795, 0.098, .0015, .0025), (0.63, .0795, 0.09, .0015, .0025), views=(P_,), role="detail")
    D("craze-2", "g", (4.7, 0, 3.6), "u", (0.2, .0795, -0.12, .0015, .0025), (0.26, .0795, -0.132, .0015, .0025), (0.31, .0795, -0.125, .0015, .0025), views=(P_,), role="detail")
    D("hammer-rack", "frame", (5.8, 4.4, 4.4), "u", (0.436, .103, -0.191, .0245, .0075, 8), (0.474, .1035, -0.1912, .0245, .0075, 8), (0.512, .103, -0.191, .0245, .0075, 8))
    D("long-rail", "frame", (6.0, 4.0, 3.0), "u", (0.008, .043, -0.217, .037, .008, 9), (0.03, .043, -0.214, .037, .011, 9), (0.5, .0435, -0.2135, .037, .0115, 9), (1.0, .043, -0.214, .037, .011, 9), (1.02, .043, -0.2135, .037, .0115, 9), (1.034, .043, -0.2065, .037, .0035, 9))
    D("rail-touch", "frame2", (6.1, 0, 0), "u", (0.55, .02, -0.2265, .008, .0015, 2.5), (0.75, .026, -0.2265, .018, .0015, 2.5), (0.92, .03, -0.2265, .024, .0015, 2.5), (1.0, .034, -0.2265, .02, .0015, 2.5), (1.016, .04, -0.2265, .01, .0015, 2.5), views=(E_,), role="texture")
    D("rail-scuffs", "bare", (6.2, 0, 0), "u", (0.3, .05, -0.2262, .004, .001, 2.5), (0.42, .052, -0.2262, .012, .001, 2.5), (0.56, .055, -0.2262, .015, .001, 2.5), (0.7, .054, -0.2262, .011, .001, 2.5), (0.78, .053, -0.2262, .004, .001, 2.5), views=(E_,), role="texture")
    D("corner-chip", "bare", (6.2, 5.2, 0), "u", (1.021, .043, -0.2255, .03, .0012, 4), (1.0355, .043, -0.2105, .03, .0012, 4), views=EF, role="texture")
    D("handle", "leather", (6.5, 0, 4.5), "u", (0.458, .0425, -0.2505, .0125, .0075, 5), (0.525, .043, -0.2528, .0125, .0075, 5), (0.592, .0425, -0.2505, .0125, .0075, 5), views=EP, role="texture")
    D("handle-end-l", "leather", (0, 0, 4.5), "w", (0.4635, .0425, -0.2555, .0085, .0125, 5), (0.4635, .0425, -0.224, .0085, .0125, 5), views=(P_,), role="texture")
    D("handle-end-r", "leather", (0, 4.7, 4.5), "w", (0.5865, .0425, -0.2555, .0085, .0125, 5), (0.5865, .0425, -0.224, .0085, .0125, 5), views=FP, role="texture")
    part(p, "hammer-l", "hammer-l", "hammer", (5.6, 4.6, 5.0), "w", (0.0, .005, 0.06, .0075, .005), (0.0005, .005, 0.13, .0075, .005), (0.0, .0045, 0.19, .0075, .004), (-0.0005, .005, 0.248, .0075, .004), (0.0, .008, 0.254, .0095, .008), (0.0, .008, 0.28, .0095, .008))
    part(p, "hammer-r", "hammer-r", "hammer", (5.6, 4.6, 5.0), "w", (0.0, .005, 0.06, .0075, .005), (-0.0006, .005, 0.12, .0075, .005), (0.0, .0045, 0.2, .0075, .004), (0.0006, .005, 0.248, .0075, .004), (0.0, .008, 0.254, .0095, .008), (0.0, .008, 0.28, .0095, .008))
    part(p, "hammer-pad-l", "hammer-l", "leather", (0, 4.65, 0), "w", (0.0, -.0005, 0.253, .008, .0018), (0.0, -.0005, 0.279, .008, .0018), views=(F_,), role="texture")
    part(p, "hammer-pad-r", "hammer-r", "leather", (0, 4.65, 0), "w", (0.0, -.0005, 0.253, .008, .0018), (0.0, -.0005, 0.279, .008, .0018), views=(F_,), role="texture")
    grounds(p.s, [(-0.36, 0.0), (-0.1, 0.006), (0.2, 0.0), (0.42, -0.004), (0.47, -0.02), (0.2, -0.03), (-0.2, -0.026), (-0.38, -0.02)],
            [(-0.37, 0.0), (-0.05, 0.005), (0.3, 0.0), (0.4, -0.006), (0.43, -0.022), (0.1, -0.03), (-0.25, -0.025), (-0.39, -0.018)],
            [(0.18, -0.345), (0.34, -0.39), (0.5, -0.375), (0.585, -0.3), (0.57, -0.19), (0.5, -0.27), (0.36, -0.33), (0.25, -0.335)])


def s100(p):
    D = lambda id, ink, z, axis, *sec, **more: part(p, id, "dulcimer", ink, z, axis, *sec, **more)
    body(p, "leg-a-r", "frame-a", "stand", (1.0, 1.4, .5), (0.272, 0.0, 0.3, .015, .0225, 5), (0.275, 0.45, 0.068, .015, .0225, 5), (0.272, 0.872, -0.151, .015, .0225, 5))
    body(p, "leg-a-l", "frame-a", "stand", (1.0, 1.4, .5), (-0.272, 0.0, 0.3, .015, .0225, 5), (-0.274, 0.4, 0.093, .015, .0225, 5), (-0.272, 0.872, -0.151, .015, .0225, 5), views=EP)
    body(p, "leg-b-r", "frame-b", "stand", (1.1, 1.2, .5), (0.242, 0.0, -0.3, .015, .0225, 5), (0.24, 0.5, -0.059, .015, .0225, 5), (0.242, 0.951, 0.159, .015, .0225, 5))
    body(p, "leg-b-l", "frame-b", "stand", (1.1, 1.2, .5), (-0.242, 0.0, -0.3, .015, .0225, 5), (-0.2395, 0.46, -0.078, .015, .0225, 5), (-0.242, 0.951, 0.159, .015, .0225, 5), views=EP)
    line(p, "rest-a", "frame-a", "stand", (1.3, 1.0, 1.0), (-0.272, 0.8605, -0.145, .016), (0.01, 0.862, -0.1456, .016), (0.272, 0.8605, -0.145, .016), role="texture")
    line(p, "rest-b", "frame-b", "stand", (0.4, 1.0, 1.0), (-0.242, 0.9408, 0.1544, .016), (-0.01, 0.942, 0.155, .016), (0.242, 0.9408, 0.1544, .016), role="texture")
    line(p, "stretcher-a", "frame-a", "stand", (0.4, 1.0, .3), (-0.272, 0.227, 0.183, .015), (0.0, 0.23, 0.184, .015), (0.272, 0.227, 0.183, .015), views=FP, role="texture")
    line(p, "stretcher-b", "frame-b", "stand", (1.5, 1.0, .3), (-0.242, 0.222, -0.193, .015), (0.0, 0.2245, -0.194, .015), (0.242, 0.222, -0.193, .015), role="texture")
    part(p, "strap-a-r", "strap-a", "web", (0, 1.5, 1.2), "w", (0.12, .0155, 0.0, .0225, .0025, 4), (0.12, .0155, 0.155, .0225, .0025, 4), views=FP, role="texture")
    part(p, "strap-a-l", "strap-a", "web", (0, 1.5, 1.2), "w", (-0.12, .0155, 0.0, .0225, .0025, 4), (-0.12, .0155, 0.155, .0225, .0025, 4), views=(P_,), role="texture")
    part(p, "strap-b-r", "strap-b", "web", (0, 1.5, 1.2), "w", (0.12, .0155, -0.155, .0225, .0025, 4), (0.12, .0155, 0.0, .0225, .0025, 4), views=FP, role="texture")
    part(p, "strap-b-l", "strap-b", "web", (0, 1.5, 1.2), "w", (-0.12, .0155, -0.155, .0225, .0025, 4), (-0.12, .0155, 0.0, .0225, .0025, 4), views=(P_,), role="texture")
    body(p, "leg-shade", "frame-a", "stand2", 1.75, (0.2885, 0.06, 0.272, .0015, .012, 2.5), (0.2885, 0.24, 0.18, .0015, .017, 2.5), (0.2885, 0.45, 0.071, .0015, .007, 2.5), views=(F_,), role="texture")

    D("back", "back", (3.0, 3.0, 2.2), "u", (0.008, .003, -0.219, .003, .006, 8), (0.282, .003, 0.001, .003, .224, 8), (0.768, .003, -0.001, .003, .224, 8), (1.015, .003, -0.1975, .003, .0275, 8), (1.033, .003, -0.203, .003, .003, 8))
    D("back-touch", "back2", (3.05, 3.05, 2.25), "u", (0.55, -.005, 0.17, .005, .03, 2.5), (0.68, -.005, 0.13, .005, .075, 2.5), (0.79, -.005, 0.1, .005, .06, 2.5), (0.89, -.005, -0.04, .005, .02, 2.5), role="texture")
    under(p, "dulcimer", (3.4, 3.4, 2.5), (0.008, .04, -0.219, .04, .006, 8), (0.282, .04, 0.001, .04, .224, 8), (0.768, .04, -0.001, .04, .224, 8), (1.015, .04, -0.1975, .04, .0275, 8), (1.033, .04, -0.203, .04, .003, 8))
    D("short-rail", "frame", (4.0, 4.0, 3.0), "u", (0.272, .043, 0.21, .037, .015, 8), (0.53, .0436, 0.2108, .037, .015, 8), (0.778, .043, 0.21, .037, .015, 8))
    D("pin-block-l", "frame", (4.2, 0, 3.0), "w", (0.06, .043, -0.195, .041, .037, 8), (0.184, .0436, 0.004, .041, .037, 8), (0.302, .043, 0.195, .041, .037, 8), views=EP)
    D("pin-block-r", "frame", (4.2, 5.0, 3.0), "w", (0.99, .043, -0.195, .041, .037, 8), (0.865, .0436, -0.004, .041, .037, 8), (0.748, .043, 0.195, .041, .037, 8))
    D("block-touch", "frame2", (4.3, 0, 3.1), "w", (1.005, .0825, -0.18, .017, .0025, 2.5), (0.955, .0825, -0.1, .022, .0025, 2.5), (0.9, .0825, -0.03, .012, .0025, 2.5), views=EP, role="texture")
    D("soundboard", "top", (4.4, 0, 3.3), "u", (0.101, .075, -0.1945, .003, .001, 8), (0.343, .075, 0.0, .003, .195, 8), (0.707, .075, 0.0, .003, .195, 8), (0.949, .075, -0.1945, .003, .001, 8), views=EP, solid=False)
    board_with_holes(p, [(-0.195, 0.101), (-0.195, 0.949), (0.195, 0.707), (0.195, 0.343)], .072, .078,
                     hole(-0.02, 0.335, [.036, .035, .037, .036, .035, .036, .037, .035, .036, .036, .035, .037]), hole(-0.02, 0.6, [.036, .037, .035, .036, .036, .035, .037, .036, .035, .036, .037, .035]))
    D("top-touch", "top2", (4.5, 0, 3.4), "u", (0.6, .082, -0.18, .003, .012, 2.5), (0.74, .082, -0.155, .003, .038, 2.5), (0.86, .082, -0.14, .003, .052, 2.5), (0.925, .082, -0.178, .003, .014, 2.5), views=EP, role="texture")
    D("worn-treble", "bare", (4.6, 0, 3.5), "w", (0.39, .0788, -0.16, .016, .0008, 3), (0.41, .0788, 0.0, .018, .0008, 3), (0.43, .0788, 0.14, .015, .0008, 3), views=EP, role="texture")
    D("sound-hole-1", "hole", (0, 0, 3.55), "v", (0.335, .0782, -0.02, .036, .036), (0.335, .0788, -0.02, .036, .036), views=(P_,), solid=False, role="texture")
    D("sound-hole-2", "hole", (0, 0, 3.55), "v", (0.6, .0782, -0.02, .036, .035), (0.6, .0788, -0.02, .036, .035), views=(P_,), solid=False, role="texture")
    D("pin-field", "nickel", (4.9, 0, 3.75), "w", (0.985, .0825, -0.185, .028, .0025, 4), (0.87, .0825, 0.0, .03, .0025, 4), (0.757, .0825, 0.185, .028, .0025, 4), views=EP, role="texture")
    D("treble-bridge", "bridge", (5.0, 4.3, 4.0), "w", (0.441, .091, -0.182, .015, .013, 4), (0.466, .0913, 0.01, .015, .013, 4), (0.487, .091, 0.19, .015, .013, 4), role="texture")
    D("bass-bridge", "bridge", (5.0, 0, 4.0), "w", (0.781, .091, -0.19, .015, .013, 4), (0.71, .0913, 0.0, .015, .013, 4), (0.649, .091, 0.18, .015, .013, 4), views=EP, role="texture")
    D("string-1", "gs", (5.2, 0, 4.2), "u", (0.1, .1045, -0.12, .005, .005), (0.52, .1045, -0.117, .005, .005), (0.95, .1045, -0.12, .005, .005), views=EP, role="detail")
    D("string-2", "gs", (0, 0, 4.2), "u", (0.22, .1045, 0.08, .005, .005), (0.53, .1045, 0.083, .005, .005), (0.83, .1045, 0.08, .005, .005), views=(P_,), role="detail")
    D("hammer-rack", "frame", (5.8, 4.4, 4.4), "u", (0.4835, .103, -0.187, .0245, .015, 6), (0.524, .1036, -0.1872, .0245, .015, 6), (0.5635, .103, -0.187, .0245, .015, 6))
    D("long-rail", "frame", (6.0, 4.0, 3.0), "u", (0.01, .043, -0.214, .037, .009, 8), (0.035, .043, -0.21, .037, .015, 8), (0.52, .0436, -0.2095, .037, .0155, 8), (1.015, .043, -0.21, .037, .015, 8), (1.031, .043, -0.2035, .037, .0045, 8))
    D("rail-touch", "frame2", (6.1, 0, 0), "u", (0.6, .022, -0.2275, .01, .0025, 2.5), (0.8, .028, -0.2275, .022, .0025, 2.5), (0.95, .032, -0.2275, .026, .0025, 2.5), (1.01, .038, -0.2275, .012, .0025, 2.5), views=(E_,), role="texture")
    D("rail-scuffs", "bare", (6.2, 0, 0), "u", (0.28, .052, -0.2262, .006, .001, 2.5), (0.42, .054, -0.2262, .015, .001, 2.5), (0.66, .055, -0.2262, .016, .001, 2.5), (0.8, .053, -0.2262, .006, .001, 2.5), views=(E_,), role="texture")
    D("handle", "leather", (6.5, 4.7, 4.5), "u", (0.452, .0425, -0.2415, .015, .015, 4), (0.525, .0432, -0.2425, .015, .015, 4), (0.598, .0425, -0.2415, .015, .015, 4), role="texture")
    part(p, "hammer-l", "hammer-l", "hammer", (5.6, 4.6, 5.0), "w", (0.05, .008, 0.06, .015, .008), (0.051, .008, 0.17, .015, .0075), (0.05, .009, 0.25, .015, .009), (0.05, .009, 0.28, .015, .009))
    part(p, "hammer-r", "hammer-r", "hammer", (5.6, 4.6, 5.0), "w", (0.05, .008, 0.06, .015, .008), (0.049, .008, 0.16, .015, .0075), (0.05, .009, 0.25, .015, .009), (0.05, .009, 0.28, .015, .009))
    grounds(p.s, [(-0.38, 0.0), (-0.05, 0.008), (0.3, 0.0), (0.47, -0.02), (0.25, -0.05), (-0.15, -0.045), (-0.4, -0.03)],
            [(-0.39, 0.0), (0.0, 0.007), (0.33, 0.0), (0.44, -0.025), (0.15, -0.05), (-0.2, -0.042), (-0.41, -0.028)],
            [(0.2, -0.35), (0.38, -0.41), (0.56, -0.37), (0.6, -0.22), (0.52, -0.29), (0.36, -0.34)])


def s200(p):
    D = lambda id, ink, z, axis, *sec, **more: part(p, id, "dulcimer", ink, z, axis, *sec, **more)
    body(p, "leg-a-r", "frame-a", "stand", (1.0, 1.4, .5), (0.285, 0.0, 0.2875, .03, .03, 4), (0.288, 0.43, 0.0685, .03, .03, 4), (0.285, 0.87, -0.1575, .03, .03, 4), role="texture")
    body(p, "leg-a-l", "frame-a", "stand", (1.0, 1.4, .5), (-0.285, 0.0, 0.2875, .03, .03, 4), (-0.283, 0.46, 0.0525, .03, .03, 4), (-0.285, 0.87, -0.1575, .03, .03, 4), views=EP, role="texture")
    body(p, "leg-b-r", "frame-b", "stand", (1.1, 1.2, .5), (0.225, 0.0, -0.302, .03, .024, 4), (0.222, 0.48, -0.073, .03, .024, 4), (0.225, 0.95, 0.151, .03, .024, 4), role="texture")
    body(p, "leg-b-l", "frame-b", "stand", (1.1, 1.2, .5), (-0.225, 0.0, -0.302, .03, .024, 4), (-0.2275, 0.44, -0.092, .03, .024, 4), (-0.225, 0.95, 0.151, .03, .024, 4), views=EP, role="texture")
    line(p, "rest-a", "frame-a", "stand", (1.3, 1.0, 1.0), (-0.285, 0.858, -0.145, .02), (0.0, 0.86, -0.146, .02), (0.285, 0.858, -0.145, .02), role="texture")
    line(p, "rest-b", "frame-b", "stand", (0.4, 1.0, 1.0), (-0.225, 0.938, 0.154, .02), (0.0, 0.94, 0.155, .02), (0.225, 0.938, 0.154, .02), role="texture")
    part(p, "strap-a", "strap-a", "web", (0, 1.5, 1.2), "w", (0.12, .013, 0.0, .03, .005, 3), (0.12, .013, 0.155, .03, .005, 3), views=FP, role="texture")
    part(p, "strap-b", "strap-b", "web", (0, 1.5, 1.2), "w", (0.12, .013, -0.155, .03, .005, 3), (0.12, .013, 0.0, .03, .005, 3), views=FP, role="texture")
    part(p, "strap-a-l", "strap-a", "web", (0, 1.5, 1.2), "w", (-0.12, .013, 0.0, .03, .005, 3), (-0.12, .013, 0.155, .03, .005, 3), views=(P_,), role="texture")
    part(p, "strap-b-l", "strap-b", "web", (0, 1.5, 1.2), "w", (-0.12, .013, -0.155, .03, .005, 3), (-0.12, .013, 0.0, .03, .005, 3), views=(P_,), role="texture")

    D("back", "back", (3.0, 3.0, 2.2), "u", (0.01, .003, -0.217, .003, .008, 7), (0.285, .003, 0.0, .003, .225, 7), (0.765, .003, 0.0, .003, .225, 7), (1.04, .003, -0.217, .003, .008, 7), role="texture")
    D("back-touch", "back2", (3.05, 3.05, 2.25), "u", (0.58, -.01, 0.15, .01, .05, 2.5), (0.72, -.01, 0.12, .01, .09, 2.5), (0.85, -.01, 0.02, .01, .04, 2.5), role="texture")
    under(p, "dulcimer", (3.4, 3.4, 2.5), (0.01, .04, -0.217, .04, .008, 7), (0.285, .04, 0.0, .04, .225, 7), (0.765, .04, 0.0, .04, .225, 7), (1.04, .04, -0.217, .04, .008, 7), role="body")
    D("short-rail", "frame", (4.0, 4.0, 3.0), "u", (0.27, .043, 0.205, .037, .02, 6), (0.525, .044, 0.206, .037, .02, 6), (0.78, .043, 0.205, .037, .02, 6), role="texture")
    D("pin-block-l", "frame", (4.2, 0, 3.0), "w", (0.065, .043, -0.185, .05, .037, 6), (0.19, .044, 0.0, .05, .037, 6), (0.305, .043, 0.185, .05, .037, 6), views=EP, role="texture")
    D("pin-block-r", "frame", (4.2, 5.0, 3.0), "w", (0.985, .043, -0.185, .05, .037, 6), (0.86, .044, 0.0, .05, .037, 6), (0.745, .043, 0.185, .05, .037, 6), role="texture")
    D("soundboard", "top", (4.4, 0, 3.3), "u", (0.125, .075, -0.184, .003, .001, 7), (0.355, .075, 0.0, .003, .185, 7), (0.695, .075, 0.0, .003, .185, 7), (0.925, .075, -0.184, .003, .001, 7), views=EP, solid=False, role="texture")
    board_with_holes(p, [(-0.185, 0.125), (-0.185, 0.925), (0.185, 0.695), (0.185, 0.355)], .072, .078,
                     hole(-0.02, 0.335, [.037, .036, .038, .037, .036, .038, .037, .036]), hole(-0.02, 0.6, [.037, .038, .036, .037, .038, .036, .037, .038]))
    D("top-touch", "top2", (4.5, 0, 3.4), "u", (0.62, .087, -0.165, .008, .02, 2.5), (0.78, .087, -0.14, .008, .045, 2.5), (0.89, .087, -0.15, .008, .03, 2.5), views=EP, role="texture")
    D("worn-treble", "bare", (4.6, 0, 3.5), "w", (0.378, .0788, 0.03, .03, .0008, 3), (0.39, .0788, 0.1, .032, .0008, 3), (0.4, .0788, 0.17, .028, .0008, 3), views=EP, role="texture")
    D("sound-hole-1", "hole", (0, 0, 3.55), "v", (0.335, .0782, -0.02, .037, .037), (0.335, .0788, -0.02, .037, .037), views=(P_,), solid=False, role="texture")
    D("sound-hole-2", "hole", (0, 0, 3.55), "v", (0.6, .0782, -0.02, .037, .036), (0.6, .0788, -0.02, .037, .036), views=(P_,), solid=False, role="texture")
    D("treble-bridge", "bridge", (5.0, 4.3, 4.0), "w", (0.443, .091, -0.175, .03, .013, 3), (0.467, .0915, 0.01, .03, .013, 3), (0.485, .091, 0.19, .03, .013, 3), role="texture")
    D("bass-bridge", "bridge", (5.0, 0, 4.0), "w", (0.778, .091, -0.19, .03, .013, 3), (0.708, .0915, 0.0, .03, .013, 3), (0.652, .091, 0.18, .03, .013, 3), views=EP, role="texture")
    D("hammer-rack", "frame", (5.8, 4.4, 4.4), "u", (0.48, .103, -0.185, .0245, .015, 5), (0.58, .103, -0.185, .0245, .015, 5), role="texture")
    D("long-rail", "frame", (6.0, 4.0, 3.0), "u", (0.012, .043, -0.212, .037, .012, 6), (0.05, .043, -0.205, .037, .02, 6), (0.53, .044, -0.2045, .037, .0205, 6), (1.0, .043, -0.205, .037, .02, 6), (1.038, .043, -0.212, .037, .012, 6), role="texture")
    D("rail-touch", "frame2", (6.1, 0, 0), "u", (0.62, .026, -0.2325, .014, .0075, 2.5), (0.82, .032, -0.2325, .026, .0075, 2.5), (0.98, .036, -0.2325, .022, .0075, 2.5), views=(E_,), role="texture")
    D("handle", "leather", (6.5, 4.7, 4.5), "u", (0.45, .04, -0.24, .02, .015, 3), (0.6, .04, -0.24, .02, .015, 3), role="texture")
    part(p, "hammer-l", "hammer-l", "hammer", (5.6, 4.6, 5.0), "w", (0.055, .011, 0.06, .024, .011), (0.056, .011, 0.18, .024, .011), (0.055, .011, 0.28, .024, .011))
    part(p, "hammer-r", "hammer-r", "hammer", (5.6, 4.6, 5.0), "w", (0.06, .011, 0.06, .024, .011), (0.059, .011, 0.16, .024, .011), (0.06, .011, 0.28, .024, .011))
    grounds(p.s, [(-0.4, 0.0), (0.0, 0.012), (0.36, 0.0), (0.5, -0.04), (0.2, -0.1), (-0.25, -0.09), (-0.43, -0.05)],
            [(-0.4, 0.0), (0.0, 0.012), (0.35, 0.0), (0.46, -0.045), (0.1, -0.1), (-0.25, -0.085), (-0.42, -0.05)],
            [(0.22, -0.36), (0.42, -0.44), (0.6, -0.38), (0.63, -0.2), (0.53, -0.3), (0.36, -0.35)])


def s500(p):
    D = lambda id, ink, z, axis, *sec, **more: part(p, id, "dulcimer", ink, z, axis, *sec, **more)
    line(p, "frame-a", "frame-a", "stand", (1.0, 1.4, .5), (-0.2625, 0.018, 0.2669, .0375), (-0.2625, 0.6, -0.0338, .0375), (-0.26, 0.8, -0.1368, .0375), (-0.22, 0.85, -0.1598, .0375), (0.0, 0.855, -0.1618, .0375), (0.22, 0.85, -0.1598, .0375), (0.26, 0.8, -0.1368, .0375), (0.2625, 0.6, -0.0338, .0375), (0.2625, 0.018, 0.2669, .0375), role="texture")
    line(p, "frame-b", "frame-b", "stand", (1.1, 1.2, .5), (-0.1875, 0.018, -0.3115, .0375), (-0.1875, 0.6, -0.0302, .0375), (-0.185, 0.87, 0.0998, .0375), (-0.15, 0.925, 0.1248, .0375), (0.0, 0.93, 0.1278, .0375), (0.15, 0.925, 0.1248, .0375), (0.185, 0.87, 0.0998, .0375), (0.1875, 0.6, -0.0302, .0375), (0.1875, 0.018, -0.3115, .0375), role="texture")
    D("box", "frame", (3.0, 3.0, 3.0), "u", (0.012, .0525, -0.215, .0525, .01, 6), (0.285, .0525, 0.0, .0525, .225, 6), (0.765, .0525, 0.0, .0525, .225, 6), (1.038, .0525, -0.215, .0525, .01, 6))
    D("top", "top", (0, 0, 3.3), "u", (0.115, .107, -0.158, .002, .004, 5), (0.31, .107, 0.0, .002, .16, 5), (0.71, .107, 0.0, .002, .16, 5), (0.905, .107, -0.158, .002, .004, 5), views=(P_,), role="texture")
    D("treble-bridge", "bridge", (4.0, 4.3, 4.0), "w", (0.445, .122, -0.14, .0375, .018, 3), (0.462, .122, -0.02, .0375, .018, 3), (0.475, .122, 0.1, .0375, .018, 3), role="texture")
    D("bass-bridge", "bridge", (0, 0, 4.0), "w", (0.79, .122, -0.14, .0375, .018, 3), (0.76, .122, -0.02, .0375, .018, 3), (0.735, .122, 0.1, .0375, .018, 3), views=(P_,), role="texture")
    D("box-drop", "frame2", (6.1, 0, 0), "u", (0.66, .03, -0.228, .008, .004, 2.5), (0.8, .035, -0.24, .03, .016, 2.5), (0.93, .04, -0.236, .036, .012, 2.5), (1.0, .04, -0.228, .02, .004, 2.5), views=(E_,), role="texture")
    part(p, "hammer-l", "hammer-l", "hammer", (5.6, 4.6, 5.0), "w", (0.07, .016, 0.06, .025, .012), (0.07, .016, 0.17, .025, .012), (0.07, .016, 0.28, .025, .012), role="texture")
    part(p, "hammer-r", "hammer-r", "hammer", (5.6, 4.6, 5.0), "w", (0.1, .016, 0.06, .025, .012), (0.1, .016, 0.17, .025, .012), (0.1, .016, 0.28, .025, .012), role="texture")
    grounds(p.s, [(-0.42, 0.0), (0.05, 0.02), (0.48, -0.03), (0.2, -0.2), (-0.35, -0.17)], [(-0.42, 0.0), (0.05, 0.02), (0.45, -0.03), (0.15, -0.2), (-0.36, -0.16)], [(0.25, -0.38), (0.5, -0.5), (0.68, -0.36), (0.6, -0.2), (0.42, -0.33)])


SHEETS = [
    (50, s50,
     [("The trapezoid box tilted on the X of its stand: pale sienna rails and slanted pin blocks round a pale ochre top with a full ochre touch toward the near right corner, two open sound holes, the two oblique bridges as dark sienna strokes with the strip worn bare beside each, five pencil strings, the pin band in pale neutral, two hammers across the strings; in the side view the long rail with its scuffed middle in bare paper, the sepia handle and the knocked-off corner.",
       "Der Trapezkasten schräg auf dem X seines Ständers: helle Sienazargen und schräge Stimmstöcke um eine helle Ockerdecke "
       "mit vollem Ockertupfer zur vorderen rechten Ecke, zwei offene Schalllöcher, die zwei schrägen Stege als dunkle Sienastriche "
       "mit je einem blanken Streifen daneben, fünf Bleistiftsaiten, das Wirbelband in hellem Neutral, zwei Schlägel quer auf den Saiten; "
       "in der Seitenansicht die lange Zarge mit gescheuerter Mitte in blankem Papier, der Sepiagriff und die abgestossene Ecke."),
      ("Envelope 1.04 x 0.65 x 1.07 m. Legs 22 x 45 mm, rest bars 32 mm, stretchers 24 mm; bridges and side bridges are painted 15 mm wide (0.3 mm on paper), hammers 15 mm, strings 5 mm (0.1 mm).",
       "Hülle 1,04 x 0,65 x 1,07 m. Beine 22 x 45 mm, Auflagestäbe 32 mm, Streben 24 mm; Stege und Seitenstege sind 15 mm breit gemalt "
       "(0,3 mm auf dem Papier), Schlägel 15 mm, Saiten 5 mm (0,1 mm)."),
      ("The 62 strings are five strokes; tuning pins one band, hitch pins one line; the rack is one block; each hammer one stroke with its head.",
       "Die 62 Saiten sind fünf Striche; die Stimmwirbel ein Band, die Anhängestifte eine Linie; der Halter ein Klotz; jeder Schlägel ein Strich mit Kopf."),
      ("Rosettes, acetal string rests, slots of the rack, single pins.", "Rosetten, Saitenauflagen aus Acetal, Schlitze des Halters, einzelne Stifte.")],
     [("Hollow box: back plate, two rails and two pin blocks, a soundboard cut with two open sound holes; bridges, pins, strings, rack, handle loop and cleats on it; four legs, two rest bars, two stretchers, four strap halves; each hammer its own body. The touches are thin bodies of their own on the shadow side.",
       "Hohler Kasten: Bodenplatte, zwei Zargen und zwei Stimmstöcke, eine Decke mit zwei offenen Schalllöchern; darauf Stege, Wirbel, Saiten, Halter, Griffschlaufe und Leisten; "
       "vier Beine, zwei Auflagestäbe, zwei Streben, vier Gurthälften; jeder Schlägel ein eigener Körper. Die Tupfer sind eigene dünne Körper auf der Schattenseite."),
      ("As the 1:50 drawing; touches stand 3 to 6 mm proud, graphite strings are 5 mm.", "Wie die Zeichnung 1:50; die Tupfer stehen 3 bis 6 mm vor, Graphitsaiten sind 5 mm."),
      ("The rack is a block without slots; the pin band one bar.", "Der Halter ist ein Klotz ohne Schlitze; das Wirbelband ein Stab."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size, a bigger brush: the trapezoid frame in pale sienna round the ochre top with one full ochre sweep, two sound holes as dots, both bridges as dark strokes, one worn strip beside the treble bridge, two pencil strings, the pin field a pale neutral band; the long rail with its paper scuff and the sepia handle; the stand four strokes with bars.",
       "Halb so gross, ein grösserer Pinsel: der Trapezrahmen in heller Siena um die Ockerdecke mit einem vollen Ockerschwung, zwei Schalllöcher als Punkte, "
       "beide Stege als dunkle Striche, ein blanker Streifen neben dem Diskantsteg, zwei Bleistiftsaiten, das Wirbelfeld ein hellneutrales Band; "
       "die lange Zarge mit Papierscheuerstelle und Sepiagriff; der Ständer vier Striche mit Stäben."),
      ("Envelope 1.03 x 0.65 x 1.07 m. Rails, legs, bridges, stretchers and hammers are painted 30 mm wide (0.3 mm on paper), strings 10 mm; the hammers lie 50 mm further right so that they stay clear of the bridge.",
       "Hülle 1,03 x 0,65 x 1,07 m. Zargen, Beine, Stege, Streben und Schlägel sind 30 mm breit gemalt (0,3 mm auf dem Papier), Saiten 10 mm; "
       "die Schlägel liegen 50 mm weiter rechts, damit sie vom Steg frei bleiben."),
      ("All strings are two strokes; pins one band; the handle one stroke; hammer and head one stroke.", "Alle Saiten sind zwei Striche; die Wirbel ein Band; der Griff ein Strich; Schlägel und Kopf ein Strich."),
      ("Cleats, side bridges, hitch pins, pivot bolts, foot scuffs, bass worn strip, corner chip as paper.", "Leisten, Seitenstege, Anhängestifte, Gelenkschrauben, Fussspuren, blanker Streifen am Bassteg, Eckabbruch als Papier.")],
     [("Hollow box of back, four frame members and a soundboard with two open holes; bridges, pin band, two strings, rack, handle; stand of four legs, four bars and four straps; two hammers.",
       "Hohler Kasten aus Boden, vier Rahmenteilen und Decke mit zwei offenen Löchern; Stege, Wirbelband, zwei Saiten, Halter, Griff; Ständer aus vier Beinen, vier Stäben und vier Gurten; zwei Schlägel."),
      ("As the 1:100 drawing; touches stand 5 to 10 mm proud, graphite strings are 10 mm.", "Wie die Zeichnung 1:100; die Tupfer stehen 5 bis 10 mm vor, Graphitsaiten sind 10 mm."),
      ("The handle is a solid bar; the knocked-off corner is only a shorter rail end.", "Der Griff ist ein massiver Stab; die abgestossene Ecke ist nur ein kürzeres Zargenende."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One contour for the box: a paper trapezoid in pencil, on it the frame as four pale sienna washes, the ochre top with one loose full touch, two hole dots, the two bridges as dark strokes, the worn patch as the one paper light, two hammers; under it four sienna strokes for the stand.",
       "Eine Kontur für den Kasten: ein Papiertrapez im Bleistift, darauf der Rahmen als vier helle Sienalavierungen, die Ockerdecke mit einem lockeren vollen Tupfer, "
       "zwei Lochpunkte, die zwei Stege als dunkle Striche, die blanke Stelle als das eine Papierlicht, zwei Schlägel; darunter vier Sienastriche für den Ständer."),
      ("Envelope 1.05 x 0.65 x 1.07 m. Legs and bridges are painted 60 mm wide (0.3 mm on paper), rails 40 mm, hammers 48 mm; the legs stand 60 mm apart so that they do not run together, the hammers lie 55 mm further right.",
       "Hülle 1,05 x 0,65 x 1,07 m. Beine und Stege sind 60 mm breit gemalt (0,3 mm auf dem Papier), Zargen 40 mm, Schlägel 48 mm; "
       "die Beine stehen 60 mm auseinander, damit sie nicht zusammenlaufen, die Schlägel liegen 55 mm weiter rechts."),
      ("Pin blocks are plain bands; rest bars one stroke each; the rack one block; the handle one sepia touch.", "Die Stimmstöcke sind schlichte Bänder; die Auflagestäbe je ein Strich; der Halter ein Klotz; der Griff ein Sepiatupfer."),
      ("Strings, pins, stretchers, rail scuff, corner chip, every pencil detail.", "Saiten, Wirbel, Streben, Scheuerstelle der Zarge, Eckabbruch, jedes Bleistiftdetail.")],
     [("Still hollow: back, four frame members, soundboard with two open holes; two bridges, rack, handle, four legs with two bars and four straps, two hammers, and the touches as bodies.",
       "Weiterhin hohl: Boden, vier Rahmenteile, Decke mit zwei offenen Löchern; zwei Stege, Halter, Griff, vier Beine mit zwei Stäben und vier Gurten, zwei Schlägel und die Tupfer als Körper."),
      ("As the 1:200 drawing; touches stand 15 to 20 mm proud.", "Wie die Zeichnung 1:200; die Tupfer stehen 15 bis 20 mm vor."),
      ("Legs are round bars of 60 mm.", "Die Beine sind Rundstäbe von 60 mm."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the object, two millimetres high: a pale sienna trapezoid in pencil with two dark oblique strokes on a pale ochre field, on two bent sienna strokes; the two hammers a pale double stroke beside the bridge.",
       "Das Zeichen des Gegenstands, zwei Millimeter hoch: ein hellsienafarbenes Trapez im Bleistift mit zwei dunklen schrägen Strichen auf hellem Ockerfeld, "
       "auf zwei gebogenen Sienastrichen; die zwei Schlägel ein heller Doppelstrich neben dem Steg."),
      ("Envelope 1.05 x 0.66 x 1.08 m. Legs and bridges 75 mm wide as in the realistic drawing of this scale, hammers 50 mm; each frame of the stand is one brush line over both legs and the rest bar.",
       "Hülle 1,05 x 0,66 x 1,08 m. Beine und Stege 75 mm breit wie in der realistischen Zeichnung dieses Massstabs, Schlägel 50 mm; "
       "jeder Rahmen des Ständers ist ein Pinselzug über beide Beine und den Auflagestab."),
      ("The box is one mass; the top one field; each frame of the stand one stroke.", "Der Kasten ist eine Masse; die Decke ein Feld; jeder Rahmen des Ständers ein Strich."),
      ("Strings, pins, sound holes, handle, rack, straps, worn strips, every trace of use, every pencil line but the box.", "Saiten, Wirbel, Schalllöcher, Griff, Halter, Gurte, blanke Streifen, jede Gebrauchsspur, jede Bleistiftlinie ausser dem Kasten.")],
     [("Nine bodies: the box, its ochre top, two bridges standing proud as the dark touch, a sienna drop low on the long rail, two bent strokes for the stand, two hammers.",
       "Neun Körper: der Kasten, seine Ockerdecke, zwei vorstehende Stege als dunkler Tupfer, ein Sienatropfen unten an der langen Zarge, zwei gebogene Striche für den Ständer, zwei Schlägel."),
      ("As the 1:500 drawing; the bridges stand 35 mm proud, the drop 30 mm.", "Wie die Zeichnung 1:500; die Stege stehen 35 mm vor, der Tropfen 30 mm."),
      ("Everything is solid.", "Alles ist massiv."),
      ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
