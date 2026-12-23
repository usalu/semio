"""🧮️ Standalone model of the brep kernel's RevolveJob (classify, parameter curves, face flags, edge senses), compared with closed forms.
Run: python3 -I revolve-orientation-check.py. Nothing of the repo is imported; the line numbers name 🌀️revolve/🦀️.rs."""
from math import pi, sin, cos, atan2, hypot, sqrt, tau

def add(a, b): return tuple(x + y for x, y in zip(a, b))
def sub(a, b): return tuple(x - y for x, y in zip(a, b))
def mul(a, s): return tuple(x * s for x in a)
def dot(a, b): return sum(x * y for x, y in zip(a, b))
def cross(a, b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def norm(a): return sqrt(dot(a, a))
def unit(a): return mul(a, 1.0 / norm(a))

Z = (0.0, 0.0, 1.0)
def radial(psi): return (cos(psi), sin(psi), 0.0)
def turned(p, a, c): x, y = p[0]-c[0], p[1]-c[1]; return (c[0]+x*cos(a)-y*sin(a), c[1]+x*sin(a)+y*cos(a), p[2])
def at(c, psi, r, z): return add(c, add(mul(radial(psi), r), (0.0, 0.0, z)))

GAUSS = [(-0.9602898565, 0.1012285363), (-0.7966664774, 0.2223810345), (-0.5255324099, 0.3137066459), (-0.1834346425, 0.3626837834), (0.1834346425, 0.3626837834), (0.5255324099, 0.3137066459), (0.7966664774, 0.2223810345), (0.9602898565, 0.1012285363)]
def nodes(lo, hi, parts=8):
    h = (hi - lo) / parts
    for i in range(parts):
        for x, w in GAUSS:
            yield lo + h * (i + 0.5 + 0.5 * x), 0.5 * h * w

def flux(edge, c, angle, sign_of):
    """(1/3) ∮ P·n dA and area of the surface `edge` sweeps through `angle` about the z axis through c."""
    v = a = 0.0
    for t, wt in nodes(0.0, 1.0):
        p = edge['eval'](t); d = sub(edge['eval'](t + 1e-6), edge['eval'](t - 1e-6)); d = mul(d, 5e5)
        for u, wu in nodes(0.0, abs(angle)):
            u = u if angle > 0 else -u
            q = turned(p, u, c); dt = sub(turned(add(p, d), u, c), q); du = cross(Z, sub(q, c))
            area = cross(du, dt); n = norm(area)
            if n < 1e-14: continue
            n_hat = mul(area, 1.0 / n)
            n_hat = mul(n_hat, sign_of(t, u, q, n_hat))
            v += dot(q, n_hat) * n * wt * wu / 3.0; a += n * wt * wu
    return v, a

# ── profiles: ordered loop of edges in a meridian plane ───────────────────
def line(c, psi, a, b):
    p, q = at(c, psi, *a), at(c, psi, *b)
    return {'kind': 'line', 'a': a, 'b': b, 'eval': lambda t: add(p, mul(sub(q, p), t))}

def circle_edge(c, psi, centre, radius, phi, s, t0, t1):
    o = at(c, psi, *centre); x_hat = radial(psi)
    X = add(mul(x_hat, cos(phi)), mul(Z, sin(phi))); Y = mul(add(mul(x_hat, -sin(phi)), mul(Z, cos(phi))), s)
    curve = lambda k: add(o, add(mul(X, radius * cos(k)), mul(Y, radius * sin(k))))
    return {'kind': 'circle', 'o': o, 'r': radius, 'X': X, 'Y': Y, 'range': (t0, t1), 'curve': curve, 'eval': lambda t: curve(t0 + (t1 - t0) * t), 'centre': centre}

# ── 1. circle trim curves (classify 105-117, lateral_pcurves 150-153) ─────
def circle_deviation(e, c, psi, fixed):
    foot = add(c, (0.0, 0.0, e['o'][2] - c[2])); x_hat = unit(sub(e['o'], foot)); major = norm(sub(e['o'], foot))
    phi = atan2(dot(e['X'], Z), dot(e['X'], x_hat)); s = 1.0 if dot(e['Y'], add(mul(x_hat, -sin(phi)), mul(Z, cos(phi)))) > 0 else -1.0
    worst = 0.0
    for i in range(33):
        k = e['range'][0] + (e['range'][1] - e['range'][0]) * i / 32
        v = phi + s * k if fixed else k
        surf = add(foot, add(mul(x_hat, major + e['r'] * cos(v)), mul(Z, e['r'] * sin(v))))
        worst = max(worst, norm(sub(surf, e['curve'](k))))
    return worst

# ── 2. whole revolve of a polygon (line profile) ──────────────────────────
def polygon(c, psi, pts): return [line(c, psi, pts[i], pts[(i + 1) % len(pts)]) for i in range(len(pts))]

def loop_area_rz(pts): return 0.5 * sum(pts[i][0]*pts[(i+1) % len(pts)][1] - pts[(i+1) % len(pts)][0]*pts[i][1] for i in range(len(pts)))

def outward(c, psi, pts, a, b):
    """The true outward direction (r,z) of the profile edge a->b: right of travel for a CCW loop in (r,z)."""
    d = (b[0]-a[0], b[1]-a[1]); s = 1.0 if loop_area_rz(pts) > 0 else -1.0
    return unit((d[1]*s, -d[0]*s, 0.0))

def kernel_flag(a, b, partial, pts):
    """The `flipped` sign relative to the natural normal that the kernel writes (-1 flipped), lines 74, 84, 103, 291, 296-315."""
    dr, dz = b[0]-a[0], b[1]-a[1]
    if abs(dz) < 1e-12:                                  # annulus
        return 1.0 if partial else (-1.0 if b[0] > a[0] else 1.0)
    if partial:
        return (-1.0 if dz < 0 else 1.0) if abs(dr) < 1e-12 else 1.0
    return None                                          # full turn, cylinder/cone: decided geometrically (correct)

def natural_normal(a, b, psi, u):
    dr, dz = b[0]-a[0], b[1]-a[1]
    if abs(dz) < 1e-12: return Z
    r_hat = radial(psi + u)
    if abs(dr) < 1e-12: return r_hat
    n = unit((abs(dz), -dr if dz > 0 else dr, 0.0))      # cone: radially outward
    return add(mul(r_hat, n[0]), mul(Z, n[1]))

def revolve_volume(c, psi, pts, angle, fixed):
    partial = abs(angle) < tau - 1e-9
    total = 0.0
    for i, a in enumerate(pts):
        b = pts[(i + 1) % len(pts)]
        o2 = outward(c, psi, pts, a, b)
        def sign(t, u, q, n_hat):
            true = add(mul(radial(psi + u), o2[0]), mul(Z, o2[1]))
            flag = None if fixed else kernel_flag(a, b, partial, pts)
            want = true if flag is None else mul(natural_normal(a, b, psi, u), flag)
            return 1.0 if dot(n_hat, want) > 0 else -1.0
        total += flux(line(c, psi, a, b), c, angle, sign)[0]
    if partial:
        s = 1.0 if angle > 0 else -1.0
        corners = [at(c, psi, *p) for p in pts]
        area = abs(loop_area_rz(pts))
        centre = mul((sum(p[0] for p in corners), sum(p[1] for p in corners), sum(p[2] for p in corners)), 1.0 / len(corners))
        travel = mul(cross(Z, sub(centre, c)), s)
        start = mul(unit(travel), -1.0)
        chord = sub(turned(corners[0], angle, c), corners[0])
        if not fixed and dot(unit(travel), chord) < 0: start = mul(start, -1.0)   # lines 232-233: chord instead of tangent
        end = turned(add(c, start), angle, c); end = sub(end, c)
        if fixed: end = mul(end, -1.0)                                           # line 240: end cap copy is not toggled
        total += dot(corners[0], start) * area / 3.0 + dot(turned(corners[0], angle, c), end) * area / 3.0
    return total

def pappus(pts, angle):
    a = loop_area_rz(pts)
    cx = sum((pts[i][0]+pts[(i+1) % len(pts)][0]) * (pts[i][0]*pts[(i+1) % len(pts)][1]-pts[(i+1) % len(pts)][0]*pts[i][1]) for i in range(len(pts))) / (6.0 * a)
    return abs(a) * cx * abs(angle)

# ── 3. edge senses of the fixed circuit: every edge twice, opposite (validation 160, 174) ──
def senses(forward, flags, b, full):
    uses = {}
    def use(edge, sense, flipped): uses.setdefault(edge, []).append(sense != flipped)
    n = len(forward)
    for i, (f, F) in enumerate(zip(forward, flags)):
        qa, qb = i, (i + 1) % n
        if not full:
            use(('start', i), f, b); use(('end', i), f, not b)
        lead = not (f ^ b ^ F)                            # sense of the first member in the circuit
        use(('rail', qb), (b != F), F); use(('rail', qa), (not b) != F, F)
        if not full:
            use(('start', i), lead, F); use(('end', i), not lead, F)
        else:
            use(('seam', i), lead, F); use(('seam', i), not lead, F)
    return all(len(v) == 2 and v[0] != v[1] for v in uses.values())

# ── 5. the forced edge senses also give the counter-clockwise (u, v) loops validation 201-205 demands ──
def circuit_uv(a, b, pts, i, f, angle):
    """The (u, v) polygon of edge i's face in the fixed circuit, and the outer/hole circle senses of a full annulus."""
    p, q = pts[i], pts[(i + 1) % len(pts)]
    dr, dz = q[0]-p[0], q[1]-p[1]
    natural = (0.0, 0.0, 1.0) if abs(dz) < 1e-12 else natural_normal(p, q, 0.0, 0.0)
    o2 = outward((0.0, 0.0, 0.0), 0.0, pts, p, q)
    F = dot(natural, (o2[0], 0.0, o2[1])) < 0
    lead = not (f ^ b ^ F)
    start, stop = (p, q) if f else (q, p)
    if abs(dz) < 1e-12:
        uv = lambda point, u: (point[0]*cos(u), point[0]*sin(u))
    else:
        z_toward = 1.0 if abs(dr) < 1e-12 else (1.0 if (dz > 0) == (dr > 0) else -1.0)
        uv = lambda point, u: (u * z_toward, point[1] * z_toward)
    from_point, to_point = (start, stop) if lead else (stop, start)
    steps = [k / 32 for k in range(33)]
    poly = [uv((from_point[0] + (to_point[0]-from_point[0])*k, from_point[1] + (to_point[1]-from_point[1])*k), 0.0) for k in steps]
    poly += [uv(to_point, angle*k) for k in steps]
    poly += [uv((to_point[0] + (from_point[0]-to_point[0])*k, to_point[1] + (from_point[1]-to_point[1])*k), angle) for k in steps]
    poly += [uv(from_point, angle*(1-k)) for k in steps]
    return 0.5 * sum(x[0]*y[1] - y[0]*x[1] for x, y in zip(poly, poly[1:] + poly[:1])), F

def windings():
    bad = []
    quad = [(2.0, 0.0), (3.0, 0.2), (3.0, 1.0), (2.0, 1.0)]
    for pts in (quad, list(reversed(quad)), [(2.0, 0.0), (3.0, 0.0), (3.0, 1.0), (2.0, 1.0)], [(2.0, 0.0), (2.0, 1.0), (3.0, 1.0), (3.0, 0.0)]):
        for angle in (pi/2, -pi/2, 1.5*pi):
            b = (loop_area_rz(pts) < 0) ^ (angle < 0)
            for i in range(len(pts)):
                for f in (True, False):
                    area, F = circuit_uv(None, b, pts, i, f, angle)
                    if area <= 0: bad.append((pts[i], pts[(i+1) % len(pts)], f, round(angle, 2), round(area, 3)))
    return bad

if __name__ == '__main__':
    C = (0.0, 0.0, 0.0)
    print('1. circle and arc trim curves: max |surface(pcurve(t)) - curve(t)|  (kernel v=t | fixed v=phi+s*t)')
    for psi in (0.0, 2.0):
        for phi in (0.0, pi/2, pi):
            for s in (1.0, -1.0):
                for name, (t0, t1) in (('full', (0.0, tau)), ('arc', (0.3, 2.0))):
                    e = circle_edge(C, psi, (3.0, 0.0), 1.0, phi, s, t0, t1)
                    print(f'   psi={psi:.1f} phi={phi:4.2f} s={s:+.0f} {name:4} {circle_deviation(e, C, psi, False):6.3f} | {circle_deviation(e, C, psi, True):.1e}')
    print('2. rectangle r in [2,3], z in [0,1]: signed volume of the kernel faces | fixed | Pappus')
    rect = [(2.0, 0.0), (3.0, 0.0), (3.0, 1.0), (2.0, 1.0)]
    for centre in ((0.0, 0.0, 0.0), (7.0, -4.0, 2.0)):
        for winding, pts in (('ccw', rect), ('cw', list(reversed(rect)))):
            for angle in (tau, pi/2, -pi/2, 1.5*pi):
                got = abs(revolve_volume(centre, 0.4, pts, angle, False)); good = abs(revolve_volume(centre, 0.4, pts, angle, True))
                print(f'   axis at {str(centre):16} {winding:3} angle={angle:+.2f}  {got:9.4f} | {good:9.4f} | {pappus(pts, angle):9.4f}')
    print('3. manifold edge senses of the fixed circuit, all windings, flags and both angle cases:', all(
        senses([bool(m >> i & 1) for i in range(4)], [bool(g >> i & 1) for i in range(4)], b, full)
        for m in range(16) for g in range(16) for b in (False, True) for full in (False, True)))
    R, r = 3.0, 1.0
    print('4. closed forms for the kernel tests (R=3, r=1)')
    print(f'   full torus volume {2*pi*pi*R*r*r:.9f}  area {4*pi*pi*R*r:.9f}')
    print(f'   quarter torus volume {pi*pi*R*r*r/2:.9f}  lateral area {pi*pi*R*r:.9f}  total with caps {pi*pi*R*r + 2*pi*r*r:.9f}')
    print(f'   3/4 torus volume {1.5*pi*pi*R*r*r:.9f}')
    half = 4*r/(3*pi)
    for name, centroid in (('outer half disc', R + half), ('inner half disc', R - half)):
        print(f'   {name}: full volume {tau*centroid*pi*r*r/2:.9f}  quarter {pi/2*centroid*pi*r*r/2:.9f}')
    print(f'   rectangle quarter {pappus(rect, pi/2):.9f}  full {pappus(rect, tau):.9f}')
    found = windings()
    print('5. faces whose fixed circuit is clockwise in (u, v):', len(found), found[:6])

# ── 6. the applied fix: its face-orientation formula, cap flag and edge circuit, run over the closed-form fixture ──
def applied_fix():
    """Ports RevolveJob::new and ::lateral (profile in the xz half-plane x >= 0, axis z): per face the flag
    F = surface.normal . (travel x turn) < 0, then edge uses (forward != flipped), (u, v) loop winding and signed volume."""
    import json, pathlib
    fixture = next(found for folder in pathlib.Path(__file__).resolve().parents for found in folder.glob('*framework/*modules/*3d/*brep/*operations/*sweep/*tests/*fixtures/revolve-closed-forms/*.json'))
    failures, count = [], 0
    for case in json.loads(fixture.read_text(encoding='utf-8'))['cases']:
        deg = case['angleDegrees']; full = abs(deg) == 360; angle = abs(deg) * pi / 180
        axis = (0.0, 0.0, 1.0 if deg > 0 else -1.0); radial = (1.0, 0.0, 0.0)
        edges = []
        for seg in case['outline']:
            if 'line' in seg:
                (r0, z0), (r1, z1) = seg['line']
                edges.append({'arc': None, 'range': (0.0, 1.0), 'at': lambda t, r0=r0, z0=z0, r1=r1, z1=z1: (r0 + (r1 - r0) * t, 0.0, z0 + (z1 - z0) * t)})
            else:
                a = seg['arc']; start, sweep = a['from'] * pi / 180, a['sweep'] * pi / 180; s = 1.0 if sweep > 0 else -1.0
                X = (cos(start), 0.0, sin(start)); Y = mul((-sin(start), 0.0, cos(start)), s); o = (a['center'][0], 0.0, a['center'][1])
                edges.append({'arc': (o, a['radius'], X, Y), 'range': (0.0, abs(sweep)), 'at': lambda t, o=o, X=X, Y=Y, R=a['radius']: add(o, add(mul(X, R * cos(t)), mul(Y, R * sin(t))))})
        outline = [e['at'](e['range'][1] * k / 64) for e in edges for k in range(64)]
        area_uv = sum(p[0] * q[2] - q[0] * p[2] for p, q in zip(outline, outline[1:] + outline[:1]))
        plane_normal = (0.0, -1.0, 0.0) if area_uv > 0 else (0.0, 1.0, 0.0)
        turn = plane_normal                                   # loop_normal: the loop is counter-clockwise in its own plane
        cap = dot(plane_normal, cross(axis, radial)) > 0
        uses, volume = {}, 0.0
        def use(key, forward, flipped): uses.setdefault(key, []).append(forward != flipped)
        n = len(edges)
        for i, e in enumerate(edges):
            t0, t1 = e['range']; mid = 0.5 * (t0 + t1)
            a_r, b_r = e['at'](t0), e['at'](t1)
            on_axis = e['arc'] is None and a_r[0] < 1e-7 and b_r[0] < 1e-7
            if not full:
                use(('start', i), True, cap)
                use(('start', i) if on_axis else ('end', i), True, not cap)
            if on_axis: continue
            annulus = e['arc'] is None and abs(b_r[2] - a_r[2]) < 1e-12
            if e['arc']:
                o, R, X, Y = e['arc']; major = dot(o, radial); centre = mul(axis, dot(o, axis))
                phi = atan2(dot(X, axis), dot(X, radial)); s = -1.0 if dot(Y, sub(mul(axis, cos(phi)), mul(radial, sin(phi)))) < 0 else 1.0
                mid_v = phi + s * mid; v0 = phi - tau * round(mid_v / tau); y = cross(axis, radial)
                M = 0.0 if abs(major) <= 1e-7 else major
                surface = lambda u, v, c=centre, M=M, R=R, y=y: add(c, add(mul(add(mul(radial, cos(u)), mul(y, sin(u))), M + R * cos(v)), mul(axis, R * sin(v))))
                mirror = False; v_at = lambda t, v0=v0, s=s: v0 + s * t
            elif annulus:
                surface = lambda u, v, z=a_r[2], y=cross(axis, radial): add((0.0, 0.0, z), add(mul(radial, u), mul(y, v)))
                mirror = False
            elif abs(b_r[0] - a_r[0]) < 1e-12:
                y = cross(axis, radial); R = a_r[0]; foot = (0.0, 0.0, a_r[2])
                surface = lambda u, v, R=R, foot=foot, y=y: add(foot, add(mul(add(mul(radial, cos(u)), mul(y, sin(u))), R), mul(axis, v)))
                mirror = False; speed = dot(sub(b_r, a_r), axis); v_at = lambda t, speed=speed: speed * t
            else:
                d = sub(b_r, a_r); dn = unit(d); b = dot(dn, axis); apex = mul(axis, (dot(axis, a_r) - b * dot(dn, a_r)) / (1 - b * b))
                middle = e['at'](mid); side = dot(sub(middle, apex), axis); toward = axis if side >= 0 else mul(axis, -1)
                half = atan2(hypot(middle[0], middle[1]), abs(side)); y = cross(toward, radial)
                surface = lambda u, v, apex=apex, y=y, half=half, toward=toward: add(apex, add(mul(add(mul(radial, cos(u)), mul(y, sin(u))), v * sin(half) / cos(half)), mul(toward, v)))
                mirror = side < 0; va, sp = dot(sub(a_r, apex), toward), dot(d, toward); v_at = lambda t, va=va, sp=sp: va + sp * t
            def normal(u, v, surface=surface):
                h = 1e-6
                return unit(cross(sub(surface(u + h, v), surface(u - h, v)), sub(surface(u, v + h), surface(u, v - h))))
            nrm = axis if annulus else normal(0.0, v_at(mid))
            travel = unit(sub(e['at'](mid + 1e-6), e['at'](mid - 1e-6)))
            F = dot(nrm, cross(travel, turn)) < 0
            sense = -1.0 if mirror else 1.0
            if full and annulus:
                rims = sorted([(a_r[0], i), (b_r[0], (i + 1) % n)], reverse=True)
                for k, (r, vertex) in enumerate([rim for rim in rims if rim[0] >= 1e-7]):
                    use(('rail', vertex), k == 0, F)
                uv_area = pi * (rims[0][0] ** 2 - rims[1][0] ** 2)
                volume += (-1 if F else 1) * dot((0.0, 0.0, a_r[2]), axis) * uv_area / 3.0
                continue
            lead = not (True ^ cap ^ F)
            near, far = ('rail', i), ('rail', (i + 1) % n)
            use(('seam', i) if full else ('start', i), lead, F)
            use(('seam', i) if full else ('end', i), not lead, F)
            use(near if lead != True else far, True, F)
            use(far if lead != True else near, False, F)
            # the loop in (u, v), following the circuit, and the face's flux through its own natural normal
            a_t, b_t = (t1, t0) if not lead else (t0, t1)
            if annulus:
                point = lambda t, u, a=a_r, b=b_r: ((a[0] + (b[0] - a[0]) * t) * cos(u), (a[0] + (b[0] - a[0]) * t) * sin(u))
            else:
                point = lambda t, u, v_at=v_at, sense=sense: (sense * u, v_at(t))
            steps = [k / 48 for k in range(49)]
            poly = [point(a_t + (b_t - a_t) * k, 0.0) for k in steps] + [point(b_t, angle * k) for k in steps]
            poly += [point(b_t + (a_t - b_t) * k, angle) for k in steps] + [point(a_t, angle * (1 - k)) for k in steps]
            signed = 0.5 * sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(poly, poly[1:] + poly[:1]))
            if signed <= 0: failures.append((case['id'], i, 'clockwise (u, v) loop', signed))
            flux_sum = 0.0
            if annulus:
                flux_sum = dot((0.0, 0.0, a_r[2]), axis) * angle * abs(b_r[0] ** 2 - a_r[0] ** 2) / 2.0
            else:
                lo, hi = sorted((v_at(t0), v_at(t1))); us = sorted((0.0, sense * angle))
                for v, wv in nodes(lo, hi, 4):
                    for u, wu in nodes(*us, 4):
                        h = 1e-6
                        du = mul(sub(surface(u + h, v), surface(u - h, v)), 0.5 / h); dv = mul(sub(surface(u, v + h), surface(u, v - h)), 0.5 / h)
                        flux_sum += dot(surface(u, v), cross(du, dv)) * wu * wv
                flux_sum /= 1.0
            volume += (-1 if F else 1) * flux_sum / 3.0
        if not full:
            a_poly = 0.5 * abs(area_uv)
            for flag, turned_by in ((cap, 0.0), (not cap, angle if deg > 0 else -angle)):
                natural = turned(plane_normal, turned_by, (0.0, 0.0, 0.0))
                point_on = turned(outline[0], turned_by, (0.0, 0.0, 0.0))
                volume += (-1 if flag else 1) * dot(point_on, natural) * a_poly / 3.0
        origin_free = abs(volume - case['volume']) <= 1e-3 * case['volume']
        if not origin_free: failures.append((case['id'], 'signed volume', round(volume, 6), case['volume']))
        for key, value in uses.items():
            pole = key[0] == 'rail' and edges[key[1]]['at'](edges[key[1]]['range'][0])[0] < 1e-7
            if not pole and not (len(value) == 2 and value[0] != value[1]): failures.append((case['id'], key, value))
        count += 1
    return count, failures

if __name__ == '__main__':
    count, failures = applied_fix()
    print('6. applied fix over', count, 'fixture cases: failures', len(failures), failures[:8])
