/** 🧱️ Procedural geometry of the volleyball scene overlays: blob shadows, rings, crosses, discs and the dynamic ribbons of arrows and guides (court, net and ball are staffage assets). Everything is plain triangle and line data ({@link GeometryItem}) in the volleyball frame (metres, `y` up), built once.
 *
 * Colours are linear (the shader applies the display gamma); {@link linear} converts from sRGB hex. Triangles wind counter-clockwise seen from outside, so back faces are culled.
 * @see ../🟦️.ts */
import type { GeometryItem } from "@semio-tech/framework-3d-js/model/viewer";

/** 🎨️ Linear rgba from an sRGB hex colour (`#rrggbb`). */
export const linear = (hex: string, alpha = 1): [number, number, number, number] => {
  const v = parseInt(hex.slice(1), 16);
  return [((v >> 16) & 255) / 255, ((v >> 8) & 255) / 255, (v & 255) / 255].map((c) => Math.pow(c, 2.2)).concat(alpha) as [number, number, number, number];
};

type C4 = readonly [number, number, number, number];

/** 🧰️ Accumulates vertices and triangles. */
export class MeshBuilder {
  readonly positions: number[] = [];
  readonly normals: number[] = [];
  readonly colors: number[] = [];
  readonly indices: number[] = [];

  vertex(x: number, y: number, z: number, nx: number, ny: number, nz: number, c: C4): number {
    this.positions.push(x, y, z);
    this.normals.push(nx, ny, nz);
    this.colors.push(c[0], c[1], c[2], c[3]);
    return this.positions.length / 3 - 1;
  }

  tri(a: number, b: number, c: number): void {
    this.indices.push(a, b, c);
  }

  /** ▭ A quad `a b c d` (counter-clockwise seen from its normal) with a flat normal. */
  quad(a: readonly number[], b: readonly number[], c: readonly number[], d: readonly number[], color: C4): void {
    const ux = b[0]! - a[0]!, uy = b[1]! - a[1]!, uz = b[2]! - a[2]!, vx = c[0]! - a[0]!, vy = c[1]! - a[1]!, vz = c[2]! - a[2]!;
    let nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
    const l = Math.hypot(nx, ny, nz) || 1;
    nx /= l; ny /= l; nz /= l;
    const i = [a, b, c, d].map((p) => this.vertex(p[0]!, p[1]!, p[2]!, nx, ny, nz, color));
    this.tri(i[0]!, i[1]!, i[2]!);
    this.tri(i[0]!, i[2]!, i[3]!);
  }

  /** ⬆️ A horizontal rectangle `[x0, x1] x [z0, z1]` at height `y` facing up. */
  floor(x0: number, x1: number, z0: number, z1: number, y: number, color: C4): void {
    this.quad([x0, y, z0], [x0, y, z1], [x1, y, z1], [x1, y, z0], color);
  }

  item(id: string, material: number, mode: "triangles" | "lines" = "triangles", capacityVertices?: number, capacityIndices?: number): GeometryItem {
    return { id, mode, positions: this.positions, normals: this.normals, colors: this.colors, indices: this.indices, material, ...(capacityVertices ? { capacityVertices } : {}), ...(capacityIndices ? { capacityIndices } : {}) };
  }
}

/** ⚫️ A unit disc on the floor, centre opaque and rim transparent through the vertex alpha (a soft blob shadow). */
export function blobGeometry(segments = 20): MeshBuilder {
  const b = new MeshBuilder(), centre = b.vertex(0, 0, 0, 0, 1, 0, [0, 0, 0, 1]), ring: number[] = [];
  for (let s = 0; s < segments; s++) ring.push(b.vertex(Math.cos((2 * Math.PI * s) / segments), 0, Math.sin((2 * Math.PI * s) / segments), 0, 1, 0, [0, 0, 0, 0]));
  for (let s = 0; s < segments; s++) b.tri(centre, ring[(s + 1) % segments]!, ring[s]!);
  return b;
}

/** ⚫️ A unit disc on the floor that stays opaque to 80 % of its radius and fades in the last fifth (a crisp sun shadow; {@link blobGeometry} fades from the centre). */
export function crispBlobGeometry(segments = 24): MeshBuilder {
  const b = new MeshBuilder(), solid: C4 = [0, 0, 0, 1], clear: C4 = [0, 0, 0, 0], centre = b.vertex(0, 0, 0, 0, 1, 0, solid), inner: number[] = [], outer: number[] = [];
  for (let s = 0; s < segments; s++) {
    const a = (2 * Math.PI * s) / segments, c = Math.cos(a), sn = Math.sin(a);
    inner.push(b.vertex(c * 0.8, 0, sn * 0.8, 0, 1, 0, solid));
    outer.push(b.vertex(c, 0, sn, 0, 1, 0, clear));
  }
  for (let s = 0; s < segments; s++) {
    const n = (s + 1) % segments;
    b.tri(centre, inner[n]!, inner[s]!);
    b.tri(inner[s]!, outer[n]!, outer[s]!);
    b.tri(inner[s]!, inner[n]!, outer[n]!);
  }
  return b;
}

/** ⭕️ A flat annulus of outer radius 1 and inner radius `inner` facing up. */
export function ringGeometry(inner = 0.82, segments = 40): MeshBuilder {
  const b = new MeshBuilder(), white: C4 = [1, 1, 1, 1], o: number[] = [], i: number[] = [];
  for (let s = 0; s < segments; s++) {
    const a = (2 * Math.PI * s) / segments, c = Math.cos(a), sn = Math.sin(a);
    o.push(b.vertex(c, 0, sn, 0, 1, 0, white));
    i.push(b.vertex(c * inner, 0, sn * inner, 0, 1, 0, white));
  }
  for (let s = 0; s < segments; s++) {
    const n = (s + 1) % segments;
    b.tri(o[s]!, i[n]!, o[n]!);
    b.tri(o[s]!, i[s]!, i[n]!);
  }
  return b;
}

/** ✖️ A unit cross (two crossed bars) on the floor, arm length 1, bar width `w`. */
export function crossGeometry(w = 0.16): MeshBuilder {
  const b = new MeshBuilder(), white: C4 = [1, 1, 1, 1];
  b.floor(-1, 1, -w / 2, w / 2, 0, white);
  b.floor(-w / 2, w / 2, -1, 1, 0, white);
  return b;
}

/** 🟢️ A unit disc (radius 1) of uniform colour. */
export function discGeometry(segments = 20): MeshBuilder {
  const b = new MeshBuilder(), white: C4 = [1, 1, 1, 1], centre = b.vertex(0, 0, 0, 0, 1, 0, white), ring: number[] = [];
  for (let s = 0; s < segments; s++) ring.push(b.vertex(Math.cos((2 * Math.PI * s) / segments), 0, Math.sin((2 * Math.PI * s) / segments), 0, 1, 0, white));
  for (let s = 0; s < segments; s++) b.tri(centre, ring[(s + 1) % segments]!, ring[s]!);
  return b;
}

/** ➡️ The capacity of one ribbon: points of the polyline, vertices (arrowhead 3 + strip 2 per point) and indices. */
export const RIBBON_POINTS = 32;
export const RIBBON_VERTICES = 3 + 2 * RIBBON_POINTS;
export const RIBBON_INDICES = 3 + 6 * (RIBBON_POINTS - 1);

/** ➡️ The static index pattern of a ribbon (arrowhead first, then the strip), so a ribbon of `n` points draws `3 + 6 (n - 1)` indices. */
export function ribbonItem(id: string, material: number): GeometryItem {
  const indices: number[] = [0, 1, 2];
  for (let k = 0; k < RIBBON_POINTS - 1; k++) {
    const a = 3 + 2 * k;
    indices.push(a, a + 1, a + 2, a + 1, a + 3, a + 2);
  }
  return { id, mode: "triangles", positions: [], normals: new Array<number>(RIBBON_VERTICES * 3).fill(0).map((_, i) => (i % 3 === 1 ? 1 : 0)), colors: new Array<number>(RIBBON_VERTICES * 4).fill(1), indices, material, capacityVertices: RIBBON_VERTICES, capacityIndices: RIBBON_INDICES };
}

/** ➡️ Writes a floor ribbon of `width` metres along `xs`/`zs` (volleyball `x`, `z`; `count` points, at most {@link RIBBON_POINTS}) at height `y` with an arrowhead of `head` metres into `vertices` from vertex `base` (stride 10); returns the index count to draw. */
export function writeRibbon(vertices: Float32Array, base: number, xs: ArrayLike<number>, zs: ArrayLike<number>, count: number, width: number, head: number, y: number): number {
  const n = Math.min(count, RIBBON_POINTS);
  if (n < 2) return 0;
  const put = (v: number, x: number, z: number): void => {
    const o = (base + v) * 10;
    vertices[o] = x; vertices[o + 1] = y; vertices[o + 2] = z;
  };
  let dx = xs[n - 1]! - xs[n - 2]!, dz = zs[n - 1]! - zs[n - 2]!;
  const dl = Math.hypot(dx, dz) || 1;
  dx /= dl; dz /= dl;
  const hx = xs[n - 1]! + dx * head * 0.4, hz = zs[n - 1]! + dz * head * 0.4, bx = xs[n - 1]! - dx * head * 0.6, bz = zs[n - 1]! - dz * head * 0.6;
  put(0, hx, hz);
  put(1, bx - dz * head * 0.5, bz + dx * head * 0.5);
  put(2, bx + dz * head * 0.5, bz - dx * head * 0.5);
  for (let k = 0; k < n; k++) {
    const a = Math.max(k - 1, 0), b = Math.min(k + 1, n - 1);
    let tx = xs[b]! - xs[a]!, tz = zs[b]! - zs[a]!;
    const tl = Math.hypot(tx, tz) || 1;
    tx /= tl; tz /= tl;
    put(3 + 2 * k, xs[k]! - tz * width / 2, zs[k]! + tx * width / 2);
    put(4 + 2 * k, xs[k]! + tz * width / 2, zs[k]! - tx * width / 2);
  }
  return 3 + 6 * (n - 1);
}
