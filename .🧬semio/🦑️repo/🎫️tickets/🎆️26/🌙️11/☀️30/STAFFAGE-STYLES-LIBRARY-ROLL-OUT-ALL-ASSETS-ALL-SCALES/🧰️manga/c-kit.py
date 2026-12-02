"""🧰️ Frame helpers of the manga sheets of worker `manga-c` (loaded by a sheet with `exec`): a body typed once in grounded rest-pose metres is written as a 2D `loft` shape (the same body in elevation, front and plan) and as a 3D `loft` solid.

Nothing here draws anything: every section, radius, strip and stroke is typed by hand in the sheet. The helpers only change the frame (rest-pose metres to the frame of the bone), rank the paint order by the nearness of the part at rest and build the tapered sliver of a pen stroke between hand-placed points.

@see ./author.py — the serialiser that runs the sheets
"""
import json
import math
import os
import sys

KIT_HERE = os.path.dirname(os.path.abspath(sys.argv[0]))
TONES = {"black": 0.04, "tone-dark": 0.5, "tone-light": 0.8, "white": 1.0}
AXES = {"y": ((1, 0, 0), (0, 0, 1)), "x": ((0, 1, 0), (0, 0, 1)), "z": ((1, 0, 0), (0, 1, 0))}


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(a):
    n = math.sqrt(sum(v * v for v in a))
    return tuple(v / n for v in a)


def quaternion(m):
    """🧭️ The unit quaternion [x, y, z, w] of a rotation matrix given as rows."""
    t = m[0][0] + m[1][1] + m[2][2]
    if t > 0:
        s = math.sqrt(t + 1) * 2
        q = [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4]
    elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
        s = math.sqrt(1 + m[0][0] - m[1][1] - m[2][2]) * 2
        q = [s / 4, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    elif m[1][1] > m[2][2]:
        s = math.sqrt(1 + m[1][1] - m[0][0] - m[2][2]) * 2
        q = [(m[0][1] + m[1][0]) / s, s / 4, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    else:
        s = math.sqrt(1 + m[2][2] - m[0][0] - m[1][1]) * 2
        q = [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4, (m[1][0] - m[0][1]) / s]
    n = math.sqrt(sum(v * v for v in q))
    return [round(v / n, 5) + 0 for v in q]


def basis(along):
    """🧭️ The axes of a section: `x`, `y`, `z` as the 3D author reads them, or a pair of rest-pose directions (first radius, second radius)."""
    e1, e2 = AXES[along] if isinstance(along, str) else (unit(along[0]), unit(along[1]))
    return e1, e2, cross(e1, e2)


class Kit:
    """🦴️ The rest frames of one asset and the two writers of a body."""

    def __init__(self, slug):
        facts = json.load(open(os.path.join(KIT_HERE, "../🗑️generated/manga/eval", slug + ".json")))
        self.frames = facts["frames"]

    def local(self, bone, lift, point):
        f = self.frames[bone]
        d = (point[0] - f["o"][0] - lift[0], point[1] - f["o"][1] - lift[1], point[2] - f["o"][2])
        return [round(sum(d[k] * f[axis][k] for k in range(3)), 4) + 0 for axis in ("u", "v", "w")]

    def turn(self, bone, along):
        f = self.frames[bone]
        e = basis(along)
        return quaternion([[sum(f[axis][k] * e[j][k] for k in range(3)) for j in range(3)] for axis in ("u", "v", "w")])

    def world(self, bone, lift, point):
        """🌍️ A point typed in the frame of a bone (along it, across it, lateral) in grounded rest-pose metres."""
        f = self.frames[bone]
        return tuple(f["o"][k] + (lift[k] if k < 2 else 0) + point[0] * f["u"][k] + point[1] * f["v"][k] + point[2] * f["w"][k] for k in range(3))

    def along(self, bone, lift, sections):
        """🦴️ Sections `(u, v, w, half depth, half width[, exponent])` typed in the frame of a bone that rests inclined, as the pair the writers take: the axes of the sections and the sections in grounded rest-pose metres."""
        f = self.frames[bone]
        return (tuple(f["v"]), tuple(f["w"])), [(*self.world(bone, lift, s), *s[3:]) for s in sections]

    def flat(self, a, views, id, bone, swatch, along, sections, exponent=None, z=None, dz=0.0, role="body", region=None, pen=None, on=None):
        """🥖️ A 2D loft shape in the given views: sections `(x, y, z, r1, r2[, exponent])` in grounded rest-pose metres, read as `Model.loft` reads them. Without `z` the shape is ranked by its nearest point at rest in each view (metres), or by that of the body `on` whose sections are given (a strip or stroke inside it), and `dz` lifts it over what it lies on."""
        quat = self.turn(bone, along)
        e1, e2, _ = basis(along)
        out = []
        for s in sections:
            section = {"at": self.local(bone, a.lift, s), "rx": s[3], "ry": s[4]}
            e = s[5] if len(s) > 5 else exponent
            if e:
                section["exponent"] = e
            section["rotation"] = quat
            out.append(section)
        reach = lambda k, sign: max(sign * s[k] + abs(e1[k]) * s[3] + abs(e2[k]) * s[4] for s in (on or sections))
        near = {"elevation": reach(2, -1), "front": reach(0, 1), "plan": reach(1, 1)}
        for view in views:
            if any(shape["id"] == id for shape in a.views[view]):
                raise SystemExit(f"{a.slug}: duplicate shape id {id} in {view}")
            shape = {"kind": "loft", "id": id, "bone": bone, "role": role, "z": round((near[view] if z is None else z) + dz + 3, 4), "filled": True, "tone": TONES[swatch], "swatch": swatch}
            if region:
                shape["region"] = region
            pen_mm = a.pens.get(role) if pen is None else pen
            if pen_mm is not None:
                shape["penMm"] = pen_mm
            shape["sections"] = out
            a.views[view].append(shape)

    def solid(self, m, id, bone, swatch, along, sections, exponent=None, caps=(True, True), **kw):
        """🗿️ The same body as a 3D loft solid."""
        if isinstance(along, str):
            return m.loft(id, bone, swatch, along, sections, exponent=exponent, caps=caps, **kw)
        e = basis(along)
        quat = quaternion([[e[j][k] for j in range(3)] for k in range(3)])
        out = []
        for s in sections:
            section = {"at": [s[0], s[1], s[2]], "rx": s[3], "ry": s[4], "rotation": quat}
            x = s[5] if len(s) > 5 else exponent
            if x:
                section["exponent"] = x
            out.append(section)
        return m.put(id, bone, swatch, "loft", {"sections": out, "capStart": caps[0], "capEnd": caps[1]}, **kw)


def strip(sections, side, part=0.3, proud=0.001):
    """🌗️ The shadow plane of a body in one drawing: the same sections squeezed to the fraction `part` of one radius and moved to that edge, `side` being (which radius: 1 or 2, sign, rest-pose axis the radius is measured on: 0 x, 1 y, 2 z). The plane keeps the full other radius, so it is as near to the viewer as the body it shades (the paint order of a pose stays consistent), and it stands `proud` metres beyond the edge: drawn in the region of its body, the two read as one silhouette whose shadow side is the plane."""
    which, sign, axis = side
    out = []
    for s in sections:
        r = s[2 + which]
        centre = list(s[:3])
        centre[axis] += sign * (r * (1 - part) + proud)
        radii = [s[3], s[4]]
        radii[which - 1] = r * part
        out.append((*centre, *radii, *s[5:]))
    return out


def ribbon(points, depth, wide, thin=0.0012):
    """🖋️ A pen stroke lying on a surface: sections `(x, y, z, depth, width)` through hand-placed points, hair-thin at both ends and `wide` between, `depth` proud of the surface; lofted along the axis the points advance on."""
    return [(p[0], p[1], p[2], depth, thin if i in (0, len(points) - 1) else wide) for i, p in enumerate(points)]


def corner(sections, a, k):
    """🌗️ The shadow plane of a boxy loft along y in 3D: a smaller, boxier loft shifted to the corner away from the light (ahead and left), so only that corner stands proud."""
    return [(s[0] + a * s[3], s[1], s[2] + a * s[4], s[3] * k, s[4] * k) for s in sections]


def sliver(p0, p1, r, steps=(0.0, 0.35, 1.0), thin=0.0012):
    """🖋️ A pen stroke as a body between two hand-placed points: sections `(x, y, z, r1, r2)` that swell to `r` and taper to a hair at both ends, to be lofted along the pair of directions the sheet names."""
    out = []
    for t in steps:
        swell = thin if t in (0.0, 1.0) else r
        out.append((p0[0] + (p1[0] - p0[0]) * t, p0[1] + (p1[1] - p0[1]) * t, p0[2] + (p1[2] - p0[2]) * t, swell, swell))
    return out


def tube(p0, p1, r, flat=None):
    """🚲️ A straight round member between two hand-placed points: the pair the writers take (axes of the sections, sections `(x, y, z, r, r)`); `flat` gives a different second radius (a blade or a spoke)."""
    d = unit(tuple(p1[k] - p0[k] for k in range(3)))
    side = cross(d, (0, 1, 0))
    e1 = unit(side) if sum(v * v for v in side) > 1e-9 else (0, 0, 1)
    e2 = cross(d, e1)
    return (e1, e2), [(*p0, r if flat is None else flat, r), (*p1, r if flat is None else flat, r)]
