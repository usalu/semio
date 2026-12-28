"""🧮️ Geometry kernel of the house author script: world-axis prisms, their cuts and their projections (python3, stdlib only).

World frame: x ahead (downhill, south), y up, z left (east). A prism is a polygon swept along one world axis.
"""
import math

AX = {"x": 0, "y": 1, "z": 2}
"""🧭️ Axis name to index."""

PROFILE = {"z": (0, 1), "x": (1, 2), "y": (2, 0)}
"""🗺️ The two world axes of a prism profile per sweep axis, in the order of the extrude planes xy, yz, zx."""

PLANE = {"z": "xy", "x": "yz", "y": "zx"}
"""🛬️ The extrude plane of the volume schema per sweep axis."""

VIEW = {"elevation": (0, 1, 2), "front": (2, 1, 0), "plan": (0, 2, 1)}
"""📐️ Paper x axis, paper y axis and view axis per viewpoint."""

NEAR = {("elevation", "forward"): -1, ("elevation", "reverse"): 1, ("front", "forward"): 1, ("front", "reverse"): -1, ("plan", "forward"): 1}
"""🔭️ Sign of the view axis towards the viewer per viewpoint and facing."""


def rnd(v):
    """🔢️ Rounds to a tenth of a millimetre."""
    return round(v + 0.0, 4)


def rect(a0, a1, b0, b1):
    """⬛️ A rectangle as a counter-clockwise ring."""
    return [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def area(poly):
    """📏️ Signed area of a ring."""
    return sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly))) / 2


def centroid(poly):
    """🎯️ Centroid of a ring."""
    a = area(poly)
    cx = sum((poly[i][0] + poly[(i + 1) % len(poly)][0]) * (poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1]) for i in range(len(poly))) / (6 * a)
    cy = sum((poly[i][1] + poly[(i + 1) % len(poly)][1]) * (poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1]) for i in range(len(poly))) / (6 * a)
    return cx, cy


class Prism:
    """🧱️ A polygon with holes swept along a world axis, with what the lists and drawings need to know about it."""

    def __init__(self, id, ax, poly, lo, hi, mat, bone="house", role="body", tone=0.7, holes=(), region=None, inside=False, face=None, **flags):
        self.id, self.ax, self.lo, self.hi, self.mat, self.bone, self.role, self.tone = id, ax, min(lo, hi), max(lo, hi), mat, bone, role, tone
        self.poly = poly if area(poly) > 0 else poly[::-1]
        self.holes = [h if area(h) < 0 else h[::-1] for h in holes]
        self.region, self.inside, self.face, self.flags = region, inside, face, flags

    def volume(self):
        """🧊️ Volume in cubic metres."""
        return (area(self.poly) + sum(area(h) for h in self.holes)) * (self.hi - self.lo)

    def com(self):
        """⚖️ Centre of volume in world coordinates (holes ignored)."""
        i, j = PROFILE[self.ax]
        c = centroid(self.poly)
        p = [0, 0, 0]
        p[i], p[j], p[AX[self.ax]] = c[0], c[1], (self.lo + self.hi) / 2
        return p

    def bounds(self):
        """📦️ Axis-aligned bounds as three intervals."""
        i, j = PROFILE[self.ax]
        b = [None, None, None]
        b[i] = (min(p[0] for p in self.poly), max(p[0] for p in self.poly))
        b[j] = (min(p[1] for p in self.poly), max(p[1] for p in self.poly))
        b[AX[self.ax]] = (self.lo, self.hi)
        return b

    def solid(self, origin):
        """🧩️ The extrude solid of the volume schema in the frame of a bone that rests at `origin` without rotation."""
        i, j = PROFILE[self.ax]
        k = AX[self.ax]
        out = {"id": self.id, "kind": "extrude", "bone": self.bone, "material": self.mat, "role": self.role, "tone": self.tone, "profile": [[rnd(p[0] - origin[i]), rnd(p[1] - origin[j])] for p in self.poly], "plane": PLANE[self.ax], "from": rnd(self.lo - origin[k]), "to": rnd(self.hi - origin[k])}
        if self.holes:
            out["holes"] = [[[rnd(p[0] - origin[i]), rnd(p[1] - origin[j])] for p in h] for h in self.holes]
        for key in ("slender", "sheet", "texture"):
            if self.flags.get(key):
                out[key] = True
        return out

    def face_area(self, direction):
        """🌡️ Area of the faces whose outward normal lies within 45 degrees of `direction` such as `+y`."""
        sign, axis = (1 if direction[0] == "+" else -1), AX[direction[1]]
        if axis == AX[self.ax]:
            return area(self.poly) + sum(area(h) for h in self.holes)
        i, j = PROFILE[self.ax]
        total = 0.0
        for ring in [self.poly] + self.holes:
            for n in range(len(ring)):
                a, b = ring[n], ring[(n + 1) % len(ring)]
                normal = (b[1] - a[1], -(b[0] - a[0]))
                length = math.hypot(*normal)
                if length == 0:
                    continue
                component = (normal[0] if axis == i else normal[1]) / length * sign
                if component > 0.7072:
                    total += length * (self.hi - self.lo)
        return total


def clip(poly, index, lo, hi):
    """✂️ Sutherland-Hodgman clip of a ring to lo <= coordinate[index] <= hi."""
    for bound, keep in ((lo, 1), (hi, -1)):
        out = []
        for n in range(len(poly)):
            a, b = poly[n], poly[(n + 1) % len(poly)]
            ina, inb = (a[index] - bound) * keep >= -1e-9, (b[index] - bound) * keep >= -1e-9
            if ina:
                out.append(a)
            if ina != inb:
                t = (bound - a[index]) / (b[index] - a[index])
                out.append((a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])))
        poly = out
        if not poly:
            return []
    return poly


def strips(poly, index, lo, hi):
    """🪵️ A ring cut into strips between its distinct coordinates along `index` inside [lo, hi]: (from, to, least, greatest of the other coordinate), neighbouring strips of equal extent merged."""
    stops = sorted({min(max(p[index], lo), hi) for p in poly})
    out = []
    for a, b in zip(stops, stops[1:]):
        if b - a < 1e-9:
            continue
        kept = clip(poly, index, a + 1e-7, b - 1e-7)
        if len(kept) < 3:
            continue
        other = [p[1 - index] for p in kept]
        o0, o1 = min(other), max(other)
        if o1 - o0 < 1e-6:
            continue
        if out and abs(out[-1][1] - a) < 1e-9 and abs(out[-1][2] - o0) < 1e-6 and abs(out[-1][3] - o1) < 1e-6:
            out[-1] = (out[-1][0], b, o0, o1)
        else:
            out.append((a, b, o0, o1))
    return out


def project(prism, viewpoint, facing="forward", lo=-1e9, hi=1e9):
    """📽️ The outlines of the part of a prism with view coordinate in [lo, hi]: a list of (rings in paper coordinates, nearness), one entry per depth step of a profile that is not convex along the view axis; larger nearness is nearer to the viewer."""
    px, py, v = VIEW[viewpoint]
    k = AX[prism.ax]
    i, j = PROFILE[prism.ax]
    sign = NEAR[(viewpoint, facing)]
    if k == v:
        if prism.hi <= lo + 1e-9 or prism.lo >= hi - 1e-9:
            return []
        order = (lambda p: (p[0], p[1])) if (i, j) == (px, py) else (lambda p: (p[1], p[0]))
        return [([[order(p) for p in ring] for ring in [prism.poly] + prism.holes], sign * (min(prism.hi, hi) if sign > 0 else max(prism.lo, lo)))]
    index = 0 if i == v else 1
    out = []
    for a, b, o0, o1 in strips(prism.poly, index, lo, hi):
        out.append(([rect(prism.lo, prism.hi, o0, o1) if k == px else rect(o0, o1, prism.lo, prism.hi)], sign * (b if sign > 0 else a)))
    return out


def cut(prism, viewpoint, plane):
    """🔪️ The section faces of a prism on the plane view-coordinate = plane, as a list of ring lists in paper coordinates."""
    px, py, v = VIEW[viewpoint]
    k = AX[prism.ax]
    i, j = PROFILE[prism.ax]
    if k == v:
        return [project(prism, viewpoint)[0][0]] if prism.lo + 1e-9 < plane < prism.hi - 1e-9 else []
    index = 0 if i == v else 1
    crossings = []
    for ring in [prism.poly] + prism.holes:
        for n in range(len(ring)):
            a, b = ring[n], ring[(n + 1) % len(ring)]
            if (a[index] - plane) * (b[index] - plane) < 0:
                t = (plane - a[index]) / (b[index] - a[index])
                crossings.append(a[1 - index] + t * (b[1 - index] - a[1 - index]))
    crossings.sort()
    faces = []
    for n in range(0, len(crossings) - 1, 2):
        o0, o1 = crossings[n], crossings[n + 1]
        if o1 - o0 > 1e-6:
            faces.append([rect(prism.lo, prism.hi, o0, o1) if k == px else rect(o0, o1, prism.lo, prism.hi)])
    return faces


def rings_shape(rings):
    """✏️ The shape geometry of a ring list: a closed poly, or an even-odd path when there are holes."""
    if len(rings) == 1:
        return {"kind": "poly", "points": [[rnd(x), rnd(y)] for x, y in rings[0]], "closed": True}
    return {"kind": "path", "d": " ".join("M " + " L ".join(f"{rnd(x)} {rnd(y)}" for x, y in ring) + " Z" for ring in rings)}


def shift(geometry, dx, dy):
    """↔️ A shape geometry moved by (-dx, -dy): world to the frame of a bone resting at (dx, dy)."""
    if dx == 0 and dy == 0:
        return geometry
    if geometry["kind"] == "poly":
        return {**geometry, "points": [[rnd(x - dx), rnd(y - dy)] for x, y in geometry["points"]]}
    tokens, out, pending = geometry["d"].split(), [], []
    for token in tokens:
        if token in ("M", "L", "Z"):
            out.append(token)
        else:
            pending.append(float(token))
            if len(pending) == 2:
                out += [str(rnd(pending[0] - dx)), str(rnd(pending[1] - dy))]
                pending = []
    return {"kind": "path", "d": " ".join(out)}


def part_volume(prism, x0):
    """⚖️ Volume of the part of a prism with world x >= x0 (the part a cantilever carries)."""
    k = AX[prism.ax]
    if k == 0:
        return (area(prism.poly) + sum(area(h) for h in prism.holes)) * max(0.0, prism.hi - max(prism.lo, x0))
    index = 0 if PROFILE[prism.ax][0] == 0 else 1
    total = 0.0
    for ring in [prism.poly] + prism.holes:
        kept = clip(ring, index, x0, 1e9)
        if len(kept) >= 3:
            total += area(kept)
    return total * (prism.hi - prism.lo)


def inside(point, rings):
    """🎯️ Whether a point lies inside a ring list (even-odd)."""
    hit = False
    for ring in rings:
        for n in range(len(ring)):
            a, b = ring[n], ring[(n + 1) % len(ring)]
            if (a[1] > point[1]) != (b[1] > point[1]) and point[0] < a[0] + (point[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]):
                hit = not hit
    return hit


def union(shapes, minus=()):
    """🧩️ The union of rectilinear ring lists less the ring lists of `minus`, as a list of parts, each an outer ring with its holes: one poché without seams."""
    key = lambda v: round(v, 5)
    xs = sorted({key(p[0]) for rings in list(shapes) + list(minus) for ring in rings for p in ring})
    ys = sorted({key(p[1]) for rings in list(shapes) + list(minus) for ring in rings for p in ring})
    ix, iy = {x: n for n, x in enumerate(xs)}, {y: n for n, y in enumerate(ys)}
    nx, ny = len(xs) - 1, len(ys) - 1
    if nx < 1 or ny < 1:
        return []
    grid = [[False] * ny for _ in range(nx)]
    for group, value in ((shapes, True), (minus, False)):
        for rings in group:
            bx = [ix[key(p[0])] for ring in rings for p in ring]
            by = [iy[key(p[1])] for ring in rings for p in ring]
            plain = len(rings) == 1 and len(rings[0]) == 4
            for a in range(min(bx), max(bx)):
                for b in range(min(by), max(by)):
                    if plain or inside(((xs[a] + xs[a + 1]) / 2, (ys[b] + ys[b + 1]) / 2), rings):
                        grid[a][b] = value
    full = lambda a, b: 0 <= a < nx and 0 <= b < ny and grid[a][b]
    edges = {}
    for a in range(nx):
        for b in range(ny):
            if not grid[a][b]:
                continue
            if not full(a, b - 1):
                edges.setdefault((a, b), []).append((a + 1, b))
            if not full(a + 1, b):
                edges.setdefault((a + 1, b), []).append((a + 1, b + 1))
            if not full(a, b + 1):
                edges.setdefault((a + 1, b + 1), []).append((a, b + 1))
            if not full(a - 1, b):
                edges.setdefault((a, b + 1), []).append((a, b))
    loops = []
    while edges:
        start = next(iter(edges))
        loop, at, before = [start], start, None
        while True:
            options = edges[at]
            if len(options) > 1 and before is not None:
                d = (at[0] - before[0], at[1] - before[1])
                options.sort(key=lambda n: (n[0] - at[0]) * -d[1] + (n[1] - at[1]) * d[0])
            following = options.pop()
            if not options:
                del edges[at]
            before, at = at, following
            if at == start:
                break
            loop.append(at)
        ring = [(xs[a], ys[b]) for a, b in loop]
        ring = [p for n, p in enumerate(ring) if not ((ring[n - 1][0] == p[0] == ring[(n + 1) % len(ring)][0]) or (ring[n - 1][1] == p[1] == ring[(n + 1) % len(ring)][1]))]
        loops.append(ring)
    outers = [[ring] for ring in loops if area(ring) > 0]
    for hole in (ring for ring in loops if area(ring) < 0):
        probe = ((hole[0][0] + hole[1][0]) / 2, (hole[0][1] + hole[1][1]) / 2)
        owner = min((part for part in outers if inside(probe, part[:1])), key=lambda part: area(part[0]))
        owner.append(hole)
    return outers


def rectilinear(rings):
    """📐️ Whether every edge of a ring list runs along an axis."""
    return all(abs(ring[n][0] - ring[(n + 1) % len(ring)][0]) < 1e-9 or abs(ring[n][1] - ring[(n + 1) % len(ring)][1]) < 1e-9 for ring in rings for n in range(len(ring)))


class Field:
    """⛰️ A terrain as a height field over a grid in plan: every cell has a top that is level or falls evenly along x, the block below reaches a flat datum; one closed polyhedron without seams between coplanar cells."""

    def __init__(self, id, xs, zs, top, datum, mat, tone):
        self.id, self.xs, self.zs, self.datum, self.mat, self.tone = id, xs, zs, datum, mat, tone
        self.tops = [[top((xs[i], xs[i + 1]), (zs[j], zs[j + 1])) for j in range(len(zs) - 1)] for i in range(len(xs) - 1)]
        self.bone, self.role, self.region, self.inside, self.face, self.ax = "site", "ground", "terrain", False, None, None

    def cell(self, i, j):
        """🔲️ The heights of a cell at its two x ends; the datum outside the grid."""
        if 0 <= i < len(self.xs) - 1 and 0 <= j < len(self.zs) - 1:
            return self.tops[i][j]
        return (self.datum, self.datum)

    def height(self, x, z):
        """📍️ Terrain level at a point in plan."""
        i = max(n for n in range(len(self.xs) - 1) if self.xs[n] <= x + 1e-9)
        j = max(n for n in range(len(self.zs) - 1) if self.zs[n] <= z + 1e-9)
        h0, h1 = self.tops[i][j]
        return h0 + (h1 - h0) * (x - self.xs[i]) / (self.xs[i + 1] - self.xs[i])

    def profile_x(self, z):
        """📈️ The ground line along x at a z as a polyline (x, y) with its steps."""
        j = max(n for n in range(len(self.zs) - 1) if self.zs[n] <= z + 1e-9)
        line = []
        for i in range(len(self.xs) - 1):
            line += [(self.xs[i], self.tops[i][j][0]), (self.xs[i + 1], self.tops[i][j][1])]
        return tidy(line)

    def profile_z(self, x):
        """📉️ The ground line along z at an x as a polyline (z, y) with its steps."""
        i = min(max(n for n in range(len(self.xs) - 1) if self.xs[n] <= x + 1e-9), len(self.xs) - 2)
        t = (x - self.xs[i]) / (self.xs[i + 1] - self.xs[i])
        line = []
        for j in range(len(self.zs) - 1):
            h = self.tops[i][j][0] + (self.tops[i][j][1] - self.tops[i][j][0]) * t
            line += [(self.zs[j], h), (self.zs[j + 1], h)]
        return tidy(line)

    def above(self, plane):
        """🔪️ The rectangles in plan (x, z) where the terrain rises above a horizontal plane."""
        out = []
        for i in range(len(self.xs) - 1):
            for j in range(len(self.zs) - 1):
                h0, h1 = self.tops[i][j]
                x0, x1 = self.xs[i], self.xs[i + 1]
                if max(h0, h1) <= plane + 1e-9:
                    continue
                if min(h0, h1) < plane:
                    xc = x0 + (x1 - x0) * (plane - h0) / (h1 - h0)
                    x0, x1 = (x0, xc) if h0 > plane else (xc, x1)
                if x1 - x0 > 1e-6:
                    out.append([rect(x0, x1, self.zs[j], self.zs[j + 1])])
        return out

    def volume(self):
        """🧊️ Volume of the block."""
        return sum((sum(self.tops[i][j]) / 2 - self.datum) * (self.xs[i + 1] - self.xs[i]) * (self.zs[j + 1] - self.zs[j]) for i in range(len(self.xs) - 1) for j in range(len(self.zs) - 1))

    def surface(self):
        """🌱️ Area of the tops."""
        return sum(math.hypot(self.xs[i + 1] - self.xs[i], self.tops[i][j][1] - self.tops[i][j][0]) * (self.zs[j + 1] - self.zs[j]) for i in range(len(self.xs) - 1) for j in range(len(self.zs) - 1))

    def solid(self, origin):
        """🧩️ The polyhedron solid of the volume schema: welded vertices, every edge shared by exactly two triangles, normals outward."""
        index, vertices, triangles = {}, [], []
        xs, zs = self.xs, self.zs

        def vertex(p):
            k = (rnd(p[0]), rnd(p[1]), rnd(p[2]))
            if k not in index:
                index[k] = len(vertices)
                vertices.append(list(k))
            return index[k]

        def tri(a, b, c, normal):
            u, w = [b[n] - a[n] for n in range(3)], [c[n] - a[n] for n in range(3)]
            cross = (u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0])
            if sum(v * v for v in cross) < 1e-18:
                return
            ids = [vertex(a), vertex(b), vertex(c)]
            triangles.append(ids if sum(cross[n] * normal[n] for n in range(3)) > 0 else ids[::-1])

        def levels(a, b):
            found = set()
            for i, end in ((a - 1, 1), (a, 0)):
                for j in (b - 1, b):
                    found.add(rnd(self.cell(i, j)[end] if 0 <= i < len(xs) - 1 and 0 <= j < len(zs) - 1 else self.datum))
            return sorted(found)

        def zipper(left, right, normal):
            i = j = 0
            while i < len(left) - 1 or j < len(right) - 1:
                if i < len(left) - 1 and (j == len(right) - 1 or (i + 1) * max(len(right) - 1, 1) <= (j + 1) * max(len(left) - 1, 1)):
                    tri(left[i], right[j], left[i + 1], normal)
                    i += 1
                else:
                    tri(left[i], right[j], right[j + 1], normal)
                    j += 1

        for i in range(len(xs) - 1):
            for j in range(len(zs) - 1):
                h0, h1 = self.tops[i][j]
                a, b, c, d = (xs[i], h0, zs[j]), (xs[i + 1], h1, zs[j]), (xs[i + 1], h1, zs[j + 1]), (xs[i], h0, zs[j + 1])
                tri(a, b, c, (0, 1, 0))
                tri(a, c, d, (0, 1, 0))
                a, b, c, d = [(p[0], self.datum, p[2]) for p in (a, b, c, d)]
                tri(a, b, c, (0, -1, 0))
                tri(a, c, d, (0, -1, 0))
        for a in range(len(xs)):
            for j in range(len(zs) - 1):
                ha, hb = self.cell(a - 1, j)[1], self.cell(a, j)[0]
                if abs(ha - hb) < 1e-9:
                    continue
                lo, hi = min(ha, hb), max(ha, hb)
                chain = lambda b: [(xs[a], h, zs[b]) for h in levels(a, b) if lo - 1e-9 <= h <= hi + 1e-9]
                zipper(chain(j), chain(j + 1), (1 if ha > hb else -1, 0, 0))
        for b in range(len(zs)):
            for i in range(len(xs) - 1):
                pa, pb = self.cell(i, b - 1), self.cell(i, b)
                if abs(pa[0] - pb[0]) < 1e-9 and abs(pa[1] - pb[1]) < 1e-9:
                    continue
                chain = lambda a, end: [(xs[a], h, zs[b]) for h in levels(a, b) if min(pa[end], pb[end]) - 1e-9 <= h <= max(pa[end], pb[end]) + 1e-9]
                zipper(chain(i, 0), chain(i + 1, 1), (0, 0, 1 if sum(pa) > sum(pb) else -1))
        seen = {}
        for t in triangles:
            for n in range(3):
                seen[(t[n], t[(n + 1) % 3])] = seen.get((t[n], t[(n + 1) % 3]), 0) + 1
        open_edges = [(vertices[a], vertices[b]) for (a, b), count in seen.items() if count != 1 or seen.get((b, a)) != 1]
        assert not open_edges, f"terrain polyhedron is not closed: {open_edges[:6]}"
        return {"id": self.id, "kind": "polyhedron", "creaseDeg": 30, "bone": self.bone, "material": self.mat, "role": self.role, "tone": self.tone, "vertices": [[rnd(v[0] - origin[0]), rnd(v[1] - origin[1]), rnd(v[2] - origin[2])] for v in vertices], "triangles": triangles}


class Sheet:
    """🌱️ A thin layer that lies on some cells of a grid in plan and follows their tops (level or falling evenly along x), such as the lawn on the soil: one closed polyhedron per call, its rim closed where the layer ends."""

    def __init__(self, id, xs, zs, tops, thickness, mat, tone):
        self.id, self.xs, self.zs, self.tops, self.thickness, self.mat, self.tone = id, xs, zs, tops, thickness, mat, tone
        self.bone, self.role, self.region, self.inside, self.face, self.ax = "site", "ground", None, False, None, None

    def solid(self, origin):
        """🧩️ The polyhedron solid of the volume schema: welded vertices, every edge shared by exactly two triangles, normals outward."""
        index, vertices, triangles = {}, [], []
        xs, zs, t = self.xs, self.zs, self.thickness

        def vertex(p):
            k = (rnd(p[0]), rnd(p[1]), rnd(p[2]))
            if k not in index:
                index[k] = len(vertices)
                vertices.append(list(k))
            return index[k]

        def quad(a, b, c, d, normal):
            for p, q, r in ((a, b, c), (a, c, d)):
                u, w = [q[n] - p[n] for n in range(3)], [r[n] - p[n] for n in range(3)]
                cross = (u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0])
                ids = [vertex(p), vertex(q), vertex(r)]
                triangles.append(ids if sum(cross[n] * normal[n] for n in range(3)) > 0 else ids[::-1])

        for (i, j), (h0, h1) in self.tops.items():
            x0, x1, z0, z1 = xs[i], xs[i + 1], zs[j], zs[j + 1]
            quad((x0, h0, z0), (x1, h1, z0), (x1, h1, z1), (x0, h0, z1), (0, 1, 0))
            quad((x0, h0 - t, z0), (x1, h1 - t, z0), (x1, h1 - t, z1), (x0, h0 - t, z1), (0, -1, 0))
            for key, x, h, normal in (((i - 1, j), x0, h0, (-1, 0, 0)), ((i + 1, j), x1, h1, (1, 0, 0))):
                if key not in self.tops:
                    quad((x, h, z0), (x, h, z1), (x, h - t, z1), (x, h - t, z0), normal)
                else:
                    assert abs(self.tops[key][1 if key[0] < i else 0] - h) < 1e-9, f"the layer {self.id} steps between two of its cells at x {x}"
            for key, z, normal in (((i, j - 1), z0, (0, 0, -1)), ((i, j + 1), z1, (0, 0, 1))):
                if key not in self.tops:
                    quad((x0, h0, z), (x1, h1, z), (x1, h1 - t, z), (x0, h0 - t, z), normal)
                else:
                    assert max(abs(self.tops[key][0] - h0), abs(self.tops[key][1] - h1)) < 1e-9, f"the layer {self.id} steps between two of its cells at z {z}"
        seen = {}
        for tri in triangles:
            for n in range(3):
                seen[(tri[n], tri[(n + 1) % 3])] = seen.get((tri[n], tri[(n + 1) % 3]), 0) + 1
        open_edges = [(vertices[a], vertices[b]) for (a, b), count in seen.items() if count != 1 or seen.get((b, a)) != 1]
        assert not open_edges, f"layer polyhedron is not closed: {open_edges[:6]}"
        return {"id": self.id, "kind": "polyhedron", "creaseDeg": 30, "bone": self.bone, "material": self.mat, "role": self.role, "tone": self.tone, "vertices": [[rnd(v[0] - origin[0]), rnd(v[1] - origin[1]), rnd(v[2] - origin[2])] for v in vertices], "triangles": triangles}


def tidy(line):
    """🧹️ A polyline without repeated and collinear points."""
    out = []
    for p in line:
        if out and abs(out[-1][0] - p[0]) < 1e-9 and abs(out[-1][1] - p[1]) < 1e-9:
            continue
        while len(out) >= 2 and abs((out[-1][0] - out[-2][0]) * (p[1] - out[-2][1]) - (out[-1][1] - out[-2][1]) * (p[0] - out[-2][0])) < 1e-9:
            out.pop()
        out.append(p)
    return out
