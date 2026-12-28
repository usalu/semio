/** 🧵️ Which parts of a sharp edge are seams of the construction and not edges of the form: where two solids of one look touch flush, the surface runs on and no line belongs there.
 *
 * The rule, per face beside an edge: a part of the face that lies against an opposite face of any look of the same domain is buried and says nothing; a visible part is continued when a face of the same look, plane and orientation covers the other side of the edge. A part of an edge is a line exactly where at least one face beside it is visible and not continued. Intervals along the edge are computed exactly from the triangles, so a neighbour that covers half an edge removes half the line.
 * @see ../🟦️.ts — `featureEdges` */
import type { Mesh, ModelDocument, Primitive, Slug } from "../../🧬️schema/🟦️.ts";
import { cross, dot, normalize, sub, type V3 } from "../../🧮️math/🟦️.ts";
import { poseModel } from "../../🦴️mechanism/🟦️.ts";
import type { Pace } from "../../⏱️operation/🟦️.ts";
import * as portable from "../../🧮️math/🎯️portable/🟦️.ts";

/** 🏷️ Where a primitive takes part in the seams: `domain` holds the solids that can touch (one model scene), `group` the look within which a flush surface runs on. */
export type SeamLook = { readonly domain: string; readonly group: string };
/** 🧲️ The look of a primitive, or nothing for a primitive whose edges stay as they are. */
export type SeamLookOf = (primitive: Primitive) => SeamLook | undefined;
/** 📏️ Parts of an edge as ascending disjoint ranges of its parameter 0…1. */
export type Spans = readonly (readonly [number, number])[];

/** 📐️ Distances (metres) of the rule: two faces are one plane within `plane`, the two sides of an edge are probed `probe` away from it, and line pieces shorter than `piece` (twice the probe: what a probe leaves over at the corner of a face) are dropped. */
export const SEAM_TOLERANCE = { plane: 2e-4, probe: 5e-4, piece: 1e-3 } as const;

type Face = { readonly a: V3; readonly b: V3; readonly c: V3; readonly n: V3; readonly d: number; readonly min: V3; readonly max: V3 };

const CELL = 1e-3;
const turnOf = (n: V3): number => (Math.round(n[0] * 500) + 500) + 1001 * ((Math.round(n[1] * 500) + 500) + 1001 * (Math.round(n[2] * 500) + 500));

type Planes = Map<number, Map<number, Plane>>;

const transformed = (m: ArrayLike<number>, x: number, y: number, z: number): V3 => [m[0]! * x + m[4]! * y + m[8]! * z + m[12]!, m[1]! * x + m[5]! * y + m[9]! * z + m[13]!, m[2]! * x + m[6]! * y + m[10]! * z + m[14]!];

/** 🧮️ The faces of one plane, in a uniform grid over the two axes the plane spreads along once there are many, so a short edge reads only the faces around it. */
class Plane {
  readonly faces: Face[] = [];
  private grid: { readonly axes: readonly [number, number]; readonly low: readonly [number, number]; readonly size: readonly [number, number]; readonly side: number; readonly cells: Face[][] } | null = null;

  private build(n: V3): NonNullable<Plane["grid"]> {
    const flat = n.map(Math.abs);
    const dominant = flat.indexOf(Math.max(...flat));
    const axes = [(dominant + 1) % 3, (dominant + 2) % 3] as const;
    const low = axes.map((k) => Math.min(...this.faces.map((f) => f.min[k]!))) as [number, number];
    const side = Math.min(64, Math.ceil(Math.sqrt(this.faces.length)));
    const size = axes.map((k, i) => Math.max((Math.max(...this.faces.map((f) => f.max[k]!)) - low[i]!) / side, 1e-6)) as [number, number];
    const grid = { axes, low, size, side, cells: Array.from({ length: side * side }, (): Face[] => []) };
    for (const face of this.faces) for (const cell of cellsOf(grid, face.min, face.max)) grid.cells[cell]!.push(face);
    return grid;
  }

  near(n: V3, lo: V3, hi: V3): readonly (readonly Face[])[] {
    if (this.faces.length <= 24) return [this.faces];
    const grid = (this.grid ??= this.build(n));
    return cellsOf(grid, lo, hi).map((cell) => grid.cells[cell]!);
  }
}

function cellsOf(grid: { readonly axes: readonly [number, number]; readonly low: readonly [number, number]; readonly size: readonly [number, number]; readonly side: number }, lo: V3, hi: V3): number[] {
  const range = (i: 0 | 1, v: number): number => Math.max(0, Math.min(grid.side - 1, Math.floor((v - grid.low[i]) / grid.size[i])));
  const [a, b] = grid.axes, out: number[] = [];
  for (let y = range(1, lo[b]!); y <= range(1, hi[b]!); y++) for (let x = range(0, lo[a]!); x <= range(0, hi[a]!); x++) out.push(y * grid.side + x);
  return out;
}

function union(spans: [number, number][]): [number, number][] {
  spans.sort((p, q) => p[0] - q[0]);
  const out: [number, number][] = [];
  for (const [from, to] of spans) {
    const last = out[out.length - 1];
    if (last !== undefined && from <= last[1] + 1e-6) last[1] = Math.max(last[1], to);
    else out.push([from, to]);
  }
  return out;
}

function minus(spans: Spans, holes: Spans): [number, number][] {
  const out: [number, number][] = [];
  for (const [from, to] of spans) {
    let at = from;
    for (const [h0, h1] of holes) {
      if (h1 <= at || h0 >= to) continue;
      if (h0 > at) out.push([at, h0]);
      at = Math.max(at, h1);
    }
    if (at < to) out.push([at, to]);
  }
  return out;
}

/** ✂️ The part of the segment `p + t·e`, t in 0…1, that lies inside a triangle of the same plane. */
function inside(face: Face, p: V3, e: V3): [number, number] | null {
  let from = 0, to = 1;
  const corners = [face.a, face.b, face.c];
  for (let i = 0; i < 3; i++) {
    const v = corners[i]!;
    const side = normalize(cross(face.n, sub(corners[(i + 1) % 3]!, v)));
    const start = dot(side, sub(p, v)) + 1e-7;
    const slope = dot(side, e);
    if (Math.abs(slope) < 1e-12) {
      if (start < 0) return null;
    } else if (slope > 0) from = Math.max(from, -start / slope);
    else to = Math.min(to, -start / slope);
    if (to - from <= 1e-9) return null;
  }
  return [from, to];
}

/** 🗂️ The faces of every primitive that has a look, in the rest placement of its node, by domain, plane and look. */
export class SeamIndex {
  private readonly planes = new Map<string, Planes>();
  private readonly world = new Map<Mesh, ArrayLike<number>>();
  private readonly lookOf: SeamLookOf;

  constructor(document: ModelDocument, lookOf: SeamLookOf, pace: Pace) {
    this.lookOf = lookOf;
    const posed = poseModel(document).world;
    const uses = new Map<Slug, Slug[]>();
    for (const node of document.nodes) if (node.mesh !== undefined) (uses.get(node.mesh) ?? uses.set(node.mesh, []).get(node.mesh)!).push(node.id);
    for (const mesh of document.meshes) {
      const nodes = uses.get(mesh.id);
      if (nodes?.length !== 1) continue;
      const matrix = posed[nodes[0]!]!;
      this.world.set(mesh, matrix as ArrayLike<number>);
      for (const primitive of mesh.primitives) {
        const look = this.lookFor(mesh, primitive);
        if (look === undefined) continue;
        const p = primitive.positions;
        for (let t = 0; t < primitive.indices.length; t += 3) {
          pace.tick();
          const [a, b, c] = [0, 1, 2].map((k) => {
            const i = primitive.indices[t + k]! * 3;
            return transformed(matrix as ArrayLike<number>, p[i]!, p[i + 1]!, p[i + 2]!);
          }) as [V3, V3, V3];
          const normal = cross(sub(b, a), sub(c, a));
          if (portable.hypot(...normal) < 1e-12) continue;
          const n = normalize(normal);
          const face: Face = { a, b, c, n, d: dot(n, a), min: [Math.min(a[0], b[0], c[0]), Math.min(a[1], b[1], c[1]), Math.min(a[2], b[2], c[2])], max: [Math.max(a[0], b[0], c[0]), Math.max(a[1], b[1], c[1]), Math.max(a[2], b[2], c[2])] };
          const cell = Math.round(face.d / CELL);
          const turn = turnOf(n);
          for (const planes of this.scopesOf(look)) {
            const level = planes.get(turn) ?? planes.set(turn, new Map()).get(turn)!;
            (level.get(cell) ?? level.set(cell, new Plane()).get(cell)!).faces.push(face);
          }
        }
      }
    }
  }

  private scopesOf(look: SeamLook): readonly [Planes, Planes] {
    const scope = (key: string): Planes => this.planes.get(key) ?? this.planes.set(key, new Map()).get(key)!;
    return [scope(look.domain), scope(`${look.domain}\u0000${look.group}`)];
  }

  private lookFor(mesh: Mesh, primitive: Primitive): SeamLook | undefined {
    return primitive.mode !== "triangles" || primitive.shell === true || primitive.joints !== undefined || !this.world.has(mesh) ? undefined : this.lookOf(primitive);
  }

  private covered(planes: Planes, n: V3, p: V3, e: V3): [number, number][] {
    const d = dot(n, p), cell = Math.round(d / CELL), reach = SEAM_TOLERANCE.plane;
    const spans: [number, number][] = [];
    const lo = [0, 1, 2].map((k) => Math.min(p[k]!, p[k]! + e[k]!) - reach) as [number, number, number], hi = [0, 1, 2].map((k) => Math.max(p[k]!, p[k]! + e[k]!) + reach) as [number, number, number];
    const level = planes.get(turnOf(n));
    if (level === undefined) return spans;
    for (let step = -1; step <= 1; step++) {
      for (const bucket of level.get(cell + step)?.near(n, lo, hi) ?? []) for (const face of bucket) {
        if (face.min[0] > hi[0]! || face.max[0] < lo[0]! || face.min[1] > hi[1]! || face.max[1] < lo[1]! || face.min[2] > hi[2]! || face.max[2] < lo[2]!) continue;
        if (Math.abs(dot(face.n, p) - face.d) > reach || dot(face.n, n) < 0.99999) continue;
        const span = inside(face, p, e);
        if (span !== null) spans.push(span);
      }
    }
    return union(spans);
  }

  /** 📏️ The parts of the edge from `from` to `to` (positions of the primitive) that are lines, given the third corner of every triangle beside it; `undefined` for a primitive without a look. */
  linesOf(mesh: Mesh, primitive: Primitive, from: V3, to: V3, faces: readonly (readonly [V3, V3, V3])[]): Spans | undefined {
    const look = this.lookFor(mesh, primitive);
    if (look === undefined) return undefined;
    const m = this.world.get(mesh)!;
    const at = (v: V3): V3 => transformed(m, v[0], v[1], v[2]);
    const a = at(from), e = sub(at(to), a);
    const length = portable.hypot(...e);
    if (length <= SEAM_TOLERANCE.piece) return [];
    const along = normalize(e);
    const [all, alike] = this.scopesOf(look);
    const shown: [number, number][] = [];
    for (const corners of faces) {
      const [p, q, r] = corners.map(at) as [V3, V3, V3];
      const n = normalize(cross(sub(q, p), sub(r, p)));
      const far = [p, q, r].reduce((best, v) => (portable.hypot(...cross(sub(v, a), along)) > portable.hypot(...cross(sub(best, a), along)) ? v : best), p);
      const off = sub(far, a);
      const t = dot(off, along);
      const inward = normalize([off[0] - along[0] * t, off[1] - along[1] * t, off[2] - along[2] * t]);
      const probe = SEAM_TOLERANCE.probe;
      const own: V3 = [a[0] + inward[0] * probe, a[1] + inward[1] * probe, a[2] + inward[2] * probe];
      const other: V3 = [a[0] - inward[0] * probe, a[1] - inward[1] * probe, a[2] - inward[2] * probe];
      const visible = minus([[0, 1]], this.covered(all, [-n[0], -n[1], -n[2]], own, e));
      shown.push(...minus(visible, this.covered(alike, n, other, e)));
    }
    return union(shown).filter(([t0, t1]) => (t1 - t0) * length > SEAM_TOLERANCE.piece);
  }
}
