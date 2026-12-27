/**
 * 🕸️ View-independent edge adjacency of one mesh for creases, boundaries and silhouettes.
 *
 * An edge of the topology is a stretch of a mesh edge together with every face that touches it there: faces that share
 * it, faces whose side lies on the same line (T-junctions, coincident layers) and coplanar faces that pass over it.
 * A stretch that faces of one plane cover on both sides is flat and never a line. Only edges whose own faces all lie in
 * one half plane search for such faces, so a closed manifold mesh costs no more than its adjacency.
 *
 * Tolerances grow with the size of an edge and its distance from the lowest corner of the mesh, never with the absolute
 * coordinates, so that a translated mesh gives the same lines.
 */

import { Floats, Ints, Pairs } from "../🧺️flat-lists/🟦️.ts";

export type MeshPoint = readonly [number, number, number];
export type MeshTriangle = readonly [MeshPoint, MeshPoint, MeshPoint];
export type MeshSegment = readonly [MeshPoint, MeshPoint];

/** 👁️ Where a contour is seen from: the vector towards the viewer of a parallel projection, or the eye of a perspective one. */
export type MeshView = { readonly direction: MeshPoint } | { readonly eye: MeshPoint };

/** 🪶️ Which lines answer a silhouette query: mesh edges, or zero crossings of the interpolated vertex normals where a view is given. */
export interface SilhouetteQuery {
  readonly facing: ArrayLike<number>;
  readonly view?: MeshView;
}

const ANGLE_ROUNDING = 1e-12;
/** 🌫️ Rounding noise of positions baked to `f32`, in the largest coordinate, up to the edge lengths beyond which a coordinate is a mere translation. */
const POSITION_NOISE = 2 * 2 ** -23;
const NOISE_REACH = 4096;
/** 📏️ Allowed deviation from a line or a plane, relative to the length of an edge and its offset inside the mesh; a few `f32` roundings. */
const RELATIVE_TOLERANCE = 4e-7;
const NONE = -1;
/** 🔲️ Cells per axis of the coarse map that tells which faces can reach an edge that looks for them. */
const REACH_CELLS = 32;

/** 🔺️ Welded corners, unit normals (zero for a degenerate face), edges and optional vertex normals of all faces. */
interface FaceTables {
  readonly corners: Ints;
  readonly normals: Floats;
  readonly sides: Ints;
  readonly smooth: (MeshTriangle | undefined)[];
}

/** 🧩️ What the faces of one edge add up to: the cosine of its sharpest fold, whether it is flat and how many half planes meet. */
interface Shape {
  readonly bend: number;
  readonly flat: boolean;
  readonly halves: number;
}

/** 📏️ One stretch of a mesh edge; `ends` names the welded vertices of a whole edge, `sides` counts the faces that have a side on it, listed first. */
interface Stretch {
  readonly points: MeshSegment;
  readonly ends: readonly [number, number] | undefined;
  readonly sides: number;
  readonly bend: number;
  readonly flat: boolean;
}

interface Half {
  readonly direction: MeshPoint;
  readonly height: number;
}

/** 🪢️ One face on the line of an edge, over the lengths `range`; `side` names its own edge there, none where it passes over. */
interface Cover {
  readonly range: readonly [number, number];
  readonly face: number;
  readonly forward: boolean;
  readonly side: number | undefined;
  readonly halves: readonly Half[];
}

/** 📐️ Start, direction, length and tolerance of the line of an edge. */
interface Carrier {
  readonly origin: MeshPoint;
  readonly along: MeshPoint;
  readonly length: number;
  readonly tolerance: number;
}

/** 🧾️ The stretches of a mesh whose edges are not all whole: `order` holds an edge, or the complement of an index into `pieces`. */
interface Cuts {
  readonly order: number[];
  readonly pieces: (Stretch & { readonly entries: number[] })[];
}

interface Tables {
  readonly positions: Floats;
  readonly faces: FaceTables;
  readonly edges: Pairs;
  readonly start: Int32Array;
  readonly incident: Int32Array;
  readonly bend: Float64Array;
  readonly flat: Uint8Array;
  readonly cuts: Cuts | undefined;
}

/** 🗺️ The box around the edges that look for faces, and which of its coarse cells they run through. */
interface Reach {
  readonly low: [number, number, number];
  readonly high: [number, number, number];
  readonly step: [number, number, number];
  readonly cells: Uint8Array;
  tolerance: number;
}

const pointAt = ({ data }: Floats, index: number): MeshPoint => [data[index * 3]!, data[index * 3 + 1]!, data[index * 3 + 2]!];

const dot = (a: MeshPoint, b: MeshPoint) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

const subtract = (a: MeshPoint, b: MeshPoint): MeshPoint => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];

const cross = (a: MeshPoint, b: MeshPoint): MeshPoint => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

const lengthOf = (a: MeshPoint) => Math.sqrt(dot(a, a));

function unit(value: MeshPoint): MeshPoint | undefined {
  const length = lengthOf(value);
  return Number.isFinite(length) && length > 0 ? [value[0] / length, value[1] / length, value[2] / length] : undefined;
}

/** ↔️ The part of a point's offset from a line that is perpendicular to it. */
function across(point: MeshPoint, origin: MeshPoint, along: MeshPoint): MeshPoint {
  const offset = subtract(point, origin), at = dot(offset, along);
  return [offset[0] - along[0] * at, offset[1] - along[1] * at, offset[2] - along[2] * at];
}

/** 🪭️ Merges the half planes around a line: equal and opposite ones are told apart by how far the nearer face would miss the other. */
function fold(halves: Iterable<Half>, faces: number, tolerance: number): Shape {
  const unique: Half[] = [];
  for (const half of halves) {
    if (!unique.some((other) => lengthOf(subtract(half.direction, other.direction)) * Math.min(half.height, other.height) <= tolerance)) unique.push(half);
  }
  const opposite = (a: Half, b: Half) => lengthOf([a.direction[0] + b.direction[0], a.direction[1] + b.direction[1], a.direction[2] + b.direction[2]]) * Math.min(a.height, b.height) <= tolerance;
  let bend = unique.length === 1 && faces > 1 ? -1 : 1;
  for (let i = 0; i < unique.length; i++) {
    for (let j = i + 1; j < unique.length; j++) if (!opposite(unique[i]!, unique[j]!)) bend = Math.min(bend, -dot(unique[i]!.direction, unique[j]!.direction));
  }
  return { bend, flat: unique.length === 2 && opposite(unique[0]!, unique[1]!), halves: unique.length };
}

function* cells(low: MeshPoint, high: MeshPoint, level: number): Generator<string> {
  const size = 2 ** level;
  for (let x = Math.floor(low[0] / size); x <= Math.floor(high[0] / size); x++) {
    for (let y = Math.floor(low[1] / size); y <= Math.floor(high[1] / size); y++) {
      for (let z = Math.floor(low[2] / size); z <= Math.floor(high[2] / size); z++) yield `${level},${x},${y},${z}`;
    }
  }
}

const precedes = (a: MeshPoint, b: MeshPoint) => (a[0] !== b[0] ? a[0] < b[0] : a[1] !== b[1] ? a[1] < b[1] : a[2] < b[2]);

const NUMBER = new Float64Array(3);
const WORDS = new Int32Array(NUMBER.buffer);

function positionHash(x: number, y: number, z: number): number {
  NUMBER[0] = x + 0;
  NUMBER[1] = y + 0;
  NUMBER[2] = z + 0;
  let hash = 0;
  for (let word = 0; word < 6; word++) hash = Math.imul(hash ^ WORDS[word]!, 0x9e3779b1);
  return hash ^ (hash >>> 16);
}

const same = (a: number, b: number) => a === b || (a !== a && b !== b);

/** 🧱️ Collects triangles; every call does a constant amount of work apart from table growth. */
export class MeshTopologyBuilder {
  /** 🪢️ Open hash table of the welded vertices, see https://en.wikipedia.org/wiki/Open_addressing. */
  private slots = new Int32Array(32).fill(NONE);
  private readonly hashes = new Ints();
  private readonly exact = new Floats();
  private readonly positions = new Floats();
  private readonly faces: FaceTables = { corners: new Ints(), normals: new Floats(), sides: new Ints(), smooth: [] };
  private readonly edges = new Pairs();
  private readonly incidences = new Ints();
  private readonly low: [number, number, number] = [Infinity, Infinity, Infinity];
  private readonly cells = new Map<string, number[]>();
  private readonly levels = new Map<number, number[]>();
  private work: Generator<void, MeshTopology> | undefined;
  private left = 0;

  /** 🔺️ Adds one triangle with optional vertex normals and returns its face index; a degenerate triangle keeps its index and joins no edge. */
  add(points: MeshTriangle, normals?: MeshTriangle): number {
    const [a, b, c] = points;
    return this.face(this.vertex(a[0], a[1], a[2]), this.vertex(b[0], b[1], b[2]), this.vertex(c[0], c[1], c[2]), normals);
  }

  /** 📍️ The number of the vertex at a position; equal positions share one. */
  vertex(x: number, y: number, z: number): number {
    const hash = positionHash(x, y, z), { exact, hashes } = this;
    let mask = this.slots.length - 1, slot = hash & mask;
    for (let index = this.slots[slot]!; index !== NONE; slot = (slot + 1) & mask, index = this.slots[slot]!) {
      if (hashes.data[index] === hash && same(exact.data[index * 3]!, x) && same(exact.data[index * 3 + 1]!, y) && same(exact.data[index * 3 + 2]!, z)) return index;
    }
    const index = hashes.push(hash), at = exact.extend(3);
    this.positions.extend(3);
    this.slots[slot] = index;
    exact.data[at] = x;
    exact.data[at + 1] = y;
    exact.data[at + 2] = z;
    this.positions.data[at] = x || 0;
    this.positions.data[at + 1] = y || 0;
    this.positions.data[at + 2] = z || 0;
    if (x < this.low[0]) this.low[0] = x;
    if (y < this.low[1]) this.low[1] = y;
    if (z < this.low[2]) this.low[2] = z;
    if (2 * hashes.length > this.slots.length) {
      this.slots = new Int32Array(this.slots.length * 4).fill(NONE);
      mask = this.slots.length - 1;
      for (let known = 0; known < hashes.length; known++) {
        let free = hashes.data[known]! & mask;
        while (this.slots[free] !== NONE) free = (free + 1) & mask;
        this.slots[free] = known;
      }
    }
    return index;
  }

  /** 🔻️ Adds the triangle of three known vertices. */
  face(a: number, b: number, c: number, normals?: MeshTriangle): number {
    const { faces } = this, at = this.positions.data;
    const ax = at[a * 3]!, ay = at[a * 3 + 1]!, az = at[a * 3 + 2]!;
    const ux = at[b * 3]! - ax, uy = at[b * 3 + 1]! - ay, uz = at[b * 3 + 2]! - az, vx = at[c * 3]! - ax, vy = at[c * 3 + 1]! - ay, vz = at[c * 3 + 2]! - az;
    const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
    const length = Math.sqrt(nx * nx + ny * ny + nz * nz);
    const solid = Number.isFinite(length) && length > 0;
    const face = faces.corners.push(a) / 3;
    faces.corners.push(b);
    faces.corners.push(c);
    const normal = faces.normals.extend(3);
    faces.normals.data[normal] = solid ? nx / length : 0;
    faces.normals.data[normal + 1] = solid ? ny / length : 0;
    faces.normals.data[normal + 2] = solid ? nz / length : 0;
    if (normals) faces.smooth[face] = normals;
    for (let side = 0; side < 3; side++) {
      if (!solid) {
        faces.sides.push(0);
        continue;
      }
      const from = side === 0 ? a : side === 1 ? b : c, to = side === 0 ? b : side === 1 ? c : a;
      const forward = this.precedes(from, to);
      const known = this.edges.add(forward ? from : to, forward ? to : from), edge = known < 0 ? ~known : known;
      faces.sides.push(edge);
      this.incidences.push(edge);
      this.incidences.push(face * 2 + Number(forward));
    }
    return face;
  }

  private precedes(a: number, b: number): boolean {
    const at = this.positions.data;
    for (let axis = 0; axis < 2; axis++) if (at[a * 3 + axis] !== at[b * 3 + axis]) return at[a * 3 + axis]! < at[b * 3 + axis]!;
    return at[a * 3 + 2]! < at[b * 3 + 2]!;
  }

  /** ⏳️ Builds the topology in at most `budget` units of about a microsecond and hands it out once complete. */
  step(budget: number): MeshTopology | undefined {
    this.left = Math.max(1, budget);
    this.work ??= this.build();
    const result = this.work.next();
    return result.done ? result.value : undefined;
  }

  /** 🎟️ Counts units of work and tells when the budget of the current step is used up. */
  private spent(units = 1): boolean {
    this.left -= units;
    return this.left <= 0;
  }

  private *build(): Generator<void, MeshTopology> {
    const edges = this.edges.length, total = this.incidences.length / 2, incidences = this.incidences.data;
    const start = new Int32Array(edges + 1), cursor = new Int32Array(edges), incident = new Int32Array(total);
    for (let at = 0; at < total; at++) {
      start[incidences[at * 2]! + 1]!++;
      if (this.spent()) yield;
    }
    for (let edge = 0; edge < edges; edge++) {
      cursor[edge] = start[edge]!;
      start[edge + 1]! += start[edge]!;
      if (this.spent()) yield;
    }
    for (let at = 0; at < total; at++) {
      incident[cursor[incidences[at * 2]!]!++] = incidences[at * 2 + 1]!;
      if (this.spent()) yield;
    }
    const bend = new Float64Array(edges), flat = new Uint8Array(edges), halves = new Int32Array(edges);
    const open: number[] = [];
    for (let edge = 0; edge < edges; edge++) {
      if (start[edge + 1]! - start[edge]! !== 2 || !this.pairShape(edge, incident[start[edge]!]! >> 1, incident[start[edge]! + 1]! >> 1, bend, flat, halves)) {
        const shape = this.shape(edge, start, incident);
        bend[edge] = shape.bend;
        flat[edge] = Number(shape.flat);
        halves[edge] = shape.halves;
      }
      if (halves[edge] === 1) open.push(edge);
      if (this.spent(start[edge + 1]! - start[edge]!)) yield;
    }
    const cuts = open.length > 0 ? yield* this.cut(open, start, incident, halves, flat) : undefined;
    return new MeshTopology({ positions: this.positions, faces: this.faces, edges: this.edges, start, incident, bend, flat, cuts });
  }

  /** ✂️ Cuts the edges whose own faces all lie in one half plane where other faces reach them. */
  private *cut(open: readonly number[], start: Int32Array, incident: Int32Array, halves: Int32Array, flat: Uint8Array): Generator<void, Cuts> {
    const reach = yield* this.reach(open);
    const smallest = Math.ceil(Math.log2(reach.tolerance));
    for (let face = 0; face < this.faces.corners.length / 3; face++) {
      const units = this.index(face, reach, smallest);
      if (this.spent(units)) yield;
    }
    const cuts: Cuts = { order: [], pieces: [] };
    for (let edge = 0; edge < halves.length; edge++) {
      if (halves[edge] !== 1) cuts.order.push(edge);
      else yield* this.emit(edge, start, incident, halves, flat, cuts);
      if (this.spent()) yield;
    }
    return cuts;
  }

  private *reach(open: readonly number[]): Generator<void, Reach> {
    const reach: Reach = { low: [Infinity, Infinity, Infinity], high: [-Infinity, -Infinity, -Infinity], step: [0, 0, 0], cells: new Uint8Array(REACH_CELLS ** 3), tolerance: 0 };
    for (const edge of open) {
      const { tolerance } = this.carrier(edge);
      reach.tolerance = Math.max(reach.tolerance, tolerance);
      for (const vertex of [this.edges.first.data[edge]!, this.edges.second.data[edge]!]) {
        for (let axis = 0; axis < 3; axis++) {
          reach.low[axis] = Math.min(reach.low[axis]!, this.positions.data[vertex * 3 + axis]! - tolerance);
          reach.high[axis] = Math.max(reach.high[axis]!, this.positions.data[vertex * 3 + axis]! + tolerance);
        }
      }
      if (this.spent()) yield;
    }
    for (let axis = 0; axis < 3; axis++) reach.step[axis] = (reach.high[axis]! - reach.low[axis]!) / REACH_CELLS || 1;
    for (const edge of open) {
      const a = pointAt(this.positions, this.edges.first.data[edge]!), b = pointAt(this.positions, this.edges.second.data[edge]!);
      const pieces = Math.max(1, ...[0, 1, 2].map((axis) => Math.ceil(Math.abs(b[axis]! - a[axis]!) / reach.step[axis]!)));
      for (let piece = 0; piece < pieces; piece++) {
        const ends = [piece, piece + 1].map((end) => [0, 1, 2].map((axis) => a[axis]! + ((b[axis]! - a[axis]!) * end) / pieces));
        const [from, to] = this.span(reach, ends[0]! as unknown as MeshPoint, ends[1]! as unknown as MeshPoint);
        for (let x = from[0]!; x <= to[0]!; x++) {
          for (let y = from[1]!; y <= to[1]!; y++) {
            for (let z = from[2]!; z <= to[2]!; z++) reach.cells[(x * REACH_CELLS + y) * REACH_CELLS + z] = 1;
          }
        }
        if (this.spent(2)) yield;
      }
    }
    return reach;
  }

  /** 📦️ The coarse cells that the box around two points touches, widened by the tolerance. */
  private span({ low, step, tolerance }: Reach, a: MeshPoint, b: MeshPoint): [number[], number[]] {
    const cell = (value: number, axis: number) => Math.min(REACH_CELLS - 1, Math.max(0, Math.floor((value - low[axis]!) / step[axis]!)));
    return [[0, 1, 2].map((axis) => cell(Math.min(a[axis]!, b[axis]!) - tolerance, axis)), [0, 1, 2].map((axis) => cell(Math.max(a[axis]!, b[axis]!) + tolerance, axis))];
  }

  private corners(face: number): [MeshPoint, MeshPoint, MeshPoint] {
    const { data } = this.faces.corners;
    return [pointAt(this.positions, data[face * 3]!), pointAt(this.positions, data[face * 3 + 1]!), pointAt(this.positions, data[face * 3 + 2]!)];
  }

  private carrier(edge: number): Carrier {
    const a = pointAt(this.positions, this.edges.first.data[edge]!), b = pointAt(this.positions, this.edges.second.data[edge]!);
    const span = subtract(b, a), length = lengthOf(span);
    const { low } = this;
    const size = Math.max(length, a[0] - low[0], a[1] - low[1], a[2] - low[2], b[0] - low[0], b[1] - low[1], b[2] - low[2]);
    const magnitude = Math.max(Math.abs(a[0]), Math.abs(a[1]), Math.abs(a[2]), Math.abs(b[0]), Math.abs(b[1]), Math.abs(b[2]));
    return { origin: a, along: unit(span) ?? [0, 0, 0], length, tolerance: Math.max(RELATIVE_TOLERANCE * size, POSITION_NOISE * Math.min(magnitude, NOISE_REACH * length)) };
  }

  /** 🤏️ The shape of an edge with exactly two faces, as `shape` finds it but without allocations; false if a face has no height over the edge. */
  private pairShape(edge: number, one: number, two: number, bend: Float64Array, flat: Uint8Array, halves: Int32Array): boolean {
    const at = this.positions.data, first = this.edges.first.data[edge]!, second = this.edges.second.data[edge]!, { low } = this;
    const ax = at[first * 3]!, ay = at[first * 3 + 1]!, az = at[first * 3 + 2]!, bx = at[second * 3]!, by = at[second * 3 + 1]!, bz = at[second * 3 + 2]!;
    let dx = bx - ax, dy = by - ay, dz = bz - az;
    const length = Math.sqrt(dx * dx + dy * dy + dz * dz);
    if (!(Number.isFinite(length) && length > 0)) return false;
    dx /= length;
    dy /= length;
    dz /= length;
    const size = Math.max(length, ax - low[0], ay - low[1], az - low[2], bx - low[0], by - low[1], bz - low[2]);
    const magnitude = Math.max(Math.abs(ax), Math.abs(ay), Math.abs(az), Math.abs(bx), Math.abs(by), Math.abs(bz));
    const tolerance = Math.max(RELATIVE_TOLERANCE * size, POSITION_NOISE * Math.min(magnitude, NOISE_REACH * length));
    let px = 0, py = 0, pz = 0, height = 0;
    for (let turn = 0; turn < 2; turn++) {
      const apex = this.apex(turn === 0 ? one : two, first, second) * 3;
      const x = at[apex]! - ax, y = at[apex + 1]! - ay, z = at[apex + 2]! - az, along = x * dx + y * dy + z * dz;
      let ox = x - dx * along, oy = y - dy * along, oz = z - dz * along;
      const own = Math.sqrt(ox * ox + oy * oy + oz * oz);
      if (!(own > 0)) return false;
      ox /= own;
      oy /= own;
      oz /= own;
      if (turn === 0) {
        px = ox;
        py = oy;
        pz = oz;
        height = own;
        continue;
      }
      const lower = Math.min(height, own);
      const near = Math.sqrt((ox - px) ** 2 + (oy - py) ** 2 + (oz - pz) ** 2) * lower <= tolerance;
      const opposite = !near && Math.sqrt((ox + px) ** 2 + (oy + py) ** 2 + (oz + pz) ** 2) * lower <= tolerance;
      bend[edge] = near ? -1 : opposite ? 1 : Math.min(1, -(px * ox + py * oy + pz * oz));
      flat[edge] = Number(opposite);
      halves[edge] = near ? 1 : 2;
    }
    return true;
  }

  /** 🔝️ The corner of a face that is not an end of its edge. */
  private apex(face: number, first: number, second: number): number {
    const { data } = this.faces.corners, a = data[face * 3]!, b = data[face * 3 + 1]!;
    return a !== first && a !== second ? a : b !== first && b !== second ? b : data[face * 3 + 2]!;
  }

  private shape(edge: number, start: Int32Array, incident: Int32Array): Shape {
    const { origin, along, tolerance } = this.carrier(edge);
    const first = this.edges.first.data[edge]!, second = this.edges.second.data[edge]!;
    const halves: Half[] = [];
    for (let at = start[edge]!; at < start[edge + 1]!; at++) {
      const off = across(pointAt(this.positions, this.apex(incident[at]! >> 1, first, second)), origin, along), height = lengthOf(off);
      if (height > 0) halves.push({ direction: [off[0] / height, off[1] / height, off[2] / height], height });
    }
    return fold(halves, start[edge + 1]! - start[edge]!, tolerance);
  }

  /** 🗃️ Puts a face into the grid if it can reach an edge that looks for faces, and returns the units that took. */
  private index(face: number, reach: Reach, smallest: number): number {
    const normal = pointAt(this.faces.normals, face);
    if (normal[0] === 0 && normal[1] === 0 && normal[2] === 0) return 1;
    const [a, b, c] = this.corners(face);
    const low: [number, number, number] = [Math.min(a[0], b[0], c[0]), Math.min(a[1], b[1], c[1]), Math.min(a[2], b[2], c[2])];
    const high: [number, number, number] = [Math.max(a[0], b[0], c[0]), Math.max(a[1], b[1], c[1]), Math.max(a[2], b[2], c[2])];
    for (let axis = 0; axis < 3; axis++) if (low[axis]! > reach.high[axis]! + reach.tolerance || high[axis]! < reach.low[axis]! - reach.tolerance) return 1;
    const [from, to] = this.span(reach, low, high);
    if ((to[0]! - from[0]! + 1) * (to[1]! - from[1]! + 1) * (to[2]! - from[2]! + 1) <= 64) {
      let touches = false;
      for (let x = from[0]!; x <= to[0]! && !touches; x++) {
        for (let y = from[1]!; y <= to[1]! && !touches; y++) {
          for (let z = from[2]!; z <= to[2]! && !touches; z++) touches = reach.cells[(x * REACH_CELLS + y) * REACH_CELLS + z] === 1;
        }
      }
      if (!touches) return 2;
    }
    const level = Math.max(smallest, Math.ceil(Math.log2(Math.max(high[0] - low[0], high[1] - low[1], high[2] - low[2]))));
    for (const cell of cells(low, high, level)) {
      const members = this.cells.get(cell);
      if (members) members.push(face);
      else this.cells.set(cell, [face]);
    }
    const members = this.levels.get(level);
    if (members) members.push(face);
    else this.levels.set(level, [face]);
    return 8;
  }

  /** 🔎️ The faces near a segment: per level the cells along it, or the whole level where that is less work. */
  private *near({ origin, along, length, tolerance }: Carrier): Generator<void, Set<number>> {
    const found = new Set<number>();
    for (const [level, members] of this.levels) {
      const pieces = Math.max(1, Math.ceil(length / 2 ** level));
      if (pieces * 8 > members.length) {
        for (const face of members) {
          found.add(face);
          if (this.spent()) yield;
        }
        continue;
      }
      for (let piece = 0; piece < pieces; piece++) {
        const [a, b] = [piece, piece + 1].map((end) => [0, 1, 2].map((axis) => origin[axis]! + (along[axis]! * length * end) / pieces));
        const low = a!.map((value, axis) => Math.min(value, b![axis]!) - tolerance) as unknown as MeshPoint;
        const high = a!.map((value, axis) => Math.max(value, b![axis]!) + tolerance) as unknown as MeshPoint;
        for (const cell of cells(low, high, level)) {
          const members = this.cells.get(cell);
          if (members) for (const face of members) found.add(face);
          if (this.spent(1 + (members?.length ?? 0))) yield;
        }
      }
    }
    return found;
  }

  /** 🪢️ Where a face lies on the line of an edge: with one of its sides, or passing over it in the same plane. */
  private cover(face: number, { origin, along, length, tolerance }: Carrier, covers: Cover[]): void {
    const normal = pointAt(this.faces.normals, face), ids = this.faces.corners.data.subarray(face * 3, face * 3 + 3);
    let on = 0;
    for (let corner = 0; corner < 3; corner++) {
      const point = ids[corner]! * 3, { data } = this.positions;
      const x = data[point]! - origin[0], y = data[point + 1]! - origin[1], z = data[point + 2]! - origin[2], at = x * along[0] + y * along[1] + z * along[2];
      const offX = x - along[0] * at, offY = y - along[1] * at, offZ = z - along[2] * at;
      if (Math.sqrt(offX * offX + offY * offY + offZ * offZ) <= tolerance) on |= 1 << corner;
    }
    if (on === 3 || on === 5 || on === 6) {
      const side = on === 3 ? 0 : on === 6 ? 1 : 2, corners = this.corners(face);
      const start = dot(subtract(corners[side]!, origin), along), end = dot(subtract(corners[(side + 1) % 3]!, origin), along);
      const range = [Math.max(Math.min(start, end), 0), Math.min(Math.max(start, end), length)] as const;
      if (range[1] - range[0] > tolerance) {
        const off = across(corners[(side + 2) % 3]!, origin, along);
        covers.push({ range, face, forward: end > start, side: this.faces.sides.data[face * 3 + side]!, halves: [{ direction: unit(off)!, height: lengthOf(off) }] });
      }
      return;
    }
    const foot = pointAt(this.positions, ids[0]!);
    if (Math.abs(normal[0] * (origin[0] - foot[0]) + normal[1] * (origin[1] - foot[1]) + normal[2] * (origin[2] - foot[2])) > tolerance) return;
    const corners = this.corners(face);
    const end: MeshPoint = [origin[0] + along[0] * length, origin[1] + along[1] * length, origin[2] + along[2] * length];
    if (Math.abs(dot(normal, subtract(end, foot))) > tolerance) return;
    let from = 0, to = length;
    const walls: [number, number][] = [];
    for (let side = 0; side < 3; side++) {
      const inward = unit(cross(normal, subtract(corners[(side + 1) % 3]!, corners[side]!)));
      if (!inward) return;
      const value = dot(inward, subtract(origin, corners[side]!)), rate = dot(inward, along);
      walls.push([value, rate]);
      if (Math.abs(rate) * length <= tolerance) {
        if (value <= tolerance) return;
      } else if (rate > 0) from = Math.max(from, -value / rate);
      else to = Math.min(to, -value / rate);
    }
    const middle = (from + to) * 0.5;
    const direction = unit(cross(normal, along));
    if (to - from <= tolerance || !walls.every(([value, rate]) => value + rate * middle > tolerance) || !direction) return;
    covers.push({ range: [from, to], face, forward: true, side: undefined, halves: [{ direction, height: length }, { direction: [-direction[0], -direction[1], -direction[2]], height: length }] });
  }

  /** 🧷️ Appends the stretches of one edge that looks for faces. */
  private *emit(edge: number, start: Int32Array, incident: Int32Array, halves: Int32Array, flat: Uint8Array, cuts: Cuts): Generator<void, void> {
    const ends = [this.edges.first.data[edge]!, this.edges.second.data[edge]!] as const;
    const points: MeshSegment = [pointAt(this.positions, ends[0]), pointAt(this.positions, ends[1])];
    const carrier = this.carrier(edge);
    const { origin, along, length, tolerance } = carrier;
    const covers: Cover[] = [];
    for (const face of yield* this.near(carrier)) {
      this.cover(face, carrier, covers);
      if (this.spent(2)) yield;
    }
    covers.sort((a, b) => Number(a.side === undefined) - Number(b.side === undefined));
    const breaks = [0];
    for (const at of covers.flatMap((cover) => cover.range).sort((a, b) => a - b)) {
      if (at > tolerance && at < length - tolerance && (breaks.length === 1 || at - breaks[breaks.length - 1]! > tolerance)) breaks.push(at);
    }
    breaks.push(length);
    const pieces: { from: number; to: number; shape: Shape; sides: number; entries: number[] }[] = [];
    for (let window = 0; window + 1 < breaks.length; window++) {
      if (this.spent(covers.length)) yield;
      const from = breaks[window]!, to = breaks[window + 1]!, middle = (from + to) * 0.5;
      const active = covers.filter((cover) => cover.range[0] <= middle && middle <= cover.range[1]);
      const entries = active.map((cover) => cover.face * 2 + Number(cover.forward));
      const found = fold(active.flatMap((cover) => cover.halves), entries.length, tolerance);
      const elsewhere = active.some(({ side }) => {
        if (side === undefined || side === edge) return false;
        return halves[side] === 1 ? side < edge : flat[side] === 0 && found.halves <= halves[side]!;
      });
      if (elsewhere) continue;
      const last = pieces[pieces.length - 1];
      const joins = last && last.to === from && last.shape.bend === found.bend && last.shape.flat === found.flat && last.shape.halves === found.halves && last.entries.join() === entries.join();
      if (joins) last.to = to;
      else pieces.push({ from, to, shape: found, sides: active.filter((cover) => cover.side !== undefined).length, entries });
    }
    for (const { from, to, shape, sides, entries } of pieces) {
      const at = (value: number): MeshPoint =>
        value === 0 ? points[0] : value === length ? points[1] : [origin[0] + along[0] * value, origin[1] + along[1] * value, origin[2] + along[2] * value];
      cuts.order.push(~cuts.pieces.length);
      cuts.pieces.push({ points: [at(from), at(to)], ends: from === 0 && to === length ? ends : undefined, sides, bend: shape.bend, flat: shape.flat, entries });
    }
  }
}

/** 🕸️ The edge stretches of a mesh welded by exact position, each with its faces in flat arrays. */
export class MeshTopology {
  private readonly tables: Tables;
  constructor(tables: Tables) { this.tables = tables; }

  get faces(): number {
    return this.tables.faces.corners.length / 3;
  }

  get edges(): number {
    return this.tables.cuts?.order.length ?? this.tables.bend.length;
  }

  /** 📍️ The end points of an edge stretch, the lexicographically smaller one first. */
  points(edge: number): MeshSegment {
    const at = this.at(edge);
    if (at < 0) return this.tables.cuts!.pieces[~at]!.points;
    const { positions, edges } = this.tables;
    return [pointAt(positions, edges.first.data[at]!), pointAt(positions, edges.second.data[at]!)];
  }

  /** 👥️ How many faces touch an edge stretch. */
  incidence(edge: number): number {
    const at = this.at(edge), { cuts, start } = this.tables;
    return at < 0 ? cuts!.pieces[~at]!.entries.length : start[at + 1]! - start[at]!;
  }

  /** 👤️ One of the faces that touch an edge stretch. */
  faceAt(edge: number, index: number): number {
    return this.entry(this.at(edge), index) >> 1;
  }

  /** 🗂️ The faces that touch an edge stretch. */
  edgeFaces(edge: number): number[] {
    return Array.from({ length: this.incidence(edge) }, (_, index) => this.faceAt(edge, index));
  }

  /** 🧭️ The unit normal of a face by winding, zero for a degenerate one. */
  normal(face: number): MeshPoint {
    return pointAt(this.tables.faces.normals, face);
  }

  private at(edge: number): number {
    return this.tables.cuts ? this.tables.cuts.order[edge]! : edge;
  }

  /** 🔖️ A face of an edge or, for a negative `at`, of a piece of one, doubled, plus one if it runs forward along it. */
  private entry(at: number, index: number): number {
    const { cuts, start, incident } = this.tables;
    return at < 0 ? cuts!.pieces[~at]!.entries[index]! : incident[start[at]! + index]!;
  }

  isBoundary(edge: number): boolean {
    return this.incidence(edge) === 1;
  }

  /** ⛰️ Whether two faces of an edge meet at more than `angle` degrees, independent of their winding. */
  isCrease(edge: number, angle: number): boolean {
    const at = this.at(edge), { cuts, bend } = this.tables;
    return angle < 180 && (at < 0 ? cuts!.pieces[~at]!.bend : bend[at]!) < Math.cos((Math.max(angle, 0) * Math.PI) / 180) - ANGLE_ROUNDING;
  }

  /** 🪶️ Whether two faces of an edge project onto the same side of it; `facing` holds one signed screen area or view dot product per face, not finite for a face that is not seen at all. */
  isSilhouette(edge: number, facing: ArrayLike<number>): boolean {
    const at = this.at(edge), { cuts, start, flat } = this.tables;
    if (at < 0 ? cuts!.pieces[~at]!.flat : flat[at] === 1) return false;
    const sides = at < 0 ? cuts!.pieces[~at]!.sides : start[at + 1]! - start[at]!;
    let seen = 0;
    for (let index = 0; index < sides; index++) {
      const entry = this.entry(at, index), value = facing[entry >> 1];
      if (value === undefined || !Number.isFinite(value)) continue;
      const side = value > 0 !== ((entry & 1) === 1) ? 1 : 2;
      if (seen & side) return true;
      seen |= side;
    }
    return false;
  }

  /** 🔪️ Whether the faces of an edge disagree about a vertex normal or lack one. */
  isHard(edge: number): boolean {
    const at = this.at(edge), { cuts, edges, faces } = this.tables;
    const ends = at < 0 ? cuts!.pieces[~at]!.ends : ([edges.first.data[at]!, edges.second.data[at]!] as const);
    if (!ends) return true;
    let first: MeshPoint[] | undefined;
    for (const face of this.edgeFaces(edge)) {
      const own = faces.corners.data.subarray(face * 3, face * 3 + 3), smooth = faces.smooth[face];
      const corners = ends.map((end) => own.indexOf(end));
      if (!smooth || corners.includes(-1)) return true;
      const normals = corners.map((corner) => smooth[corner]!);
      if (first && normals.some((normal, end) => normal.some((value, axis) => value !== first![end]![axis]))) return true;
      first ??= normals;
    }
    return first === undefined;
  }

  /** 🌊️ The segment of a face on which the interpolated vertex normal is perpendicular to the view; faces that share both normals of an edge share the crossing bit for bit. */
  contour(face: number, view: MeshView): MeshSegment | undefined {
    const { faces, positions } = this.tables, normal = this.normal(face), normals = faces.smooth[face];
    if (!normals || (normal[0] === 0 && normal[1] === 0 && normal[2] === 0)) return undefined;
    const points = [0, 1, 2].map((corner) => pointAt(positions, faces.corners.data[face * 3 + corner]!));
    const values = points.map((point, corner) => dot(normals[corner]!, "direction" in view ? view.direction : [view.eye[0] - point[0], view.eye[1] - point[1], view.eye[2] - point[2]]));
    const crossings: MeshPoint[] = [];
    for (let side = 0; side < 3; side++) {
      const next = (side + 1) % 3;
      if (values[side]! > 0 === values[next]! > 0) continue;
      const [from, to] = precedes(points[side]!, points[next]!) ? [side, next] : [next, side];
      const at = values[from]! / (values[from]! - values[to]!);
      const a = points[from]!, b = points[to]!;
      crossings.push([a[0] + at * (b[0] - a[0]), a[1] + at * (b[1] - a[1]), a[2] + at * (b[2] - a[2])]);
    }
    const [a, b] = crossings;
    return a && b && a.some((value, axis) => value !== b[axis]) ? [a, b] : undefined;
  }

  *boundaries(): Generator<number> {
    for (let edge = 0; edge < this.edges; edge++) if (this.isBoundary(edge)) yield edge;
  }

  *creases(angle: number): Generator<number> {
    for (let edge = 0; edge < this.edges; edge++) if (this.isCrease(edge, angle)) yield edge;
  }

  /** 🪶️ Silhouette segments, linear in faces and edges. */
  *silhouettes({ facing, view }: SilhouetteQuery): Generator<MeshSegment> {
    if (view) {
      for (let face = 0; face < this.faces; face++) {
        const segment = this.contour(face, view);
        if (segment) yield segment;
      }
    }
    for (let edge = 0; edge < this.edges; edge++) if ((!view || this.isHard(edge)) && this.isSilhouette(edge, facing)) yield this.points(edge);
  }
}
