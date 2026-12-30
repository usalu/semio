"""🥪️ The construction all houses share: a thick EPS core between two thin reinforced concrete skins, the skins carrying every load; and the relief cast into the outer skin by its formwork (python3, stdlib only)."""
import math

OUTER, INNER, WALL = 0.06, 0.06, 0.40
"""🧱️ Outer skin of pigmented concrete, inner skin of fair-faced concrete and the whole wall, metres; the EPS fills what is left between them (0.28 m)."""

CORE = WALL - OUTER - INNER
FLOOR_FINISH, ROOF_FINISH = 0.07, 0.08
"""🪵️ Floor finish on the upper skin of a floor, and membrane with gravel on the upper skin of a roof."""

DENSITY = {"skin": 2400, "concrete": 2400, "eps": 25}
"""⚖️ Densities in kg/m3."""

COVER, MESH = 0.025, "Q188A"
"""🕸️ Cover of the single light mesh in the middle of each skin."""


class Dice:
    """🎲️ A reproducible sequence (Lehmer): the same seed casts the same facade on every machine."""

    def __init__(self, seed):
        self.state = seed

    def pick(self, options):
        self.state = self.state * 48271 % 2147483647
        return options[self.state % len(options)]


def slab(y0, y1, roof=False):
    """🍞️ Levels of a floor or roof between underside and finished surface, bottom up: (part, low, high) of lower skin, EPS, upper skin and finish."""
    finish = ROOF_FINISH if roof else FLOOR_FINISH
    stops = (y0, y0 + INNER, y1 - finish - INNER, y1 - finish, y1)
    return [(part, a, b) for part, a, b in zip(("under", "core", "over", "finish"), stops, stops[1:])]


def stiffness(depth, walls=2):
    """📐️ Area and second moment of the skins of `walls` bridge walls of a depth, bending in their own plane."""
    t = walls * (OUTER + INNER)
    return t * depth, t * depth ** 3 / 12


def clear(span, holes, margin):
    """✂️ The parts of an interval left free by the intervals of `holes`, each kept `margin` away."""
    parts, at = [], span[0]
    for a, b in sorted(holes):
        if a - margin > at:
            parts.append((at, min(a - margin, span[1])))
        at = max(at, b + margin)
    if at < span[1]:
        parts.append((at, span[1]))
    return parts


def crossing(ring, u):
    """📏️ The heights at which the upright at `u` lies inside a rectilinear ring."""
    ys = sorted(a[1] for a, b in zip(ring, ring[1:] + ring[:1]) if a[1] == b[1] and min(a[0], b[0]) < u < max(a[0], b[0]))
    return list(zip(ys[::2], ys[1::2]))


def ribs(ring, holes, seed, widths=(0.08, 0.12, 0.12, 0.18, 0.26), gap=0.03, margin=0.06, shortest=0.25):
    """🪵️ Upright ribs of irregular width, as cast between thick planks fixed into the form: they start and end at the corners of the wall, never cross an opening and keep a smooth margin round it. Returns rectangles (u0, u1, v0, v1)."""
    dice, out = Dice(seed), []
    stops = sorted({p[0] for p in ring})
    for a, b in zip(stops, stops[1:]):
        field, at = [], 0.0
        while True:
            w = dice.pick(widths)
            if at + w > b - a:
                break
            field.append((at, w))
            at += w + gap
        used = field[-1][0] + field[-1][1] if field else 0
        scale = (b - a) / used if used else 1
        for start, w in field:
            u0, u1 = a + start * scale, a + (start + w) * scale
            for low, high in crossing(ring, (u0 + u1) / 2):
                blocked = [(h[2], h[3]) for h in holes if h[0] - margin < u1 and u0 < h[1] + margin]
                out += [(round(u0, 4), round(u1, 4), round(v0, 4), round(v1, 4)) for v0, v1 in clear((low, high), blocked, margin) if v1 - v0 >= shortest]
    return out


def ornament(ring, holes, pitch, size, margin=0.08, sides=4, turn=0.0):
    """💠️ A regular pattern pressed into the form (rhombus, hexagon or roundel by `sides`), centred on the wall; a figure an opening or an edge would cut is left out whole. Returns polygons."""
    us, vs = [p[0] for p in ring], [p[1] for p in ring]
    u0, u1, v0, v1 = min(us), max(us), min(vs), max(vs)
    nu, nv = int((u1 - u0) / pitch[0]), int((v1 - v0) / pitch[1])
    out = []
    for j in range(nv):
        for i in range(nu - j % 2):
            c = ((u0 + u1) / 2 + (i - (nu - 1 - j % 2) / 2) * pitch[0], (v0 + v1) / 2 + (j - (nv - 1) / 2) * pitch[1])
            box = (c[0] - size[0] / 2 - margin, c[0] + size[0] / 2 + margin, c[1] - size[1] / 2 - margin, c[1] + size[1] / 2 + margin)
            fits = all(any(low <= box[2] and box[3] <= high for low, high in crossing(ring, u)) for u in (box[0], c[0], box[1]))
            if fits and not any(h[0] < box[1] and box[0] < h[1] and h[2] < box[3] and box[2] < h[3] for h in holes):
                out.append([(round(c[0] + size[0] / 2 * math.cos(turn + 2 * math.pi * k / sides), 4), round(c[1] + size[1] / 2 * math.sin(turn + 2 * math.pi * k / sides), 4)) for k in range(sides)])
    return out


def beam_windows(centres, size, sill, storey, chord=0.45):
    """🌉️ Whether windows leave a wall its action as a beam: a full chord above and below, and posts between them at least as wide as the windows are high. Returns the faults."""
    faults = []
    if sill < chord or storey - sill - size[1] < chord:
        faults.append(f"chord below {chord} m")
    ordered = sorted(centres)
    faults += [f"post {b - a - size[0]:.2f} m at {a:.2f}" for a, b in zip(ordered, ordered[1:]) if b - a - size[0] < max(size) - 1e-9]
    return faults


def pipe_line(corners, radii, step=0.12):
    """〰️ The centre line of one bent pipe through `corners` in space: straight runs joined by circular bends that are tangent to both, `radii` one per inner corner. Raises where a bend does not fit between its neighbours."""
    unit = lambda a, b: [(q - p) / math.dist(a, b) for p, q in zip(a, b)]
    line, room = [tuple(corners[0])], [0.0] * len(corners)
    for n, r in enumerate(radii, 1):
        d, e = unit(corners[n - 1], corners[n]), unit(corners[n], corners[n + 1])
        turn = math.acos(max(-1.0, min(1.0, sum(p * q for p, q in zip(d, e)))))
        cut = room[n] = r * math.tan(turn / 2)
        if room[n - 1] + cut > math.dist(corners[n - 1], corners[n]) + 1e-9 or n == len(radii) and cut > math.dist(corners[n], corners[n + 1]) + 1e-9:
            raise ValueError(f"bend {n} of radius {r} does not fit")
        a = [p - cut * q for p, q in zip(corners[n], d)]
        side = [(q - p * math.cos(turn)) / math.sin(turn) for p, q in zip(d, e)]
        count = max(4, math.ceil(r * turn / step))
        line += [tuple(a[k] + r * math.sin(turn * m / count) * d[k] + r * (1 - math.cos(turn * m / count)) * side[k] for k in range(3)) for m in range(count + 1)]
    line.append(tuple(corners[-1]))
    return [p for n, p in enumerate(line) if n == 0 or math.dist(p, line[n - 1]) > 1e-6]


def pipe_faults(line, diameter, bend=3.0, kink=0.2):
    """🔍️ What keeps a centre line from reading as one bent pipe: a kink sharper than `kink` radians between two pieces, or a bend tighter than `bend` diameters."""
    faults = []
    for n, (a, b, c) in enumerate(zip(line, line[1:], line[2:]), 1):
        u, v = math.dist(a, b), math.dist(b, c)
        turn = math.acos(max(-1.0, min(1.0, sum((q - p) * (s - q) for p, q, s in zip(a, b, c)) / (u * v))))
        if turn > kink:
            faults.append(f"kink of {math.degrees(turn):.1f} degrees at point {n}")
        elif turn > 1e-6 and min(u, v) / turn < bend * diameter * 0.95:
            faults.append(f"bend radius {min(u, v) / turn:.2f} m at point {n}")
    return faults


def chord(permanent, imposed, depth, walls=2, bars=(12, 16, 20, 25)):
    """🔩️ Bars in the upper chord of each bridge wall over the support: from the characteristic moments (Nm) with 1.35 and 1.5, lever arm 0.9 of the effective depth, steel B500B; an even number up to eight, half in each skin. Returns (count, diameter in mm, required cm2 per wall)."""
    need = (1.35 * permanent + 1.5 * imposed) / (0.9 * (depth - 0.3) * 435e6) / walls * 1e4
    for d in bars:
        count = max(2, 2 * math.ceil(need / (math.pi * d * d / 400) / 2))
        if count <= 8:
            return count, d, round(need, 1)
    raise ValueError(f"{need:.1f} cm2 do not fit into two thin skins")
