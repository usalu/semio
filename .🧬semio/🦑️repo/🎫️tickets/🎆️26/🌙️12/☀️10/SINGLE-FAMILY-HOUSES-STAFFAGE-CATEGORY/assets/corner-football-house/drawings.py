"""📐 The drawings of `corner-football-house`: the three standard views, floor plans with merged poché, door swings, stairs, furniture, room labels and dimension chains, sections, elevations, roof and site plan, and the machine-readable layout block, all cut from the solids of `model.py` and the numbers of `plan.py`.
@see model.py"""
import math

import kernel
from kernel import AREA_MM, CUT_PEN, GLYPH, NAME_MM, PLACE_MM, TEXT_MM, Sheet, T, area, arrow, bbox, box2, chain, circle, clip, clip_poly, copies, cut_face, cut_style, dissolve, level_mark, north_arrow, proj, rect
from model import FRAME, FURNITURE
from plan import *

CROP = (-3.0, 31.5, -10.6, 14.6)
KEEP = ("swing-seat", "sliding-door")
VIEWPOINT = {"E": "elevation", "F": "front", "P": "plan"}
STOREYS = [(G, "Ground floor", "Erdgeschoss", Y_GF, Y_US - Y_GF), (U, "Upper floor", "Obergeschoss", Y_US, Y_ROOF - Y_US)]
ELEVATIONS = [
    ("elevation-north", "E", "forward", "North elevation (street)", "Nordansicht (Strasse)"),
    ("elevation-south", "E", "reverse", "South elevation (garden)", "Südansicht (Garten)"),
    ("elevation-west", "F", "forward", "West elevation (corner)", "Westansicht (Ecke)"),
    ("elevation-east", "F", "reverse", "East elevation (garden)", "Ostansicht (Garten)"),
]
SECTIONS = (("section-a", "z", SEC_A, "Section A-A", "Schnitt A-A"), ("section-b", "x", SEC_B, "Section B-B", "Schnitt B-B"), ("section-c", "x", SEC_C, "Section C-C", "Schnitt C-C"))
VIEW_PEN = {50: 0.18, 100: 0.2, 200: 0.18, 500: 0.18}
MM = lambda sc, mm: mm * sc / 1000


def extent(view, sc):
    """The horizontal range a section or an elevation shows: the house with a margin for its chains and level marks, inside the site."""
    m = max(3.5, MM(sc, 34))
    return (max(SITE_X0, -m), min(xo(SITE_Z0), XN_N + m)) if view == "E" else (max(SITE_Z0, -HALF - m), min(SITE_Z1, max(TERRACE_Z + 1.0, HALF + m)))


def inside(p, poly):
    return sum(1 for a, b in zip(poly, poly[1:] + poly[:1]) if (a[1] > p[1]) != (b[1] > p[1]) and p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])) % 2 == 1


def layout(storey):
    """🗺️ The layout block of one storey: rooms with their areas, every opening as its clear line in the wall and the furniture footprints."""
    R2 = lambda p: [round(p[0], 3), round(p[1], 3)]
    rooms = []
    for s, id, use, en, de, outline, ensuite in ROOMS:
        if s == storey:
            rooms.append({"id": id, "title": T(en, de), "use": use, "outline": [R2(p) for p in outline], "areaM2": round(abs(area(outline)), 2), **({"ensuiteOf": ensuite} if ensuite else {})})
    ops = []
    for o in OPENINGS:
        if o[0] == storey:
            d = {"id": o[1], "kind": o[2], "between": [o[3], o[4]], "line": [R2(p) for p in opening_line(o)], "headM": o[9], "sillM": 0}
            if o[10]:
                d["swing"] = {"hinge": o[10][0], "into": o[10][1]}
            ops.append(d)
    kinds = {"win": "window", "door": "door", "gdoor": "door", "pair": "sliding", "panels": "sliding"}
    for name in OPS:
        n = {}
        for a, b, ya, yb, kind, r in openings(name):
            if kind == "fixed" or r == "void" or room(r)[0] != storey:
                continue
            what, face = kinds[kind], FACES[name]
            n[what] = n.get(what, 0) + 1
            d = {"id": f"{name}-{r}-{what}-{n[what]}", "kind": what, "between": [r, "outside"], "line": [R2(face.at(s, WALL / 2)) for s in (a, b)], "headM": round(yb - LEVEL[storey], 3), "sillM": round(ya - LEVEL[storey], 3)}
            if what == "door":
                d["swing"] = {"hinge": "start", "into": r}
            ops.append(d)
    for s, id, a_room, b_room, axis, c, za, zb, zm, low in GLAZING:
        if s != storey:
            continue
        P = (lambda z: (xa(z) - 0.035 / SIN, z)) if axis == "skew" else (lambda z: (c + (0.035 if c == X_EAST_GLASS else PART - 0.035), z))
        for a, b, moving in ((za, zm, low), (zm, zb, not low)):
            ops.append({"id": f"{id}-{'sliding' if moving else 'fixed'}", "kind": "sliding" if moving else "window", "between": [a_room, b_room], "line": [R2(P(a)), R2(P(b))], "headM": round(Y_US_CEIL - Y_US, 3), "sillM": 0})
    if storey == U:
        ops.append({"id": "door-terrace-fanlight", "kind": "window", "between": ["gallery", "terrace"], "line": [R2((X_TERRACE + PART / 2, -1.5)), R2((X_TERRACE + PART / 2, -0.6))], "headM": round(Y_US_CEIL - Y_US, 3), "sillM": D + 0.05})
        ops.append({"id": "door-terrace-sidelight", "kind": "window", "between": ["gallery", "terrace"], "line": [R2((X_TERRACE + PART / 2, -0.55)), R2((X_TERRACE + PART / 2, -SPINE - 0.05))], "headM": round(Y_US_CEIL - Y_US, 3), "sillM": 0})
    fixtures = [{"id": id, "kind": kind, "room": r, "outline": [R2(p) for p in rect(*box)]} for s, id, kind, r, box in FIXTURES if s == storey]
    return {"rooms": rooms, "openings": ops, "fixtures": fixtures}


def stairs():
    s = STAIR
    x1 = s["x0"] - stair_run(s)
    R2 = lambda q: [[round(p[0], 3), round(p[1], 3)] for p in q]
    return [{"id": "main-stair", "from": {"storey": G, "room": "hall"}, "to": {"storey": U, "room": "gallery"}, "outline": R2(rect(x1, s["x0"], *s["z"])), "widthM": s["width"], "risers": s["risers"], "riseM": round((Y_US - Y_GF) / s["risers"], 4), "goingM": s["going"], "well": R2(rect(x1, s["well"], s["z"][0] - 0.1, s["z"][1]))}]


def view_shape(sh, e, rings, key, sc, drawing=False, pen=None):
    kw = dict(region=e.th[0] if e.th else None, material=e.mat, bone=e.bone if e.bone in KEEP else "site", penMm=None if e.role == "texture" else pen)
    if e.furn:
        sh.add(e.id, rings, key, "detail", 0.9, **kw)
    elif e.kind == "pipe" and (e.role == "texture" or sc == 500 and 2 * e.r < 0.2):
        k = {"E": (0, 1), "F": (2, 1), "P": (0, 2)}[sh.view]
        pts = [(p[k[0]], p[k[1]]) for p in e.pts]
        if math.dist(pts[0], pts[-1]) > 1e-6 or len(pts) > 2:
            sh.line(e.id, pts, key, "texture" if e.role == "texture" else "detail", **kw)
    elif e.role == "texture":
        for r in rings[:1]:
            sh.add(e.id, [r + [r[0]]], key, "texture", 0.6, False, False, **kw)
    elif e.role == "glazing":
        sh.add(e.id, rings, key, "glazing", e.tone, **kw)
    else:
        if e.figures and sh.view != "P":
            solid, figures = rings[:-len(e.figures)], rings[-len(e.figures):]
            for n, ring in enumerate(figures if len(rings) > len(e.figures) else (), 1):
                sh.line(f"{e.id}-roundel-{n}", ring + ring[:1], key + 0.0005, "texture", material=e.mat)
            rings = solid or rings
        sh.add(e.id, rings, key, "body" if e.role in ("body", "ground") else e.role, min(0.97, e.tone + (0.12 if drawing else 0.0)), **kw)


def near(b, view, facing):
    if view == "E":
        return -b[4] if facing == "forward" else b[5]
    return b[1] if facing == "forward" else -b[0]


def facade_shapes(sh, f, view, facing, sc, far=None, ground=None):
    """One outer wall face in an elevation: its outline with the open ends as holes, the roundels of the form, and every opening with frame, pane or leaf."""
    t = {("E", "forward"): (0, -1), ("E", "reverse"): (0, 1), ("F", "forward"): (1, 0), ("F", "reverse"): (-1, 0)}[(view, facing)]
    face, k = f["face"], 0 if view == "E" else 1
    if abs(face.d[k]) < 0.01:
        if ground is None and f["region"] == "wall-east" and f["gaps"]:
            sh.add(f["id"], [box2(0.0, WALL, Y_SOFFIT, Y_PARAPET)], near((0.0, WALL, 0, 0, -HALF, HALF), view, facing) - WALL, "body", 0.92, region=f["region"], material="skin")
        return
    front = -(face.n[0] * t[0] + face.n[1] * t[1])
    h = lambda s: face.at(s)[k]
    ends = [face.at(s) for s, _ in f["ring"]]
    key = max(near((p[0], p[0], 0, 0, p[1], p[1]), view, facing) for p in ends)
    pen = VIEW_PEN[sc] if far is not None and key < far else None
    low = min(y for _, y in f["ring"]) if ground is None else ground
    flat = lambda ring: [(h(s), max(y, low)) for s, y in ring]
    span = lambda a, b: sorted((h(a), h(b)))
    if not f.get("glass"):
        sh.add(f["id"], [flat(f["ring"])] + [flat(g) for g in f["gaps"]], key - (0.0 if front > 0.05 else WALL), "body", 0.92, region=f["region"], material="skin", penMm=pen)
    if front <= 0.05:
        return
    for n, ring in enumerate(f["figures"], 1):
        sh.line(f"{f['id']}-roundel-{n}", flat(ring + ring[:1]), key + 0.0005, "texture", material="skin")
    for a, b, ya, yb, kind, *_ in f["ops"]:
        ha, hb = span(a, b)
        if hb - ha < 0.02:
            continue
        box = [box2(ha, hb, ya, yb)]
        if kind == "door":
            sh.add(f["id"] + "-door", box, key + 0.001, "detail", 0.55, material="oak", penMm=pen)
        elif kind == "bar":
            sh.add(f["id"] + "-frame", box, key + 0.001, "detail", 0.3, material="frame", penMm=pen)
        else:
            i = FRAME if sc <= 100 and hb - ha > 0.3 else 0.0
            if i:
                sh.add(f["id"] + "-frame", box + [box2(ha + i, hb - i, ya + i, yb - i)], key + 0.001, "detail", 0.3, material="frame", penMm=pen)
            sh.add(f["id"] + "-glass", [box2(ha + i, hb - i, ya + i, yb - i)], key + 0.002, "glazing", 0.9, region="glazing", material="glass", penMm=pen)
            parts = {"pair": 2, "panels": 4}.get(kind, 1) if sc <= 100 else 1
            for q in range(1, parts):
                m = ha + (hb - ha) * q / parts
                sh.line(f["id"] + "-mullion", [(m, ya + i), (m, yb - i)], key + 0.003, "detail")


def ground_line(sh, els, view, sc, key=3e5):
    """🌍️ The ground of an elevation: everything below the terrain is masked, the terrain is one heavy line along its real levels and a strip of 0.4 m below it carries short strokes."""
    lo, hi = extent(view, sc)
    k = (0, 1) if view == "E" else (4, 5)
    tops = [(max(b[k[0]], lo), min(b[k[1]], hi), b[3]) for b in (bbox(e) for e in els if e.role == "ground" and e.bone == "site" and e.id != "terrain-terrace" and not e.id.startswith("pool-")) if b[k[0]] < hi and b[k[1]] > lo]
    hs = sorted({h for a, b, _ in tops for h in (a, b)})
    line = []
    for a, b in zip(hs, hs[1:]):
        y = max(t for c, d, t in tops if c <= (a + b) / 2 <= d)
        if line and abs(line[-1][1] - y) < 1e-9:
            line[-1] = (b, y)
        else:
            line += [(a, y), (b, y)]
    sh.add("ground-mask", [line + [(hi, -0.9), (lo, -0.9)]], key, "detail", 0.97, mask=True)
    if sc <= 100:
        sh.add("ground-strip", [line + [(h, y - 0.4) for h, y in line[::-1]]], key + 1, "ground", 0.7, material="soil", hatch="soil", penMm=0.1)
        sh.add("ground-lawn", [line + [(h, y - 0.06) for h, y in line[::-1]]], key + 2, "ground", 0.8, material="lawn", penMm=0.1)
    sh.line("ground-line", line, key + 3, "body", penMm=kernel.PENS[sc]["ground"])


def elevation(els, fac, view, facing, sc, drawing=False):
    sh = Sheet(view, sc)
    far = max(near((p[0], p[0], 0, 0, p[1], p[1]), view, facing) for f in fac if not f.get("glass") for p in (f["face"].at(s) for s, _ in f["ring"])) - 2.5 if drawing else None
    for e0 in els:
        if e0.tiny:
            continue
        if drawing and (e0.bone == "pool-water" or e0.bone == "site" and e0.id not in ("entrance-step", "terrain-terrace") and not e0.furn):
            continue
        for e in copies(e0):
            rings = proj(e, view)
            if not (e0.fac or e0.interior and not e0.th):
                key = near(bbox(e), view, facing)
                view_shape(sh, e, rings, key + (-50 if e0.interior else 0), sc, drawing, VIEW_PEN[sc] if far is not None and key < far else None)
    for f in fac:
        facade_shapes(sh, f, view, facing, sc, far, 0.0 if drawing else None)
    if drawing:
        ground_line(sh, els, view, sc)
    return sh


def pitch_lines(sh, sc):
    x0, x1, z0, z1 = PITCH
    mx = (x0 + x1) / 2
    marks = [[(x0, z0), (x1, z0), (x1, z1), (x0, z1), (x0, z0)], [(mx, z0), (mx, z1)]]
    if sc <= 200:
        marks += [circle(mx, 0, 1.5, 24) + [(mx + 1.5, 0)], [(x0, -3), (x0 + 3, -3), (x0 + 3, 3), (x0, 3)], [(x1, -3), (x1 - 3, -3), (x1 - 3, 3), (x1, 3)]]
    for i, m in enumerate(marks):
        sh.line(f"pitch-line-{i + 1}", m, Y_ROOF + 0.001)
    if sc <= 100:
        rs = ROOF_STAIR
        for k in range(5, rs["risers"]):
            x = rs["x0"] + k * rs["going"]
            sh.line(f"pitch-stair-riser-{k}", [(x, rs["z"][0]), (x, rs["z"][1])], Y_ROOF - 0.1, "detail")


def top_view(els, sc, drawing=False):
    sh = Sheet("P", sc)
    for e0 in els:
        if e0.interior or e0.leaf or e0.tiny or e0.mat == "line-paint":
            continue
        for e in copies(e0):
            view_shape(sh, e, proj(e, "P"), bbox(e)[3], sc, drawing)
    pitch_lines(sh, sc)
    return sh


def add_cuts(sh, cuts, sc):
    """Cut faces merged per material into closed poché outlines."""
    for (mat, glazing, bone), polys in cuts.items():
        tone, hatch = cut_style(mat, sc)
        for n, rings in enumerate(dissolve(polys)):
            sh.add(f"cut-{mat}-{bone}-{n + 1}" if bone != "site" else f"cut-{mat}-{n + 1}", [list(r) for r in rings], 1e5, "glazing" if glazing else "body", tone, material=mat, hatch=None if glazing else hatch, penMm=CUT_PEN[sc], cut=True, bone=bone)


def section(els, ax, c, sc):
    view, facing = ("E", "forward") if ax == "z" else ("F", "forward")
    keep = 1 if ax == "z" else -1
    sh, cuts = Sheet(view, sc), {}
    lo, hi = extent(view, sc)
    for e0 in els:
        for e1 in copies(e0):
            if e0.bone == "site" and e0.role == "ground":
                e1 = clip(e1, "x" if ax == "z" else "z", lo, 1)
                e1 = e1 and clip(e1, "x" if ax == "z" else "z", hi, -1)
                if e1 is None:
                    continue
            e = clip(e1, ax, c, keep)
            if e is None:
                continue
            parts = [clip(e, "y", Y_SOFFIT, side) for side in (1, -1)] if e.kind == "mw" and e.face.k == 0 and ax == "x" else [e]
            for part in filter(None, parts):
                view_shape(sh, part, proj(part, view), near(bbox(part), view, facing), sc, True, VIEW_PEN[sc])
            if e0.role == "texture":
                continue
            for rings in cut_face(e1, ax, c):
                if len(rings) > 1:
                    tone, hatch = cut_style(e0.mat, sc)
                    sh.add(e0.id + "-cut", rings, 1e5, "body", tone, material=e0.mat, hatch=hatch, penMm=CUT_PEN[sc], cut=True)
                else:
                    cuts.setdefault((e0.mat, e0.role == "glazing", e0.bone if e0.bone in KEEP else "site"), []).append(rings[0])
    add_cuts(sh, cuts, sc)
    return sh


def cropped(ring, m=0.3):
    for axis, c, keep in ((0, CROP[0] - m, 1), (0, CROP[1] + m, -1), (1, CROP[2] - m, 1), (1, CROP[3] + m, -1)):
        ring = clip_poly(ring, axis, c, keep) if ring else None
    return ring


def floor_plan(els, storey, sc):
    h, lo = LEVEL[storey] + 1.0, LEVEL[storey] - 0.05
    sh, cuts = Sheet("P", sc), {}
    for e0 in els:
        ground = e0.bone in ("site", "pool-water")
        if e0.leaf or e0.stair or e0.furn or e0.role == "texture" or (e0.floor and not ground) or (ground and storey != G):
            continue
        for e1 in copies(e0):
            b = bbox(e1)
            if b[3] <= lo + 1e-9 and not ground:
                continue
            e = clip(e1, "y", h, -1)
            if e is None:
                continue
            rings = proj(e, "P")
            if e0.iw and len(rings) > 1:
                rings = [r[0] for r in dissolve(rings)]
            if ground and sc < 500 and (b[0] < CROP[0] or b[1] > CROP[1] or b[4] < CROP[2] or b[5] > CROP[3]):
                if e0.mat == "soil":
                    continue
                rings = [r for r in (cropped(r) for r in rings[:1]) if r]
            if rings:
                view_shape(sh, e, rings, bbox(e)[3], sc, True)
            for rings in cut_face(e1, "y", h):
                cuts.setdefault((e0.mat, e0.role == "glazing", e0.bone if e0.bone in KEEP else "site"), []).append(rings[0])
    add_cuts(sh, cuts, sc)
    if storey == G and sc < 500:
        (x0, x1, z0, z1), m = CROP, 1.0
        for n, band in enumerate((rect(x0 - m, x0, z0 - m, z1 + m), rect(x1, x1 + m, z0 - m, z1 + m), rect(x0, x1, z0 - m, z0), rect(x0, x1, z1, z1 + m)), 1):
            sh.add(f"ground-edge-mask-{n}", [band], Y_TERRACE + 0.005, "detail", 1.0, mask=True)
    for s, id, use, en, de, outline, _ in ROOMS:
        if s == storey:
            sh.add(f"floor-{id}", [outline], LEVEL[storey], "body", 0.9, material="timber" if use in ("loggia", "terrace") else "screed", penMm=0.1)
    return sh


def dashed(sh, id, pts, key=1.3e5, dash=0.3, gap=0.2, role="detail"):
    n = 0
    for a, b in zip(pts, pts[1:]):
        L = math.dist(a, b)
        if L < 1e-6:
            continue
        m = max(1, round((L + gap) / (dash + gap)))
        d = (L - (m - 1) * gap) / m
        for i in range(m):
            s0, s1 = i * (d + gap), i * (d + gap) + d
            n += 1
            sh.line(f"{id}-{n}", [(a[0] + (b[0] - a[0]) * s0 / L, a[1] + (b[1] - a[1]) * s0 / L), (a[0] + (b[0] - a[0]) * s1 / L, a[1] + (b[1] - a[1]) * s1 / L)], key, role)


def door_symbols(sh, lay, storey, key=1.5e5):
    """Door leaves open at 90 degrees with exact quarter circles; pocket doors as a half-open leaf in the wall axis."""
    for o in lay["openings"]:
        a, b = o["line"]
        if o["kind"] == "door":
            hinge, free = (a, b) if o["swing"]["hinge"] == "start" else (b, a)
            w = math.dist(a, b)
            u = ((free[0] - hinge[0]) / w, (free[1] - hinge[1]) / w)
            n = (-u[1], u[0])
            target = next(r[5] for r in ROOMS if r[1] == o["swing"]["into"])
            if not inside((hinge[0] + u[0] * w / 2 + n[0] * 0.5, hinge[1] + u[1] * w / 2 + n[1] * 0.5), target):
                n = (u[1], -u[0])
            arc = [(hinge[0] + w * (u[0] * math.cos(math.pi / 2 * i / 24) + n[0] * math.sin(math.pi / 2 * i / 24)), hinge[1] + w * (u[1] * math.cos(math.pi / 2 * i / 24) + n[1] * math.sin(math.pi / 2 * i / 24))) for i in range(25)]
            sh.line(o["id"] + "-swing", arc, key)
            sh.line(o["id"] + "-open", [hinge, arc[-1]], key, "detail")
        elif o["kind"] == "sliding":
            w = math.dist(a, b)
            u, m = ((b[0] - a[0]) / w, (b[1] - a[1]) / w), ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
            if o["id"].startswith("door-"):
                sh.line(o["id"] + "-open", [m, b], key, "detail")
            home = next(r[5] for r in ROOMS if r[1] == o["between"][0])
            n = next((n for n in ((-u[1], u[0]), (u[1], -u[0])) if inside((m[0] + n[0] * 0.45, m[1] + n[1] * 0.45), home)), (-u[1], u[0]))
            c, l = (m[0] + n[0] * 0.3, m[1] + n[1] * 0.3), min(0.3, w / 4)
            arrow(sh, o["id"] + "-slides", (c[0] - u[0] * l, c[1] - u[1] * l), (c[0] + u[0] * l, c[1] + u[1] * l), 0.1, key)


def stair_symbol(sh, id, x0, d, risers, going, z, cut, sc, label, key=1.5e5, under=0, rail=0):
    """A flight in plan: risers solid below the break line, dashed above it, the walking line as an arrow from the foot to the head with "up"; `cut` is the riser at the cut plane, None for a flight seen whole from above, whose first `under` risers lie beneath the floor and are dashed."""
    zc = (z[0] + z[1]) / 2
    step = 1 if sc <= 100 else 2
    x = lambda k: x0 + d * k * going
    for k in range(0, risers, step):
        if (cut is None and k >= under) or (cut is not None and k <= cut):
            sh.line(f"{id}-riser-{k + 1}", [(x(k), z[0]), (x(k), z[1])], key, "detail")
        else:
            dashed(sh, f"{id}-riser-{k + 1}", [(x(k), z[0]), (x(k), z[1])], key, 0.12, 0.1, "texture")
    if cut is not None:
        xb = x(cut + 0.5)
        sh.line(f"{id}-break", [(xb - d * 0.18, z[0] - 0.08), (xb + d * 0.18, z[1] + 0.08)], key, "detail")
        sh.line(f"{id}-side-1", [(x(0), z[0]), (xb - d * 0.18, z[0])], key, "detail")
        sh.line(f"{id}-side-2", [(x(0), z[1]), (xb + d * 0.18, z[1])], key, "detail")
        dashed(sh, f"{id}-above-1", [(xb - d * 0.18, z[0]), (x(risers - 1), z[0])], key, 0.12, 0.1, "texture")
        dashed(sh, f"{id}-above-2", [(xb + d * 0.18, z[1]), (x(risers - 1), z[1])], key, 0.12, 0.1, "texture")
    if sc <= 100:
        sh.line(f"{id}-handrail", [(x(0) - d * 0.25, z[rail] + (0.05 if rail == 0 else -0.05)), (x(risers - 1) + d * 0.3, z[rail] + (0.05 if rail == 0 else -0.05))], key, "detail")
    sh.line(f"{id}-foot", circle(x(0) + d * going / 2, zc, 0.05, 8) + [(x(0) + d * going / 2 + 0.05, zc)], key, "detail")
    arrow(sh, f"{id}-arrow", (x(0) + d * going / 2, zc), (x(risers - 1) - d * 0.05, zc), 0.2, key)
    if label and sc <= 200:
        sh.text(f"{id}-up", x(0) - d * MM(sc, 2.6), zc - 0.35 * MM(sc, TEXT_MM), "up", "auf", anchor="middle")


def fixture_symbols(sh, storey, key=1.4e5):
    """Furniture and fittings of the layout as plan symbols at their real sizes."""
    for s, id, kind, r, (x0, x1, z0, z1) in FIXTURES:
        if s != storey or id == "roof-stair":
            continue
        L = lambda nm, pts, role="detail": sh.line(f"{id}-{nm}", pts, key, role)
        box = lambda a0, a1, b0, b1: box2(a0, a1, b0, b1) + [(a0, b0)]
        if id.startswith("shaft-"):
            L("cross-1", [(x0, z0), (x1, z1)], "texture")
            L("cross-2", [(x0, z1), (x1, z0)], "texture")
            continue
        sh.add(f"{id}-outline", [box2(x0, x1, z0, z1)], key - 1, "detail", 0.9, material=FURNITURE.get(kind, (0, "oak"))[1])
        outline = room(r)[5]
        xs, zs = [p[0] for p in outline], [p[1] for p in outline]
        w, dp = x1 - x0, z1 - z0
        long_x = w >= dp
        back = (min((x0 - min(xs), "x0"), (max(xs) - x1, "x1"))[1]) if (long_x if kind in ("bed", "toilet") else not long_x) else (min((z0 - min(zs), "z0"), (max(zs) - z1, "z1"))[1])
        along = lambda t, a=0.0, b=1.0: {"x0": box(x0 + t[0], x0 + t[1], z0 + a * dp, z0 + b * dp), "x1": box(x1 - t[1], x1 - t[0], z0 + a * dp, z0 + b * dp), "z0": box(x0 + a * w, x0 + b * w, z0 + t[0], z0 + t[1]), "z1": box(x0 + a * w, x0 + b * w, z1 - t[1], z1 - t[0])}[back]
        cx, cz = (x0 + x1) / 2, (z0 + z1) / 2
        if kind == "bed":
            if min(w, dp) > 1.2:
                L("pillow-1", along((0.08, 0.5), 0.06, 0.47), "texture")
                L("pillow-2", along((0.08, 0.5), 0.53, 0.94), "texture")
            else:
                L("pillow", along((0.08, 0.5), 0.1, 0.9), "texture")
            L("cover", along((0.65, 0.65))[:2], "texture")
        elif kind == "toilet":
            L("cistern", along((0.0, 0.16)))
            rx, rz = (0.21, 0.17) if long_x else (0.17, 0.21)
            ox = {"x0": 0.08, "x1": -0.08}.get(back, 0.0)
            oz = {"z0": 0.08, "z1": -0.08}.get(back, 0.0)
            L("bowl", [(cx + ox + rx * math.cos(2 * math.pi * i / 16), cz + oz + rz * math.sin(2 * math.pi * i / 16)) for i in range(17)], "texture")
        elif kind == "basin":
            L("bowl", [(cx + 0.36 * w * math.cos(2 * math.pi * i / 16), cz + 0.36 * dp * math.sin(2 * math.pi * i / 16)) for i in range(17)], "texture")
        elif kind == "bath":
            L("inner", box(x0 + 0.08, x1 - 0.08, z0 + 0.08, z1 - 0.08), "texture")
        elif kind == "shower":
            L("fall-1", [(x0, z0), (x1, z1)], "texture")
            L("fall-2", [(x0, z1), (x1, z0)], "texture")
        elif kind in ("wardrobe", "shelf"):
            L("diagonal", [(x0, z0), (x1, z1)], "texture")
        elif kind == "sofa":
            L("back", along((0.0, 0.2)), "texture")
        elif kind in ("washer", "tank"):
            L("drum", circle(cx, cz, 0.36 * min(w, dp), 16) + [(cx + 0.36 * min(w, dp), cz)], "texture")
        elif kind == "kitchen-run":
            for i in range(4):
                hx, hz = (x0 + w / 2 + (i % 2 - 0.5) * 0.28, z0 + 0.9 + (i // 2) * 0.3) if not long_x else (x0 + 0.9 + (i // 2) * 0.3, z0 + dp / 2 + (i % 2 - 0.5) * 0.28)
                L(f"hob-{i + 1}", circle(hx, hz, 0.09, 10) + [(hx + 0.09, hz)], "texture")
            L("sink", box(x0 + 0.1, x1 - 0.1, z0 + 2.0, z0 + 2.8) if not long_x else box(x0 + 2.0, x0 + 2.8, z0 + 0.1, z1 - 0.1), "texture")
            L("tall", [(x0, z1 - 1.2), (x1, z1 - 1.2)] if not long_x else [(x1 - 1.2, z0), (x1 - 1.2, z1)], "texture")


def room_names(sh, storey, sc):
    """🔤 Room name and floor area as two bilingual text shapes per room; a room narrower than its name at the scale carries a number that the legend resolves, and 1:500 carries no room names."""
    h, ha, n = NAME_MM * sc / 1000, AREA_MM * sc / 1000, 0
    for s, id, use, en, de, outline, _ in ROOMS:
        if s != storey:
            continue
        at = LETTERED_AT.get((sc, id))
        x, z = at or LABEL_AT.get(id) or centroid(outline)
        xs = sorted(a[0] + (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) for a, b in zip(outline, outline[1:] + outline[:1]) if (a[1] > z) != (b[1] > z))
        i = next((i for i in range(0, len(xs) - 1, 2) if xs[i] <= x <= xs[i + 1]), 0)
        fig = f"{abs(area(outline)):.1f} m²"
        if not at and sc < 500 and len(xs) >= 2:
            half = lambda wide: max(len(en), len(de)) * GLYPH * h / 2 if wide else max(2 * GLYPH * h, len(fig) * GLYPH * ha) / 2
            for wide in (True, False):
                w = half(wide) + 0.25 * h
                free = [c for cut in (SEC_B, SEC_C) if abs(x - cut) < w for c in (cut - w, cut + w) if xs[i] + w <= c <= xs[i + 1] - w]
                if free or not any(abs(x - cut) < w for cut in (SEC_B, SEC_C)):
                    x = min(free, key=lambda c: abs(c - x)) if free else x
                    break
        if not at and sc < 500 and not (id == "pantry" and sc <= 100) and z - 1.6 * h < SEC_A < z + 1.5 * h:
            zs = sorted(a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]) for a, b in zip(outline, outline[1:] + outline[:1]) if (a[0] > x) != (b[0] > x))
            k = next((k for k in range(0, len(zs) - 1, 2) if zs[k] <= z <= zs[k + 1]), None)
            free = [] if k is None else [c for c in (SEC_A - 1.8 * h, SEC_A + 1.9 * h) if zs[k] + 1.7 * h <= c <= zs[k + 1] - 1.4 * h]
            z = min(free, key=lambda c: abs(c - z)) if free else SEC_A + 0.15 * h
        wdt = 2 * min(x - xs[i], xs[i + 1] - x) - 0.1 if len(xs) >= 2 else 1.0
        fits = max(len(en), len(de)) * GLYPH * h <= wdt
        if sc >= 500:
            continue
        fits = fits and (sc < 200 or max(len(en), len(de)) * GLYPH * h <= wdt - 0.3)
        zs = sorted(a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]) for a, b in zip(outline, outline[1:] + outline[:1]) if (a[0] > x) != (b[0] > x))
        tall = next((zs[k + 1] - zs[k] for k in range(0, len(zs) - 1, 2) if zs[k] <= z <= zs[k + 1]), 9.0)
        fits = fits and (sc < 200 or tall >= 3.4 * h)
        size = PLACE_MM if use in ("terrace", "loggia") else NAME_MM
        if fits or at:
            sh.text(f"room-{id}-name", x, z + 0.3 * h, en, de, size=size)
        else:
            n += 1
            sh.text(f"room-{id}-name", x, z + 0.3 * h, str(n), str(n), size=size)
            sh.text(f"room-{id}-legend", -MM(sc, 34) if storey == U else MM(sc, 1.5), HALF - (n - 2 if storey == U else n + 3.2) * 1.5 * h, f"{n} {en}", f"{n} {de}", anchor="start")
        if len(fig) * GLYPH * ha <= wdt + 0.3:
            sh.text(f"room-{id}-area", x, z - 0.3 * h - 0.85 * ha, fig, fig.replace(".", ","), size=AREA_MM)


def site_lines(sh, lay, sc, crop=CROP, key=1.2e5):
    """The edges of the forecourt and of both streets around the house where the plan crops them, the parked car and the names of the outdoor places."""
    kin = lambda z: xk(z) - KERB_W / SIN
    zk = KERB_Z + KERB_W
    lines = {"forecourt-north": [(xg(-HALF), -HALF), (kin(-HALF), -HALF)], "forecourt-south": [(BED_X, STEP[1]), (kin(STEP[1]), STEP[1])], "kerb": [(SITE_X0, zk), (kin(zk), zk), (kin(SITE_Z1), SITE_Z1)], "street": [(SITE_X0, KERB_Z), (xk(KERB_Z), KERB_Z), (xk(SITE_Z1), SITE_Z1)]}
    for id, pts in lines.items() if crop else ():
        for n, (a, b) in enumerate(zip(pts, pts[1:])):
            seg = [a, b]
            for axis, c, keep in ((0, crop[0], 1), (0, crop[1], -1), (1, crop[2], 1), (1, crop[3], -1)):
                if seg is None:
                    break
                (pa, pb) = seg
                da, db = (pa[axis] - c) * keep, (pb[axis] - c) * keep
                if da < 0 and db < 0:
                    seg = None
                elif da < 0 or db < 0:
                    t = da / (da - db)
                    m = (pa[0] + (pb[0] - pa[0]) * t, pa[1] + (pb[1] - pa[1]) * t)
                    seg = [m, pb] if da < 0 else [pa, m]
            if seg and math.dist(*seg) > 1e-6:
                sh.line(f"site-{id}-{n + 1}", seg, key, "detail")
    if sc <= 100 and crop:
        x0, x1, z0, z1 = CAR
        dashed(sh, "car", [(x0, z0), (x1, z0), (x1, z1), (x0, z1), (x0, z0)], key, 0.2, 0.12, "texture")
        for n, (x0, x1, z0, z1) in enumerate(LOUNGERS, 1):
            sh.line(f"lounger-{n}", box2(x0, x1, z0, z1) + [(x0, z0)], key, "detail")
            sh.line(f"lounger-{n}-head", [(x1 - 0.6, z0), (x1 - 0.6, z1)], key, "texture")
        for id, x, z, en, de in (("carport", 24.6, -3.6, "Carport", "Carport"), ("pool", 10.8, 13.05, "Pool", "Pool"), ("garden-terrace", 2.5, 3.4, "Covered terrace", "Gedeckte Terrasse"), ("pool-terrace", 3.4, 10.9, "Pool terrace", "Poolterrasse"), ("swing", 23.0, 2.75, "Swing", "Schaukel"), ("entrance", 21.9, -0.5, "Entrance", "Eingang")):
            sh.text(f"site-{id}-name", x, z, en, de, size=PLACE_MM)


def high_windows(sh, storey, key=1.2e5):
    """🪟️ The windows above the cut plane as dashed jambs in the wall."""
    for name, face in FACES.items():
        for a, b, ya, yb, _, r in openings(name, storey == U):
            if ya > LEVEL[storey] + 1.0 and r != "void":
                for k, s in enumerate((a, b), 1):
                    dashed(sh, f"{name}-{r}-high-{k}", [face.at(s, 0.0), face.at(s, WALL)], key, 0.08, 0.06, "texture")


def chains(sh, sc, side, at, sets, avoid):
    """📏 The dimension chains of one side, from the building outwards: the first 10 mm from it, the next ones 7 mm apart."""
    for n, (id, pts) in enumerate(sets):
        d = MM(sc, 10 + 7 * n)
        chain(sh, f"dimension-{id}", pts, at + (d if side in ("south", "west") else -d), side in ("east", "west"), avoid=avoid)


def edges(name, upper):
    return [c for o in openings(name, upper) for c in o[:2]]


def plan_notes(sh, storey, lay, sc):
    room_names(sh, storey, sc)
    if sc < 500:
        high_windows(sh, storey)
    if storey == G and sc < 500:
        site_lines(sh, lay, sc)
    s, rs = STAIR, ROOF_STAIR
    if sc <= 100:
        door_symbols(sh, lay, storey)
        fixture_symbols(sh, storey)
    fine, mid = sc == 50, sc <= 100
    size = max(0.2, MM(sc, 1.2))
    if storey == G:
        stair_symbol(sh, "stair", s["x0"], -1, s["risers"], s["going"], s["z"], 6, sc, True)
        if sc < 500:
            north_arrow(sh, CROP[1] - MM(sc, 9), CROP[3] - MM(sc, 9))
            dashed(sh, "upper-storey-over", [(X_GF_REAR, -HALF), (0.0, -HALF), (0.0, HALF), (X_GF_REAR, HALF)], 1.3e5)
            dashed(sh, "cantilever-over", [(X_GF_FRONT, -HALF), (xn(-HALF), -HALF), (xn(HALF), HALF), (xg(HALF), HALF)], 1.3e5)
            dashed(sh, "void-over", VOID + [VOID[0]], 1.3e5, 0.15, 0.15, "texture")
            level_mark(sh, "level-entrance", 16.9, -0.9, size, value=Y_GF)
            level_mark(sh, "level-forecourt", 24.6, -1.2, size, value=0.0)
            level_mark(sh, "level-terrace", 2.5, 5.2, size, value=Y_TERRACE)
            xs = [X_GF_REAR, 9.075, 11.175, 13.575, 15.975, X_GF_FRONT] if mid else [X_GF_REAR, 13.575, X_GF_FRONT]
            chains(sh, sc, "north", -HALF - SPLASH, ([("x-openings", [X_GF_REAR, X_GF_FRONT] + edges("north", False))] if fine else []) + [("x-rooms", xs), ("x-outer", [X_GF_REAR, X_GF_FRONT])], (SEC_B,))
            chains(sh, sc, "south", HALF, [("x-south", [X_GF_REAR, xg(HALF)] + (edges("south", False) if mid else [*DINING]))], (SEC_B,))
            chains(sh, sc, "east", 0.0, ([("z-openings", [-HALF, HALF] + edges("east", False))] if mid else []) + [("z-rooms", [-HALF, -2.825, 0.0, HALF]), ("z-outer", [-HALF, HALF])], (SEC_A,))
    else:
        stair_symbol(sh, "stair", s["x0"], -1, s["risers"], s["going"], s["z"], None, sc, True, under=round((s["x0"] - s["well"]) / s["going"] + 0.5))
        stair_symbol(sh, "pitch-stair", rs["x0"], 1, rs["risers"], rs["going"], rs["z"], 6, sc, True, rail=1)
        if sc < 500:
            north_arrow(sh, XN_N + MM(sc, 9), HALF + MM(sc, 9))
            sh.line("void-cross-1", [VOID[0], VOID[2]], 1.3e5)
            sh.line("void-cross-2", [VOID[1], VOID[3]], 1.3e5)
            sh.text("void-name", (VOID[0][0] + VOID[2][0]) / 2, VOID[0][1] + 0.78 * (VOID[2][1] - VOID[0][1]), "Void", "Luftraum", size=NAME_MM)
            level_mark(sh, "level-upper", 12.4, -2.5, size, value=Y_US)
            xs = [0.0, X_EAST_GLASS, 6.55, 7.925, 11.175, 13.575, 14.875, X_TERRACE + PART / 2, xn(-HALF)] if mid else [0.0, 7.925, X_TERRACE + PART / 2, xn(-HALF)]
            chains(sh, sc, "north", -HALF, ([("x-openings", [0.0, xn(-HALF)] + edges("north", True))] if fine else []) + [("x-rooms", xs), ("x-outer", [0.0, xn(-HALF)])], (SEC_B, SEC_C))
            chains(sh, sc, "south", HALF, [("x-south", [0.0, xn(HALF)] + (edges("south", True) if fine else [VOID[0][0], VOID[1][0]]))], (SEC_B, SEC_C))
            chains(sh, sc, "east", 0.0, [("z-rooms", [-HALF, -ZI, -2.425, 2.425, ZI, HALF] if mid else [-HALF, -2.425, 2.425, HALF]), ("z-outer", [-HALF, HALF])], (SEC_A,))


def section_notes(sh, view, sc, reverse=False):
    """📐 Level marks and two height chains (storeys, overall) for a section or an elevation; marks closer than 3 mm are spread, the moved one keeps a leader to its level."""
    th, last = MM(sc, TEXT_MM), -1e9
    size = max(0.2, MM(sc, 1.2))
    lo, hi = extent(view, sc)
    h1 = hi + MM(sc, 8) + 3 * size if view != "E" else hi - MM(sc, 12) - 3 * size
    for i, y in enumerate((0.0, Y_GF, Y_US, Y_ROOF, Y_PARAPET, Y_FENCE)):
        at = max(y, last + MM(sc, 3.4))
        level_mark(sh, f"level-{i + 1}", h1, at, size, value=y, beside=True)
        if at > y + 1e-9:
            sh.line(f"level-{i + 1}-leader", [(h1 - 3 * size, at), (h1 - 3 * size - MM(sc, 2), y), (h1 - 3 * size - MM(sc, 5), y)], 2e5)
        last = at
    cuts = tuple(lvl + 1.0 for _, _, _, lvl, _ in STOREYS)
    h0 = min(lo + MM(sc, 12), (0.0 if view == "E" else -HALF) - MM(sc, 6))
    chain(sh, "dimension-heights", [0.0, Y_GF, Y_GF_CEIL, Y_US, Y_US_CEIL, Y_ROOF, Y_PARAPET, Y_FENCE], h0, True, avoid=cuts, reverse=reverse)
    chain(sh, "dimension-height-overall", [0.0, Y_FENCE], h0 - MM(sc, 7), True, avoid=cuts, reverse=reverse)


def drawings(els, fac, sc):
    out = []

    def add(id, kind, en, de, sh, facing="forward", section_=None, storey=None):
        d = {"id": id, "kind": kind, "title": T(en, de), "viewpoint": VIEWPOINT[sh.view], "facing": facing}
        if section_:
            d["section"] = {"plane": section_[0], "label": T(section_[1], section_[2]), "retained": "far"}
        if storey:
            d["storey"] = storey
        d["geometry"] = sh.out()
        out.append(d)

    for sid, en, de, lvl, _ in STOREYS:
        sh = floor_plan(els, sid, sc)
        plan_notes(sh, sid, layout(sid), sc)
        add(f"{sid}-plan", "floor-plan", f"{en} plan", f"Grundriss {de}", sh, section_=(round(lvl + 1.0, 3), en, de), storey=sid)
    for id, ax, c, en, de in SECTIONS if sc < 500 else SECTIONS[:1]:
        sh = section(els, ax, c, sc)
        section_notes(sh, sh.view, sc)
        add(id, "section", en, de, sh, section_=(c, id[-1].upper() + "-" + id[-1].upper(), id[-1].upper() + "-" + id[-1].upper()))
    sh = top_view(els, sc, True)
    th = TEXT_MM * sc / 1000
    north_arrow(sh, xo(SITE_Z1) - MM(sc, 10), SITE_Z1 - MM(sc, 10))
    if sc < 500:
        px = FENCE_X[0] + 4.5 * (FENCE_X[1] - FENCE_X[0]) / (RIBS - 1)
        sh.text("pitch-name", px, 3.6 + 0.3 * MM(sc, PLACE_MM), "Football pitch", "Fussballfeld", size=PLACE_MM)
        sh.text("pitch-size", px, 3.6 - 0.3 * MM(sc, PLACE_MM) - 0.85 * MM(sc, AREA_MM), "20 × 12 m", "20 × 12 m", size=AREA_MM)
        level_mark(sh, "level-roof", px, -4.2, max(0.2, MM(sc, 1.2)), value=Y_ROOF)
        add("roof-plan", "roof-plan", "Roof plan", "Dachaufsicht", sh)
    else:
        arrow(sh, "access-arrow", (xk(-0.9) - 0.5, -0.9), (xg(-0.9) + 1.6, -0.9), 1.2)
        sh.text("site-name", SITE_X0 + 2.0, SITE_Z1 - 2.5, "Corner House with Football Roof", "Eckhaus mit Fussballdach", anchor="start")
        level_mark(sh, "level-garden", SITE_X0 + 6.0, SITE_Z1 - 6.0, 0.6 * th, value=0.0)
        level_mark(sh, "level-roof", (PITCH[0] + PITCH[1]) / 2, 3.0, 0.6 * th, value=Y_ROOF)
        add("site-plan", "site-plan", "Site plan", "Lageplan", sh)
    for id, v, facing, en, de in ELEVATIONS:
        sh = elevation(els, fac, v, facing, sc, True)
        section_notes(sh, v, sc, facing == "reverse")
        add(id, "elevation", en, de, sh, facing)
    return out
