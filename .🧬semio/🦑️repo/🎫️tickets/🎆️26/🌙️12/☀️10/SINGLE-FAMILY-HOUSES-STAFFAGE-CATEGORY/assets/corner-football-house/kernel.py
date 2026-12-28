"""🧰️ Kernel of the house author scripts: plan geometry, the element model with its volume solids, the drawing sheet, projections, cuts and annotations. Frame: world x ahead, y up, z left; plan x to the right, z up the page.
@see author-corner-football-house.py"""
import math

BONES = {"site": (0.0, 0.0, 0.0, 0)}


def R(v):
    return round(v + 0.0, 4)


def area(poly):
    return 0.5 * sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly)))


def rect(x0, x1, z0, z1):
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def circle(cx, cz, r, n=24, a0=0.0):
    return [(cx + r * math.cos(math.radians(a0) + 2 * math.pi * i / n), cz + r * math.sin(math.radians(a0) + 2 * math.pi * i / n)) for i in range(n)]


def isect(p, d, q, e):
    den = d[0] * e[1] - d[1] * e[0]
    t = ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / den
    return (p[0] + d[0] * t, p[1] + d[1] * t)


def scan(poly, c, axis):
    """Sorted crossings of the polygon boundary with the line coordinate[axis] = c, as values of the other coordinate."""
    out = []
    n = len(poly)
    for i in range(n):
        a, b = poly[i], poly[(i + 1) % n]
        ca, cb = a[axis], b[axis]
        if (ca <= c < cb) or (cb <= c < ca):
            t = (c - ca) / (cb - ca)
            out.append(a[1 - axis] + t * (b[1 - axis] - a[1 - axis]))
    return sorted(out)


def spans(poly, holes, c, axis):
    xs = scan(poly, c, axis)
    segs = [(xs[i], xs[i + 1]) for i in range(0, len(xs) - 1, 2)]
    for h in holes:
        hs = scan(h, c, axis)
        for i in range(0, len(hs) - 1, 2):
            a, b = hs[i], hs[i + 1]
            nxt = []
            for s0, s1 in segs:
                if b <= s0 or a >= s1:
                    nxt.append((s0, s1))
                else:
                    if a > s0:
                        nxt.append((s0, a))
                    if b < s1:
                        nxt.append((b, s1))
            segs = nxt
    return [(a, b) for a, b in segs if b - a > 1e-6]


class Face:
    """🧭️ A vertical plane given by a point, the unit direction of its stations and the unit normal that points into the wall, all in plan (x, z)."""

    def __init__(self, o, d, n):
        self.o, self.d, self.n = o, d, n
        self.k = 0 if abs(d[0]) > 0.5 else 1

    def at(self, s, t=0.0):
        return (self.o[0] + self.d[0] * s + self.n[0] * t, self.o[1] + self.d[1] * s + self.n[1] * t)

    def station(self, c, t=0.0, k=None):
        """The station whose point at depth t has the coordinate c (x or z, by default the one the face runs along)."""
        k = self.k if k is None else k
        return (c - self.o[k] - self.n[k] * t) / self.d[k]


def between(p, q):
    """🧭️ The face from p to q with its inner side on the left."""
    L = math.dist(p, q)
    d = ((q[0] - p[0]) / L, (q[1] - p[1]) / L)
    return Face(p, d, (-d[1], d[0]))


class El(dict):
    __getattr__ = dict.get


def vp(id, poly, y0, y1, mat, tone=0.7, holes=None, **kw):
    return El(id=id, kind="vp", poly=[tuple(p) for p in poly], holes=[list(h) for h in (holes or [])], y0=y0, y1=y1, mat=mat, tone=tone, bone=kw.pop("bone", "house"), role=kw.pop("role", "body"), **kw)


def xw(id, prof, z0, z1, mat, tone=0.7, holes=None, **kw):
    return El(id=id, kind="xw", poly=[tuple(p) for p in prof], holes=[list(h) for h in (holes or [])], z0=min(z0, z1), z1=max(z0, z1), mat=mat, tone=tone, bone=kw.pop("bone", "house"), role=kw.pop("role", "body"), **kw)


def zw(id, prof, x0, x1, mat, tone=0.7, holes=None, **kw):
    return El(id=id, kind="zw", poly=[tuple(p) for p in prof], holes=[list(h) for h in (holes or [])], x0=min(x0, x1), x1=max(x0, x1), mat=mat, tone=tone, bone=kw.pop("bone", "house"), role=kw.pop("role", "body"), **kw)


def mw(id, face, ta, tb, rings, mat, tone=0.7, figures=(), **kw):
    """🧱️ One layer of a wall between the depths ta and tb of a face: `rings(t)` gives its outline and its holes as (station, height) at a depth, so that its ends and jambs may be mitred; `figures` are sunk through the layer and shown on elevations only."""
    (front, holes), (back, inner) = rings(ta), rings(tb)
    return El(id=id, kind="mw", face=face, ta=ta, tb=tb, front=front, back=back, holes=list(holes), inner=list(inner), figures=list(figures), mat=mat, tone=tone, bone=kw.pop("bone", "house"), role=kw.pop("role", "body"), **kw)


def mw_spans(e, y, back=False):
    """Station intervals of a wall layer that are solid at a height, on its outer or inner side."""
    return spans(e.back if back else e.front, e.inner if back else e.holes, y, 1)


def quaternion(m):
    tr = m[0][0] + m[1][1] + m[2][2]
    if tr > 0:
        q = [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1], 1 + tr]
    elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
        q = [1 + m[0][0] - m[1][1] - m[2][2], m[0][1] + m[1][0], m[0][2] + m[2][0], m[2][1] - m[1][2]]
    elif m[1][1] > m[2][2]:
        q = [m[0][1] + m[1][0], 1 + m[1][1] - m[0][0] - m[2][2], m[1][2] + m[2][1], m[0][2] - m[2][0]]
    else:
        q = [m[0][2] + m[2][0], m[1][2] + m[2][1], 1 + m[2][2] - m[0][0] - m[1][1], m[1][0] - m[0][1]]
    L = math.sqrt(sum(v * v for v in q))
    return [round(v / L + 0.0, 6) for v in q]


def pipe(id, pts, r, mat, tone=0.45, **kw):
    return El(id=id, kind="pipe", pts=[tuple(p) for p in pts], r=r, mat=mat, tone=tone, bone=kw.pop("bone", "house"), role=kw.pop("role", "body"), **kw)


def copies(e):
    """World-space copies of an element (its repeat expanded)."""
    n, (dx, dy, dz) = e.rep or (1, (0, 0, 0))
    out = []
    for i in range(n):
        c = El(e)
        c["rep"] = None
        c["id"] = e.id if n == 1 else f"{e.id}-{i + 1}"
        ox, oy, oz = dx * i, dy * i, dz * i
        if e.kind == "mw":
            pass
        elif e.kind == "vp":
            c["poly"] = [(x + ox, z + oz) for x, z in e.poly]
            c["holes"] = [[(x + ox, z + oz) for x, z in h] for h in e.holes]
            c["y0"], c["y1"] = e.y0 + oy, e.y1 + oy
        elif e.kind == "xw":
            c["poly"] = [(x + ox, y + oy) for x, y in e.poly]
            c["holes"] = [[(x + ox, y + oy) for x, y in h] for h in e.holes]
            c["z0"], c["z1"] = e.z0 + oz, e.z1 + oz
        elif e.kind == "zw":
            c["poly"] = [(z + oz, y + oy) for z, y in e.poly]
            c["holes"] = [[(z + oz, y + oy) for z, y in h] for h in e.holes]
            c["x0"], c["x1"] = e.x0 + ox, e.x1 + ox
        else:
            c["pts"] = [(x + ox, y + oy, z + oz) for x, y, z in e.pts]
        out.append(c)
    return out


def bbox(e):
    """(x0, x1, y0, y1, z0, z1) of one copy."""
    if e.kind == "mw":
        q = [e.face.at(s, t) for ring, t in ((e.front, e.ta), (e.back, e.tb)) for s, _ in ring]
        ys = [y for _, y in e.front]
        return (min(p[0] for p in q), max(p[0] for p in q), min(ys), max(ys), min(p[1] for p in q), max(p[1] for p in q))
    if e.kind == "vp":
        xs, zs = [p[0] for p in e.poly], [p[1] for p in e.poly]
        return (min(xs), max(xs), e.y0, e.y1, min(zs), max(zs))
    if e.kind == "xw":
        xs, ys = [p[0] for p in e.poly], [p[1] for p in e.poly]
        return (min(xs), max(xs), min(ys), max(ys), e.z0, e.z1)
    if e.kind == "zw":
        zs, ys = [p[0] for p in e.poly], [p[1] for p in e.poly]
        return (e.x0, e.x1, min(ys), max(ys), min(zs), max(zs))
    xs, ys, zs = [p[0] for p in e.pts], [p[1] for p in e.pts], [p[2] for p in e.pts]
    return (min(xs) - e.r, max(xs) + e.r, min(ys) - e.r, max(ys) + e.r, min(zs) - e.r, max(zs) + e.r)


def volume(e):
    n = (e.rep or (1, 0))[0]
    if e.kind == "mw":
        net = lambda ring, holes: abs(area(ring)) - sum(abs(area(h)) for h in holes)
        return ((net(e.front, e.holes) + net(e.back, e.inner)) / 2 - sum(abs(area(f)) for f in e.figures)) * (e.tb - e.ta)
    if e.kind == "pipe":
        return n * math.pi * e.r * e.r * sum(math.dist(e.pts[i], e.pts[i + 1]) for i in range(len(e.pts) - 1))
    a = abs(area(e.poly)) - sum(abs(area(h)) for h in e.holes)
    t = (e.y1 - e.y0) if e.kind == "vp" else (e.z1 - e.z0) if e.kind == "xw" else (e.x1 - e.x0)
    return n * a * t


def untwisted(pts):
    """🌀 One rotation per station of a round pipe, [x, y, z, w]: the section stands across the centre line (central difference, as the loft does on its own) and its x axis is carried from station to station without turning about the pipe, so that no stretch of the tube is wrung to a waist where the centre line passes the bone axis."""
    out, x = [], None
    for k in range(len(pts)):
        a, b = pts[max(k - 1, 0)], pts[min(k + 1, len(pts) - 1)]
        L = math.dist(a, b)
        t = [(b[i] - a[i]) / L for i in range(3)]
        if x is None:
            x = [1 - t[0] * t[0], -t[1] * t[0], -t[2] * t[0]]
            if math.hypot(*x) < 1e-6:
                x = [-t[0] * t[2], -t[1] * t[2], 1 - t[2] * t[2]]
        d = sum(x[i] * t[i] for i in range(3))
        x = [x[i] - d * t[i] for i in range(3)]
        L = math.hypot(*x)
        x = [v / L for v in x]
        y = [t[1] * x[2] - t[2] * x[1], t[2] * x[0] - t[0] * x[2], t[0] * x[1] - t[1] * x[0]]
        m = [[x[0], y[0], t[0]], [x[1], y[1], t[1]], [x[2], y[2], t[2]]]
        out.append(quaternion(m))
    return out


def triangulate(ring, holes):
    """🔺️ Triangles of a polygon with holes as indices into ring + holes: every hole is joined to the outline by a bridge at its leftmost corner, then ears are cut, tested against the reflex corners near them only."""
    pts = [p for r in (ring, *holes) for p in r]
    turn = lambda a, b, c: (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    opens = lambda a, b, c, p: (turn(a, b, p) > 0 and turn(b, c, p) > 0) if turn(a, b, c) > 0 else (turn(a, b, p) > 0 or turn(b, c, p) > 0)
    loop, at = list(range(len(ring))), len(ring)
    if area(ring) < 0:
        loop.reverse()
    chains = []
    for h in holes:
        q = list(range(at, at + len(h)))
        at += len(h)
        if area(h) > 0:
            q.reverse()
        m = min(range(len(q)), key=lambda i: pts[q[i]])
        chains.append(q[m:] + q[:m])
    for q in sorted(chains, key=lambda q: pts[q[0]]):
        p, best = pts[q[0]], None
        for i, a in enumerate(loop):
            a, b = pts[a], pts[loop[(i + 1) % len(loop)]]
            if a[1] >= p[1] >= b[1] and a[1] != b[1]:
                x = a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
                if x <= p[0] + 1e-12 and (best is None or x > best[0]):
                    best = (x, i if a[0] > b[0] else (i + 1) % len(loop))
        x, i = best
        m = pts[loop[i]]
        if abs(m[1] - p[1]) > 1e-12 or m[0] < x - 1e-12:
            reach = [(abs(p[1] - pts[v][1]) / max(p[0] - pts[v][0], 1e-12), -pts[v][0], j) for j, v in enumerate(loop) if pts[v][0] < p[0] and turn(pts[loop[j - 1]], pts[v], pts[loop[(j + 1) % len(loop)]]) <= 0 and pts[v] != m and inside_triangle(pts[v], p, m, (x, p[1]))]
            i = min(reach)[2] if reach else i
        i = next(j for j, v in enumerate(loop) if pts[v] == pts[loop[i]] and opens(pts[loop[j - 1]], pts[v], pts[loop[(j + 1) % len(loop)]], p))
        loop = loop[:i + 1] + q + [q[0]] + loop[i:]
    n = len(loop)
    after, before = [(i + 1) % n for i in range(n)], [(i - 1) % n for i in range(n)]
    cell = 0.5
    reflex = {}
    for i in range(n):
        if turn(pts[loop[before[i]]], pts[loop[i]], pts[loop[after[i]]]) <= 0:
            reflex.setdefault((int(pts[loop[i]][0] // cell), int(pts[loop[i]][1] // cell)), []).append(i)
    gone, out, i, stuck = set(), [], 0, 0
    while n - len(gone) > 2:
        a, b, c = pts[loop[before[i]]], pts[loop[i]], pts[loop[after[i]]]
        ear = turn(a, b, c) > 1e-12
        if ear:
            xs, ys = [v[0] for v in (a, b, c)], [v[1] for v in (a, b, c)]
            near = (j for u in range(int(min(xs) // cell), int(max(xs) // cell) + 1) for v in range(int(min(ys) // cell), int(max(ys) // cell) + 1) for j in reflex.get((u, v), ()))
            ear = not any(j not in gone and pts[loop[j]] not in (a, b, c) and inside_triangle(pts[loop[j]], a, b, c) for j in near)
        if ear:
            out.append((loop[before[i]], loop[i], loop[after[i]]))
            gone.add(i)
            after[before[i]], before[after[i]] = after[i], before[i]
            stuck = 0
        else:
            stuck += 1
            assert stuck <= n, "no ear left"
        i = after[i]
    return out


def inside_triangle(p, a, b, c):
    """Whether p lies in or on a triangle, whatever its sense."""
    s = [(v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]) for u, v in ((a, b), (b, c), (c, a))]
    return min(s) >= -1e-12 or max(s) <= 1e-12


def mitred(e, origin):
    """🧩️ A wall layer with oblique ends or jambs as a closed shell: both sides triangulated on their own, joined by the reveals of the outline and of every hole."""
    sides = [(e.front, e.holes + e.figures, e.ta), (e.back, e.inner + e.figures, e.tb)]
    vertices, triangles, base = [], [], []
    left = -e.face.d[1] * e.face.n[0] + e.face.d[0] * e.face.n[1] > 0
    for side, (ring, holes, t) in enumerate(sides):
        base.append(len(vertices))
        for s, y in [p for r in (ring, *holes) for p in r]:
            x, z = e.face.at(s, t)
            vertices.append([R(x - origin[0]), R(y - origin[1]), R(z - origin[2])])
        out = left == bool(side)
        triangles += [[base[side] + v for v in (tri if out else tri[::-1])] for tri in triangulate(ring, holes)]
    at = 0
    for number, ring in enumerate((e.front, *e.holes, *e.figures)):
        n = len(ring)
        ccw = (area(ring) > 0) == (number == 0)
        for i in range(n):
            a, b = at + i, at + (i + 1) % n
            quad = (a, b, base[1] + b, base[1] + a)
            quad = quad if ccw == left else quad[::-1]
            triangles += [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]]
        at += n
    edges = {(t[i], t[(i + 1) % 3]) for t in triangles for i in range(3)}
    assert len(edges) == 3 * len(triangles) and all((b, a) in edges for a, b in edges), f"{e.id} is not closed"
    return {"vertices": vertices, "triangles": triangles}


def solid(e):
    """The volume solid of an element in the frame of its bone."""
    ox, oy, oz, ang = BONES[e.bone]
    s = {"id": e.id, "bone": e.bone, "material": e.mat, "role": e.role, "tone": e.tone}
    for flag in ("slender", "sheet", "texture", "envelope"):
        if e.get(flag):
            s[flag] = True
    if e.faces:
        s["sectionFaces"] = e.faces
    P2 = lambda pts: [[R(a), R(b)] for a, b in pts]
    if e.kind == "mw":
        d, n = e.face.d, e.face.n
        holes = e.holes + e.figures
        if e.front != e.back or e.holes != e.inner:
            s.update(kind="polyhedron", creaseDeg=30, **mitred(e, (ox, oy, oz)))
            return s
        if e.face.k == 1 and abs(d[0]) < 1e-9:
            f0, f1 = sorted(e.face.at(0, t)[0] - ox for t in (e.ta, e.tb))
            s.update(kind="extrude", plane="yz", profile=P2([(y - oy, u - oz) for u, y in e.front]), **{"from": R(f0), "to": R(f1)})
            hs = [P2([(y - oy, u - oz) for u, y in h]) for h in holes]
        elif abs(d[1]) < 1e-9:
            f0, f1 = sorted(e.face.at(0, t)[1] - oz for t in (e.ta, e.tb))
            s.update(kind="extrude", plane="xy", profile=P2([(u - ox, y - oy) for u, y in e.front]), **{"from": R(f0), "to": R(f1)})
            hs = [P2([(u - ox, y - oy) for u, y in h]) for h in holes]
        else:
            s.update(kind="extrude", plane="xy", profile=P2([(u, y - oy) for u, y in e.front]), **{"from": R(e.ta), "to": R(e.tb)})
            s["transform"] = {"rotation": quaternion([[d[0], 0, n[0]], [0, 1, 0], [d[1], 0, n[1]]]), "translation": [R(e.face.o[0] - ox), 0, R(e.face.o[1] - oz)]}
            hs = [P2([(u, y - oy) for u, y in h]) for h in holes]
    elif e.kind == "vp":
        if ang == -90:
            s.update(kind="extrude", plane="yz", profile=P2([(x - ox, z - oz) for x, z in e.poly]), **{"from": R(-(e.y1 - oy)), "to": R(-(e.y0 - oy))})
            hs = [P2([(x - ox, z - oz) for x, z in h]) for h in e.holes]
        else:
            s.update(kind="extrude", plane="zx", profile=P2([(z - oz, x - ox) for x, z in e.poly]), **{"from": R(e.y0 - oy), "to": R(e.y1 - oy)})
            hs = [P2([(z - oz, x - ox) for x, z in h]) for h in e.holes]
    elif e.kind == "xw":
        s.update(kind="extrude", plane="xy", profile=P2([(x - ox, y - oy) for x, y in e.poly]), **{"from": R(e.z0 - oz), "to": R(e.z1 - oz)})
        hs = [P2([(x - ox, y - oy) for x, y in h]) for h in e.holes]
    elif e.kind == "zw":
        s.update(kind="extrude", plane="yz", profile=P2([(y - oy, z - oz) for z, y in e.poly]), **{"from": R(e.x0 - ox), "to": R(e.x1 - ox)})
        hs = [P2([(y - oy, z - oz) for z, y in h]) for h in e.holes]
    else:
        loc = (lambda x, y, z: [R(-(y - oy)), R(x - ox), R(z - oz)]) if ang == -90 else (lambda x, y, z: [R(x - ox), R(y - oy), R(z - oz)])
        at = [loc(*p) for p in e.pts]
        s.update(kind="loft", sections=[{"at": a, "rx": e.r, "ry": e.r, "rotation": q} for a, q in zip(at, untwisted(at))], capStart=True, capEnd=True)
        hs = []
    if hs:
        s["holes"] = hs
    if e.rep:
        n, (dx, dy, dz) = e.rep
        s["repeat"] = {"count": n, "translation": [R(dx), R(dy), R(dz)]}
    return s


def notched(a0, a1, y0, y1, doors):
    pts = [(a0, y0)]
    for a, b, top in sorted(doors):
        pts += [(a, y0), (a, top), (b, top), (b, y0)]
    return pts + [(a1, y0), (a1, y1), (a0, y1)]



def offset(poly, t):
    n = len(poly)
    faces = [between(poly[i], poly[(i + 1) % n]) for i in range(n)]
    return [isect(faces[i - 1].at(0, t), faces[i - 1].d, faces[i].at(0, t), faces[i].d) for i in range(n)]


PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.25},
    500: {"body": 0.13, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.18},
}
CUT_PEN = {50: 0.5, 100: 0.35, 200: 0.25, 500: 0.18}
HATCH_OF = {"concrete": "concrete", "skin": "concrete", "eps": "eps", "soil": "soil", "timber": "timber", "gravel": "gravel", "partition": "partition"}
CUT_TONE = {"concrete": 0.82, "eps": 0.97, "skin": 0.6, "partition": 0.9, "soil": 0.9, "lawn": 0.75, "paving": 0.7, "gravel": 0.85, "glass": 0.6, "timber": 0.85, "screed": 0.7, "steel": 0.2, "steel-turquoise": 0.3, "steel-white": 0.9, "roof-turf": 0.4, "roof-gravel": 0.5, "water": 0.65, "aluminium": 0.3, "rope": 0.4, "net": 0.9, "frame": 0.2, "oak": 0.85, "door": 0.95, "ceramic": 0.95, "unit": 0.45, "safety-glass": 0.6, "asphalt": 0.45, "stone": 0.8, "epdm": 0.6, "line-paint": 0.97}


def T(en, de):
    return {"en": en, "de": de}


def r3(v):
    v = round(v, 3)
    return 0.0 if v == 0 else v



PRINT_FEATURE_MM = 0.24
TEXT_MM = 1.8
NAME_MM = 2.5
PLACE_MM = 2.2
AREA_MM = 1.8
GLYPH = 0.52
PRINT_MIN_MM = 0.2


def thinness(ring):
    """📏 Narrowest width of a ring in metres: the smaller of its bounding box side and twice its area over its perimeter."""
    hs, vs = [q[0] for q in ring], [q[1] for q in ring]
    area = abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1]))) / 2
    per = sum(math.dist(a, b) for a, b in zip(ring, ring[1:] + ring[:1]))
    return min(max(hs) - min(hs), max(vs) - min(vs), 2 * area / per if per else 0.0)


class Sheet:
    """📄 Collects the shapes of one drawing, names them uniquely and ranks them by their painter key."""

    def __init__(self, view, sc):
        self.view, self.sc, self.items, self.ids, self.texts = view, sc, [], {}, []

    def text(self, id, x, y, en, de, size=TEXT_MM, anchor="middle", rotation=0):
        self.texts.append({"kind": "text", "id": id, "x": r3(x), "y": r3(y), "text": T(en, de), "sizeMm": size, "anchor": anchor, **({"rotationDeg": rotation} if rotation else {})})

    def add(self, id, rings, key=0.0, role="body", tone=0.9, filled=True, closed=True, bone="site", **kw):
        rings = [r for r in rings if len(r) >= (3 if closed else 2)]
        if not rings:
            return
        if filled and closed and len(rings) == 1 and thinness(rings[0]) < PRINT_FEATURE_MM * self.sc / 1000:
            filled, rings = False, [rings[0] + [rings[0][0]]]
            closed = False
        n = self.ids.get(id, 0)
        self.ids[id] = n + 1
        sid = id if n == 0 else f"{id}-{n + 1}"
        ox, oy, oz, ang = BONES.get(bone, (0, 0, 0, 0))
        if self.view == "E" and bone != "site":
            f = (lambda p: (-(p[1] - oy), p[0] - ox)) if ang == -90 else (lambda p: (p[0] - ox, p[1] - oy))
            rings = [[f(p) for p in r] for r in rings]
        s = {"id": sid, "bone": bone, "role": role, "z": 0, "filled": filled, "tone": tone}
        for k in ("region", "material", "hatch", "penMm", "cut", "mask"):
            if kw.get(k) is not None:
                s[k] = kw[k]
        if len(rings) == 1:
            s.update(kind="poly", points=[[r3(a), r3(b)] for a, b in rings[0]], closed=closed)
        else:
            s.update(kind="path", d=" ".join("M" + " L".join(f"{r3(a)},{r3(b)}" for a, b in r) + " Z" for r in rings))
        self.items.append((key, len(self.items), s))

    def line(self, id, pts, key=1e6, role="texture", **kw):
        self.add(id, [pts], key, role, 0.2, False, False, **kw)

    def out(self):
        res = []
        ordered = sorted(self.items, key=lambda t: (t[0], t[1]))
        thr, boxes = PRINT_MIN_MM * self.sc / 1000, []
        for _, _, s in ordered:
            b = None
            if s["kind"] == "poly" and s["filled"] and len(s["points"]) == 4:
                hs, vs = sorted({q[0] for q in s["points"]}), sorted({q[1] for q in s["points"]})
                if len(hs) == 2 and len(vs) == 2:
                    b = [hs[0], hs[1], vs[0], vs[1]]
            boxes.append(b)
        for i, a in enumerate(boxes):
            if a is None:
                continue
            for j, b in enumerate(boxes[i + 1:], i + 1):
                if b is None or ordered[j][2]["bone"] != ordered[i][2]["bone"]:
                    continue
                for k in (0, 2):
                    m = 2 - k
                    if b[m] <= a[m] + 1e-6 and b[m + 1] >= a[m + 1] - 1e-6 and b[k] < a[k + 1] and b[k + 1] > a[k]:
                        if 1e-6 < b[k] - a[k] < thr:
                            a[k] = b[k]
                        if 1e-6 < a[k + 1] - b[k + 1] < thr:
                            a[k + 1] = b[k + 1]
            ordered[i][2]["points"] = [[r3(a[0]), r3(a[2])], [r3(a[1]), r3(a[2])], [r3(a[1]), r3(a[3])], [r3(a[0]), r3(a[3])]]
        for rank, (_, _, s) in enumerate(ordered):
            s["z"] = rank
            res.append(s)
        return res + self.texts


def box2(a0, a1, b0, b1):
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def tube(pts, r, a, b, d, n=8):
    """🧪 Outline of a round pipe of radius r seen along the world axis d on the paper axes (a, b): the centre line widened to r, each end closed by the half ellipse of its end face (flat where the pipe ends in the paper plane, a half circle where it runs towards the viewer), a pipe that only runs towards the viewer a circle."""
    def bulge(i):
        p, q = pts[max(i - 1, 0)], pts[min(i + 1, len(pts) - 1)]
        return r * abs(q[d] - p[d]) / (math.dist(p, q) or 1.0)

    q = []
    for i, p in enumerate(pts):
        if q and math.hypot(p[a] - q[-1][0], p[b] - q[-1][1]) < 1e-6:
            q[-1] = (q[-1][0], q[-1][1], max(q[-1][2], bulge(i)))
        else:
            q.append((p[a], p[b], bulge(i)))
    if len(q) == 1:
        return circle(q[0][0], q[0][1], r, 12)
    far = max(q, key=lambda p: math.hypot(p[0] - q[0][0], p[1] - q[0][1]))
    l = math.hypot(far[0] - q[0][0], far[1] - q[0][1])
    u = ((far[0] - q[0][0]) / l, (far[1] - q[0][1]) / l)
    cap = lambda c, t, nn, bg: [(c[0] + nn[0] * r * math.cos(math.pi * k / n) + t[0] * bg * math.sin(math.pi * k / n), c[1] + nn[1] * r * math.cos(math.pi * k / n) + t[1] * bg * math.sin(math.pi * k / n)) for k in range(1, n)] if bg > 1e-6 else []
    if all(abs((p[0] - q[0][0]) * u[1] - (p[1] - q[0][1]) * u[0]) < 1e-6 for p in q):
        s = [(p[0] - q[0][0]) * u[0] + (p[1] - q[0][1]) * u[1] for p in q]
        lo, hi = min(s), max(s)
        blo, bhi = max(p[2] for p, v in zip(q, s) if v < lo + 1e-6), max(p[2] for p, v in zip(q, s) if v > hi - 1e-6)
        at = lambda v, w: (q[0][0] + u[0] * v - u[1] * w, q[0][1] + u[1] * v + u[0] * w)
        nn = (u[1], -u[0])
        return [at(lo, -r), at(hi, -r)] + cap(at(hi, 0), u, nn, bhi) + [at(hi, r), at(lo, r)] + cap(at(lo, 0), (-u[0], -u[1]), (-nn[0], -nn[1]), blo)
    left, right, tan = [], [], []
    for i, p in enumerate(q):
        g, h = q[max(i - 1, 0)], q[min(i + 1, len(q) - 1)]
        l = math.hypot(h[0] - g[0], h[1] - g[1])
        t = ((h[0] - g[0]) / l, (h[1] - g[1]) / l)
        tan.append(t)
        left.append((p[0] - t[1] * r, p[1] + t[0] * r))
        right.append((p[0] + t[1] * r, p[1] - t[0] * r))
    t0, t1 = tan[0], tan[-1]
    return left + cap(q[-1], t1, (-t1[1], t1[0]), q[-1][2]) + right[::-1] + cap(q[0], (-t0[0], -t0[1]), (t0[1], -t0[0]), q[0][2])


def proj(e, view):
    """Rings of the projection of one element copy: view E (x, y), F (z, y), P (x, z)."""
    b = bbox(e)
    if e.kind == "mw":
        if view == "P":
            return mw_plan(e, *(merged(mw_spans(e, b[2] + 1e-3, side) + mw_spans(e, b[3] - 1e-3, side)) for side in (False, True)))
        k = 0 if view == "E" else 1
        h = lambda s: e.face.at(s, e.ta)[k]
        if abs(e.face.d[k]) < 0.01:
            return [box2(b[0], b[1], b[2], b[3]) if view == "E" else box2(b[4], b[5], b[2], b[3])]
        return [[(h(s), y) for s, y in r] for r in (e.front, *e.holes, *e.figures)]
    if e.kind in ("xw", "zw") and view == "P" and e.low:
        return [box2(a, c, e.z0, e.z1) if e.kind == "xw" else box2(e.x0, e.x1, a, c) for a, c in e.low]
    if e.kind == "vp":
        if view == "P":
            return [e.poly] + e.holes
        return [box2(b[0], b[1], e.y0, e.y1)] if view == "E" else [box2(b[4], b[5], e.y0, e.y1)]
    if e.kind == "xw":
        if view == "E":
            return [e.poly] + e.holes
        return [box2(e.z0, e.z1, b[2], b[3])] if view == "F" else [box2(b[0], b[1], e.z0, e.z1)]
    if e.kind == "zw":
        if view == "F":
            return [e.poly] + e.holes
        return [box2(e.x0, e.x1, b[2], b[3])] if view == "E" else [box2(e.x0, e.x1, b[4], b[5])]
    return [tube(e.pts, e.r, *{"E": (0, 1, 2), "F": (2, 1, 0), "P": (0, 2, 1)}[view])]


def merged(segs):
    out = []
    for a, b in sorted(segs):
        if out and a <= out[-1][1] + 1e-6:
            out[-1] = (out[-1][0], max(out[-1][1], b))
        else:
            out.append((a, b))
    return out


def mw_plan(e, front, back):
    """Plan outlines of a wall layer from its solid station intervals on both sides."""
    return [[e.face.at(a, e.ta), e.face.at(b, e.ta), e.face.at(d, e.tb), e.face.at(c, e.tb)] for (a, b), (c, d) in zip(front, back)]


def clip_poly(poly, axis, c, keep):
    out = []
    n = len(poly)
    inside = (lambda p: p[axis] >= c - 1e-9) if keep > 0 else (lambda p: p[axis] <= c + 1e-9)
    for i in range(n):
        a, b = poly[i], poly[(i + 1) % n]
        if inside(a):
            out.append(a)
        if inside(a) != inside(b) and abs(b[axis] - a[axis]) > 1e-12:
            t = (c - a[axis]) / (b[axis] - a[axis])
            out.append((a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])))
    return out if len(out) >= 3 and abs(area(out)) > 1e-9 else None


def clip(e, ax, c, keep):
    """The part of an element copy on one side of an axis plane (ax 'x', 'y' or 'z'; keep +1 above, -1 below), or None."""
    b = bbox(e)
    lo, hi = {"x": (b[0], b[1]), "y": (b[2], b[3]), "z": (b[4], b[5])}[ax]
    if (keep > 0 and hi <= c + 1e-9) or (keep < 0 and lo >= c - 1e-9):
        return None
    if (keep > 0 and lo >= c - 1e-9) or (keep < 0 and hi <= c + 1e-9):
        return e
    o = El(e)
    rng = lambda a0, a1: (max(a0, c), a1) if keep > 0 else (a0, min(a1, c))
    if e.kind == "mw":
        k = {"x": 0, "z": 1}.get(ax)
        if ax != "y" and k != e.face.k:
            return e
        for ring, holes, t in (("front", "holes", e.ta), ("back", "inner", e.tb)):
            at, side = (1, keep) if ax == "y" else (0, keep * (1 if e.face.d[k] > 0 else -1))
            cc = c if ax == "y" else e.face.station(c, t)
            o[ring] = clip_poly(e[ring], at, cc, side)
            if o[ring] is None:
                return None
            o[holes] = [h for h in (clip_poly(h, at, cc, side) for h in e[holes]) if h]
        o["figures"] = [f for f in e.figures if all((p[at] >= cc) == (side > 0) for p in f)]
        return o
    if ax == "y" and e.kind in ("xw", "zw"):
        ylo, yhi = rng(lo, hi)
        o["low"] = merged(spans(e.poly, e.holes, ylo + 1e-3, 1) + spans(e.poly, e.holes, yhi - 1e-3, 1))
    if e.kind == "pipe":
        k = {"x": 0, "y": 1, "z": 2}[ax]
        pts = [p for p in e.pts if (p[k] >= c if keep > 0 else p[k] <= c)]
        if len(pts) < 2:
            return None
        o["pts"] = pts
        return o
    plane_axis = {"vp": {"x": 0, "z": 1}, "xw": {"x": 0, "y": 1}, "zw": {"z": 0, "y": 1}}[e.kind].get(ax)
    if plane_axis is None:
        if e.kind == "vp":
            o["y0"], o["y1"] = rng(e.y0, e.y1)
        elif e.kind == "xw":
            o["z0"], o["z1"] = rng(e.z0, e.z1)
        else:
            o["x0"], o["x1"] = rng(e.x0, e.x1)
        return o
    poly = clip_poly(e.poly, plane_axis, c, keep)
    if poly is None:
        return None
    o["poly"] = poly
    o["holes"] = [h for h in (clip_poly(h, plane_axis, c, keep) for h in e.holes) if h]
    return o


def cut_face(e, ax, c):
    """Rings groups of the cut of one element copy by an axis plane, in the coordinates of the drawing that looks along that axis."""
    b = bbox(e)
    lo, hi = {"x": (b[0], b[1]), "y": (b[2], b[3]), "z": (b[4], b[5])}[ax]
    if not (lo + 1e-6 < c < hi - 1e-6):
        return []
    if e.kind == "mw":
        if ax == "y":
            return [[q] for q in mw_plan(e, mw_spans(e, c), mw_spans(e, c, True))]
        k = {"x": 0, "z": 1}[ax]
        if k != e.face.k:
            return []
        s0, s1 = e.face.station(c, e.ta), e.face.station(c, e.tb)
        h = sorted(e.face.at(s, t)[1 - k] for s, t in ((s0, e.ta), (s1, e.tb)))
        return [[box2(*h, a, bb)] for a, bb in spans(e.front, e.holes, s0, 0)]
    if e.kind == "pipe":
        k = {"x": 0, "y": 1, "z": 2}[ax]
        o = [i for i in range(3) if i != k]
        pick = (lambda p: (p[0], p[2])) if ax == "y" else (lambda p: (p[2], p[1])) if ax == "x" else (lambda p: (p[0], p[1]))
        out = []
        for i in range(len(e.pts) - 1):
            p, q = e.pts[i], e.pts[i + 1]
            if (p[k] - c) * (q[k] - c) < 0:
                t = (c - p[k]) / (q[k] - p[k])
                m = tuple(p[j] + t * (q[j] - p[j]) for j in range(3))
                out.append([circle(*pick(m), e.r, 12)])
        return out
    if e.kind == "vp":
        if ax == "y":
            return [[e.poly] + e.holes]
        return [[box2(a, bb, e.y0, e.y1)] for a, bb in spans(e.poly, e.holes, c, 1 if ax == "z" else 0)]
    if e.kind == "xw":
        if ax == "z":
            return [[e.poly] + e.holes]
        if ax == "y":
            return [[box2(a, bb, e.z0, e.z1)] for a, bb in spans(e.poly, e.holes, c, 1)]
        return [[box2(e.z0, e.z1, a, bb)] for a, bb in spans(e.poly, e.holes, c, 0)]
    if ax == "x":
        return [[e.poly] + e.holes]
    if ax == "y":
        return [[box2(e.x0, e.x1, a, bb)] for a, bb in spans(e.poly, e.holes, c, 1)]
    return [[box2(e.x0, e.x1, a, bb)] for a, bb in spans(e.poly, e.holes, c, 0)]


def cut_style(mat, sc):
    if sc >= 200:
        return (0.25 if mat not in ("soil", "glass", "water", "lawn", "gravel", "paving") else CUT_TONE[mat]), None
    if sc == 100 and mat in ("concrete", "skin"):
        return 0.4, None
    return CUT_TONE.get(mat, 0.8), HATCH_OF.get(mat)


def arrow(sh, id, a, b, size=0.25, key=2e5):
    d = math.dist(a, b)
    ux, uy = (b[0] - a[0]) / d, (b[1] - a[1]) / d
    sh.line(id, [a, b], key)
    sh.line(id + "-head", [(b[0] - ux * size - uy * size * 0.4, b[1] - uy * size + ux * size * 0.4), b, (b[0] - ux * size + uy * size * 0.4, b[1] - uy * size - ux * size * 0.4)], key)


def chain(sh, id, pts_h, v, vertical=False, key=2e5, avoid=(), reverse=False):
    """📏 A dimension chain: one line with a 45 degree tick of 1.5 mm at every station and a figure in metres per segment, turned by 90 degrees on a vertical chain and moved off the lines listed in avoid."""
    pts_h = sorted(set(round(p, 3) for p in pts_h))
    tick = 0.00053 * sh.sc
    sh.line(id, [(v, pts_h[0] - tick), (v, pts_h[-1] + tick)] if vertical else [(pts_h[0] - tick, v), (pts_h[-1] + tick, v)], key)
    for i, h in enumerate(pts_h):
        c = (v, h) if vertical else (h, v)
        sh.line(f"{id}-tick-{i + 1}", [(c[0] - tick, c[1] - tick), (c[0] + tick, c[1] + tick)], key, "detail")
    th = TEXT_MM * sh.sc / 1000
    for i, (a, b) in enumerate(zip(pts_h, pts_h[1:])):
        fig = f"{b - a:.2f}" if sh.sc <= 100 else f"{b - a:.1f}"
        w = len(fig) * GLYPH * th
        if b - a < w + 0.4 * th:
            continue
        m, pad = (a + b) / 2, w / 2 + 0.9 * th
        for c in avoid:
            if abs(m - c) < pad:
                m = next((q for q in ((c - pad, c + pad) if vertical else (c + pad, c - pad)) if a + w / 2 <= q <= b - w / 2), None)
                break
        if m is None:
            continue
        x, y = (v + (1 if reverse else -1) * 0.45 * th, m) if vertical else (m, v + 0.45 * th)
        sh.text(f"{id}-figure-{i + 1}", x, y, fig, fig.replace(".", ","), rotation=90 if vertical else 0)


def level_mark(sh, id, h, y, size=0.25, key=2e5, value=None, beside=False):
    """🔻 A level mark; its figure in metres with sign stands above the mark in plan and beside it in sections and elevations."""
    sh.line(id, [(h - size, y + size), (h, y), (h + size, y + size), (h - size, y + size)], key)
    sh.line(id + "-line", [(h - 3 * size, y), (h + 3 * size, y)], key)
    if value is not None:
        fig = "±0.00" if abs(value) < 0.005 else f"{value:+.2f}".replace("-", "−")
        th = TEXT_MM * sh.sc / 1000
        x, t = (h + size + 0.4 * th, y + 0.45 * th) if beside else (h, y + size + 0.4 * th)
        sh.text(id + "-figure", x, t, fig, fig.replace(".", ","), anchor="start" if beside else "middle")


def north_arrow(sh, x, z, key=2e5):
    """🧭️ The north arrow of every plan: a circle of 8 mm on paper, one needle through its centre with one half filled, the letter N outside the circle at the tip; north is -z, down the page."""
    r = 0.004 * sh.sc
    tip, tail, w = (x, z - r), (x, z + r), 0.3 * r
    sh.line("north-arrow-ring", circle(x, z, r, 32) + [(x + r, z)], key, "detail")
    sh.add("north-arrow", [[tip, (x - w, z + 0.94 * r), tail]], key, "body", 0.12)
    sh.line("north-arrow-needle", [tip, (x + w, z + 0.94 * r), tail], key, "detail")
    sh.text("north-letter", x, z - r - 1.15 * NAME_MM * sh.sc / 1000, "N", "N", size=NAME_MM)


def dissolve(polys):
    """🫧️ Union outlines of polygons that touch along edges without overlapping: shared edge parts cancel, the rest chains into rings (outer rings first, each followed by its holes)."""
    P = lambda p: (round(p[0], 4), round(p[1], 4))
    rings = []
    for q in polys:
        q = [P(p) for p in q]
        q = [p for i, p in enumerate(q) if p != q[i - 1]]
        if len(q) >= 3 and abs(area(q)) > 1e-7:
            rings.append(q if area(q) > 0 else q[::-1])
    pts = sorted({p for q in rings for p in q})
    edges = {}
    for q in rings:
        for a, b in zip(q, q[1:] + q[:1]):
            dx, dy = b[0] - a[0], b[1] - a[1]
            L2 = dx * dx + dy * dy
            on = [(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / L2, p) for p in pts if min(a[0], b[0]) - 1e-9 <= p[0] <= max(a[0], b[0]) + 1e-9 and min(a[1], b[1]) - 1e-9 <= p[1] <= max(a[1], b[1]) + 1e-9 and abs((p[0] - a[0]) * dy - (p[1] - a[1]) * dx) < 2e-4 * math.sqrt(L2)]
            chain_ = [p for t, p in sorted(on) if -1e-9 <= t <= 1 + 1e-9]
            for u, v in zip(chain_, chain_[1:]):
                if u == v:
                    continue
                if (v, u) in edges and edges[(v, u)] > 0:
                    edges[(v, u)] -= 1
                else:
                    edges[(u, v)] = edges.get((u, v), 0) + 1
    nxt = {}
    for (u, v), n in edges.items():
        if n > 0:
            nxt.setdefault(u, []).append(v)
    loops = []
    while nxt:
        start = next(iter(nxt))
        loop, cur, prev = [start], start, None
        while True:
            outs = nxt[cur]
            if len(outs) > 1 and prev is not None:
                ang = lambda v: (math.atan2(v[1] - cur[1], v[0] - cur[0]) - math.atan2(prev[1] - cur[1], prev[0] - cur[0])) % (2 * math.pi)
                v = min(outs, key=ang)
            else:
                v = outs[0]
            outs.remove(v)
            if not outs:
                del nxt[cur]
            if v == start:
                break
            loop.append(v)
            prev, cur = cur, v
            if cur not in nxt:
                break
        clean = [p for i, p in enumerate(loop) if abs((loop[i - 1][0] - p[0]) * (loop[(i + 1) % len(loop)][1] - p[1]) - (loop[i - 1][1] - p[1]) * (loop[(i + 1) % len(loop)][0] - p[0])) > 1e-7]
        if len(clean) >= 3:
            loops.append(clean)
    outer = [l for l in loops if area(l) > 0]
    holes = [l for l in loops if area(l) < 0]
    inside = lambda p, q: sum(1 for a, b in zip(q, q[1:] + q[:1]) if (a[1] > p[1]) != (b[1] > p[1]) and p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])) % 2 == 1
    return [[o] + [h for h in holes if inside(((h[0][0] + h[1][0]) / 2 + 0, (h[0][1] + h[1][1]) / 2), o) or inside(h[0], o)] for o in outer]
