"""☀️ Used solar collector pallet in aquarell at 1:50, 1:100, 1:200 and 1:500: six blue panes on edge in a warm ochre timber cage, thin cool aluminium against thick sawn wood, the fogged pane of the front collector left as bare paper, sienna caps on the short sides. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, n, spline, text, ring, stroke, cut
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-solar-collector-pallet", "floor"
SW, AL, AS, SA, SG, CU, PA = "softwood", "anodised-aluminium", "aluminium-sheet", "selective-absorber", "solar-glass", "copper", "polyamide"
INK = {"wood": (SW, "yellow-ochre-pale", .92), "wood2": (SW, "yellow-ochre", .7), "grey": (SW, "neutral-tint", .5), "nail": (SW, "sepia", .5),
       "alu": (AL, "neutral-tint-pale", .85), "cool": (AL, "shadow-blue", .75), "bare": (AL, "paper", .95), "sheet": (AS, "neutral-tint-pale", .8),
       "glass": (SA, "ultramarine-pale", .95), "deep": (SA, "ultramarine", .66), "dirt": (SG, "neutral-tint", .5), "fog": (SG, "paper", .95),
       "stub": (CU, "burnt-sienna-pale", .9), "cap": (CU, "burnt-sienna", .7), "black": (PA, "neutral-tint", .55)}
NOTES = text("Six used flat-plate collectors on edge in a timber transport frame, painted wet: the panes are pale ultramarine washes with a few drawn risers, one slim deep reflection and the full pigment pooled low on the right, the aluminium frames a thin cool grey line round them, the cage thick ochre brush strokes with a full ochre touch on the shadow side. The fogged corner of the front pane is left as bare paper, the soldered copper caps are sienna dots on the short sides.",
             "Sechs gebrauchte Flachkollektoren hochkant im Transportgestell aus Holz, nass gemalt: die Scheiben sind helle Ultramarinlavierungen mit einigen gezeichneten Steigrohren, einem schmalen tiefen Reflex und dem vollen Pigment unten rechts,"
             " die Aluminiumrahmen eine dünne kühle graue Linie darum, das Gestell dicke Pinselstriche in Ocker mit einem vollen Ockertupfer auf der Schattenseite. Die beschlagene Ecke der vorderen Scheibe bleibt blankes Papier, die gelöteten Kupferkappen sind Sienapunkte an den Schmalseiten.")


def quad(a0, a1, b0, b1, bow=(0, 0, 0, 0), at=.5):
    """▱ A hand-bowed wash with four lifted corners: how far the bottom, right, top and left edges sway, and where along the edge."""
    m, h = a0 + (a1 - a0) * at, b0 + (b1 - b0) * (1 - at)
    return [(a0, b0, K), (m, b0 + bow[0]), (a1, b0, K), (a1 + bow[1], h), (a1, b1, K), (m, b1 + bow[2]), (a0, b1, K), (a0 + bow[3], h)]


def smooth(points, steps=4):
    """🌊 The closed brush contour as a polygon for the model; `K` points stay corners."""
    out, count = [], len(points)
    for i in range(count):
        a, b, c, d = (points[(i + k) % count] for k in (-1, 0, 1, 2))
        out.append(b[:2])
        if len(b) > 2 and len(c) > 2: continue
        a, d = b if len(b) > 2 else a, c if len(c) > 2 else d
        for k in range(1, steps):
            t = k / steps
            out.append(tuple(.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in (0, 1)))
    return out


def lifted(points):
    """🖌️ Lifts the brush at every acute tip of a slim touch, so that it runs out in a point instead of a club."""
    out, count = [], len(points)
    for i, q in enumerate(points):
        a, b = points[i - 1], points[(i + 1) % count]
        bend = abs((math.degrees(math.atan2(a[1] - q[1], a[0] - q[0]) - math.atan2(b[1] - q[1], b[0] - q[0])) + 180) % 360 - 180)
        out.append((q[0], q[1], K) if bend < 75 else q)
    return out


def carry(p, view, bone, lo, hi):
    """🧭 How a paper point of a view (elevation x, y; front z, y; plan x, z) and its depth range (z; x; y) read in the frame of a lying (`frame`) or an upright bone: point map, sweep axis, range."""
    ox, oy, _ = p.s.bones[bone]["frame"]["o"]
    if bone in ("frame", ROOT):
        return {E_: (lambda a, b: (a, b), "w", lo, hi), F_: (lambda a, b: (b, a), "u", lo, hi), P_: (lambda a, b: (a, b), "v", lo, hi)}[view]
    return {E_: (lambda a, b: (b - oy, ox - a), "w", lo, hi), F_: (lambda a, b: (b - oy, a), "v", ox - hi, ox - lo), P_: (lambda a, b: (ox - a, b), "u", lo - oy, hi - oy)}[view]


def lay(p, view, id, bone, ink, outline, lo, hi, role="body", up=0.0, model=False, more=(), into=None):
    """🖌️ One wash drawn on the paper of a view and swept through its true depth, so that it turns with its collector; `more` adds further touches (or holes) of the same brush load, `model` cuts the same outline as a body, `into` paints it in another view instead of its own."""
    material, swatch, tone = INK[ink]
    place, sweep, z0, z1 = carry(p, view, bone, lo, hi)
    paper = into or view
    d = "".join(spline([place(q[0], q[1]) for q in ring_], True, {i for i, q in enumerate(ring_) if len(q) > 2}) for ring_ in (outline, *more))
    depth = {E_: -lo, F_: hi, P_: hi}[view] if into is None else {P_: .9, F_: hi, E_: -lo}[into]
    p.s._add(paper, {"id": id, "bone": bone, "role": role, "z": round(5 + depth + up, 4), "filled": True, "tone": tone, "swatch": swatch, "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": sweep, "z0": n(z0), "z1": n(z1)}})
    if model:
        body(p, view, id, bone, ink, outline, lo, hi, role, more)


def body(p, view, id, bone, ink, outline, lo, hi, role="body", holes=(), **extra):
    """✂️ A body of the model cut from a hand-drawn outline of a view between two world depths."""
    material, swatch, tone = INK[ink]
    place, sweep, z0, z1 = carry(p, view, bone, lo, hi)
    swap = (lambda q: (q[1], q[0])) if sweep == "v" else (lambda q: q)
    p.add(cut(id, bone, material, swatch, [swap(place(*q)) for q in smooth(outline)], {"w": "xy", "u": "yz", "v": "zx"}[sweep], z0, z1, role=role, tone=tone, holes=[[[round(c, 5) for c in swap(place(*q))] for q in smooth(hole)] for hole in holes] or None, **extra))


def touch(p, view, id, bone, ink, outline, lo, hi, more=(), up=0.0, model=True, **extra):
    """🌘 A second touch: a wash without a line; every separate patch is a thin proud body of its own in the model."""
    outline, more = lifted(outline), tuple(lifted(patch) for patch in more)
    lay(p, view, id, bone, ink, outline, lo, hi, role="texture", up=up, more=more, **extra)
    if model:
        for k, patch in enumerate((outline, *more)):
            body(p, view, id if k == 0 else f"{id}-{k + 1}", bone, ink, patch, lo, hi, role="texture")


def line(p, view, id, bone, points, lo, hi, mm=.14, model=None, into=None, up=.001):
    """✏️ An open pencil stroke at its true depth; `model` gives it a graphite stroke of that radius in the model."""
    proud = 0 if into is None else .0065
    place, sweep, z0, z1 = carry(p, view, bone, lo + proud, hi + proud)
    depth = {E_: -lo, F_: hi, P_: hi}[view] if into is None else .9
    p.s._add(into or view, {"id": id, "bone": bone, "role": "detail", "z": round(5 + depth + up, 4), "filled": False, "tone": .35, "swatch": "graphite", "penMm": mm, "kind": "path", "d": spline([place(*q) for q in (*points, *((a + .002, b + .002) for a, b in points[::-1]))], False, {len(points) - 1, len(points)}), "solid": {"kind": "extruded", "sweep": sweep, "z0": n(z0), "z1": n(z1)}})
    if model:
        at = {E_: lambda q: (q[0], q[1], lo), F_: lambda q: (hi, q[1], q[0]), P_: lambda q: (q[0], hi, q[1])}[view]
        p.add(stroke(id, bone, INK["wood"][0] if bone == "frame" else AL, "graphite", p.local(bone, at(points[0])), p.local(bone, at(points[-1])), model, model, role="detail", tone=.35))


def tilt(p, id):
    """🔁 The front wash of a pane also in the plan, where it shows once the collector lies on the roof; at rest it hides under the upper edge of its frame. It lies 3.5 mm before the frame, a touch 1.3 mm before its pane, or the frame covers it."""
    shape = next(q for q in p.s.views[F_] if q["id"] == id)
    front = -.0935 if id.endswith("-pane") else -.0948
    p.s._add(P_, dict(shape, z=round(5.9 + shape["z"] / 100, 4), solid=dict(shape["solid"], z0=round(front, 5), z1=round(front + .0008, 5))))


def stubs(p, tag, bone, x, ys, z0, z1, z2, r, R, reps=1, core="stub"):
    """🔶 The capped copper stubs of one collector (or of the pack) in the model: a pale stub and a sienna cap at each corner of the short sides."""
    more = {"repeat": {"count": reps, "translation": [0, -.09, 0]}} if reps > 1 else {}
    for side, s in (("near", -1), ("far", 1)):
        for level, y in ys:
            if z1 > z0: p.add(stroke(f"{tag}-stub-{level}-{side}", bone, CU, INK[core][1], p.local(bone, (x, y, s * z0)), p.local(bone, (x, y, s * z1)), r, r, tone=INK[core][2], **more))
            p.add(stroke(f"{tag}-cap-{level}-{side}", bone, CU, INK["cap"][1], p.local(bone, (x, y, s * (z1 + R * .3))), p.local(bone, (x, y, s * (z2 - R))), R, R, role="texture", tone=INK["cap"][2], **more))


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.1, 0.0), (.25, .008), (.7, 0.0), (1.0, .006), (1.04, -.02), (.5, -.03), (-.08, -.025)])
    s.ground(F_, "ground", ROOT, [(-1.22, 0.0), (-.4, .008), (.5, 0.0), (1.24, .006), (1.28, -.02), (.2, -.03), (-1.2, -.025)])
    s.ground(P_, "ground", ROOT, [(.12, -1.16), (.5, -1.18), (.9, -1.15), (.91, -.3), (.9, .8), (1.0, .7), (1.03, -.4), (1.0, -1.22), (.7, -1.26), (.25, -1.24)])
    wood50(p)
    pack50(p)
    loose50(p, "b", "collector-b", .52, (.003, -.004, -.003, .003), (-.002, .004, .003, -.003))
    loose50(p, "a", "collector-a", .65, (-.003, .004, .004, -.004), (.003, -.004, -.004, .003))
    fog50(p)


def wood50(p):
    lay(p, E_, "bearer-near", "frame", "wood", quad(0.0, .86, 0.0, .1, (.002, .003, -.004, -.002), .4), -.9, -.8)
    for tag, z, bow in (("near", -.85, (.002, .003, -.002, -.003)), ("mid", 0.0, (-.001, .002, .003, -.002)), ("far", .85, (.002, -.003, -.003, .002))):
        lay(p, F_, f"bearer-{tag}", "frame", "wood", quad(z - .05, z + .05, 0.0, .1, bow), 0.0, .86, model=True)
        lay(p, P_, f"bearer-{tag}", "frame", "wood", quad(0.0, .86, z - .05, z + .05, bow), 0.0, .1)
    touch(p, E_, "bearer-shade", "frame", "wood2", [(.3, .012), (.6, .008), (.848, .01, K), (.85, .05), (.846, .078), (.72, .05), (.5, .034)], -.905, -.899)
    touch(p, F_, "bearer-ends", "frame", "wood2", [(-.842, .008), (-.81, .009, K), (-.808, .05), (-.812, .085), (-.826, .05)], .859, .865, more=([(.0, .01), (.04, .008, K), (.043, .05), (.038, .078), (.025, .04)], [(.862, .012), (.892, .008, K), (.893, .055), (.888, .088), (.874, .046)]))
    line(p, F_, "bearer-ring-near", "frame", [(-.888, .02), (-.868, .062), (-.832, .078)], .86, .866, model=.003)
    line(p, F_, "bearer-ring-far", "frame", [(.812, .03), (.834, .07), (.872, .08)], .86, .866, model=.003)
    line(p, E_, "bearer-grain", "frame", [(.04, .064), (.3, .07), (.6, .062)], -.905, -.9, model=.003)
    for tag, a, b, bow in (("back", .02, .08, (0, -.002, .002, .002)), ("front", .78, .84, (0, .002, -.002, -.002))):
        lay(p, E_, f"sole-{tag}", "frame", "wood", quad(a, b, .1, .14, bow), -1.13, 1.13)
        lay(p, P_, f"sole-{tag}", "frame", "wood", quad(a, b, -1.13, 1.13, (0, bow[1] * 2, 0, bow[3] * 2), .4), .1, .14, model=tag == "back")
        lay(p, E_, f"post-{tag}-near", "frame", "wood", quad(a, b, .14, 1.04, (0, bow[1] * 2, 0, bow[1] * 1.5), .45), -1.13, -1.07, model=True)
        body(p, E_, f"post-{tag}-far", "frame", "wood", quad(a, b, .14, 1.04, (0, -bow[1] * 2, 0, bow[3] * 1.5), .6), 1.07, 1.13)
    lay(p, F_, "sole-front", "frame", "wood", quad(-1.13, 1.13, .1, .14, (.002, .002, -.003, -.002), .42), .78, .84, model=True)
    lay(p, F_, "post-front-near", "frame", "wood", quad(-1.13, -1.07, .14, 1.04, (0, .004, 0, .003), .45), .78, .84)
    lay(p, F_, "post-front-far", "frame", "wood", quad(1.07, 1.13, .14, 1.04, (0, -.003, 0, -.004), .55), .78, .84)
    touch(p, F_, "post-front-shade", "frame", "wood2", [(1.1, .15), (1.123, .148, K), (1.126, .5), (1.122, .9), (1.112, .7), (1.106, .36)], .839, .845, more=([(-1.098, .15), (-1.077, .148, K), (-1.073, .42), (-1.077, .72), (-1.088, .48)],))
    touch(p, E_, "post-near-shade", "frame", "wood2", [(.81, .15), (.833, .148, K), (.836, .52), (.832, .94), (.822, .62)], -1.135, -1.129, more=([(.053, .3), (.073, .3, K), (.075, .7), (.072, 1.0), (.063, .7)],))
    body(p, E_, "post-far-touch", "frame", "wood2", lifted([(.8, .3), (.833, .298, K), (.836, .6), (.832, .9), (.82, .6)]), 1.129, 1.135, role="texture")
    body(p, E_, "top-rail-far-touch", "frame", "wood2", lifted([(.3, 1.05), (.6, 1.047), (.832, 1.048, K), (.834, 1.084), (.6, 1.068)]), 1.129, 1.135, role="texture")
    lay(p, E_, "top-rail-near", "frame", "wood", quad(.02, .84, 1.04, 1.1, (.003, .002, -.003, -.002), .55), -1.13, -1.07, up=.001, model=True)
    body(p, E_, "top-rail-far", "frame", "wood", quad(.02, .84, 1.04, 1.1, (-.002, .002, .003, -.002), .4), 1.07, 1.13)
    touch(p, E_, "top-rail-shade", "frame", "wood2", [(.36, 1.05), (.6, 1.047), (.832, 1.048, K), (.834, 1.086), (.7, 1.07), (.5, 1.064)], -1.135, -1.129)
    for tag, a, b, bow in (("near", -1.13, -1.07, .003), ("far", 1.07, 1.13, -.003)):
        lay(p, F_, f"top-rail-{tag}", "frame", "wood", quad(a, b, 1.04, 1.1, (.001, .002, -.002, -.001)), .02, .8405)
        lay(p, P_, f"top-rail-{tag}", "frame", "wood", quad(.02, .84, a, b, (bow, .002, bow * .8, -.002), .45), 1.04, 1.1)
    touch(p, P_, "top-rail-top", "frame", "wood2", [(.4, -1.124), (.7, -1.126), (.833, -1.123, K), (.834, -1.085), (.74, -1.1), (.55, -1.108)], 1.099, 1.105, more=([(.46, 1.077), (.72, 1.074), (.833, 1.077, K), (.832, 1.112), (.7, 1.096)],))
    touch(p, F_, "top-rail-ends", "frame", "wood2", [(-1.1, 1.047), (-1.077, 1.046, K), (-1.074, 1.07), (-1.077, 1.09), (-1.086, 1.066)], .84, .846, more=([(1.1, 1.046), (1.123, 1.047, K), (1.126, 1.07), (1.122, 1.092), (1.112, 1.066)],))
    for tag, a, b, bow in (("back", .08, .12, .003), ("front", .74, .78, -.003)):
        lay(p, E_, f"fence-{tag}", "frame", "wood", quad(a, b, .78, .86, (0, .002, 0, -.002)), -1.13, 1.13, up=-.002)
        lay(p, P_, f"fence-{tag}", "frame", "wood", quad(a, b, -1.13, 1.13, (0, bow, 0, bow * 1.3), .55), .78, .86)
    body(p, F_, "fence-back", "frame", "wood", quad(-1.13, 1.13, .78, .86, (.003, 0, .004, 0), .4), .08, .12)
    lay(p, F_, "fence-paper", "frame", "bare", quad(-1.13, 1.13, .78, .86, (.005, 0, -.004, 0), .56), .742, .778, role="texture")
    lay(p, F_, "fence-front", "frame", "wood", quad(-1.13, 1.13, .78, .86, (.005, 0, -.004, 0), .56), .74, .78, model=True)
    touch(p, F_, "fence-shade", "frame", "wood2", [(.02, .797), (.4, .789), (.8, .793), (1.12, .786, K), (1.123, .82), (1.118, .85), (.9, .822), (.5, .812), (.2, .806)], .779, .786, more=([(-1.12, .788), (-.86, .787), (-.62, .795), (-.85, .803), (-1.11, .81)],))
    touch(p, F_, "fence-grey", "frame", "grey", [(-.5, .84), (-.3, .848), (-.06, .845), (-.2, .834), (-.4, .831)], .779, .785)
    line(p, F_, "fence-grain", "frame", [(-1.0, .834), (-.5, .823), (.05, .832), (.56, .826)], .78, .787, model=.003)
    line(p, F_, "fence-check", "frame", [(.62, .842), (.8, .836), (1.0, .841)], .78, .787, model=.003)
    lay(p, F_, "fence-nails", "frame", "nail", ring(-1.106, .838, [.008, .007, .009, .007, .008]), .78, .788, role="texture", more=(ring(-1.094, .8, [.007, .009, .007, .008, .008]), ring(1.094, .838, [.008, .008, .007, .009, .007]), ring(1.108, .802, [.007, .008, .009, .007, .008])))
    lay(p, E_, "brace-paper", "frame", "bare", [(.02, .14, K), (.02, .24, K), (.42, .682), (.84, 1.04, K), (.84, .94, K), (.45, .604)], -1.149, -1.131, role="texture", up=-.002)
    lay(p, E_, "brace-near", "frame", "wood", [(.02, .14, K), (.02, .24, K), (.42, .682), (.84, 1.04, K), (.84, .94, K), (.45, .604)], -1.15, -1.13, model=True)
    body(p, E_, "brace-far", "frame", "wood", [(.02, .14, K), (.02, .24, K), (.44, .698), (.84, 1.04, K), (.84, .94, K), (.42, .584)], 1.13, 1.15)
    touch(p, E_, "brace-shade", "frame", "wood2", [(.2, .35), (.45, .618), (.7, .834), (.832, .944, K), (.834, .985), (.66, .838), (.42, .628)], -1.155, -1.149)
    line(p, E_, "brace-grain", "frame", [(.06, .238), (.3, .5), (.6, .794)], -1.155, -1.15, model=.003)
    lay(p, E_, "brace-nails", "frame", "nail", ring(.044, .2, [.008, .007, .009, .007, .008]), -1.156, -1.15, role="texture", more=(ring(.058, .234, [.007, .008, .007, .009, .007]), ring(.806, .955, [.008, .007, .008, .009, .007]), ring(.818, .99, [.007, .009, .007, .008, .008])))
    for tag, a, b in (("near", -1.15, -1.13), ("far", 1.13, 1.15)):
        lay(p, F_, f"brace-{tag}", "frame", "wood2", quad(a, b, .14, 1.04, (0, .001, 0, .001)), .02, .84, role="texture")
        lay(p, P_, f"brace-{tag}", "frame", "wood2", quad(.02, .84, a, b, (.001, 0, .001, 0)), .14, 1.04, role="texture")


def pack50(p):
    lay(p, E_, "stack", "stack", "alu", quad(.12, .48, .1, 1.25, (.002, .004, -.003, -.004), .45), -1.025, 1.025)
    for k, x, y0, y1 in ((1, .21, .13, 1.2), (2, .3, .18, 1.235), (3, .39, .115, 1.17)):
        line(p, E_, f"stack-joint-{k}", "stack", [(x, y0), (x + .003, .6), (x - .001, y1)], -1.03, -1.025)
        line(p, P_, f"stack-joint-{k}", "stack", [(x, -1.0 + .03 * k), (x - .003, .1), (x + .001, .92 + .02 * k)], 1.25, 1.256)
    lay(p, P_, "stack", "stack", "alu", quad(.12, .48, -1.025, 1.025, (-.002, .004, .002, .004), .42), .1, 1.25)
    body(p, F_, "stack", "stack", "alu", quad(-1.025, 1.025, .1, 1.25, (.002, -.003, -.003, .003), .45), .1225, .2075, repeat={"count": 4, "translation": [0, -.09, 0]})
    touch(p, E_, "stack-shade", "stack", "cool", [(.43, .12), (.47, .115, K), (.474, .6), (.47, 1.12), (.452, .8), (.436, .42)], -1.031, -1.025, more=([(.262, .42), (.292, .4), (.294, .8), (.288, 1.18), (.274, .8)], [(.172, .16), (.203, .15), (.202, .5), (.196, .74), (.182, .46)]))
    touch(p, P_, "stack-top", "stack", "cool", [(.43, -1.012), (.471, -1.015, K), (.474, -.3), (.47, .5), (.452, .1), (.44, -.5)], 1.249, 1.255, more=([(.27, -1.0), (.293, -1.01), (.292, -.4), (.285, .1), (.276, -.5)],))
    outline, pane = quad(-1.025, 1.025, .1, 1.25, (.002, -.003, -.003, .003), .45), quad(-1.0, 1.0, .125, 1.225, (.003, .002, -.002, -.003), .4)
    lay(p, F_, "stack-paper", "stack", "bare", outline, .44, .45, role="texture")
    lay(p, F_, "stack", "stack", "alu", outline, .12, .48, more=(pane,))
    body(p, F_, "stack-back-rim", "stack", "alu", outline, .1195, .1225, holes=(pane,))
    body(p, F_, "stack-back-touch", "stack", "cool", lifted([(-.985, .14, K), (-.4, .138), (.1, .15), (-.5, .22), (-.8, .4), (-.93, .72), (-.985, 1.0)]), .1195, .1235, role="texture")
    lay(p, F_, "stack-pane", "stack", "glass", pane, .47, .476, role="texture", model=True)
    touch(p, F_, "stack-pane-deep", "stack", "deep", [(.38, .14), (.7, .137), (.982, .14, K), (.985, .42), (.968, .75), (.93, .44), (.78, .24), (.55, .175)], .4755, .479)
    touch(p, F_, "stack-reflection", "stack", "deep", [(-.62, 1.16), (-.57, .84), (-.45, .52), (-.24, .25), (-.38, .54), (-.51, .86)], .4755, .479)
    lay(p, E_, "stack-caps", "stack", "cap", ring(.165, .15, [.014, .013, .015, .013, .014, .013]), -1.06, 1.06, role="texture", more=tuple(ring(x, y, [.013, .015, .013, .014, .014, .013]) for x, y in ((.255, .15), (.345, .15), (.435, .15), (.165, 1.2), (.255, 1.2), (.345, 1.2), (.435, 1.2))))
    lay(p, F_, "stack-caps", "stack", "cap", quad(1.024, 1.06, .136, .164, (0, .001, 0, 0)), .421, .449, role="texture", more=(quad(1.024, 1.06, 1.186, 1.214), quad(-1.06, -1.024, .136, .164), quad(-1.06, -1.024, 1.186, 1.214)))
    lay(p, P_, "stack-caps", "stack", "cap", quad(.151, .179, 1.024, 1.06, (0, .001, 0, 0)), 1.186, 1.214, role="texture", more=tuple(quad(x - .014, x + .014, a, b) for x, a, b in ((.255, 1.024, 1.06), (.345, 1.024, 1.06), (.435, 1.024, 1.06), (.165, -1.06, -1.024), (.255, -1.06, -1.024), (.345, -1.06, -1.024), (.435, -1.06, -1.024))))
    stubs(p, "stack", "stack", .165, (("low", .15), ("high", 1.2)), 1.02, 1.036, 1.06, .011, .014, reps=4)


def loose50(p, tag, bone, x, bow, inner):
    """🪟 One loose collector: the swaying aluminium ring, the pane with its risers, reflection and pool, the dirt along the lower edge, two rails with black caps behind it and four capped stubs."""
    c = f"collector-{tag}"
    outline, pane = quad(-1.025, 1.025, .1, 1.25, bow, .45), quad(-1.0, 1.0, .125, 1.225, inner, .58)
    lay(p, E_, c, bone, "alu", quad(x, x + .09, .1, 1.25, (0, bow[1] * .6, 0, bow[3] * .5), .4), -1.025, 1.025)
    lay(p, P_, c, bone, "alu", quad(x, x + .09, -1.025, 1.025, (0, bow[1] * .7, 0, bow[1] * .5), .55), .1, 1.25)
    lay(p, F_, f"{c}-paper", bone, "bare", outline, x + .06, x + .07, role="texture")
    lay(p, F_, f"{c}-paper-2", bone, "bare", outline, x + .061, x + .071, role="texture")
    lay(p, F_, c, bone, "alu", outline, x, x + .09, more=(pane,), model=True)
    body(p, F_, f"{c}-back", bone, "sheet", quad(-1.002, 1.002, .123, 1.227), x + .004, x + .01)
    lay(p, F_, f"{c}-pane", bone, "glass", pane, x + .078, x + .086, role="texture", model=True)
    lay(p, F_, f"{c}-pane-ground", bone, "bare", pane, x + .0885, x + .0912, role="texture", into=P_)
    lay(p, F_, f"{c}-pane-ground-2", bone, "bare", pane, x + .0886, x + .0914, role="texture", into=P_)
    tilt(p, f"{c}-pane")
    pool = {"a": [(.44, .172), (.7, .165), (.984, .168, K), (.988, .46), (.976, .73), (.94, .47), (.82, .29), (.62, .205)], "b": [(.3, .176), (.66, .168), (.985, .17, K), (.986, .4), (.972, .62), (.925, .4), (.77, .25), (.52, .2)]}[tag]
    flash = {"a": [(.13, 1.17), (.17, .92), (.29, .6), (.5, .3), (.37, .62), (.235, .94)], "b": [(-.5, 1.18), (-.46, .9), (-.35, .56), (-.15, .27), (-.28, .59), (-.4, .92)]}[tag]
    grime = {"a": [(-.99, .133, K), (-.3, .129), (.4, .134), (.99, .13, K), (.985, .162), (.6, .156), (.1, .168), (-.4, .157), (-.985, .166)], "b": [(-.99, .132, K), (.0, .13), (.99, .133, K), (.986, .16), (.3, .169), (-.4, .158), (-.985, .162)]}[tag]
    for name, ink, shape in (("pool", "deep", pool), ("reflection", "deep", flash), ("dirt", "dirt", grime)):
        touch(p, F_, f"{c}-{name}", bone, ink, shape, x + .0855, x + .0885)
        tilt(p, f"{c}-{name}")
    for k, (z, y0, y1) in enumerate({"a": ((-.76, .62, 1.2), (-.47, .52, 1.17), (-.16, .4, 1.205), (.64, .5, 1.18)), "b": ((-.8, .3, 1.18), (.12, .4, 1.2), (.42, .46, 1.16), (.72, .52, 1.2))}[tag]):
        for paper in (None, P_):
            line(p, F_, f"{c}-riser-{k}", bone, [(z, y0), (z + .005, (y0 + y1) / 2), (z - .002, y1)], x + .086, x + .0885, model=None if paper else .003, into=paper, up=.001)
    touch(p, F_, f"{c}-lip", bone, "cool", [(1.005, .2), (1.021, .16), (1.022, .6), (1.02, 1.02), (1.007, .7)], x + .0895, x + .0935, more=([(.1, .104), (.6, .103), (1.0, .106), (.6, .12), (.3, .117)],))
    touch(p, E_, f"{c}-shade", bone, "cool", [(x + .052, .12), (x + .082, .115, K), (x + .084, .6), (x + .081, 1.16), (x + .068, .8), (x + .058, .4)], -1.031, -1.025)
    touch(p, P_, f"{c}-top", bone, "cool", [(x + .052, -1.01), (x + .082, -1.014, K), (x + .084, -.2), (x + .08, .56), (x + .066, .1), (x + .058, -.5)], 1.249, 1.255)
    lay(p, E_, f"plate-{tag}", bone, "bare", quad(x + .018, x + .05, .9, .97, (.001, .001, -.001, 0)), -1.032, -1.026, role="texture", model=True)
    lay(p, E_, f"rail-{tag}", bone, "alu", quad(x - .04, x, .108, 1.242, (0, .001, 0, -.002)), -.62, .62, role="texture")
    lay(p, E_, f"rail-caps-{tag}", bone, "black", quad(x - .04, x, .1, .116), -.62, .62, role="texture", more=(quad(x - .04, x, 1.234, 1.25),), up=.001)
    lay(p, P_, f"rail-{tag}", bone, "black", quad(x - .04, x, -.62, -.58, (.001, 0, -.001, 0)), .1, 1.25, role="texture", more=(quad(x - .04, x, .58, .62, (-.001, 0, .001, 0)),))
    for side, z in (("near", -.6), ("far", .6)):
        body(p, P_, f"rail-{tag}-{side}", bone, "alu", quad(x - .04, x, z - .02, z + .02), .108, 1.242)
        body(p, P_, f"rail-cap-{tag}-{side}-low", bone, "black", quad(x - .04, x, z - .02, z + .02), .1, .11, role="texture")
        body(p, P_, f"rail-cap-{tag}-{side}-high", bone, "black", quad(x - .04, x, z - .02, z + .02), 1.24, 1.25, role="texture")
    lay(p, E_, f"{c}-caps", bone, "cap", ring(x + .045, .15, [.014, .013, .015, .013, .014, .013]), -1.06, 1.06, role="texture", more=(ring(x + .045, 1.2, [.013, .015, .013, .014, .014, .013]),))
    lay(p, F_, f"{c}-caps", bone, "cap", quad(1.024, 1.06, .136, .164, (0, .001, 0, 0)), x + .031, x + .059, role="texture", more=(quad(1.024, 1.06, 1.186, 1.214), quad(-1.06, -1.024, .136, .164), quad(-1.06, -1.024, 1.186, 1.214)))
    lay(p, P_, f"{c}-caps", bone, "cap", quad(x + .031, x + .059, 1.024, 1.06, (0, .001, 0, 0)), 1.186, 1.214, role="texture", more=(quad(x + .031, x + .059, -1.06, -1.024),))
    stubs(p, c, bone, x + .045, (("low", .15), ("high", 1.2)), 1.02, 1.036, 1.06, .011, .014)


def fog50(p):
    veil = [(-.975, .172, K), (-.5, .176), (-.04, .173), (.16, .205), (.27, .27), (.22, .345), (.05, .355), (-.1, .44), (-.33, .47), (-.44, .555), (-.66, .53), (-.8, .545), (-.976, .43, K), (-.98, .3)]
    touch(p, F_, "fog", "collector-a", "fog", veil, .7365, .739)
    tilt(p, "fog")
    for paper in (None, P_):
        line(p, F_, "fog-edge", "collector-a", [(-.42, .54), (-.32, .462), (-.1, .432), (.04, .35), (.2, .345), (.262, .28)], .736, .7395, model=None, into=paper, up=.002)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.13, 0.0), (.4, .012), (1.03, 0.0), (1.08, -.035), (.45, -.05), (-.11, -.04)])
    s.ground(F_, "ground", ROOT, [(-1.24, 0.0), (-.2, .012), (1.26, 0.0), (1.32, -.035), (.2, -.05), (-1.22, -.04)])
    s.ground(P_, "ground", ROOT, [(.16, -1.16), (.88, -1.15), (.92, -.2), (.9, .7), (1.04, .5), (1.07, -.5), (1.02, -1.25), (.6, -1.3)])
    lay(p, E_, "bearers", "frame", "wood", quad(0.0, .86, 0.0, .1, (.003, .004, -.005, -.003), .42), -.9, .9)
    lay(p, F_, "bearers", "frame", "wood", quad(-.9, -.8, 0.0, .1, (.002, .003, -.002, -.002)), 0.0, .86, more=(quad(-.05, .05, 0.0, .1, (-.001, .003, .002, -.003)), quad(.8, .9, 0.0, .1, (.002, -.002, -.003, .003))))
    lay(p, P_, "bearers", "frame", "wood", quad(0.0, .86, -.9, -.8, (.003, 0, -.003, 0)), 0.0, .1, more=(quad(0.0, .86, -.05, .05, (-.002, 0, .003, 0)), quad(0.0, .86, .8, .9, (.003, 0, -.002, 0))))
    for tag, z, bow in (("near", -.85, (.002, .003, -.002, -.002)), ("mid", 0.0, (-.001, .003, .002, -.003)), ("far", .85, (.002, -.002, -.003, .003))):
        body(p, F_, f"bearer-{tag}", "frame", "wood", quad(z - .05, z + .05, 0.0, .1, bow), 0.0, .86)
    touch(p, E_, "bearer-shade", "frame", "wood2", [(.34, .014), (.84, .012, K), (.846, .075), (.68, .05)], -.908, -.899)
    touch(p, F_, "bearer-ends", "frame", "wood2", [(-.84, .012), (-.808, .012, K), (-.806, .084), (-.826, .05)], .859, .868, more=([(.005, .012), (.042, .012, K), (.044, .08), (.022, .045)], [(.858, .012), (.892, .012, K), (.894, .086), (.872, .05)]))
    portal = [(.02, .1, K), (.018, .6), (.02, 1.1, K), (.4, 1.103), (.84, 1.1, K), (.843, .55), (.84, .1, K), (.78, .1, K), (.777, .6), (.78, 1.04, K), (.45, 1.036), (.08, 1.04, K), (.083, .5), (.08, .1, K)]
    lay(p, E_, "cage-end", "frame", "wood", portal, -1.13, -1.07)
    body(p, E_, "cage-end-near", "frame", "wood", portal, -1.13, -1.07)
    body(p, E_, "cage-end-far", "frame", "wood", [(.02, .1, K), (.022, .5), (.02, 1.1, K), (.5, 1.097), (.84, 1.1, K), (.838, .65), (.84, .1, K), (.78, .1, K), (.782, .5), (.78, 1.04, K), (.4, 1.043), (.08, 1.04, K), (.077, .6), (.08, .1, K)], 1.07, 1.13)
    body(p, E_, "cage-far-touch", "frame", "wood2", lifted([(.8, .13), (.832, .128, K), (.834, .5), (.83, .88), (.814, .5)]), 1.129, 1.138, role="texture")
    touch(p, E_, "cage-shade", "frame", "wood2", [(.803, .115), (.832, .112, K), (.835, .6), (.831, .96), (.814, .6)], -1.138, -1.129, more=([(.46, 1.049), (.83, 1.048, K), (.832, 1.086), (.66, 1.07)],))
    lay(p, E_, "brace-paper", "frame", "bare", [(.02, .14, K), (.02, .24, K), (.4, .668), (.84, 1.04, K), (.84, .94, K), (.46, .61)], -1.149, -1.131, role="texture", up=-.002)
    lay(p, E_, "brace", "frame", "wood", [(.02, .14, K), (.02, .24, K), (.4, .668), (.84, 1.04, K), (.84, .94, K), (.46, .61)], -1.15, -1.13)
    body(p, E_, "brace-near", "frame", "wood", [(.02, .14, K), (.02, .24, K), (.4, .668), (.84, 1.04, K), (.84, .94, K), (.46, .61)], -1.15, -1.13)
    body(p, E_, "brace-far", "frame", "wood", [(.02, .14, K), (.02, .24, K), (.44, .7), (.84, 1.04, K), (.84, .94, K), (.42, .586)], 1.13, 1.15)
    touch(p, E_, "brace-shade", "frame", "wood2", [(.24, .4), (.48, .643), (.828, .948, K), (.83, 1.0), (.6, .8)], -1.158, -1.149)
    posts = [(-1.15, .1, K), (-1.146, .6), (-1.15, 1.04, K), (-1.13, 1.1, K), (-1.07, 1.1, K), (-1.073, .6), (-1.07, .145, K), (0.0, .148), (1.07, .145, K), (1.074, .6), (1.07, 1.1, K), (1.13, 1.1, K), (1.15, 1.04, K), (1.147, .5), (1.15, .1, K), (.2, .098)]
    lay(p, F_, "cage-front", "frame", "wood", posts, .78, .84)
    body(p, F_, "sole-front", "frame", "wood", quad(-1.08, 1.08, .1, .143, (.002, 0, -.003, 0), .4), .78, .84)
    body(p, F_, "sole-back", "frame", "wood", quad(-1.08, 1.08, .1, .143, (-.002, 0, .003, 0), .6), .02, .08)
    touch(p, F_, "cage-front-shade", "frame", "wood2", [(1.1, .16), (1.138, .155, K), (1.141, .6), (1.134, .92), (1.118, .55)], .839, .848, more=([(-1.104, .17), (-1.078, .165, K), (-1.077, .5), (-1.081, .74), (-1.094, .46)],))
    rails = (("back", .02, .12, .004), ("front", .74, .84, -.004))
    for tag, a, b, bow in rails:
        lay(p, P_, f"cage-{tag}", "frame", "wood", quad(a, b, -1.13, 1.13, (0, bow, 0, bow * .8), .45), .1, .86)
    for tag, a, b, bow in (("near", -1.15, -1.07, .004), ("far", 1.07, 1.15, -.004)):
        lay(p, P_, f"cage-{tag}", "frame", "wood", quad(.02, .84, a, b, (bow, 0, bow * .7, 0), .55), .1, 1.1)
    touch(p, P_, "cage-top", "frame", "wood2", [(.44, -1.125), (.83, -1.125, K), (.832, -1.082), (.64, -1.104)], 1.099, 1.108, more=([(.5, 1.076), (.83, 1.076, K), (.828, 1.122), (.68, 1.098)],))
    body(p, F_, "fence-back", "frame", "wood", quad(-1.13, 1.13, .78, .86, (.004, 0, .005, 0), .4), .08, .12)
    fence = quad(-1.13, 1.13, .78, .86, (.006, 0, -.005, 0), .57)
    lay(p, F_, "fence-paper", "frame", "bare", fence, .742, .778, role="texture", up=.07)
    lay(p, F_, "fence-front", "frame", "wood", fence, .74, .78, up=.07, model=True)
    touch(p, F_, "fence-shade", "frame", "wood2", [(-.1, .797), (.5, .79), (1.115, .787, K), (1.12, .846), (.8, .82), (.35, .812)], .779, .789, up=.07)
    line(p, F_, "fence-grain", "frame", [(-1.0, .834), (-.45, .822), (.3, .833)], .78, .79, model=.005, up=.072)
    lay(p, E_, "stack", "stack", "alu", quad(.12, .48, .1, 1.25, (.003, .005, -.004, -.005), .45), -1.025, 1.025)
    lay(p, P_, "stack", "stack", "alu", quad(.12, .48, -1.025, 1.025, (-.003, .005, .003, .005), .42), .1, 1.25)
    line(p, E_, "stack-joint-1", "stack", [(.241, .16), (.244, .66), (.24, 1.2)], -1.03, -1.025, model=.004)
    line(p, E_, "stack-joint-2", "stack", [(.36, .13), (.357, .6), (.361, 1.14)], -1.03, -1.025, model=.004)
    line(p, P_, "stack-seam-1", "stack", [(.24, -.96), (.237, .0), (.241, .94)], 1.25, 1.256, model=.004)
    line(p, P_, "stack-seam-2", "stack", [(.36, -.98), (.363, .1), (.359, .9)], 1.25, 1.256, model=.004)
    touch(p, E_, "stack-shade", "stack", "cool", [(.41, .125), (.47, .12, K), (.474, .6), (.468, 1.14), (.438, .7)], -1.034, -1.025)
    touch(p, P_, "stack-top", "stack", "cool", [(.41, -1.01), (.471, -1.012, K), (.474, -.2), (.468, .6), (.44, -.1)], 1.249, 1.258)
    outline, pane = quad(-1.025, 1.025, .1, 1.25, (.003, -.004, -.004, .004), .45), quad(-.995, .995, .13, 1.22, (.004, .003, -.003, -.004), .4)
    lay(p, F_, "stack-paper", "stack", "bare", outline, .44, .45, role="texture")
    lay(p, F_, "stack", "stack", "alu", outline, .12, .48, more=(pane,))
    body(p, F_, "stack", "stack", "alu", outline, .128, .472)
    body(p, F_, "stack-back-rim", "stack", "alu", outline, .12, .129, holes=(pane,))
    body(p, F_, "stack-back-touch", "stack", "cool", lifted([(-.97, .15, K), (.2, .152), (-.5, .27), (-.84, .52), (-.965, .92)]), .12, .13, role="texture")
    body(p, F_, "stack-rim", "stack", "alu", outline, .471, .48, holes=(pane,))
    lay(p, F_, "stack-pane", "stack", "glass", pane, .47, .476, role="texture", model=True)
    touch(p, F_, "stack-pool", "stack", "deep", [(.36, .15), (.975, .148, K), (.98, .46), (.955, .74), (.88, .4), (.66, .215)], .4755, .481)
    caps(p, "stack", "stack", (.21, .39), .02)
    for tag, bone, x, bow in (("b", "collector-b", .52, (.004, -.005, -.004, .004)), ("a", "collector-a", .65, (-.004, .005, .005, -.005))):
        loose100(p, tag, bone, x, bow)
    veil = [(-.965, .19, K), (-.3, .186), (.1, .2), (.27, .28), (.14, .36), (-.12, .43), (-.4, .55), (-.7, .53), (-.968, .45, K)]
    touch(p, F_, "fog", "collector-a", "fog", veil, .7365, .7405)
    tilt(p, "fog")


def caps(p, tag, bone, xs, r):
    """🔶 The capped stubs of a collector at 1:100: one sienna dot per connection, painted 40 mm wide."""
    lay(p, E_, f"{tag}-caps", bone, "cap", ring(xs[0], .15, [r, r * .93, r * 1.06, r * .95, r, r * .94]), -1.06, 1.06, role="texture", more=tuple(ring(x, y, [r * .95, r * 1.05, r * .94, r, r, r * .94]) for x, y in [(x, y) for x in xs for y in (.15, 1.2)][1:]))
    lay(p, F_, f"{tag}-caps", bone, "cap", quad(1.022, 1.06, .15 - r, .15 + r, (0, .002, 0, 0)), xs[0] - r, xs[-1] + r, role="texture", more=(quad(1.022, 1.06, 1.2 - r, 1.2 + r), quad(-1.06, -1.022, .15 - r, .15 + r), quad(-1.06, -1.022, 1.2 - r, 1.2 + r)))
    lay(p, P_, f"{tag}-caps", bone, "cap", quad(xs[0] - r, xs[0] + r, 1.022, 1.06, (0, .002, 0, 0)), 1.2 - r, 1.2 + r, role="texture", more=tuple(quad(x - r, x + r, a, b) for x, a, b in [(x, a, b) for x in xs for a, b in ((1.022, 1.06), (-1.06, -1.022))][1:]))
    for k, x in enumerate(xs): stubs(p, tag if k == 0 else f"{tag}-{k + 1}", bone, x, (("low", .15), ("high", 1.2)), 1.0, 1.0, 1.06, r, r)


def loose100(p, tag, bone, x, bow):
    """🪟 One loose collector at half the size: ring and pane, one pool, one reflection, two risers, the dirt as one stroke, rails without caps."""
    c = f"collector-{tag}"
    outline, pane = quad(-1.025, 1.025, .1, 1.25, bow, .45), quad(-.995, .995, .13, 1.22, tuple(-q * .8 for q in bow), .58)
    lay(p, E_, c, bone, "alu", quad(x, x + .09, .1, 1.25, (0, bow[1] * .6, 0, bow[3] * .5), .4), -1.025, 1.025)
    lay(p, P_, c, bone, "alu", quad(x, x + .09, -1.025, 1.025, (0, bow[1] * .7, 0, bow[1] * .5), .55), .1, 1.25)
    lay(p, F_, f"{c}-paper", bone, "bare", outline, x + .06, x + .07, role="texture")
    lay(p, F_, f"{c}-paper-2", bone, "bare", outline, x + .061, x + .071, role="texture")
    lay(p, F_, c, bone, "alu", outline, x, x + .09, more=(pane,), model=True)
    body(p, F_, f"{c}-back", bone, "sheet", quad(-1.0, 1.0, .125, 1.225), x + .005, x + .02)
    lay(p, F_, f"{c}-pane", bone, "glass", pane, x + .07, x + .086, role="texture", model=True)
    lay(p, F_, f"{c}-pane-ground", bone, "bare", pane, x + .0885, x + .0912, role="texture", into=P_)
    lay(p, F_, f"{c}-pane-ground-2", bone, "bare", pane, x + .0886, x + .0914, role="texture", into=P_)
    tilt(p, f"{c}-pane")
    pool = {"a": [(.42, .165), (.974, .16, K), (.98, .5), (.962, .76), (.9, .42), (.7, .235)], "b": [(.28, .16), (.975, .158, K), (.979, .44), (.955, .64), (.86, .35), (.6, .21)]}[tag]
    flash = {"a": [(.12, 1.16), (.19, .82), (.48, .32), (.35, .7), (.22, 1.0)], "b": [(-.52, 1.17), (-.44, .8), (-.16, .3), (-.27, .66), (-.41, .98)]}[tag]
    for name, ink, shape in (("pool", "deep", pool), ("reflection", "deep", flash)):
        touch(p, F_, f"{c}-{name}", bone, ink, shape, x + .0855, x + .0895)
        tilt(p, f"{c}-{name}")
    for k, (z, y0, y1) in enumerate({"a": ((-.6, .62, 1.18), (.66, .5, 1.16)), "b": ((-.78, .4, 1.17), (.4, .46, 1.18))}[tag]):
        for paper in (None, P_):
            line(p, F_, f"{c}-riser-{k}", bone, [(z, y0), (z + .007, (y0 + y1) / 2), (z - .002, y1)], x + .086, x + .0895, model=None if paper else .005, into=paper)
    touch(p, E_, f"{c}-shade", bone, "cool", [(x + .046, .125), (x + .081, .12, K), (x + .084, .6), (x + .08, 1.15), (x + .06, .7)], -1.034, -1.025)
    touch(p, P_, f"{c}-top", bone, "cool", [(x + .046, -1.005), (x + .081, -1.01, K), (x + .084, -.2), (x + .079, .6), (x + .06, .0)], 1.249, 1.258)
    lay(p, E_, f"rail-{tag}", bone, "alu", quad(x - .04, x, .1, 1.25, (0, .001, 0, -.002)), -.62, .62, role="texture")
    lay(p, P_, f"rail-{tag}", bone, "black", quad(x - .04, x, -.625, -.575), .1, 1.25, role="texture", more=(quad(x - .04, x, .575, .625),))
    for side, z in (("near", -.6), ("far", .6)): body(p, P_, f"rail-{tag}-{side}", bone, "alu", quad(x - .04, x, z - .02, z + .02), .1, 1.25)
    caps(p, c, bone, (x + .045,), .02)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.18, 0.0), (.3, .025), (1.06, 0.0), (1.14, -.06), (.5, -.1), (-.12, -.07)])
    s.ground(F_, "ground", ROOT, [(-1.3, 0.0), (0.0, .025), (1.32, 0.0), (1.42, -.06), (.3, -.1), (-1.24, -.07)])
    s.ground(P_, "ground", ROOT, [(.2, -1.15), (.88, -1.16), (.92, -.3), (.9, .5), (1.12, .2), (1.14, -.7), (1.06, -1.32), (.6, -1.36)])
    lay(p, E_, "bearers", "frame", "wood", quad(0.0, .86, 0.0, .1, (.004, .006, -.006, -.004), .42), -.9, .9)
    lay(p, F_, "bearers", "frame", "wood", quad(-.9, -.8, 0.0, .1, (.003, .004, 0, -.004)), 0.0, .86, more=(quad(-.05, .05, 0.0, .1, (.002, .005, 0, -.004)), quad(.8, .9, 0.0, .1, (.003, -.004, 0, .005))))
    lay(p, P_, "bearers", "frame", "wood", quad(0.0, .86, -.9, -.8, (.005, 0, -.004, 0)), 0.0, .1, more=(quad(0.0, .86, -.05, .05, (-.004, 0, .005, 0)), quad(0.0, .86, .8, .9, (.005, 0, -.004, 0))))
    for tag, z, bow in (("near", -.85, (.003, .004, 0, -.004)), ("mid", 0.0, (.002, .005, 0, -.004)), ("far", .85, (.003, -.004, 0, .005))):
        body(p, F_, f"bearer-{tag}", "frame", "wood", quad(z - .05, z + .05, 0.0, .1, bow), 0.0, .86)
    portal = [(.02, .1, K), (.016, .6), (.02, 1.1, K), (.4, 1.105), (.84, 1.1, K), (.845, .55), (.84, .1, K), (.775, .1, K), (.771, .6), (.775, 1.035, K), (.45, 1.03), (.085, 1.035, K), (.089, .5), (.085, .1, K)]
    lay(p, E_, "cage-end", "frame", "wood", portal, -1.15, -1.07)
    body(p, E_, "cage-end-near", "frame", "wood", portal, -1.15, -1.07)
    body(p, E_, "cage-end-far", "frame", "wood", portal, 1.07, 1.15)
    body(p, E_, "cage-far-touch", "frame", "wood2", lifted([(.79, .13), (.83, .128, K), (.834, .5), (.826, .86), (.805, .5)]), 1.149, 1.166, role="texture")
    touch(p, E_, "cage-shade", "frame", "wood2", [(.785, .115, K), (.83, .112, K), (.836, .6), (.83, 1.085, K), (.64, 1.082), (.4, 1.072, K), (.6, 1.052), (.782, 1.045, K), (.796, .6)], -1.166, -1.149)
    posts = [(-1.15, .1, K), (-1.144, .6), (-1.15, 1.1, K), (-1.07, 1.1, K), (-1.075, .6), (-1.07, .155, K), (0.0, .16), (1.07, .155, K), (1.076, .6), (1.07, 1.1, K), (1.15, 1.1, K), (1.145, .5), (1.15, .1, K), (.2, .096)]
    lay(p, F_, "cage-front", "frame", "wood", posts, .78, .84)
    body(p, F_, "sole-front", "frame", "wood", quad(-1.08, 1.08, .1, .155, (.002, 0, .004, 0), .4), .78, .84)
    body(p, F_, "sole-back", "frame", "wood", quad(-1.08, 1.08, .1, .155, (-.002, 0, .004, 0), .6), .02, .08)
    touch(p, F_, "cage-front-shade", "frame", "wood2", [(1.085, .17), (1.138, .165, K), (1.139, .6), (1.13, .95), (1.1, .5)], .839, .856)
    lay(p, P_, "cage", "frame", "wood", quad(.02, .84, -1.15, 1.15, (.006, .005, -.005, .005), .45), .1, 1.1, more=(quad(.12, .74, -1.07, 1.07, (.005, -.004, -.004, .005), .55),))
    touch(p, P_, "cage-top", "frame", "wood2", [(.4, -1.137), (.828, -1.137, K), (.83, -1.085), (.6, -1.1)], 1.099, 1.116)
    body(p, F_, "fence-back", "frame", "wood", quad(-1.12, 1.12, .78, .86, (.005, 0, .006, 0), .4), .08, .12)
    fence = quad(-1.12, 1.12, .78, .86, (.008, 0, -.006, 0), .57)
    lay(p, F_, "fence-paper", "frame", "bare", fence, .742, .778, role="texture", up=.07)
    lay(p, F_, "fence-front", "frame", "wood", fence, .74, .78, role="texture", up=.07, model=True)
    touch(p, F_, "fence-shade", "frame", "wood2", [(.1, .8), (1.1, .787, K), (1.105, .848), (.6, .83)], .779, .796, up=.07)
    lay(p, E_, "stack", "stack", "alu", quad(.12, .475, .1, 1.25, (.004, .008, -.006, -.008), .45), -1.025, 1.025)
    lay(p, P_, "stack", "stack", "alu", quad(.12, .475, -1.025, 1.025, (-.004, .008, .004, .008), .42), .1, 1.25)
    line(p, E_, "stack-joint", "stack", [(.3, .26), (.306, .66), (.301, 1.09)], -1.03, -1.025, model=.007)
    line(p, P_, "stack-seam", "stack", [(.3, -.9), (.294, .1), (.301, .86)], 1.25, 1.256, model=.007)
    touch(p, E_, "stack-shade", "stack", "cool", [(.38, .13), (.462, .125, K), (.467, .6), (.458, 1.05), (.42, .6)], -1.042, -1.025)
    touch(p, P_, "stack-top", "stack", "cool", [(.38, -1.0), (.462, -1.005, K), (.467, -.2), (.458, .4), (.42, -.3)], 1.249, 1.266)
    outline, pane = quad(-1.025, 1.025, .1, 1.25, (.005, -.006, -.006, .006), .45), quad(-.97, .97, .155, 1.195, (.006, .005, -.005, -.006), .4)
    lay(p, F_, "stack", "stack", "alu", outline, .12, .455)
    lay(p, F_, "stack-pane-paper", "stack", "bare", pane, .45, .456, role="texture")
    body(p, F_, "stack", "stack", "alu", outline, .136, .46)
    body(p, F_, "stack-back-rim", "stack", "alu", outline, .12, .137, holes=(pane,))
    body(p, F_, "stack-back-touch", "stack", "cool", lifted([(-.94, .18, K), (.0, .185), (-.6, .36), (-.93, .8)]), .12, .138, role="texture")
    body(p, F_, "stack-rim", "stack", "alu", outline, .459, .475, holes=(pane,))
    lay(p, F_, "stack-pane", "stack", "glass", pane, .458, .468, role="texture", model=True)
    touch(p, F_, "stack-pool", "stack", "deep", [(.3, .18), (.945, .175, K), (.95, .5), (.9, .72), (.78, .36)], .467, .48)
    for tag, bone, x, bow, pool in (("b", "collector-b", .52, (.006, -.008, -.006, .006), [(.2, .18), (.945, .175, K), (.952, .46), (.915, .66), (.76, .33)]), ("a", "collector-a", .65, (-.004, .008, .007, -.007), [(.4, .182), (.948, .175, K), (.953, .54), (.91, .8), (.8, .4)])):
        c = f"collector-{tag}"
        outline, pane = quad(-1.025, 1.025, .1, 1.25, bow, .45), quad(-.97, .97, .155, 1.195, tuple(-q * .7 for q in bow), .58)
        lay(p, E_, c, bone, "alu", quad(x - .035, x + .09, .1, 1.25, (0, bow[1] * .5, 0, bow[3] * .5), .4), -1.025, 1.025)
        lay(p, P_, c, bone, "alu", quad(x - .035, x + .09, -1.025, 1.025, (0, bow[1] * .7, 0, bow[1] * .5), .55), .1, 1.25)
        lay(p, F_, f"{c}-paper", bone, "bare", outline, x + .04, x + .05, role="texture")
        lay(p, F_, f"{c}-paper-2", bone, "bare", outline, x + .041, x + .051, role="texture")
        lay(p, F_, c, bone, "alu", outline, x, x + .078)
        body(p, F_, c, bone, "alu", outline, x, x + .09, holes=(pane,))
        lay(p, F_, f"{c}-pane-paper", bone, "bare", pane, x + .05, x + .079, role="texture")
        body(p, F_, f"{c}-back", bone, "sheet", quad(-1.0, 1.0, .125, 1.225), x + .005, x + .035)
        lay(p, F_, f"{c}-pane", bone, "glass", pane, x + .05, x + .082, role="texture", model=True)
        touch(p, F_, f"{c}-pool", bone, "deep", pool, x + .081, x + .0945)
        lay(p, F_, f"{c}-pane-ground", bone, "bare", pane, x + .089, x + .092, role="texture", into=P_)
        tilt(p, f"{c}-pane")
        tilt(p, f"{c}-pool")
        touch(p, E_, f"{c}-shade", bone, "cool", [(x + .02, .13), (x + .08, .125, K), (x + .083, .6), (x + .078, 1.12), (x + .05, .6)], -1.042, -1.025)
        touch(p, P_, f"{c}-top", bone, "cool", [(x + .02, -1.0), (x + .08, -1.006, K), (x + .083, -.2), (x + .078, .5), (x + .05, -.2)], 1.249, 1.266)
        for side, z in (("near", -.6), ("far", .6)): body(p, P_, f"rail-{tag}-{side}", bone, "alu", quad(x - .035, x + .002, z - .03, z + .03), .1, 1.25)
    veil = [(-.94, .19, K), (-.1, .185), (.22, .27), (-.1, .42), (-.5, .55), (-.945, .5, K)]
    touch(p, F_, "fog", "collector-a", "fog", veil, .7315, .745)
    tilt(p, "fog")
    for tag, bone, xs in (("stack", "stack", (.3,)), ("collector-b", "collector-b", (.565,)), ("collector-a", "collector-a", (.695,))):
        dots200(p, tag, bone, xs[0])


def dots200(p, tag, bone, x):
    """🔶 The copper at 1:200: one sienna drop per corner, 60 mm wide, which stands for the pair of stub and cap."""
    lay(p, E_, f"{tag}-caps", bone, "cap", ring(x, .165, [.032, .029, .034, .03, .032, .029]), -1.06, 1.06, role="texture", more=(ring(x, 1.185, [.03, .033, .029, .032, .031, .03]),))
    lay(p, F_, f"{tag}-caps", bone, "cap", quad(1.0, 1.06, .135, .195, (0, .003, 0, 0)), x - .03, x + .03, role="texture", more=(quad(1.0, 1.06, 1.155, 1.215), quad(-1.06, -1.0, .135, .195), quad(-1.06, -1.0, 1.155, 1.215)))
    lay(p, P_, f"{tag}-caps", bone, "cap", quad(x - .03, x + .03, 1.0, 1.06, (0, .003, 0, 0)), 1.155, 1.215, role="texture", more=(quad(x - .03, x + .03, -1.06, -1.0),))
    stubs(p, tag, bone, x, (("low", .165), ("high", 1.185)), 1.0, 1.0, 1.06, .03, .03)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.4, 0.0), (.4, .06), (1.24, 0.0), (1.32, -.14), (-.2, -.14)])
    s.ground(F_, "ground", ROOT, [(-1.5, 0.0), (.1, .06), (1.6, 0.0), (1.7, -.14), (-1.3, -.14)])
    s.ground(P_, "ground", ROOT, [(.4, -1.2), (.9, -1.14), (.92, .2), (1.24, -.3), (1.2, -1.45), (.6, -1.5)])
    lay(p, E_, "cage", "frame", "wood", [(0.0, 0.0, K), (.86, 0.0, K), (.85, .6), (.84, 1.1, K), (.4, 1.115), (.02, 1.1, K), (.01, .5)], -1.15, 1.15, role="texture")
    lay(p, F_, "cage", "frame", "wood", [(-1.15, 0.0, K), (0.0, .008), (1.15, 0.0, K), (1.14, .6), (1.15, 1.1, K), (1.035, 1.1, K), (1.03, .13, K), (0.0, .124), (-1.03, .13, K), (-1.035, 1.1, K), (-1.15, 1.1, K), (-1.14, .5)], .78, .86, role="texture")
    lay(p, P_, "cage", "frame", "wood", quad(.0, .86, -1.15, 1.15, (.012, .0, -.012, .0), .45), 0.0, 1.1, role="texture")
    body(p, F_, "plinth", "frame", "wood", quad(-1.15, 1.15, 0.0, .13, (.004, 0, .006, 0), .4), 0.0, .86)
    for tag, a, b in (("near", -1.15, -1.035), ("far", 1.035, 1.15)):
        body(p, E_, f"cage-end-{tag}", "frame", "wood", [(.02, .12, K), (.015, .6), (.02, 1.1, K), (.4, 1.115), (.84, 1.1, K), (.848, .55), (.84, .12, K), (.72, .12, K), (.715, .6), (.72, .97, K), (.4, .96), (.14, .97, K), (.145, .5), (.14, .12, K)], a, b)
    touch(p, E_, "cage-shade", "frame", "wood2", [(.7, .06), (.845, .05, K), (.846, .5), (.83, .86), (.75, .45)], -1.18, -1.149)
    body(p, F_, "fence-back", "frame", "wood", quad(-1.05, 1.05, .75, .88, (.01, 0, -.01, 0), .4), .03, .115)
    lay(p, F_, "fence", "frame", "wood2", [(-1.04, .75, K), (.1, .768), (1.04, .75, K), (1.04, .88, K), (.2, .888), (-1.04, .87, K)], .745, .82, role="texture", up=.05, model=True)
    lay(p, E_, "stack", "stack", "alu", quad(.12, .475, .12, 1.25, (.01, .015, -.012, -.012), .45), -1.02, 1.02, up=.2)
    lay(p, P_, "stack", "stack", "alu", quad(.12, .475, -1.02, 1.02, (-.01, .014, .01, .014), .42), .12, 1.25)
    lay(p, F_, "stack", "stack", "glass", quad(-1.0, 1.0, .14, 1.25, (.01, -.01, -.012, .01), .45), .12, .475, role="texture")
    body(p, F_, "stack", "stack", "alu", quad(-1.0, 1.0, .14, 1.25, (.01, -.01, -.012, .01), .45), .14, .465)
    body(p, F_, "stack-back-touch", "stack", "cool", lifted([(-.95, .19, K), (-.15, .2), (-.6, .42), (-.94, .82)]), .115, .142, role="texture")
    body(p, F_, "stack-pane", "stack", "glass", quad(-.94, .94, .2, 1.17, (.01, .01, -.01, -.01), .45), .46, .48)
    touch(p, F_, "stack-pool", "stack", "deep", [(.22, .2), (.9, .2, K), (.925, .5), (.89, .78), (.66, .4)], .47, .5)
    for tag, bone, x, bow, pool in (("b", "collector-b", .52, (.01, -.012, -.01, .012), [(.14, .21), (.92, .2, K), (.935, .5), (.9, .82), (.68, .4)]), ("a", "collector-a", .65, (-.006, .012, .012, -.014), [(.3, .21), (.92, .2, K), (.94, .46), (.91, .72), (.72, .37)])):
        c = f"collector-{tag}"
        outline = quad(-1.0, 1.0, .14, 1.25, bow, .45)
        lay(p, E_, c, bone, "alu" if tag == "b" else "cool", quad(x - .035, x + .09, .12, 1.25, (0, bow[1], 0, 0), .4), -1.02, 1.02, role="texture", up=.2)
        lay(p, P_, c, bone, "alu" if tag == "b" else "cool", quad(x - .035, x + .09, -1.02, 1.02, (0, bow[1], 0, 0), .55), .12, 1.25, role="texture")
        lay(p, F_, f"{c}-paper", bone, "bare", outline, x + .01, x + .02, role="texture")
        lay(p, F_, c, bone, "glass", outline, x - .035, x + .09, role="body" if tag == "a" else "texture")
        touch(p, F_, f"{c}-pool", bone, "deep", pool, x + .09, x + .118)
        tilt(p, f"{c}-pool")
        body(p, F_, c, bone, "alu" if tag == "b" else "cool", outline, x - .05, x + .08)
        body(p, F_, f"{c}-pane", bone, "glass", quad(-.94, .94, .2, 1.17, (.01, .01, -.01, -.01), .45), x + .079, x + .095)
        lay(p, F_, f"{c}-pane", bone, "glass", quad(-.94, .94, .2, 1.17, (.01, .01, -.01, -.01), .45), x + .079, x + .0935, role="texture", into=P_)
    touch(p, E_, "stack-shade", "stack", "cool", [(.33, .17), (.46, .16, K), (.468, .6), (.45, .95), (.39, .55)], -1.05, -1.019, up=.17)
    touch(p, P_, "stack-top", "stack", "cool", [(.33, -.97), (.46, -.98, K), (.468, -.2), (.45, .4), (.39, -.3)], 1.249, 1.28, model=False)


SHEETS = [
    (50, s50,
     [("Six panes on edge in a timber cage: each loose collector a cool grey ring round a pale ultramarine pane with four pencil risers, one slim deep reflection, the full pigment pooled low on the right and a dirt stroke along the lower edge; the front pane keeps a bare-paper field of fog low on the left. Bearers, posts, rails and the diagonal brace are ochre washes in swaying pencil, each with a full ochre touch.",
       "Sechs Scheiben hochkant in einem Holzkäfig: jeder lose Kollektor ein kühler grauer Ring um eine helle Ultramarinscheibe mit vier Steigrohren in Bleistift, einem schmalen tiefen Reflex, dem vollen Pigment unten rechts und einem Schmutzstrich an der Unterkante; die vordere Scheibe behält unten links ein Feld Beschlag aus blankem Papier. Lagerhölzer, Pfosten, Riegel und die Diagonalstrebe sind Ockerlavierungen in schwankendem Bleistift, jede mit einem vollen Ockertupfer."),
      ("Envelope 0.86 x 2.30 x 1.25 m; collectors 2.05 x 1.15 x 0.09 m in true size, edges bowed by 2 to 5 mm, stub caps 28 mm, nail heads 16 mm.", "Hülle 0,86 x 2,30 x 1,25 m; Kollektoren 2,05 x 1,15 x 0,09 m in wahrer Grösse, Kanten um 2 bis 5 mm gebogen, Stutzenkappen 28 mm, Nagelköpfe 16 mm."),
      ("The pack of four is one wash with three pencil joints, nineteen risers are four strokes, stub and cap one sienna touch, end grain one pencil arc.", "Das Viererpaket ist eine Lavierung mit drei Bleistiftfugen, neunzehn Steigrohre sind vier Striche, Stutzen und Kappe ein Sienatupfer, das Hirnholz ein Bleistiftbogen."),
      ("Timbers exactly behind others in a view, the headers, the lettering of the type plates.", "Hölzer, die in einer Ansicht genau hinter anderen liegen, die Sammelrohre, die Schrift der Typenschilder.")],
     [("The cage of fifteen timbers cut from their swaying outlines, four packed slabs with open joints, two loose collectors as aluminium rings with back sheet and recessed pane, rails with black caps, capped stubs; every second touch is a thin body of its own on the shadow side.",
       "Das Gestell aus fünfzehn Hölzern, aus ihren schwankenden Umrissen geschnitten, vier gepackte Tafeln mit offenen Fugen, zwei lose Kollektoren als Aluminiumringe mit Rückblech und zurückgesetzter Scheibe, Schienen mit schwarzen Kappen, verschlossene Stutzen; jeder zweite Tupfer ist ein eigener dünner Körper auf der Schattenseite."),
      ("As the 1:50 drawing; touches stand 3 to 7 mm proud, pencil lines are graphite strokes of 6 mm.", "Wie die Zeichnung 1:50; die Tupfer stehen 3 bis 7 mm vor, Bleistiftlinien sind Graphitstriche von 6 mm."),
      ("The four packed collectors are closed slabs, only the foremost has a pane; the rails are solid bars.", "Die vier gepackten Kollektoren sind geschlossene Tafeln, nur der vorderste hat eine Scheibe; die Schienen sind volle Stäbe."),
      ("Nail heads and the ground wash (paint on the paper).", "Nagelköpfe und die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("The same cage with a bigger brush: posts and top rail of an end are one ochre portal under the diagonal brace, the panes keep one pool, one reflection and two risers, the fog is one paper field.",
       "Dasselbe Gestell mit grösserem Pinsel: Pfosten und Riegel einer Stirnseite sind ein Ockerportal unter der Diagonalstrebe, die Scheiben behalten eine Lache, einen Reflex und zwei Steigrohre, der Beschlag ist ein Papierfeld."),
      ("Envelope as built; aluminium lip painted 30 mm instead of 25 mm, copper caps 40 mm.", "Hülle wie gebaut; Aluminiumlippe 30 mm statt 25 mm gemalt, Kupferkappen 40 mm."),
      ("Three bearers are one wash, sole plate and front posts one, the pack of four one block with two joints and two copper dots per level.", "Drei Lagerhölzer sind eine Lavierung, Schwelle und vordere Pfosten eine, das Viererpaket ein Block mit zwei Fugen und zwei Kupferpunkten je Höhe."),
      ("Nails, end grain, dirt stroke, type plates, rail caps, the cool touch on the front lip.", "Nägel, Hirnholz, Schmutzstrich, Typenschilder, Schienenkappen, der kühle Tupfer auf der vorderen Lippe.")],
     [("Two ochre portals with brace, sole and fence rails between them, one pack with a rim round its pane, two hollow collector rings with back and pane.", "Zwei Ockerportale mit Strebe, dazwischen Schwellen und Längsholme, ein Paket mit einem Rand um seine Scheibe, zwei hohle Kollektorringe mit Rückwand und Scheibe."),
      ("As the 1:100 drawing; touches stand 5 to 10 mm proud.", "Wie die Zeichnung 1:100; die Tupfer stehen 5 bis 10 mm vor."),
      ("Posts, top rail and sole end are one body per end; stub and cap are one drop.", "Pfosten, Riegel und Schwellenende sind ein Körper je Stirnseite; Stutzen und Kappe sind ein Tropfen."),
      ("Rail caps, nails, ground wash.", "Schienenkappen, Nägel, Bodenlavierung.")]),
    (200, s200,
     [("One wash per mass: the ochre portal, the grey pack and two grey slabs, the blue pane with one pool low on the right and the bare field of fog, the fence rail as one brush band across it.", "Eine Lavierung je Masse: das Ockerportal, das graue Paket und zwei graue Tafeln, die blaue Scheibe mit einer Lache unten rechts und dem blanken Feld des Beschlags, der Längsholm als ein Pinselband davor."),
      ("Aluminium lip painted 55 mm, loose collectors 125 mm thick with their rails, copper drops 60 mm, end timbers 80 mm wide.", "Aluminiumlippe 55 mm breit gemalt, lose Kollektoren mit Schienen 125 mm dick, Kupfertropfen 60 mm, Stirnhölzer 80 mm breit."),
      ("Rails merge into the side of their collector, the pack keeps one joint, the timber of the plan is one ring.", "Schienen gehen in der Seite ihres Kollektors auf, das Paket behält eine Fuge, das Holz im Grundriss ist ein Ring."),
      ("Braces, risers, reflections, dirt, nails, grain.", "Streben, Steigrohre, Reflexe, Schmutz, Nägel, Maserung.")],
     [("Two portals, soles, fence rails and three bearers, one pack with a rim, two collector rings with recessed panes, one sienna drop per corner.", "Zwei Portale, Schwellen, Längsholme und drei Lagerhölzer, ein Paket mit Rand, zwei Kollektorringe mit zurückgesetzten Scheiben, ein Sienatropfen je Ecke."),
      ("As the 1:200 drawing; touches stand 15 mm proud.", "Wie die Zeichnung 1:200; die Tupfer stehen 15 mm vor."),
      ("Rails are 35 x 60 mm bars behind the ring.", "Schienen sind Stäbe von 35 x 60 mm hinter dem Ring."),
      ("Braces and the ground wash.", "Streben und die Bodenlavierung.")]),
    (500, s500,
     [("A blue blot in an ochre cradle: the front collector carries the only pencil line of the front view, one dark pool low on the right and one ochre bar across it.", "Ein blauer Fleck in einer Ockerwiege: der vordere Kollektor trägt die einzige Bleistiftlinie der Vorderansicht, eine dunkle Lache unten rechts und einen Ockerbalken davor."),
      ("Timber painted 130 mm wide, each loose collector 125 mm thick with its rails.", "Holz 130 mm breit gemalt, jeder lose Kollektor mit Schienen 125 mm dick."),
      ("The cage is one wash per view, the pack one mass, each loose collector one wash of its own.", "Das Gestell ist eine Lavierung je Ansicht, das Paket eine Masse, jeder lose Kollektor eine eigene Lavierung."),
      ("Frame lips, fog, copper, joints, bearers as single timbers.", "Rahmenlippen, Beschlag, Kupfer, Fugen, einzelne Lagerhölzer.")],
     [("A plinth, two portals and two fence bars in ochre, the pack and the rear slab in grey, the front slab in cool blue, with a proud blue pane and a dark pool on each loose one.", "Ein Sockel, zwei Portale und zwei Holme in Ocker, das Paket und die hintere Tafel in Grau, die vordere Tafel in kühlem Blau, mit einer vorstehenden blauen Scheibe und je einer dunklen Lache auf den losen."),
      ("Panes stand 15 mm, pools 23 mm, the cool touch on the side of the pack 30 mm proud; the slabs close the gap of the rails.", "Scheiben stehen 15 mm, Lachen 23 mm, der kühle Tupfer an der Seite des Pakets 30 mm vor; die Tafeln schliessen den Spalt der Schienen."),
      ("Three bearers and two soles are one plinth.", "Drei Lagerhölzer und zwei Schwellen sind ein Sockel."),
      ("Braces, stubs, rails, ground wash.", "Streben, Stutzen, Schienen, Bodenlavierung.")]),
]
if __name__ == "__main__":
    keys = ("essence", "proportions", "simplified", "omitted")
    for scale, artist, drawn, modelled in SHEETS:
        if len(sys.argv) > 1 and str(scale) not in sys.argv[1:]: continue
        page = Garden(PATH, scale, INK)
        artist(page)
        print(scale, {view: sum(q["role"] != "ground" for q in shapes) for view, shapes in page.s.views.items()}, len(page.solids))
        page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
