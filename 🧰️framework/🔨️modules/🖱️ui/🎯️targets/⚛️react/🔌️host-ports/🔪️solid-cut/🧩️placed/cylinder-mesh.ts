import type { BufferGeometry } from "three";
import type { PlacedCutModel } from "./🟦️.ts";
import type { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";

type ExactPoint = readonly [bigint, bigint];
type Vertex = { readonly key: string; readonly radial: string; readonly level: 0 | 1; readonly center: boolean; readonly u: number; readonly v: number; readonly w: number; readonly eu: bigint; readonly ev: bigint; readonly ew: bigint };
const MAX_SEGMENTS = 512;
const MAX_VERTICES = 4096;

/** 🪈 Certifies a closed two-ring Float32 cylinder independently of index and vertex ordering. */
export async function provesCylinderMesh(geometry: BufferGeometry, band: NonNullable<PlacedCutModel["cylinder"]>["band"], slices: Slices): Promise<boolean> {
  const { frame, radius, lower, upper } = band, { x, y, z, origin } = frame;
  if (![...x, ...y, ...z, ...origin, radius, lower, upper].every(Number.isFinite) || !(radius > 0) || !(upper > lower)) return false;
  const cardinal = (values: readonly number[]) => { const at = values.findIndex((value) => Math.abs(value) === 1); return at >= 0 && values.every((value, i) => i === at || value === 0) ? { at, sign: values[at] } : undefined; };
  const U = cardinal(x), V = cardinal(y), W = cardinal(z);
  if (!U || !V || !W || new Set([U.at, V.at, W.at]).size !== 3 || x[1] * y[2] - x[2] * y[1] !== z[0] || x[2] * y[0] - x[0] * y[2] !== z[1] || x[0] * y[1] - x[1] * y[0] !== z[2]) return false;
  const position = geometry.getAttribute("position"), index = geometry.getIndex(), total = index?.count ?? position?.count ?? 0;
  if (!position || !(position.array instanceof Float32Array) || position.itemSize !== 3 || position.normalized || !Number.isSafeInteger(position.count) || position.count < 3 || position.count > MAX_VERTICES || !Number.isSafeInteger(total) || total < 96 || total > MAX_SEGMENTS * 12 || total % 3 || geometry.drawRange.start !== 0 || geometry.drawRange.count < total) return false;
  const low = Math.fround(origin[W.at] + W.sign * lower) * W.sign, high = Math.fround(origin[W.at] + W.sign * upper) * W.sign;
  const centerU = origin[U.at] * U.sign, centerV = origin[V.at] * V.sign;
  const extent = Math.max(...origin.map(Math.abs)) + Math.max(radius, Math.abs(lower), Math.abs(upper));
  const margin = 2 * Math.SQRT2 * (extent * 2 ** -24 + 2 ** -149) + 64 * Number.EPSILON * extent;
  if (![low, high, centerU, centerV, margin, Math.fround(centerU), Math.fround(centerV)].every(Number.isFinite) || !(high > low) || !(radius > 16 * margin)) return false;
  const view = new DataView(new ArrayBuffer(4));
  const exact = (value: number): bigint => { view.setFloat32(0, value); const bits = view.getUint32(0), exponent = (bits >>> 23) & 255, mantissa = bits & 0x7fffff; const integer = exponent === 0 ? BigInt(mantissa) : BigInt(mantissa | 0x800000) << BigInt(exponent - 1); return bits >>> 31 ? -integer : integer; };
  const euCenter = exact(Math.fround(centerU)), evCenter = exact(Math.fround(centerV));
  const read = (at: number) => [position.getX(at), position.getY(at), position.getZ(at)];
  const vertices: Vertex[] = [], rings: [Map<string, Vertex>, Map<string, Vertex>] = [new Map(), new Map()];
  for (let i = 0; i < position.count; i++) {
    if (slices.due()) await slices.pause();
    const p = read(i); if (!p.every(Number.isFinite)) return false;
    const u = p[U.at] * U.sign, v = p[V.at] * V.sign, w = p[W.at] * W.sign, level = w === low ? 0 : w === high ? 1 : -1;
    if (level < 0) return false;
    const radialDistance = Math.hypot(u - centerU, v - centerV), center = radialDistance <= margin;
    if (!center && Math.abs(radialDistance - radius) > margin) return false;
    const radial = `${u}:${v}`, vertex: Vertex = { key: p.join(":"), radial, level: level as 0 | 1, center, u, v, w, eu: exact(u), ev: exact(v), ew: exact(w) };
    vertices.push(vertex);
    if (!center) rings[vertex.level].set(radial, vertex);
  }
  const n = rings[0].size;
  if (n < 8 || n > MAX_SEGMENTS || rings[1].size !== n || [...rings[0].keys()].some((key) => !rings[1].has(key))) return false;
  const ordered = [...rings[0].values()].sort((a, b) => Math.atan2(a.v - centerV, a.u - centerU) - Math.atan2(b.v - centerV, b.u - centerU));
  const cross = (a: ExactPoint, b: ExactPoint, c: ExactPoint) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
  const pair = (vertex: Vertex): ExactPoint => [vertex.eu, vertex.ev];
  const sectors = new Map<string, number>(), sectorKey = (a: string, b: string) => a < b ? `${a}/${b}` : `${b}/${a}`;
  let polygonArea = 0n;
  for (let i = 0; i < n; i++) {
    const a = ordered[i], b = ordered[(i + 1) % n], c = ordered[(i + 2) % n];
    let gap = Math.atan2(b.v - centerV, b.u - centerU) - Math.atan2(a.v - centerV, a.u - centerU); if (gap <= 0) gap += 2 * Math.PI;
    if (!(gap > 1e-10 && gap <= Math.PI / 4 + 128 * Number.EPSILON) || cross(pair(a), pair(b), pair(c)) <= 0n) return false;
    polygonArea += a.eu * b.ev - a.ev * b.eu;
    sectors.set(sectorKey(a.radial, b.radial), 0);
  }
  if (!(polygonArea > 0n)) return false;
  const edges = new Map<string, { count: number; direction: number }>(), areas: [bigint, bigint] = [0n, 0n];
  for (let i = 0; i < total; i += 3) {
    if (slices.due()) await slices.pause();
    const ids = [index?.getX(i) ?? i, index?.getX(i + 1) ?? i + 1, index?.getX(i + 2) ?? i + 2];
    if (ids.some((id) => !Number.isSafeInteger(id) || id < 0 || id >= vertices.length)) return false;
    const [a, b, c] = ids.map((id) => vertices[id]);
    if (a.key === b.key || b.key === c.key || c.key === a.key) return false;
    if (a.level === b.level && b.level === c.level) {
      const area = cross(pair(a), pair(b), pair(c));
      if (a.level === 0 ? area >= 0n : area <= 0n) return false;
      areas[a.level] += a.level === 0 ? -area : area;
    } else {
      if (a.center || b.center || c.center) return false;
      const radial = [...new Set([a.radial, b.radial, c.radial])];
      if (radial.length !== 2) return false;
      const key = sectorKey(radial[0], radial[1]), count = sectors.get(key);
      if (count === undefined || count >= 2) return false;
      sectors.set(key, count + 1);
      const du1 = b.eu - a.eu, dv1 = b.ev - a.ev, dw1 = b.ew - a.ew, du2 = c.eu - a.eu, dv2 = c.ev - a.ev, dw2 = c.ew - a.ew;
      const nu = dv1 * dw2 - dw1 * dv2, nv = dw1 * du2 - du1 * dw2;
      if (nu * (a.eu - euCenter) + nv * (a.ev - evCenter) <= 0n) return false;
    }
    for (const [from, to] of [[a, b], [b, c], [c, a]] as const) {
      const key = from.key < to.key ? `${from.key}/${to.key}` : `${to.key}/${from.key}`, edge = edges.get(key) ?? { count: 0, direction: 0 };
      edge.count++; edge.direction += from.key < to.key ? 1 : -1; edges.set(key, edge);
    }
  }
  return areas[0] === polygonArea && areas[1] === polygonArea && [...sectors.values()].every((count) => count === 2) && [...edges.values()].every((edge) => edge.count === 2 && edge.direction === 0);
}
