"""🏙️ Bench of the futuristic houses: every plate is typed once by hand in site metres (ahead, up, left) and stands as the same prism in the
3D body and in the three drawings of its scale (bench of worker c, `bench_c.py`), so 2D and 3D are one figure.

One script per house, one line per plate: `<kind> <bone> <id> <tone>[@material] <scales> <numbers…> [options]`
- kinds: `box x0 x1 y0 y1 z0 z1 [e|p|f chamfer…]` (chamfered in the elevation, plan or front plane; four chamfers = lower-left, lower-right,
  upper-right, upper-left of that plane), `plate z0 z1 x,y …` (cut in elevation, pushed left), `slab y0 y1 x,z …` (cut in plan, pushed up),
  `bar x0 x1 y,z …` (cut in front, pushed ahead), `ribe|ribp|ribf s0 s1 width a,b …` (a strip of one width along a bent line in that plane),
  `pipe radius exponent x,y,z …` (a facet pipe through points in space, a loft with boxy sections).
- tones: D hull-deep, H hull, L hull-lift, V visor, O holo, C cyan, M magenta, G glow. Scales `50-500`, `50-100`, `200`, …
- a number written `a/b/c/d` is its value at 1:50 / 1:100 / 1:200 / 1:500; P (proud pane), t (half glass), E (light strip), K (proud plate), G (lawn layer), J (module seam), r (half strut) are the per-scale limits of the scale rules.
- options: `g` terrain (ground solid, drawn as body like the realistic terrain section), `v=ef` views, `r=body` role, `h=scanline` hatch, `+n` paint lift, `n=12,z,1.6` a row of twelve stepped 1.6 m to the left.
`House.preview()` writes a depth-buffered picture of every scale without the engine (numpy), for the modeller's eye between engine previews.
See ../🎚️futuristic-scale-rules.md, ../../../☀️10 styles brief of the houses ticket.
"""
import json, math, struct, subprocess, sys, zlib
from repo_figure import figure
from bench_c import box, CATALOG, HERE

SCALES = (50, 100, 200, 500)
TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta", G="glow")
RGB = {"hull-deep": (26, 42, 99), "hull": (44, 74, 154), "hull-lift": (79, 118, 198), "visor": (61, 143, 184), "holo": (98, 185, 207), "cyan": (0, 180, 220), "magenta": (224, 24, 154), "glow": (255, 255, 255)}
LIT = ("cyan", "magenta", "glow")


def ribbon(points, width):
    """🎗️ The outline of a strip of one width along a bent line (mitred corners)."""
    h, left, right = width / 2, [], []
    for i, p in enumerate(points):
        a, b = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
        if i == 0: a = p
        if i == len(points) - 1: b = p
        dirs = []
        for q, r in ((a, p), (p, b)):
            d = math.hypot(r[0] - q[0], r[1] - q[1])
            if d > 1e-9: dirs.append(((r[0] - q[0]) / d, (r[1] - q[1]) / d))
        n = [(-d[1], d[0]) for d in dirs]
        m = (sum(v[0] for v in n) / len(n), sum(v[1] for v in n) / len(n))
        k = h / max(m[0] * n[0][0] + m[1] * n[0][1], 0.3)
        left.append((p[0] + m[0] * k, p[1] + m[1] * k)); right.append((p[0] - m[0] * k, p[1] - m[1] * k))
    return right + left[::-1]


class House:
    def __init__(self, slug, default_material):
        self.slug, self.fig, self.default = slug, figure("🏠️houses/" + slug), default_material
        self.sheets = {s: self.fig.at(s, dim=False) for s in SCALES}
        self.parts = {s: [] for s in SCALES}
        self.consts = dict(P=(.03, .03, .05, .1), t=(.02, .02, .03, .0625), E=(.05, .05, .08, .2), K=(.02, .02, .04, .1), G=(.15, .15, .2, .3), J=(.03, .03, 0, 0), r=(.015, .02, .03, .0625))
        text = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(HERE / "🔎️inspect-c.ts"), "🏠️houses/" + slug], capture_output=True, text=True).stdout
        boxes = [list(map(float, l.split()[3:7])) for l in text.splitlines() if l.startswith("   2D ")]
        self.real2d = {s: boxes[3 * i:3 * i + 3] for i, s in enumerate(SCALES)}

    def cut(self, design):
        for raw in design.strip().splitlines():
            line = raw.split("#")[0].split()
            if not line: continue
            kind, bone, name, finish, span, *rest = line
            tone, _, material = finish.partition("@")
            lo, _, hi = span.partition("-")
            lo, hi = int(lo), int(hi or lo)
            opts = [t for t in rest if t == "g" or t[1:2] == "=" or t[0] == "+"]
            nums = [t for t in rest if t not in opts]
            for i, scale in enumerate(SCALES):
                if not lo <= scale <= hi: continue
                val = lambda t: float(eval(t.split("/")[i] if "/" in t else t, {}, {k: v[i] for k, v in self.consts.items()}))
                pair = lambda t: tuple(val(c) for c in t.split(","))
                if kind == "box":
                    x0, x1, y0, y1, z0, z1 = map(val, nums[:6])
                    plane = nums[6] if len(nums) > 6 else "e"
                    c = [val(t) for t in nums[7:]] or [0.0]
                    c = c[0] if len(c) == 1 else c
                    a0, a1, b0, b1, s0, s1 = dict(e=(x0, x1, y0, y1, z0, z1), p=(x0, x1, z0, z1, y0, y1), f=(y0, y1, z0, z1, x0, x1))[plane]
                    prof = box(a0, b0, a1, b1, c)
                elif kind in ("plate", "slab", "bar"):
                    plane, s0, s1, prof = dict(plate="e", slab="p", bar="f")[kind], val(nums[0]), val(nums[1]), [pair(t) for t in nums[2:]]
                elif kind in ("ribe", "ribp", "ribf"):
                    plane, s0, s1, prof = kind[3], val(nums[0]), val(nums[1]), ribbon([pair(t) for t in nums[3:]], val(nums[2]))
                elif kind == "pipe":
                    self.pipe(scale, bone, name, TONES[tone], material or self.default[tone], val(nums[0]), val(nums[1]), [pair(t) for t in nums[2:]], opts)
                    continue
                else: raise ValueError(kind)
                count, axis, step = next(((int(val(a)), b, val(c)) for a, b, c in (t[2:].split(",") for t in opts if t[:2] == "n=")), (1, "x", 0))
                for j in range(count):
                    d = j * step
                    shift = lambda q, ai, bi: [(a + d * (axis == ai), b + d * (axis == bi)) for a, b in q]
                    moved = dict(e=shift(prof, "x", "y"), p=shift(prof, "x", "z"), f=shift(prof, "y", "z"))[plane]
                    ds = d * (axis == dict(e="z", p="y", f="x")[plane])
                    self.add(scale, plane, bone, name + (f"-{j + 1}" if count > 1 else ""), TONES[tone], material or self.default[tone], moved, s0 + ds, s1 + ds, opts)

    def add(self, scale, plane, bone, name, swatch, material, prof, s0, s1, opts=()):
        sheet, frame = self.sheets[scale], self.fig.frames[bone]
        if sum(prof[i][0] * prof[(i + 1) % len(prof)][1] - prof[(i + 1) % len(prof)][0] * prof[i][1] for i in range(len(prof))) < 0: prof = prof[::-1]
        o = frame["o"]
        ground = "g" in opts
        o_ = {t[0]: t[2:] for t in opts if t[1:2] == "="}
        role = o_.get("r") or ("body" if scale == 500 or ground or swatch in ("hull", "hull-deep", "hull-lift") else None)
        lift = next((float(t[1:]) for t in opts if t[0] == "+"), 0)
        keep = (list(sheet.lo), list(sheet.hi), {v: len(sheet.geometry[v]) for v in sheet.geometry})
        kw = dict(lift=lift, mat=material, role=role, views=o_.get("v", "efp"))
        axes = (frame["u"], frame["v"], frame["w"])
        local = lambda q: tuple(sum((q[i] - o[i]) * axis[i] for i in range(3)) for axis in axes)
        space = lambda s: [dict(e=(a, b, s), p=(a, s, b), f=(s, a, b))[plane] for a, b in prof]
        near, far = [local(q) for q in space(s0)], local(space(s1)[0])
        k = max(range(3), key=lambda i: abs(far[i] - near[0][i]))
        i, j = [n for n in range(3) if n != k]
        cut = [(q[i], q[j]) for q in near]
        if sum(cut[n][0] * cut[(n + 1) % len(cut)][1] - cut[(n + 1) % len(cut)][0] * cut[n][1] for n in range(len(cut))) < 0: cut = cut[::-1]
        r0, r1 = sorted((near[0][k], far[k]))
        if k == 2 and abs(frame["w"][2] - 1) > 1e-6: raise ValueError(f"{name}: cut this plate in another plane, its bone is turned")
        (sheet.plate, sheet.slab, sheet.bar)[2 - k](bone, name, swatch, cut, r0, r1, **kw)
        for view, n in keep[2].items():
            for shape in sheet.geometry[view][n:]:
                if "h" in o_: shape["hatch"] = o_["h"]
        if ground:
            sheet.body[-1]["role"] = "ground"
            sheet.lo, sheet.hi = keep[0], keep[1]
        self.parts[scale].append((plane, [tuple(p) for p in prof], s0, s1, swatch, ground, name))

    def pipe(self, scale, bone, name, swatch, material, radius, exponent, points, opts=()):
        """🧵 A facet pipe through points in space: one loft with boxy sections (hard exponent), body and drawing alike."""
        import numpy as np
        sheet, frame = self.sheets[scale], self.fig.frames[bone]
        local = lambda q: [round(sum((q[i] - frame["o"][i]) * axis[i] for i in range(3)), 4) for axis in (frame["u"], frame["v"], frame["w"])]
        sections = [{"at": local(q), "rx": radius, "ry": radius, "exponent": exponent} for q in points]
        role = "body"
        grown = [local([q[0] + a * radius, q[1] + b * radius, q[2] + c * radius]) for q in points for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)]
        order = sheet._order(bone, grown, 0)
        sheet._solid(bone, name, swatch, material, role, {"kind": "loft", "sections": sections, "capStart": True, "capEnd": True})
        sheet._shape(bone, name, swatch, role, order, {"kind": "loft", "sections": sections})
        faces = []
        for a, b in zip(points, points[1:]):
            a, b = np.array(a, float), np.array(b, float)
            d = (b - a) / np.linalg.norm(b - a)
            side = np.cross(d, [0, 0, 1.0] if abs(d[2]) < 0.9 else [1.0, 0, 0]); side = side / np.linalg.norm(side) * radius
            up = np.cross(d, side)
            ring = [side + up, -side + up, -side - up, side - up]
            for n in range(4): faces.append(np.array([a + ring[n], a + ring[(n + 1) % 4], b + ring[(n + 1) % 4], b + ring[n]]))
        self.parts[scale].append(("raw", faces, 0, 0, swatch, False, name))

    def bounds2d(self, scale):
        out = []
        for a, b in ((0, 1), (2, 1), (0, 2)):
            lo, hi = [math.inf, math.inf], [-math.inf, -math.inf]
            for plane, prof, s0, s1, *_ in self.parts[scale]:
                if plane == "raw":
                    for face in prof:
                        for q in face: lo, hi = [min(lo[0], q[a]), min(lo[1], q[b])], [max(hi[0], q[a]), max(hi[1], q[b])]
                    continue
                for p in prof:
                    for s in (s0, s1):
                        q = dict(e=(p[0], p[1], s), p=(p[0], s, p[1]), f=(s, p[0], p[1]))[plane]
                        lo, hi = [min(lo[0], q[a]), min(lo[1], q[b])], [max(hi[0], q[a]), max(hi[1], q[b])]
            out.append(lo + hi)
        return out

    def faces(self, part):
        """🧱 The faces of one part as polygons in space."""
        import numpy as np
        plane, prof, s0, s1 = part[:4]
        if plane == "raw": return prof
        P = np.array([[dict(e=(a, b, s), p=(a, s, b), f=(s, a, b))[plane] for a, b in prof] for s in (s0, s1)])
        n = len(prof)
        return [P[0], P[1]] + [np.array([P[0][i], P[0][(i + 1) % n], P[1][(i + 1) % n], P[1][i]]) for i in range(n)]

    def reorder(self, scale):
        """🎨 Paint order per view from the parts themselves: a part is drawn after every part it hides, judged at sample points inside the faces of both (nearest surface there, majority of the points), because the nearest corner alone lets a bent core cover the panes of a facade set back."""
        import heapq
        import numpy as np
        parts, sheet = self.parts[scale], self.sheets[scale]
        lattice = (np.arange(6) + 0.5) / 6
        def inside(X, Y, px, py):
            hit = np.zeros(px.shape, bool)
            for n in range(len(X)):
                xa, ya, xb, yb = X[n], Y[n], X[(n + 1) % len(X)], Y[(n + 1) % len(X)]
                if ya != yb: hit ^= ((ya > py) != (yb > py)) & (px < xa + (py - ya) * (xb - xa) / (yb - ya))
            return hit
        for view, (h, v, d, sign) in dict(elevation=(0, 1, 2, 1), front=(2, 1, 0, -1), plan=(0, 2, 1, -1)).items():
            seen = []
            for part in parts:
                faces, px, py = [], [], []
                for q in self.faces(part):
                    q = np.asarray(q, float)
                    X, Y, D = q[:, h], q[:, v], sign * q[:, d]
                    if abs(np.dot(X, np.roll(Y, -1)) - np.dot(Y, np.roll(X, -1))) < 1e-7: continue
                    faces.append((X, Y, np.linalg.lstsq(np.c_[X, Y, np.ones(len(X))], D, rcond=None)[0], D.min(), D.max()))
                    gx, gy = np.meshgrid(X.min() + lattice * (X.max() - X.min()), Y.min() + lattice * (Y.max() - Y.min()))
                    gx, gy = np.r_[gx.ravel(), X.mean() + 0.8 * (X - X.mean())], np.r_[gy.ravel(), Y.mean() + 0.8 * (Y - Y.mean())]
                    keep = inside(X, Y, gx, gy)
                    px.append(gx[keep]); py.append(gy[keep])
                allp = np.concatenate([np.asarray(q, float) for q in self.faces(part)])
                seen.append((faces, np.concatenate(px) if px else np.zeros(0), np.concatenate(py) if py else np.zeros(0), allp[:, h].min(), allp[:, h].max(), allp[:, v].min(), allp[:, v].max()))
            def near(n, px, py):
                out = np.full(px.shape, np.inf)
                for X, Y, coef, lo, hi in seen[n][0]:
                    out = np.where(inside(X, Y, px, py), np.minimum(out, np.clip(coef[0] * px + coef[1] * py + coef[2], lo, hi)), out)
                return out
            own = [near(n, seen[n][1], seen[n][2]) for n in range(len(parts))]
            count = len(parts)
            after, waits = [set() for _ in range(count)], [0] * count
            for a in range(count):
                A = seen[a]
                for b in range(a + 1, count):
                    B = seen[b]
                    if A[3] >= B[4] or B[3] >= A[4] or A[5] >= B[6] or B[5] >= A[6]: continue
                    da, db = np.r_[own[a], near(a, B[1], B[2])], np.r_[near(b, A[1], A[2]), own[b]]
                    both = np.isfinite(da) & np.isfinite(db)
                    front_a, front_b = int((both & (da < db - 1e-3)).sum()), int((both & (db < da - 1e-3)).sum())
                    if front_b > front_a: after[a].add(b); waits[b] += 1
                    elif front_a > front_b: after[b].add(a); waits[a] += 1
            shapes = {shape["id"]: shape for shape in sheet.geometry[view]}
            first = [(shapes[part[6]]["z"] if part[6] in shapes else 0, n) for n, part in enumerate(parts)]
            heap, done, rank = [first[n] for n in range(count) if waits[n] == 0], set(), 0
            heapq.heapify(heap)
            while len(done) < count:
                if not heap:
                    forced = min(first[n] for n in range(count) if n not in done)
                    print(f"  note 1:{scale} {view}: paint order cycle broken at {parts[forced[1]][6]}")
                    heapq.heappush(heap, forced)
                _, n = heapq.heappop(heap)
                if n in done: continue
                done.add(n); rank += 1
                if parts[n][6] in shapes: shapes[parts[n][6]]["z"] = rank
                for m in after[n]:
                    waits[m] -= 1
                    if waits[m] == 0 and m not in done: heapq.heappush(heap, first[m])

    def finish(self, notes, levels):
        """💾 `notes` = essence en/de, proportions en/de; `levels` = per scale simplified en/de, omitted en/de."""
        for scale, level, target in zip(SCALES, levels, (100, 65, 35, 18)):
            share = round(100 * len(self.parts[scale]) / len(self.parts[50]))
            if share > target and getattr(self, "why", None):
                level = [level[0] + f". {len(self.parts[scale])} parts, {share} % of 1:50, above the {target} % of the scale rules: {self.why[0]}", level[1] + f". {len(self.parts[scale])} Teile, {share} % von 1:50, über den {target} % der Maßstabsregeln: {self.why[1]}", *level[2:]]
            self.sheets[scale].decide(essence=notes[:2], proportions=notes[2:], simplified=level[:2], omitted=level[2:])
        for scale in SCALES: self.reorder(scale)
        self.fig.write(notes[:2])
        file = CATALOG / self.fig.folder / "🎭️styles" / "futuristic" / "🔣️.json"
        file.write_text(file.read_text().replace('"created": "2026-11-30"', '"created": "2026-12-12"'))
        for scale in SCALES:
            worst = 0
            for mine, real in zip(self.bounds2d(scale), self.real2d[scale]):
                w, h = real[2] - real[0], real[3] - real[1]
                worst = max(worst, abs(mine[0] - real[0]) / w, abs(mine[2] - real[2]) / w, abs(mine[1] - real[1]) / h, abs(mine[3] - real[3]) / h)
            print(f"1:{scale} 2D envelope worst {worst * 100:.1f}%")

    def preview(self, scales=SCALES, views=((50, 24), (230, 30)), size=(1500, 760)):
        import numpy as np
        W, H = size
        for scale in scales:
            img = np.full((H * len(views), W, 3), (241, 245, 252), np.uint8)
            for vi, (az, el) in enumerate(views):
                t, f = math.radians(az), math.radians(el)
                R = np.array([[math.cos(t), 0, math.sin(t)], [-math.sin(f) * math.sin(t), math.cos(f), math.sin(f) * math.cos(t)], [math.cos(f) * math.sin(t), math.sin(f), -math.cos(f) * math.cos(t)]])
                faces = []
                for plane, prof, s0, s1, swatch, ground, name in self.parts[scale]:
                    if plane == "raw": polys = prof
                    else:
                        P = np.array([[dict(e=(a, b, s), p=(a, s, b), f=(s, a, b))[plane] for a, b in prof] for s in (s0, s1)])
                        n = len(prof)
                        polys = [P[0], P[1]] + [np.array([P[0][i], P[0][(i + 1) % n], P[1][(i + 1) % n], P[1][i]]) for i in range(n)]
                    for poly in polys:
                        faces.append((poly @ R.T, swatch, poly))
                allp = np.concatenate([q for q, _, _ in faces])
                lo, hi = allp.min(0), allp.max(0)
                k = min((W - 20) / (hi[0] - lo[0]), (H - 20) / (hi[1] - lo[1]))
                zb = np.full((H, W), -1e9)
                canvas = img[vi * H:(vi + 1) * H]
                sx = lambda q: 10 + (q[:, 0] - lo[0]) * k
                sy = lambda q: H - 10 - (q[:, 1] - lo[1]) * k
                edges = []
                for q, swatch, world in faces:
                    X, Y, Z = sx(q), sy(q), q[:, 2]
                    a = np.cross(world[1] - world[0], world[2] - world[0]) if len(world) == 4 else None
                    area = 0.5 * abs(np.dot(X, np.roll(Y, -1)) - np.dot(Y, np.roll(X, -1)))
                    for i in range(len(X)): edges.append((X[i], Y[i], Z[i], X[(i + 1) % len(X)], Y[(i + 1) % len(X)], Z[(i + 1) % len(X)]))
                    if area < 0.5: continue
                    x0, x1, y0, y1 = max(int(X.min()), 0), min(int(X.max()) + 1, W - 1), max(int(Y.min()), 0), min(int(Y.max()) + 1, H - 1)
                    if x1 <= x0 or y1 <= y0: continue
                    gx, gy = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
                    inside = np.zeros(gx.shape, bool)
                    for i in range(len(X)):
                        xa, ya, xb, yb = X[i], Y[i], X[(i + 1) % len(X)], Y[(i + 1) % len(X)]
                        if abs(ya - yb) < 1e-12: continue
                        cond = ((ya > gy) != (yb > gy)) & (gx < (xb - xa) * (gy - ya) / (yb - ya) + xa)
                        inside ^= cond
                    A = np.c_[X, Y, np.ones(len(X))]
                    coef = np.linalg.lstsq(A, Z, rcond=None)[0]
                    depth = coef[0] * gx + coef[1] * gy + coef[2]
                    sub = zb[y0:y1 + 1, x0:x1 + 1]
                    win = inside & (depth > sub)
                    nrm = np.cross(world[1] - world[0], world[-1] - world[0]); nrm = nrm / (np.linalg.norm(nrm) + 1e-12)
                    shade = 1.0 if swatch in LIT else 0.62 + 0.38 * abs(nrm[1]) + 0.12 * abs(nrm[0])
                    sub[win] = depth[win]
                    canvas[y0:y1 + 1, x0:x1 + 1][win] = np.clip(np.array(RGB[swatch]) * min(shade, 1.08), 0, 255)
                for xa, ya, za, xb, yb, zb_ in edges:
                    m = int(max(abs(xb - xa), abs(yb - ya))) + 1
                    tt = np.linspace(0, 1, m + 1)
                    px, py, pz = (xa + (xb - xa) * tt).astype(int), (ya + (yb - ya) * tt).astype(int), za + (zb_ - za) * tt
                    ok = (px >= 0) & (px < W) & (py >= 0) & (py < H)
                    px, py, pz = px[ok], py[ok], pz[ok]
                    vis = pz + 0.03 >= zb[py, px]
                    canvas[py[vis], px[vis]] = (10, 61, 143)
            raw = b"".join(b"\0" + img[y].tobytes() for y in range(img.shape[0]))
            chunk = lambda tag, data: struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
            path = HERE.parent / "🗑️generated" / "futuristic" / f"{self.slug}-eye-{scale}.png"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", W, img.shape[0], 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))
            print("eye", path)

    def measure(self):
        """📏 Per scale: parts and their share of 1:50, the smallest printed side of a part and the smallest printed gap between two parts in paper millimetres (terrain left out), with every part below the limits of the scale rules (plate side 0.6 mm, strut 0.25 mm, light 0.15 mm, gap 0.2 mm)."""
        import numpy as np
        for scale in SCALES:
            rows = []
            for part in self.parts[scale]:
                if part[5]: continue
                q = np.concatenate([np.asarray(f, float) for f in self.faces(part)])
                rows.append((part[6], part[4], q.min(0), q.max(0)))
            mm = 1000 / scale
            small = []
            for name, swatch, lo, hi in rows:
                thick, side, length = sorted((hi - lo) * mm)
                limit = 0.15 if swatch in LIT else 0.25 if length > 6 * side else 0.6
                small.append((side, limit, name))
            gaps = []
            for a in range(len(rows)):
                for b in range(a + 1, len(rows)):
                    la, ha, lb, hb = rows[a][2], rows[a][3], rows[b][2], rows[b][3]
                    over = np.minimum(ha, hb) - np.maximum(la, lb)
                    for k in range(3):
                        o = [i for i in range(3) if i != k]
                        if -over[k] > 1e-4 and over[o[0]] > 1e-4 and over[o[1]] > 1e-4: gaps.append((-over[k] * mm, rows[a][0], rows[b][0]))
            small.sort(); gaps.sort()
            total = len(self.parts[scale])
            print(f"1:{scale} parts {total} ({100 * total / len(self.parts[50]):.0f} % of 1:50, terrain {total - len(rows)}) · smallest side {small[0][0]:.2f} mm {small[0][2]} · smallest gap {gaps[0][0]:.2f} mm {gaps[0][1]} | {gaps[0][2]}" if gaps else f"1:{scale} parts {total}")
            under = [f"{n} {s:.2f}<{l}" for s, l, n in small if s < l - 1e-6]
            if under: print("   sides under limit:", ", ".join(under[:40]))
            tight = [f"{a}|{b} {g:.2f}" for g, a, b in gaps if g < 0.2 - 1e-6]
            if tight: print("   gaps under 0.2 mm:", ", ".join(tight[:30]))

    def run(self, notes, levels):
        if "--measure" in sys.argv: return self.measure()
        if "--eye" in sys.argv:
            return self.preview([int(a) for a in sys.argv[sys.argv.index("--eye") + 1:]] or SCALES)
        self.finish(notes, levels)
