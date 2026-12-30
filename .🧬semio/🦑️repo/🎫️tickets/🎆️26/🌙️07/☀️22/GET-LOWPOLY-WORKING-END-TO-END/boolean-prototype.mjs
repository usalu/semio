// 🧪️ Prototype of the BSP boolean kernel (iterative tree, relative tolerance, weld, T-junction repair, validation), checked against manifold-3d.
import Module from "manifold-3d";

const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const len = (a) => Math.sqrt(dot(a, a));

function planeOf(points) {
  let n = [0, 0, 0];
  for (let i = 0; i < points.length; i++) {
    const a = points[i];
    const b = points[(i + 1) % points.length];
    n[0] += (a[1] - b[1]) * (a[2] + b[2]);
    n[1] += (a[2] - b[2]) * (a[0] + b[0]);
    n[2] += (a[0] - b[0]) * (a[1] + b[1]);
  }
  const l = len(n);
  if (l < 1e-300) return null;
  n = n.map((c) => c / l);
  return { n, w: dot(n, points[0]) };
}

const FRONT = 1, BACK = 2, SPAN = 3;

function split(plane, poly, eps, cf, cb, front, back) {
  let kind = 0;
  const types = poly.v.map((p) => {
    const t = dot(plane.n, p) - plane.w;
    const k = t < -eps ? BACK : t > eps ? FRONT : 0;
    kind |= k;
    return k;
  });
  if (kind === 0) return (dot(plane.n, poly.plane.n) > 0 ? cf : cb).push(poly);
  if (kind === FRONT) return front.push(poly);
  if (kind === BACK) return back.push(poly);
  const f = [], b = [];
  const n = poly.v.length;
  for (let i = 0; i < n; i++) {
    const j = (i + 1) % n;
    const ti = types[i], tj = types[j];
    const vi = poly.v[i], vj = poly.v[j];
    if (ti !== BACK) f.push(vi);
    if (ti !== FRONT) b.push(vi);
    if ((ti | tj) === SPAN) {
      const t = (plane.w - dot(plane.n, vi)) / dot(plane.n, sub(vj, vi));
      const v = [vi[0] + (vj[0] - vi[0]) * t, vi[1] + (vj[1] - vi[1]) * t, vi[2] + (vj[2] - vi[2]) * t];
      f.push(v);
      b.push(v);
    }
  }
  if (f.length >= 3) front.push({ v: f, plane: poly.plane });
  if (b.length >= 3) back.push({ v: b, plane: poly.plane });
}

class Tree {
  constructor() { this.nodes = []; }
  node() { this.nodes.push({ plane: null, front: -1, back: -1, polys: [] }); return this.nodes.length - 1; }
  pick(polys) {
    let best = polys[0].plane, bestScore = Infinity;
    const step = Math.max(1, Math.floor(polys.length / 7));
    for (let i = 0; i < polys.length; i += step) {
      const pl = polys[i].plane;
      let f = 0, b = 0, s = 0;
      for (const p of polys) {
        let k = 0;
        for (const v of p.v) { const t = dot(pl.n, v) - pl.w; k |= t < -this.eps ? BACK : t > this.eps ? FRONT : 0; }
        if (k === FRONT) f++; else if (k === BACK) b++; else if (k === SPAN) s++;
      }
      const score = s * 8 + Math.abs(f - b);
      if (score < bestScore) { bestScore = score; best = pl; }
    }
    return best;
  }
  build(polys, eps) {
    this.eps = eps;
    if (!this.nodes.length) this.node();
    const stack = [[0, polys]];
    while (stack.length) {
      const [idx, list] = stack.pop();
      if (!list.length) continue;
      if (!this.nodes[idx].plane) this.nodes[idx].plane = this.pick(list);
      const plane = this.nodes[idx].plane;
      const front = [], back = [];
      for (const p of list) split(plane, p, eps, this.nodes[idx].polys, this.nodes[idx].polys, front, back);
      if (front.length) { if (this.nodes[idx].front < 0) { const c = this.node(); this.nodes[idx].front = c; } stack.push([this.nodes[idx].front, front]); }
      if (back.length) { if (this.nodes[idx].back < 0) { const c = this.node(); this.nodes[idx].back = c; } stack.push([this.nodes[idx].back, back]); }
    }
  }
  invert() {
    for (const nd of this.nodes) {
      nd.polys = nd.polys.map((p) => ({ v: [...p.v].reverse(), plane: { n: p.plane.n.map((c) => -c), w: -p.plane.w } }));
      if (nd.plane) nd.plane = { n: nd.plane.n.map((c) => -c), w: -nd.plane.w };
      [nd.front, nd.back] = [nd.back, nd.front];
    }
  }
  clip(polys, eps) {
    if (!this.nodes.length) return polys;
    const out = [];
    const stack = [[0, polys]];
    while (stack.length) {
      const [idx, list] = stack.pop();
      const nd = this.nodes[idx];
      if (!nd.plane) { out.push(...list); continue; }
      const front = [], back = [];
      for (const p of list) split(nd.plane, p, eps, front, back, front, back);
      if (nd.front >= 0) stack.push([nd.front, front]); else out.push(...front);
      if (nd.back >= 0) stack.push([nd.back, back]);
    }
    return out;
  }
  clipTo(other, eps) { for (const nd of this.nodes) nd.polys = other.clip(nd.polys, eps); }
  all() { return this.nodes.flatMap((nd) => nd.polys); }
}

function toPolys(mesh) {
  const out = [];
  for (const f of mesh.faces) {
    const pts = f.map((i) => mesh.positions[i]);
    const plane = planeOf(pts);
    if (plane) out.push({ v: pts, plane });
  }
  return out;
}

function bsp(a, b, mode, eps) {
  const A = new Tree(), B = new Tree();
  A.build(toPolys(a), eps);
  B.build(toPolys(b), eps);
  if (mode === "union") {
    A.clipTo(B, eps); B.clipTo(A, eps); B.invert(); B.clipTo(A, eps); B.invert(); A.build(B.all(), eps);
  } else if (mode === "difference") {
    A.invert(); A.clipTo(B, eps); B.clipTo(A, eps); B.invert(); B.clipTo(A, eps); B.invert(); A.build(B.all(), eps); A.invert();
  } else {
    A.invert(); B.clipTo(A, eps); B.invert(); A.clipTo(B, eps); B.clipTo(A, eps); A.build(B.all(), eps); A.invert();
  }
  return A.all();
}

function weld(polys, tol) {
  const cell = (p) => p.map((c) => Math.floor(c / tol));
  const grid = new Map();
  const reps = [];
  const parent = [];
  const find = (i) => { while (parent[i] !== i) { parent[i] = parent[parent[i]]; i = parent[i]; } return i; };
  const ids = polys.map((poly) => poly.v.map((p) => {
    const c = cell(p);
    let found = -1;
    for (let dx = -1; dx <= 1 && found < 0; dx++) for (let dy = -1; dy <= 1 && found < 0; dy++) for (let dz = -1; dz <= 1 && found < 0; dz++) {
      for (const i of grid.get(`${c[0] + dx},${c[1] + dy},${c[2] + dz}`) ?? []) if (len(sub(reps[i], p)) <= tol) { found = i; break; }
    }
    if (found >= 0) return found;
    reps.push(p); parent.push(reps.length - 1);
    const k = c.join(",");
    if (!grid.has(k)) grid.set(k, []);
    grid.get(k).push(reps.length - 1);
    return reps.length - 1;
  }));
  return { positions: reps, faces: ids };
}

function clean(mesh) {
  const faces = [];
  for (let f of mesh.faces) {
    const out = [];
    for (const v of f) if (out[out.length - 1] !== v) out.push(v);
    while (out.length > 1 && out[0] === out[out.length - 1]) out.pop();
    if (new Set(out).size === out.length && out.length >= 3) faces.push(out);
    else if (out.length >= 3) faces.push(out);
  }
  return { positions: mesh.positions, faces };
}

function repair(mesh, tol) {
  const count = new Map();
  const key = (a, b) => (a < b ? `${a},${b}` : `${b},${a}`);
  for (const f of mesh.faces) for (let i = 0; i < f.length; i++) { const k = key(f[i], f[(i + 1) % f.length]); count.set(k, (count.get(k) ?? 0) + 1); }
  const open = [];
  for (let fi = 0; fi < mesh.faces.length; fi++) { const f = mesh.faces[fi]; for (let i = 0; i < f.length; i++) if (count.get(key(f[i], f[(i + 1) % f.length])) !== 2) open.push([fi, i]); }
  const cand = [...new Set(open.flatMap(([fi, i]) => { const f = mesh.faces[fi]; return [f[i], f[(i + 1) % f.length]]; }))];
  const inserts = new Map();
  for (const [fi, i] of open) {
    const f = mesh.faces[fi];
    const a = f[i], b = f[(i + 1) % f.length];
    const pa = mesh.positions[a], pb = mesh.positions[b];
    const d = sub(pb, pa), l2 = dot(d, d);
    const on = [];
    for (const c of cand) {
      if (c === a || c === b) continue;
      const t = dot(sub(mesh.positions[c], pa), d) / l2;
      if (t <= 0 || t >= 1) continue;
      const q = [pa[0] + d[0] * t, pa[1] + d[1] * t, pa[2] + d[2] * t];
      if (len(sub(q, mesh.positions[c])) <= tol) on.push([t, c]);
    }
    if (on.length) inserts.set(`${fi},${i}`, on.sort((x, y) => x[0] - y[0]).map((x) => x[1]));
  }
  const faces = mesh.faces.map((f, fi) => f.flatMap((v, i) => [v, ...(inserts.get(`${fi},${i}`) ?? [])]));
  return { positions: mesh.positions, faces };
}

function validate(mesh) {
  const dir = new Map();
  for (const f of mesh.faces) for (let i = 0; i < f.length; i++) { const k = `${f[i]},${f[(i + 1) % f.length]}`; dir.set(k, (dir.get(k) ?? 0) + 1); }
  for (const [k, c] of dir) { if (c !== 1) return false; const [a, b] = k.split(","); if (dir.get(`${b},${a}`) !== 1) return false; }
  return mesh.faces.length > 0;
}

export function boolean(a, b, mode) {
  const all = [...a.positions, ...b.positions];
  const lo = [0, 1, 2].map((i) => Math.min(...all.map((p) => p[i])));
  const hi = [0, 1, 2].map((i) => Math.max(...all.map((p) => p[i])));
  const diag = len(sub(hi, lo));
  for (const rel of [1e-6, 1e-5, 1e-4]) {
    const eps = diag * rel;
    const polys = bsp(a, b, mode, eps);
    let mesh = weld(polys, eps * 4);
    mesh = clean(mesh);
    mesh = repair(mesh, eps * 4);
    mesh = clean(mesh);
    if (validate(mesh)) return { mesh, rel };
  }
  return null;
}

export function measure(mesh) {
  let volume = 0, area = 0;
  for (const f of mesh.faces) {
    const pts = f.map((i) => mesh.positions[i]);
    const n = planeOf(pts);
    let nn = [0, 0, 0];
    for (let i = 0; i < pts.length; i++) { const x = pts[i], y = pts[(i + 1) % pts.length]; nn[0] += (x[1] - y[1]) * (x[2] + y[2]); nn[1] += (x[2] - y[2]) * (x[0] + y[0]); nn[2] += (x[0] - y[0]) * (x[1] + y[1]); }
    area += len(nn) / 2;
    volume += dot(pts[0], nn) / 6;
  }
  return { volume, area };
}

function fromManifold(m) {
  const mesh = m.getMesh();
  const positions = [];
  for (let i = 0; i < mesh.numVert; i++) positions.push([0, 1, 2].map((k) => mesh.vertProperties[i * mesh.numProp + k]));
  const faces = [];
  for (let t = 0; t < mesh.triVerts.length; t += 3) faces.push([mesh.triVerts[t], mesh.triVerts[t + 1], mesh.triVerts[t + 2]]);
  return { positions, faces };
}

const wasm = await Module();
wasm.setup();
const { Manifold } = wasm;
const cases = [
  ["overlap boxes", () => Manifold.cube([1, 1, 1], true), () => Manifold.cube([1, 1, 1], true).translate([0.5, 0.5, 0.5])],
  ["coplanar top", () => Manifold.cube([2, 2, 2], true), () => Manifold.cube([1, 1, 1], true).translate([0.5, 0.5, 0.5])],
  ["touching boxes", () => Manifold.cube([1, 1, 1], true), () => Manifold.cube([1, 1, 1], true).translate([1, 0, 0])],
  ["inside box", () => Manifold.cube([2, 2, 2], true), () => Manifold.cube([1, 1, 1], true)],
  ["disjoint", () => Manifold.cube([1, 1, 1], true), () => Manifold.cube([1, 1, 1], true).translate([3, 0, 0])],
  ["identical", () => Manifold.cube([1, 1, 1], true), () => Manifold.cube([1, 1, 1], true)],
  ["cylinder through box", () => Manifold.cube([2, 2, 2], true), () => Manifold.cylinder(4, 0.5, 0.5, 16, true)],
  ["cylinder flush top", () => Manifold.cube([2, 2, 2], true), () => Manifold.cylinder(1, 0.5, 0.5, 16, false).translate([0, 0, 0])],
  ["sphere box", () => Manifold.cube([1, 1, 1], true), () => Manifold.sphere(0.65, 16)],
  ["sphere sphere", () => Manifold.sphere(1, 24), () => Manifold.sphere(1, 24).translate([0.7, 0.2, 0.1])],
  ["rotated box", () => Manifold.cube([1, 1, 1], true), () => Manifold.cube([1, 1, 1], true).rotate([20, 30, 40]).translate([0.3, 0.2, 0.1])],
  ["torus-ish cylinders", () => Manifold.cylinder(1, 1, 1, 24, true), () => Manifold.cylinder(2, 0.5, 0.5, 24, true)],
  ["rotated flush", () => Manifold.cube([1, 1, 1], true).rotate([0, 0, 45]), () => Manifold.cube([1, 1, 1], true).rotate([0, 0, 45]).translate([0.5, 0.5, 0])],
];
let bad = 0;
for (const [name, ma, mb] of cases) {
  const a = ma(), b = mb();
  const oracle = { union: a.add(b), difference: a.subtract(b), intersection: a.intersect(b) };
  for (const mode of ["union", "difference", "intersection"]) {
    const t0 = performance.now();
    const got = boolean(fromManifold(a), fromManifold(b), mode);
    const dt = (performance.now() - t0).toFixed(0);
    const want = oracle[mode].volume();
    if (!got) { console.log(`${name} ${mode}: REFUSED (oracle volume ${want.toFixed(4)}) ${dt}ms`); if (want > 1e-9) bad++; continue; }
    const m = measure(got.mesh);
    const ok = Math.abs(m.volume - want) < 1e-4 && Math.abs(m.area - oracle[mode].surfaceArea()) < 1e-3;
    if (!ok) bad++;
    console.log(`${name} ${mode}: ${ok ? "ok" : "MISMATCH"} volume ${m.volume.toFixed(4)} vs ${want.toFixed(4)} area ${m.area.toFixed(4)} vs ${oracle[mode].surfaceArea().toFixed(4)} rel ${got.rel} faces ${got.mesh.faces.length} ${dt}ms`);
  }
}
console.log(bad ? `${bad} problems` : "all agree");
