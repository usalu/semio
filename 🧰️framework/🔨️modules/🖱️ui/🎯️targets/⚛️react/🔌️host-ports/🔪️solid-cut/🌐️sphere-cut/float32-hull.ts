export type HullPoint = readonly [number, number, number];
export type HullProgress = { phase: "seed" | "insertion" | "certification"; checks: number; maxChecks: number };
export type HullOptions = { maxVertices: number; maxFaces: number; maxChecks: number; requiredIndices?: readonly number[] };
export type HullResult = { positions: number[]; indices: number[]; vertices: number[] };
type Face = [number, number, number];
type ExactPoint = [bigint, bigint, bigint];

/** 🔺 Proves two Float32 triangles meet only at their shared indexed vertices or edge. */
export function certifyFloat32TriangleSeparation(points: readonly ExactPoint[], positions: readonly number[], left: number[], right: number[], charge: () => void): boolean {
  const sub = (a: ExactPoint, b: ExactPoint): ExactPoint => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
  const cross = (a: ExactPoint, b: ExactPoint): ExactPoint => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const dot = (a: ExactPoint, b: ExactPoint): bigint => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const separated = (direction: ExactPoint, left: number[], right: number[], shared: Set<number>): boolean => {
    if (direction.every(v => v === 0n)) {
      return false;
    }
    charge();
    const av = left.map(id => dot(points[id], direction));
    const bv = right.map(id => dot(points[id], direction));
    const minA = av.reduce((a, b) => a < b ? a : b);
    const maxA = av.reduce((a, b) => a > b ? a : b);
    const minB = bv.reduce((a, b) => a < b ? a : b);
    const maxB = bv.reduce((a, b) => a > b ? a : b);
    if (maxA < minB || maxB < minA) {
      return true;
    }
    const touch = (supportA: number[], supportB: number[]): boolean => {
      if (supportA.every(id => shared.has(id)) && supportB.every(id => shared.has(id))) {
        return true;
      }
      if (supportA.length === 1 && shared.has(supportA[0]) || supportB.length === 1 && shared.has(supportB[0])) {
        return true;
      }
      if (supportA.length !== 2 || supportB.length !== 2) {
        return false;
      }
      const common = supportA.find(id => supportB.includes(id) && shared.has(id));
      if (common === undefined) {
        return false;
      }
      const a = supportA.find(id => id !== common)!;
      const b = supportB.find(id => id !== common)!;
      const u = sub(points[a], points[common]);
      const v = sub(points[b], points[common]);
      return cross(u, v).some(value => value !== 0n) || dot(u, v) <= 0n;
    };
    if (maxA === minB) {
      return touch(left.filter((_, i) => av[i] === maxA), right.filter((_, i) => bv[i] === minB));
    }
    if (maxB === minA) {
      return touch(left.filter((_, i) => av[i] === minA), right.filter((_, i) => bv[i] === maxB));
    }
    return false;
  };
  charge();
  const shared = new Set(left.filter(id => right.includes(id)));
  let disjoint = false;
  for (let axis = 0; axis < 3; axis++) {
    const A = left.map(id => positions[3 * id + axis]);
    const B = right.map(id => positions[3 * id + axis]);
    if (Math.max(...A) < Math.min(...B) || Math.max(...B) < Math.min(...A)) {
      disjoint = true;
      break;
    }
  }
  if (!disjoint) {
    const le = left.map((id, q) => sub(points[left[(q + 1) % 3]], points[id]));
    const re = right.map((id, q) => sub(points[right[(q + 1) % 3]], points[id]));
    const na = cross(le[0], le[1]);
    const nb = cross(re[0], re[1]);
    const directions: ExactPoint[] = [na, nb];
    for (const x of le) {
      for (const y of re) {
        directions.push(cross(x, y));
      }
    }
    for (const edge of [...le, ...re]) {
      directions.push(cross(na, edge));
      directions.push(cross(nb, edge));
    }
    if (shared.size === 2) {
      const common = [...shared];
      const apexA = left.find(id => !shared.has(id))!;
      const apexB = right.find(id => !shared.has(id))!;
      const e = sub(points[common[1]], points[common[0]]);
      const av = sub(points[apexA], points[common[0]]);
      const bv = sub(points[apexB], points[common[0]]);
      directions.push(cross(e, [av[0] + bv[0], av[1] + bv[1], av[2] + bv[2]]));
    }
    if (!directions.some(direction => separated(direction, left, right, shared))) {
      return false;
    }
  }
  return true;
}

/** 🧊 Builds a bounded Float32 convex hull and certifies its incidence, support planes and coplanar faces. */
export function* generateFloat32Hull(input: readonly HullPoint[], options: HullOptions): Generator<HullProgress, HullResult, void> {
  const { maxVertices, maxFaces, maxChecks } = options, required = [...(options.requiredIndices ?? [])];
  if (!Number.isSafeInteger(maxVertices) || maxVertices < 4 || maxVertices > 512 || !Number.isSafeInteger(maxFaces) || maxFaces < 4 || maxFaces > 1020 || !Number.isSafeInteger(maxChecks) || maxChecks < 1 || maxChecks > 2000000 || input.length < 4 || input.length > maxVertices || required.some((i) => !Number.isSafeInteger(i) || i < 0 || i >= input.length)) throw new RangeError("Invalid hull input or work budget");
  const positions: number[] = [], points: ExactPoint[] = [], seen = new Set<string>(), view = new DataView(new ArrayBuffer(4));
  const exact = (value: number): bigint => { view.setFloat32(0, value); const bits = view.getUint32(0), exponent = (bits >>> 23) & 255, mantissa = bits & 0x7fffff; if (exponent === 255) throw new RangeError("Unrepresentable Float32 point"); const integer = exponent === 0 ? BigInt(mantissa) : BigInt(mantissa | 0x800000) << BigInt(exponent - 1); return bits >>> 31 ? -integer : integer; };
  for (const point of input) {
    if (point.length !== 3 || !point.every(Number.isFinite)) throw new RangeError("Invalid hull point");
    const p = point.map(Math.fround), key = p.join(":");
    if (!p.every(Number.isFinite) || seen.has(key)) throw new RangeError("Collapsed or unrepresentable Float32 point");
    seen.add(key); positions.push(...p); points.push([exact(p[0]), exact(p[1]), exact(p[2])]);
  }
  let checks = 0, lastYield = 0, phase: HullProgress["phase"] = "seed";
  const charge = () => { if (++checks > maxChecks) throw new RangeError("Hull certification exceeds work budget"); };
  const normal = (a: number, b: number, c: number): ExactPoint => { const A = points[a], B = points[b], C = points[c], x = B[0] - A[0], y = B[1] - A[1], z = B[2] - A[2], X = C[0] - A[0], Y = C[1] - A[1], Z = C[2] - A[2]; return [y * Z - z * Y, z * X - x * Z, x * Y - y * X]; };
  const orient = (a: number, b: number, c: number, p: number): bigint => { charge(); const A = points[a], P = points[p], n = normal(a, b, c); return n[0] * (P[0] - A[0]) + n[1] * (P[1] - A[1]) + n[2] * (P[2] - A[2]); };
  let third = -1;
  for (let i = 2; i < points.length; i++) { charge(); if (normal(0, 1, i).some((n) => n !== 0n)) { third = i; break; } if (checks - lastYield >= 256) { lastYield = checks; yield { phase, checks, maxChecks }; } }
  if (third < 0) throw new RangeError("Hull points are collinear");
  let fourth = -1;
  for (let i = 2; i < points.length; i++) { if (i === third) continue; if (orient(0, 1, third, i) !== 0n) { fourth = i; break; } if (checks - lastYield >= 256) { lastYield = checks; yield { phase, checks, maxChecks }; } }
  if (fourth < 0) throw new RangeError("Hull points are coplanar");
  const seeds = [0, 1, third, fourth], seedSet = new Set(seeds);
  const interior: ExactPoint = [0n, 0n, 0n];
  for (const seed of seeds) for (let i = 0; i < 3; i++) interior[i] += points[seed][i];
  const interiorSide = (a: number, b: number, c: number): bigint => { charge(); const A = points[a], n = normal(a, b, c); return n[0] * (interior[0] - 4n * A[0]) + n[1] * (interior[1] - 4n * A[1]) + n[2] * (interior[2] - 4n * A[2]); };
  const outward = (a: number, b: number, c: number, opposite: number): Face => orient(a, b, c, opposite) < 0n ? [a, b, c] : [a, c, b];
  let faces: Face[] = [outward(seeds[0], seeds[1], seeds[2], seeds[3]), outward(seeds[0], seeds[3], seeds[1], seeds[2]), outward(seeds[0], seeds[2], seeds[3], seeds[1]), outward(seeds[1], seeds[3], seeds[2], seeds[0])];
  phase = "insertion";
  for (let p = 0; p < points.length; p++) {
    if (seedSet.has(p)) continue;
    const visible: boolean[] = [];
    let count = 0;
    for (const [a, b, c] of faces) { const shown = orient(a, b, c, p) > 0n; visible.push(shown); if (shown) count++; if (checks - lastYield >= 256) { lastYield = checks; yield { phase, checks, maxChecks }; } }
    if (!count) continue;
    const horizon = new Map<string, { a: number; b: number; count: number }>();
    for (let i = 0; i < faces.length; i++) if (visible[i]) {
      const face = faces[i];
      for (let j = 0; j < 3; j++) { const a = face[j], b = face[(j + 1) % 3], key = `${Math.min(a, b)}:${Math.max(a, b)}`, edge = horizon.get(key); if (!edge) horizon.set(key, { a, b, count: 1 }); else { if (edge.count !== 1 || edge.a !== b || edge.b !== a) throw new RangeError("Nonmanifold hull horizon"); edge.count++; } }
    }
    const boundary = [...horizon.values()].filter((edge) => edge.count === 1), outgoing = new Map<number, number>(), incoming = new Set<number>();
    for (const edge of boundary) { if (outgoing.has(edge.a) || incoming.has(edge.b)) throw new RangeError("Ambiguous hull horizon"); outgoing.set(edge.a, edge.b); incoming.add(edge.b); }
    if (boundary.length < 3 || outgoing.size !== incoming.size) throw new RangeError("Degenerate hull horizon");
    let cursor = boundary[0].a;
    const start = cursor, cycle: [number, number][] = [];
    do { const next = outgoing.get(cursor); if (next === undefined || cycle.length >= boundary.length) throw new RangeError("Disconnected hull horizon"); cycle.push([cursor, next]); cursor = next; } while (cursor !== start);
    if (cycle.length !== boundary.length || faces.length - count + cycle.length > maxFaces) throw new RangeError("Hull horizon or face budget exceeded");
    const retained = faces.filter((_, i) => !visible[i]);
    for (const [a, b] of cycle) { if (interiorSide(a, b, p) >= 0n) throw new RangeError("Degenerate or inverted hull facet"); retained.push([a, b, p]); if (checks - lastYield >= 256) { lastYield = checks; yield { phase, checks, maxChecks }; } }
    faces = retained;
  }
  phase = "certification";
  const edges = new Map<string, { forward: number; backward: number; faces: number[] }>(), vertices = new Set<number>();
  for (let i = 0; i < faces.length; i++) {
    const [a, b, c] = faces[i];
    if (interiorSide(a, b, c) >= 0n) throw new RangeError("Degenerate or inverted hull facet");
    vertices.add(a); vertices.add(b); vertices.add(c);
    for (const [x, y] of [[a, b], [b, c], [c, a]]) { const key = `${Math.min(x, y)}:${Math.max(x, y)}`, entry = edges.get(key) ?? { forward: 0, backward: 0, faces: [] }; if (x < y) entry.forward++; else entry.backward++; entry.faces.push(i); edges.set(key, entry); }
    for (let p = 0; p < points.length; p++) { if (orient(a, b, c, p) > 0n) throw new RangeError("Hull facet is not supporting"); if (checks - lastYield >= 256) { lastYield = checks; yield { phase, checks, maxChecks }; } }
  }
  if (required.some((i) => !vertices.has(i))) throw new RangeError("Required hull vertex was lost");
  if ([...edges.values()].some((edge) => edge.forward !== 1 || edge.backward !== 1 || edge.faces.length !== 2) || vertices.size - edges.size + faces.length !== 2) throw new RangeError("Hull is not a closed oriented sphere");
  const neighbours = faces.map(() => [] as number[]);
  for (const edge of edges.values()) { neighbours[edge.faces[0]].push(edge.faces[1]); neighbours[edge.faces[1]].push(edge.faces[0]); }
  const reached = new Set([0]), stack = [0];
  while (stack.length) for (const next of neighbours[stack.pop()!]) if (!reached.has(next)) { reached.add(next); stack.push(next); }
  if (reached.size !== faces.length) throw new RangeError("Hull has disconnected faces");
  for (let i = 0; i < faces.length; i++) for (let j = i + 1; j < faces.length; j++) {
    const a = faces[i], b = faces[j];
    let coplanar = true;
    for (const p of b) if (orient(a[0], a[1], a[2], p) !== 0n) { coplanar = false; break; }
    if (checks - lastYield >= 256) { lastYield = checks; yield { phase, checks, maxChecks }; }
    if (!coplanar) continue;
    const n = normal(a[0], a[1], a[2]), abs = (v: bigint) => v < 0n ? -v : v;
    const drop = abs(n[0]) >= abs(n[1]) && abs(n[0]) >= abs(n[2]) ? 0 : abs(n[1]) >= abs(n[2]) ? 1 : 2, x = (drop + 1) % 3, y = (drop + 2) % 3;
    const side = (u: number, v: number, w: number): bigint => { charge(); return (points[v][x] - points[u][x]) * (points[w][y] - points[u][y]) - (points[v][y] - points[u][y]) * (points[w][x] - points[u][x]); };
    const on = (u: number, v: number, w: number, value: bigint) => value === 0n && w !== u && w !== v && points[w][x] >= (points[u][x] < points[v][x] ? points[u][x] : points[v][x]) && points[w][x] <= (points[u][x] > points[v][x] ? points[u][x] : points[v][x]) && points[w][y] >= (points[u][y] < points[v][y] ? points[u][y] : points[v][y]) && points[w][y] <= (points[u][y] > points[v][y] ? points[u][y] : points[v][y]);
    for (let k = 0; k < 3; k++) for (let l = 0; l < 3; l++) {
      const u = a[k], v = a[(k + 1) % 3], w = b[l], z = b[(l + 1) % 3], p = side(u, v, w), q = side(u, v, z), r = side(w, z, u), t = side(w, z, v);
      if ((p > 0n && q < 0n || p < 0n && q > 0n) && (r > 0n && t < 0n || r < 0n && t > 0n) || on(u, v, w, p) || on(u, v, z, q) || on(w, z, u, r) || on(w, z, v, t)) throw new RangeError("Coplanar hull facets overlap");
    }
    const inside = (triangle: Face, p: number) => { const u = side(triangle[0], triangle[1], p), v = side(triangle[1], triangle[2], p), w = side(triangle[2], triangle[0], p); return u > 0n && v > 0n && w > 0n || u < 0n && v < 0n && w < 0n; };
    if (a.some((p) => inside(b, p)) || b.some((p) => inside(a, p))) throw new RangeError("Coplanar hull facets overlap");
    if (checks - lastYield >= 256) { lastYield = checks; yield { phase, checks, maxChecks }; }
  }
  yield { phase, checks, maxChecks };
  return { positions, indices: faces.flat(), vertices: [...vertices].sort((a, b) => a - b) };
}
