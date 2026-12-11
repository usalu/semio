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


def project(prism, viewpoint, lo=-1e9, hi=1e9):
    """📽️ The outline of the part of a prism with view coordinate in [lo, hi], as rings in paper coordinates (first the outer ring), or None."""
    px, py, v = VIEW[viewpoint]
    k = AX[prism.ax]
    i, j = PROFILE[prism.ax]
    if k == v:
        if prism.hi <= lo + 1e-9 or prism.lo >= hi - 1e-9:
            return None
        order = (lambda p: (p[0], p[1])) if (i, j) == (px, py) else (lambda p: (p[1], p[0]))
        return [[order(p) for p in ring] for ring in [prism.poly] + prism.holes]
    index = 0 if i == v else 1
    kept = clip(prism.poly, index, lo, hi)
    if len(kept) < 3:
        return None
    other = [p[1 - index] for p in kept]
    o0, o1 = min(other), max(other)
    if o1 - o0 < 1e-6:
        return None
    return [rect(prism.lo, prism.hi, o0, o1) if k == px else rect(o0, o1, prism.lo, prism.hi)]


def nearest(prism, viewpoint, facing, lo=-1e9, hi=1e9):
    """👁️ Nearness of the nearest point of the part of a prism inside [lo, hi] of the view axis: larger is nearer to the viewer."""
    v = VIEW[viewpoint][2]
    b = prism.bounds()[v]
    sign = NEAR[(viewpoint, facing)]
    return sign * (min(b[1], hi) if sign > 0 else max(b[0], lo))


def cut(prism, viewpoint, plane):
    """🔪️ The section faces of a prism on the plane view-coordinate = plane, as a list of ring lists in paper coordinates."""
    px, py, v = VIEW[viewpoint]
    k = AX[prism.ax]
    i, j = PROFILE[prism.ax]
    if k == v:
        return [project(prism, viewpoint)] if prism.lo + 1e-9 < plane < prism.hi - 1e-9 else []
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
