/** 🔪️ Bounded polygon Boolean for closed, consistently oriented triangle sources. */
import { convexPlanes } from "./⛰️convex/🟦️.ts";

export type CutPoint = readonly [number, number, number];

export interface CutTriangle<Source> {
  readonly points: readonly [CutPoint, CutPoint, CutPoint];
  readonly source: Source;
}

type Plane = { readonly origin: CutPoint; readonly normal: CutPoint };

/** 🧬️ A generated corner and its barycentric weights on the source triangle. */
export interface CutVertex {
  readonly point: CutPoint;
  readonly weights: CutPoint;
}

/** 🪓️ A retained stock face or reversed tool face carrying its authored source. */
export interface CutFace<Source> {
  readonly vertices: readonly CutVertex[];
  readonly plane: Plane;
  readonly source: Source;
  readonly flipped: boolean;
}

const MAX_FACES = 100_000;
const MAX_STEPS = 4_000_000;
const MAX_CORNERS = 512;
const weights: readonly [CutPoint, CutPoint, CutPoint] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const difference = (a: CutPoint, b: CutPoint): CutPoint => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const scaled = (p: CutPoint, s: number): CutPoint => [p[0] * s, p[1] * s, p[2] * s];
const dot = (a: CutPoint, b: CutPoint) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: CutPoint, b: CutPoint): CutPoint => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const mix = (a: CutPoint, b: CutPoint, t: number): CutPoint => [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])];

interface SolidBoundary<Source> {
  readonly faces: CutFace<Source>[];
  readonly coordinates: CutPoint[];
  readonly open: Set<CutPoint>;
  readonly volume: number;
}

function* inspectSolid<Source>(triangles: readonly CutTriangle<Source>[], repaired?: ReadonlyMap<string, CutPoint>): Generator<void, SolidBoundary<Source>> {
  const vertices = new Map<string, number>();
  const coordinates: CutPoint[] = [];
  const edges = new Map<string, { first: number; last: number; count: number }>();
  const faces: CutFace<Source>[] = [];
  const reference = triangles[0]!.points[0];
  let volume = 0;
  for (const { points: corners, source } of triangles) {
    if (faces.length % 64 === 0) yield;
    const points = repaired ? corners.map((point) => repaired.get(point.join(",")) ?? point) : corners;
    const [a, b, c] = points as readonly [CutPoint, CutPoint, CutPoint];
    if (!points.every((point) => point.every(Number.isFinite))) throw new Error("Cutter operand has a nonfinite vertex");
    const normal = cross(difference(b, a), difference(c, a));
    const size = Math.hypot(...normal);
    if (!(size > 0) || !Number.isFinite(size)) throw new Error("Cutter operand has a degenerate face");
    volume += dot(difference(a, reference), cross(difference(b, reference), difference(c, reference)));
    const ids = points.map((point) => {
      const key = point.join(",");
      let id = vertices.get(key);
      if (id === undefined) { id = coordinates.length; coordinates.push(point); vertices.set(key, id); }
      return id;
    });
    for (let index = 0; index < 3; index++) {
      const start = ids[index]!, end = ids[(index + 1) % 3]!;
      const key = start < end ? `${start}:${end}` : `${end}:${start}`;
      const edge = edges.get(key);
      if (!edge) edges.set(key, { first: start, last: end, count: 1 });
      else if (edge.count !== 1 || edge.first === start) throw new Error("Cutter operand must have a consistently oriented closed boundary");
      else edge.count++;
    }
    faces.push({ vertices: points.map((point, index) => ({ point, weights: weights[index]! })), plane: { origin: a, normal: scaled(normal, 1 / size) }, source, flipped: false });
  }
  const open = new Set<CutPoint>();
  let examined = 0;
  for (const edge of edges.values()) {
    if (++examined % 64 === 0) yield;
    if (edge.count !== 2) {
      open.add(coordinates[edge.first]!);
      open.add(coordinates[edge.last]!);
    }
  }
  return { faces, coordinates, open, volume };
}

function* seamRepairs(open: ReadonlySet<CutPoint>, coordinates: readonly CutPoint[]): Generator<void, Map<string, CutPoint>> {
  const lower = [Infinity, Infinity, Infinity], upper = [-Infinity, -Infinity, -Infinity];
  for (const [index, point] of coordinates.entries()) {
    if (index % 64 === 0) yield;
    for (let axis = 0; axis < 3; axis++) {
      lower[axis] = Math.min(lower[axis]!, point[axis]!);
      upper[axis] = Math.max(upper[axis]!, point[axis]!);
    }
  }
  const span = Math.hypot(...upper.map((value, axis) => value - lower[axis]!));
  const magnitude = Math.max(...lower.map(Math.abs), ...upper.map(Math.abs));
  const tolerance = Math.max(span * 1e-12, magnitude * 4 * Number.EPSILON);
  const repaired = new Map<string, CutPoint>();
  if (!(tolerance > 0) || !Number.isFinite(tolerance)) return repaired;
  const cells = new Map<string, CutPoint[]>();
  let examined = 0;
  for (const point of open) {
    if (++examined % 8 === 0) yield;
    const [x, y, z] = point.map((coordinate, axis) => Math.floor((coordinate - lower[axis]!) / tolerance)) as [number, number, number];
    let nearest: CutPoint | undefined, nearestDistance = tolerance;
    for (let i = x - 1; i <= x + 1; i++) for (let j = y - 1; j <= y + 1; j++) for (let k = z - 1; k <= z + 1; k++) {
      for (const candidate of cells.get(`${i}:${j}:${k}`) ?? []) {
        const distance = Math.hypot(...difference(point, candidate));
        if (distance <= nearestDistance) { nearest = candidate; nearestDistance = distance; }
      }
    }
    if (nearest) repaired.set(point.join(","), nearest);
    else {
      const address = `${x}:${y}:${z}`;
      const cell = cells.get(address);
      if (cell) cell.push(point);
      else cells.set(address, [point]);
    }
  }
  return repaired;
}

/** 📦️ Certifies reciprocal oriented edges, allowing numerical seams on open edge endpoints. */
export function* solidFaces<Source>(triangles: readonly CutTriangle<Source>[]): Generator<void, CutFace<Source>[]> {
  if (triangles.length < 4 || triangles.length > MAX_FACES) throw new Error("Cutter operands require a closed triangle mesh within the face budget");
  let solid = yield* inspectSolid(triangles);
  if (solid.open.size) {
    const repaired = yield* seamRepairs(solid.open, solid.coordinates);
    if (repaired.size) solid = yield* inspectSolid(triangles, repaired);
  }
  if (solid.open.size) throw new Error("Cutter operand must have a closed boundary");
  if (!(solid.volume > 0) || !Number.isFinite(solid.volume)) throw new Error("Cutter operand must enclose positive finite volume");
  return solid.faces;
}

class Work {
  private steps = 0;
  readonly tolerance: number;
  constructor(tolerance: number) { this.tolerance = tolerance; }
  checkpoint(weight = 1): boolean {
    const previous = this.steps;
    this.steps += weight;
    if (this.steps > MAX_STEPS) throw new Error("Cutter difference exceeded its geometry budget");
    return (previous >>> 6) !== (this.steps >>> 6);
  }
}

function split<Source>(plane: Plane, face: CutFace<Source>, tolerance: number, front: CutFace<Source>[], back: CutFace<Source>[], same: CutFace<Source>[], opposite: CutFace<Source>[]): void {
  const distances = face.vertices.map(({ point }) => dot(plane.normal, difference(point, plane.origin)));
  const side = distances.map((distance) => distance > tolerance ? 1 : distance < -tolerance ? -1 : 0);
  const inside = side.includes(-1), outside = side.includes(1);
  if (!inside && !outside) { (dot(plane.normal, face.plane.normal) > 0 ? same : opposite).push(face); return; }
  if (!inside) { front.push(face); return; }
  if (!outside) { back.push(face); return; }
  const pieces: [CutVertex[], CutVertex[]] = [[], []];
  for (const [index, a] of face.vertices.entries()) {
    const next = (index + 1) % face.vertices.length;
    const sa = side[index]!, sb = side[next]!;
    if (sa >= 0) pieces[0].push(a);
    if (sa <= 0) pieces[1].push(a);
    if (sa * sb !== -1) continue;
    const b = face.vertices[next]!;
    const t = distances[index]! / (distances[index]! - distances[next]!);
    const vertex = { point: mix(a.point, b.point, t), weights: mix(a.weights, b.weights, t) };
    pieces[0].push(vertex);
    pieces[1].push(vertex);
  }
  if (pieces.some((vertices) => vertices.length > MAX_CORNERS)) throw new Error("Cutter difference exceeded its contour budget");
  if (pieces[0].length >= 3) front.push({ ...face, vertices: pieces[0] });
  if (pieces[1].length >= 3) back.push({ ...face, vertices: pieces[1] });
}

class Boundary<Source> {
  private plane?: Plane;
  private faces: CutFace<Source>[] = [];
  private front?: Boundary<Source>;
  private back?: Boundary<Source>;

  *insertSource(faces: readonly CutFace<Source>[], work: Work): Generator<void, void> {
    if (faces.length < 256) return yield* this.insert(faces, work);
    const planes = yield* convexPlanes(faces, work.tolerance);
    if (!planes) return yield* this.insert(faces, work);
    let node: Boundary<Source> = this;
    for (const [index, { plane, faces: group }] of planes.entries()) {
      if (work.checkpoint()) yield;
      if (index) node = node.back = new Boundary();
      node.plane = plane;
      node.faces = group;
    }
  }

  *insert(faces: readonly CutFace<Source>[], work: Work): Generator<void, void> {
    const queue: { node: Boundary<Source>; faces: readonly CutFace<Source>[] }[] = [{ node: this, faces }];
    while (queue.length) {
      const { node, faces: batch } = queue.pop()!;
      if (!batch.length) continue;
      const plane = node.plane ??= batch[0]!.plane;
      const front: CutFace<Source>[] = [], back: CutFace<Source>[] = [];
      for (const face of batch) {
        if (work.checkpoint(face.vertices.length)) yield;
        split(plane, face, work.tolerance, front, back, node.faces, node.faces);
      }
      if (back.length) queue.push({ node: node.back ??= new Boundary(), faces: back });
      if (front.length) queue.push({ node: node.front ??= new Boundary(), faces: front });
    }
  }

  private *walk(): Generator<Boundary<Source>> {
    const queue: Boundary<Source>[] = [this];
    while (queue.length) {
      const node = queue.pop()!;
      yield node;
      if (node.front) queue.push(node.front);
      if (node.back) queue.push(node.back);
    }
  }

  *invert(work: Work): Generator<void, void> {
    for (const node of this.walk()) {
      for (const [index, face] of node.faces.entries()) {
        if (work.checkpoint(face.vertices.length)) yield;
        node.faces[index] = { ...face, vertices: [...face.vertices].reverse(), plane: { ...face.plane, normal: scaled(face.plane.normal, -1) }, flipped: !face.flipped };
      }
      if (node.plane) node.plane = { ...node.plane, normal: scaled(node.plane.normal, -1) };
      [node.front, node.back] = [node.back, node.front];
    }
  }

  private *outside(faces: CutFace<Source>[], work: Work): Generator<void, CutFace<Source>[]> {
    const output: CutFace<Source>[] = [];
    const queue: { node: Boundary<Source>; faces: CutFace<Source>[] }[] = [{ node: this, faces }];
    while (queue.length) {
      const { node, faces: batch } = queue.pop()!;
      const front: CutFace<Source>[] = [], back: CutFace<Source>[] = [];
      const plane = node.plane;
      for (const face of batch) {
        if (work.checkpoint(face.vertices.length)) yield;
        if (plane) split(plane, face, work.tolerance, front, back, front, back);
        else output.push(face);
      }
      if (!plane) continue;
      if (back.length && node.back) queue.push({ node: node.back, faces: back });
      if (front.length && node.front) queue.push({ node: node.front, faces: front });
      else for (const face of front) output.push(face);
    }
    return output;
  }

  *clipTo(other: Boundary<Source>, work: Work): Generator<void, void> {
    for (const node of this.walk()) node.faces = yield* other.outside(node.faces, work);
  }

  *collect(work: Work, extent?: Extent): Generator<void, CutFace<Source>[]> {
    const output: CutFace<Source>[] = [];
    for (const node of this.walk()) for (const face of node.faces) {
      if (work.checkpoint(extent ? face.vertices.length : 1)) yield;
      if (extent) for (const { point } of face.vertices) extent.include(point);
      output.push(face);
    }
    return output;
  }
}

interface CutBounds {
  readonly min: CutPoint;
  readonly max: CutPoint;
}

class Extent {
  readonly min: [number, number, number] = [Infinity, Infinity, Infinity];
  readonly max: [number, number, number] = [-Infinity, -Infinity, -Infinity];

  include(point: CutPoint): void {
    for (let axis = 0; axis < 3; axis++) {
      this.min[axis] = Math.min(this.min[axis]!, point[axis]!);
      this.max[axis] = Math.max(this.max[axis]!, point[axis]!);
    }
  }
}

function* extentOf<Source>(faces: readonly CutFace<Source>[]): Generator<void, Extent> {
  const extent = new Extent();
  let cursor = 0;
  for (const face of faces) for (const { point } of face.vertices) {
    if (++cursor % 64 === 0) yield;
    extent.include(point);
  }
  return extent;
}

/** 📐️ Measures the region where the operands can interact, even when either contains distant parts. */
function coordinateTolerance(stock: CutBounds, tool: CutBounds): number {
  const minimum = stock.min.map((at, axis) => Math.max(at, tool.min[axis]!));
  const maximum = stock.max.map((at, axis) => Math.min(at, tool.max[axis]!));
  const magnitude = Math.max(...minimum.map(Math.abs), ...maximum.map(Math.abs));
  const span = Math.hypot(...maximum.map((at, axis) => Math.max(0, at - minimum[axis]!)));
  return Math.max(span * 1e-10, magnitude * 16 * Number.EPSILON, 1e-14);
}

/** 🪓️ Retains the stock partition across ordered subtraction without tightening its numeric tolerance. */
export class SolidSubtraction<Source> {
  private retained?: { readonly boundary: Boundary<Source>; readonly tolerance: number };
  private output: readonly CutFace<Source>[];
  private outputBounds?: Extent;

  constructor(stock: readonly CutFace<Source>[]) { this.output = stock; }

  get faces(): readonly CutFace<Source>[] { return this.output; }
  get bounds(): CutBounds | undefined { return this.outputBounds; }

  /** 📦️ Measures the current boundary once and reuses its bounds during subtraction. */
  *measureBounds(): Generator<void, CutBounds> {
    return this.outputBounds ??= (yield* extentOf(this.output));
  }

  *apply(tool: readonly CutFace<Source>[]): Generator<void, void> {
    if (!this.output.length || !tool.length) return;
    const stockBounds = yield* this.measureBounds();
    const toolBounds = yield* extentOf(tool);
    if (stockBounds.min.some((start, axis) => start > toolBounds.max[axis]! || stockBounds.max[axis]! < toolBounds.min[axis]!)) return;
    const work = new Work(Math.max(this.retained?.tolerance ?? 0, coordinateTolerance(stockBounds, toolBounds)));
    const reused = this.retained?.boundary;
    this.retained = undefined;
    const a = reused ?? new Boundary<Source>(), b = new Boundary<Source>();
    if (!reused) yield* a.insertSource(this.output, work);
    yield* b.insertSource(tool, work);
    yield* a.invert(work);
    yield* a.clipTo(b, work);
    yield* b.clipTo(a, work);
    yield* b.invert(work);
    yield* b.clipTo(a, work);
    yield* b.invert(work);
    yield* a.insert(yield* b.collect(work), work);
    yield* a.invert(work);
    const extent = new Extent();
    this.output = yield* a.collect(work, extent);
    this.outputBounds = extent;
    this.retained = { boundary: a, tolerance: work.tolerance };
  }
}

/** ➖️ Returns the stock exterior plus the reversed tool boundary that encloses the void. */
export function* subtractSolid<Source>(stock: readonly CutFace<Source>[], tool: readonly CutFace<Source>[]): Generator<void, readonly CutFace<Source>[]> {
  const operation = new SolidSubtraction(stock);
  yield* operation.apply(tool);
  return operation.faces;
}
