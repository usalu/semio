"""🔬️ Line-for-line port of the B-Rep face triangulation and refinement, measuring whether refinement reaches the deflection."""
import math, sys, time

TAU = math.tau

def orient(a, b, c): return (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])
def ccw(p, t): return (t[0], t[2], t[1]) if orient(p[t[0]], p[t[1]], p[t[2]]) < 0 else t
def incircle(P, t, p):
    a, b, c = P[t[0]], P[t[1]], P[t[2]]
    adx, ady, bdx, bdy, cdx, cdy = a[0]-p[0], a[1]-p[1], b[0]-p[0], b[1]-p[1], c[0]-p[0], c[1]-p[1]
    al, bl, cl = adx*adx+ady*ady, bdx*bdx+bdy*bdy, cdx*cdx+cdy*cdy
    det = adx*(bdy*cl-bl*cdy)-ady*(bdx*cl-bl*cdx)+al*(bdx*cdy-bdy*cdx)
    return det > 1e-9*max(al, bl, cl, 1.0)
def edges(t): return ((t[0], t[1]), (t[1], t[2]), (t[2], t[0]))
def insert(P, tris, i):
    p = P[i]
    bad, good = [], []
    for t in tris: (bad if incircle(P, t, p) else good).append(t)
    if not bad: return tris
    start = next((k for k, t in enumerate(bad) if all(orient(P[u], P[v], p) >= -1e-12 for u, v in edges(t))), None)
    if start is not None:
        em = {}
        for k, t in enumerate(bad):
            for u, v in edges(t): em.setdefault((min(u, v), max(u, v)), []).append(k)
        reached = {start}; stack = [start]
        while stack:
            k = stack.pop()
            for u, v in edges(bad[k]):
                for j in em[(min(u, v), max(u, v))]:
                    if j not in reached: reached.add(j); stack.append(j)
        good += [t for k, t in enumerate(bad) if k not in reached]
        bad = [t for k, t in enumerate(bad) if k in reached]
    directed = [e for t in bad for e in edges(t)]
    present = set(directed)
    return good+[ccw(P, (u, v, i)) for u, v in directed if (v, u) not in present]
def bowyer(pts):
    n = len(pts)
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    cx, cy = (min(xs)+max(xs))/2, (min(ys)+max(ys))/2
    r = max(max(xs)-min(xs), max(ys)-min(ys), 1e-6)*20+10
    all_ = pts+[(cx-2*r, cy-r), (cx+2*r, cy-r), (cx, cy+2*r)]
    tris = [ccw(all_, (n, n+1, n+2))]
    for i in range(n): tris = insert(all_, tris, i)
    return [t for t in tris if max(t) < n]
def inside(ring, p):
    c = False; j = len(ring)-1
    for i in range(len(ring)):
        ui, vi = ring[i]; uj, vj = ring[j]
        if (vi > p[1]) != (vj > p[1]) and p[0] < (uj-ui)*(p[1]-vi)/(vj-vi)+ui: c = not c
        j = i
    return c
def cen(P, t): return (sum(P[i][0] for i in t)/3, sum(P[i][1] for i in t)/3)
def dist(a, b): return math.dist(a, b)
POLE = [lambda p: False]
def mid(a, b):
    u = (a[0]+b[0])/2
    if POLE[0](a) and not POLE[0](b): u = b[0]
    if POLE[0](b) and not POLE[0](a): u = a[0]
    return (u, (a[1]+b[1])/2)
def cen_pole(P, t):
    us = [P[i][0] for i in t if not POLE[0](P[i])] or [P[i][0] for i in t]
    return (sum(us)/len(us), sum(P[i][1] for i in t)/3)
def deviation(S, P, X, t):
    worst = 0.0
    for u, v in edges(t):
        m = mid(P[u], P[v])
        worst = max(worst, dist(S(*m), [(a+b)/2 for a, b in zip(X[u], X[v])]))
    worst = max(worst, dist(S(*cen_pole(P, t)), [sum(X[i][k] for i in t)/3 for k in range(3)]))
    return worst
def angle(a, b): return math.acos(max(-1, min(1, sum(x*y for x, y in zip(a, b)))))
def run(S, N, ring, defl, ang, iters, cap=20000, centroid=True):
    P = list(ring); X = [S(*p) for p in P]
    tris = [t for t in bowyer(P) if inside(ring, cen(P, t))]
    used = 0
    for it in range(iters):
        cand = []
        for t in tris:
            d = deviation(S, P, X, t)
            ns = [N(*P[i]) for i in t if not POLE[0](P[i])]
            ns = [n for n in ns if n]
            a = max([angle(x, y) for x in ns for y in ns] or [0])
            if d > defl or a > ang: cand.append(cen(P, t))
        if not cand or len(P) >= cap: break
        used = it+1
        added = False
        for uv in cand:
            if len(P) >= cap: break
            if any(abs(q[0]-uv[0]) < 1e-6 and abs(q[1]-uv[1]) < 1e-6 for q in P): continue
            P.append(uv); X.append(S(*uv)); tris = insert(P, tris, len(P)-1); added = True
        if not added: break
    worst = max(deviation(S, P, X, t) for t in tris)
    return used, len(P), len(tris), worst
def segs(r, arc, d, ang):
    th = min(2*math.acos(max(-1, min(1, 1-min(d, r*1.999)/r))), ang)
    return max(1, math.ceil(arc/th))
def cone(r, h, d, ang):
    n = segs(r, TAU, d, ang)
    S = lambda u, v: (r*(1-v/h)*math.cos(u), r*(1-v/h)*math.sin(u), v)
    k = math.hypot(r, h)
    N = lambda u, v: (h/k*math.cos(u), h/k*math.sin(u), r/k)
    return S, N, [(u, 0.0) for u in lin(0, TAU, n)]+[(TAU, h), (0.0, h)]
def lin(a, b, n): return [a+(b-a)*i/n for i in range(n+1)]
def cylinder(r, h, d, ang):
    n = segs(r, TAU, d, ang)
    S = lambda u, v: (r*math.cos(u), r*math.sin(u), v)
    N = lambda u, v: (math.cos(u), math.sin(u), 0)
    ring = [(u, 0.0) for u in lin(0, TAU, n)]+[(u, h) for u in lin(TAU, 0, n)]
    return S, N, ring
def sphere(r, d, ang):
    n = segs(r, math.pi, d, ang)
    S = lambda u, v: (r*math.cos(v)*math.cos(u), r*math.cos(v)*math.sin(u), r*math.sin(v))
    N = lambda u, v: tuple(c/r for c in S(u, v))
    vs = lin(-math.pi/2, math.pi/2, n)
    ring = [(TAU, v) for v in vs]+[(0.0, v) for v in reversed(vs)]
    return S, N, ring
def torus(R, r, d, ang):
    n, m = segs(R+r, TAU, d, ang), segs(r, TAU, d, ang)
    S = lambda u, v: ((R+r*math.cos(v))*math.cos(u), (R+r*math.cos(v))*math.sin(u), r*math.sin(v))
    N = lambda u, v: (math.cos(v)*math.cos(u), math.cos(v)*math.sin(u), math.sin(v))
    ring = [(u, 0.0) for u in lin(0, TAU, n)][:-1]+[(TAU, v) for v in lin(0, TAU, m)][:-1]+[(u, TAU) for u in lin(TAU, 0, n)][:-1]+[(0.0, v) for v in lin(TAU, 0, m)][:-1]
    return S, N, ring

if __name__ == "__main__":
    ang = float(sys.argv[1]); iters = int(sys.argv[2])
    cases = [("cylinder r1 h2 d0.2", cylinder(1, 2, .2, ang), .2), ("cylinder r1 h2 d0.1", cylinder(1, 2, .1, ang), .1), ("cylinder r1 h2 d0.05", cylinder(1, 2, .05, ang), .05),
             ("cylinder r1 h2 d0.02", cylinder(1, 2, .02, ang), .02), ("cylinder r1 h2 d0.005", cylinder(1, 2, .005, ang), .005), ("cylinder r10 h1 d0.01", cylinder(10, 1, .01, ang), .01),
             ("sphere r1 d0.5", sphere(1, .5, ang), .5), ("sphere r1 d0.1", sphere(1, .1, ang), .1), ("sphere r1 d0.02", sphere(1, .02, ang), .02), ("sphere r1 d0.005", sphere(1, .005, ang), .005),
             ("cone r1 h2 d0.1", cone(1, 2, .1, ang), .1), ("cone r1 h2 d0.01", cone(1, 2, .01, ang), .01), ("cone r3 h1 d0.005", cone(3, 1, .005, ang), .005),
             ("torus 2/.5 d0.15", torus(2, .5, .15, ang), .15), ("torus 2/.5 d0.02", torus(2, .5, .02, ang), .02)]
    for name, (S, N, ring), d in cases:
        t = time.time()
        POLE[0] = (lambda p, h=(2 if "h2" in name else 1): abs(p[1]-h) < 1e-9) if name.startswith("cone") else (lambda p: abs(abs(p[1])-math.pi/2) < 1e-9) if name.startswith("sphere") else (lambda p: False)
        used, pts, tri, worst = run(S, N, ring, d, ang, iters, cap=6000)
        print(f"{name:24} iters={used:3} points={pts:6} tris={tri:6} worst={worst:.5f} ok={worst <= d*(1+1e-6)} {time.time()-t:.1f}s", flush=True)
