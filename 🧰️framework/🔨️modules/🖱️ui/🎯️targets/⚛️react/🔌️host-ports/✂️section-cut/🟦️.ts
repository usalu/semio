/**
 * ✂️ Cuts world triangles with a plane, see https://en.wikipedia.org/wiki/Cross_section_(geometry).
 *
 * The half space the normal points to is removed. The result is the limit of a cut just beyond the plane: a vertex on
 * the plane is kept, a face in the plane stays a surface, and a body standing on the plane is cut with its footprint.
 * Contours are welded per body; the area of a body is the even-odd area of its closed contours, given both as loops
 * and as trapezoids. Contours that do not close give lines only; where two faces of a body meet inside its area there is no line. The result does not depend on the order of the triangles.
 */

export type SectionPoint = readonly [number, number, number];
export type SectionSegment = readonly [SectionPoint, SectionPoint];
export type SectionTriangle = readonly [SectionPoint, SectionPoint, SectionPoint];
export type SectionPoint2 = readonly [number, number];

/** 🔪️ The cutting plane in world space; the normal needs no unit length. */
export interface SectionPlane {
  readonly origin: SectionPoint;
  readonly normal: SectionPoint;
}

/** 🧱️ The cut face of one body; `face` is its first crossed source triangle. `open` are the lines that bound no loop. */
export interface SectionBody {
  readonly body: number;
  readonly face: number;
  readonly lines: SectionSegment[];
  readonly open: SectionSegment[];
  readonly loops: SectionPoint[][];
  readonly triangles: SectionTriangle[];
}

/**
 * 🗿️ What a cut leaves: per kept triangle its source, nine barycentric weights, nine coordinates and whether its source
 * was crossed, and the cut faces by ascending body.
 */
export interface SectionResult {
  /** 📏️ The smallest contour tolerance, bounded by its weld radius, or the smallest nearby-body tolerance without contours. */
  readonly tolerance: number;
  readonly sources: Int32Array;
  readonly weights: Float64Array;
  readonly corners: Float64Array;
  readonly crossed: Uint8Array;
  readonly bodies: SectionBody[];
}

export type SectionStep = { readonly state: "working" } | { readonly state: "finished"; readonly result: SectionResult };

const BUDGET = 1024;
const RELATIVE_TOLERANCE = 1e-6;
const POSITION_NOISE = 2 ** -22;
const NOISE_REACH = 4096;
const WELD = 4;
/** 🔍️ Up to this many contour ends a body is welded by scanning instead of hashing. */
const SCANNED = 64;

const subtract = (a: SectionPoint, b: SectionPoint): SectionPoint => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: SectionPoint, b: SectionPoint) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: SectionPoint, b: SectionPoint): SectionPoint => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: SectionPoint): SectionPoint => {
  const scale = Math.max(Math.abs(a[0]), Math.abs(a[1]), Math.abs(a[2]));
  const x = a[0] / scale, y = a[1] / scale, z = a[2] / scale;
  const length = Math.hypot(x, y, z);
  return [x / length, y / length, z / length];
};
const mix = (a: SectionPoint, b: SectionPoint, t: number): SectionPoint => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
const compare = (a: SectionPoint, b: SectionPoint) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2];

/** 📐️ An orthonormal basis `u`, `v`, `normal` of the plane, its `height` along the normal, and the signed distance from it, positive on the removed side. */
export interface SectionFrame {
  readonly normal: SectionPoint;
  readonly u: SectionPoint;
  readonly v: SectionPoint;
  readonly height: number;
  readonly distance: (point: SectionPoint) => number;
}

/** 🧭️ The frame of a plane. */
export function sectionFrame(plane: SectionPlane): SectionFrame {
  if (![...plane.origin, ...plane.normal].every(Number.isFinite) || !(Math.hypot(...plane.normal) > 0)) throw new Error("section plane needs a finite origin and a normal");
  const normal = unit(plane.normal);
  const helper: SectionPoint = Math.abs(normal[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0];
  const u = unit(cross(helper, normal));
  return { normal, u, v: cross(normal, u), height: dot(normal, plane.origin), distance: (point) => dot(normal, subtract(point, plane.origin)) };
}

/** 🪚️ The kept part of a segment; a segment in the plane is kept whole. */
export function clipSectionSegment(plane: SectionPlane, tolerance: number, a: SectionPoint, b: SectionPoint): SectionSegment | undefined {
  const { distance } = sectionFrame(plane);
  const x = distance(a), y = distance(b);
  const above = (d: number) => d > tolerance;
  if (above(x) && above(y)) return undefined;
  if (!above(x) && !above(y)) return [a, b];
  if (above(x)) {
    const point = mix(b, a, Math.min(y, 0) / (Math.min(y, 0) - x));
    return Math.hypot(...subtract(point, b)) > tolerance ? [point, b] : undefined;
  }
  const point = mix(a, b, Math.min(x, 0) / (Math.min(x, 0) - y));
  return Math.hypot(...subtract(point, a)) > tolerance ? [a, point] : undefined;
}

/** 🔪️ One cancellable cut; `corners` holds nine coordinates per triangle and `bodies` one identity per triangle. */
export class SectionCut {
  private readonly work: Generator<void, SectionResult>;
  private result: SectionResult | undefined;

  constructor(plane: SectionPlane, corners: ArrayLike<number>, bodies: ArrayLike<number>) {
    this.work = cutting(plane, corners, bodies);
  }

  /** 👣️ Advances about `budget` thousand triangles or contour segments. */
  step(budget = 1): SectionStep {
    for (let unit = 0; !this.result && unit < budget; unit++) {
      const next = this.work.next();
      if (next.done) this.result = next.value;
    }
    return this.result ? { state: "finished", result: this.result } : { state: "working" };
  }
}

/** 🏁️ Runs a cut to its result. */
export function cutSection(plane: SectionPlane, corners: ArrayLike<number>, bodies: ArrayLike<number>): SectionResult {
  const cut = new SectionCut(plane, corners, bodies);
  for (;;) {
    const step = cut.step();
    if (step.state === "finished") return step.result;
  }
}

interface Raw {
  face: number;
  readonly segments: { segment: SectionSegment; tolerance: number }[];
}

function* cutting(plane: SectionPlane, corners: ArrayLike<number>, bodies: ArrayLike<number>): Generator<void, SectionResult> {
  const frame = sectionFrame(plane);
  const count = Math.floor(corners.length / 9);
  const [nx, ny, nz] = frame.normal;
  const [ox, oy, oz] = plane.origin;
  const ax = Math.abs(nx), ay = Math.abs(ny), az = Math.abs(nz);
  const tolerances = new Map<number, number>();
  for (let face = 0; face < count; face++) {
    if (face % BUDGET === 0) yield;
    let low = Infinity, high = -Infinity, reach = 0;
    for (let index = face * 9; index < (face + 1) * 9; index += 3) {
      const x = corners[index]!, y = corners[index + 1]!, z = corners[index + 2]!;
      const distance = nx * (x - ox) + ny * (y - oy) + nz * (z - oz);
      low = Math.min(low, distance);
      high = Math.max(high, distance);
      reach = Math.max(reach, ax * Math.abs(x) + ay * Math.abs(y) + az * Math.abs(z));
    }
    const local = Math.max(RELATIVE_TOLERANCE * (high - low), POSITION_NOISE * Math.min(reach, NOISE_REACH), 1e-12);
    if (low > local || high < -local) continue;
    const body = bodies[face]!;
    tolerances.set(body, Math.min(tolerances.get(body) ?? Infinity, local));
  }
  let tolerance = Infinity;
  let measured = 0;
  for (const local of tolerances.values()) {
    if (measured++ % BUDGET === 0) yield;
    tolerance = Math.min(tolerance, local);
  }
  if (!tolerances.size) tolerance = 1e-12;
  const sources = new Int32Array(count * 2), weights = new Float64Array(count * 18), kept = new Float64Array(count * 18), crossed = new Uint8Array(count * 2);
  let size = 0;
  const cuts = new Map<number, Raw>();
  const distances = new Float64Array(3), errors = new Float64Array(3);
  const polygon = new Float64Array(24);
  const ends = new Float64Array(6);
  const corner = (at: number, x: number, y: number, z: number, from: number, to: number, t: number) => {
    polygon[at * 6] = x;
    polygon[at * 6 + 1] = y;
    polygon[at * 6 + 2] = z;
    polygon[at * 6 + 3] = polygon[at * 6 + 4] = polygon[at * 6 + 5] = 0;
    polygon[at * 6 + 3 + from] = 1 - t;
    if (t > 0) polygon[at * 6 + 3 + to] = t;
  };
  for (let face = 0; face < count; face++) {
    if (face % BUDGET === 0) yield;
    const base = face * 9;
    let above = 0;
    for (let index = 0; index < 3; index++) {
      const at = base + index * 3;
      const distance = nx * (corners[at]! - ox) + ny * (corners[at + 1]! - oy) + nz * (corners[at + 2]! - oz);
      distances[index] = distance;
      errors[index] = Math.max(POSITION_NOISE * Math.min(ax * Math.abs(corners[at]!) + ay * Math.abs(corners[at + 1]!) + az * Math.abs(corners[at + 2]!), NOISE_REACH), 1e-12);
      if (distance > errors[index]!) above++;
    }
    if (above === 3) continue;
    if (above === 0) {
      sources[size] = face;
      for (let index = 0; index < 9; index++) kept[size * 9 + index] = corners[base + index]!;
      weights[size * 9] = weights[size * 9 + 4] = weights[size * 9 + 8] = 1;
      size++;
      continue;
    }
    const tolerance = Math.min(errors[0]!, errors[1]!, errors[2]!);
    let vertices = 0, found = 0;
    for (let index = 0; index < 3; index++) {
      const next = index === 2 ? 0 : index + 1;
      const at = base + index * 3;
      const keeps = distances[index]! <= errors[index]!;
      if (keeps) corner(vertices++, corners[at]!, corners[at + 1]!, corners[at + 2]!, index, index, 0);
      if (keeps === (distances[next]! <= errors[next]!)) continue;
      const below = keeps ? index : next, over = keeps ? next : index;
      const depth = Math.min(distances[below]!, 0);
      const t = depth / (depth - distances[over]!);
      const from = base + below * 3, to = base + over * 3;
      const x = corners[from]! + (corners[to]! - corners[from]!) * t;
      const y = corners[from + 1]! + (corners[to + 1]! - corners[from + 1]!) * t;
      const z = corners[from + 2]! + (corners[to + 2]! - corners[from + 2]!) * t;
      ends[found * 3] = x;
      ends[found * 3 + 1] = y;
      ends[found * 3 + 2] = z;
      found++;
      if (t > 0) corner(vertices++, x, y, z, below, over, t);
    }
    for (let index = 1; index + 1 < vertices; index++) {
      const b = index * 6, c = b + 6;
      const ux = polygon[b]! - polygon[0]!, uy = polygon[b + 1]! - polygon[1]!, uz = polygon[b + 2]! - polygon[2]!;
      const vx = polygon[c]! - polygon[0]!, vy = polygon[c + 1]! - polygon[1]!, vz = polygon[c + 2]! - polygon[2]!;
      const x = uy * vz - uz * vy, y = uz * vx - ux * vz, z = ux * vy - uy * vx;
      if (!(x * x + y * y + z * z > tolerance ** 4)) continue;
      sources[size] = face;
      crossed[size] = 1;
      for (let axis = 0; axis < 3; axis++) {
        kept[size * 9 + axis] = polygon[axis]!;
        kept[size * 9 + 3 + axis] = polygon[b + axis]!;
        kept[size * 9 + 6 + axis] = polygon[c + axis]!;
        weights[size * 9 + axis] = polygon[3 + axis]!;
        weights[size * 9 + 3 + axis] = polygon[b + 3 + axis]!;
        weights[size * 9 + 6 + axis] = polygon[c + 3 + axis]!;
      }
      size++;
    }
    if (found !== 2) continue;
    const x = ends[0]! - ends[3]!, y = ends[1]! - ends[4]!, z = ends[2]! - ends[5]!;
    if (!(x * x + y * y + z * z > tolerance * tolerance)) continue;
    const body = bodies[face]!;
    let raw = cuts.get(body);
    if (!raw) cuts.set(body, (raw = { face, segments: [] }));
    const segment: SectionSegment = [[ends[0]!, ends[1]!, ends[2]!], [ends[3]!, ends[4]!, ends[5]!]];
    const reach = Math.max(...segment.map(([x, y, z]) => Math.max(Math.abs(x), Math.abs(y), Math.abs(z))));
    raw.segments.push({ segment, tolerance: Math.max(RELATIVE_TOLERANCE * Math.hypot(x, y, z), POSITION_NOISE * Math.min(reach, NOISE_REACH), 1e-12) });
  }
  const result: SectionBody[] = [];
  let contourTolerance = Infinity;
  for (const body of [...cuts.keys()].sort((a, b) => a - b)) {
    const { face, segments } = cuts.get(body)!;
    const local = segments.reduce((smallest, segment) => Math.min(smallest, segment.tolerance), Infinity);
    const cap = yield* assemble(frame, local, segments);
    if (!cap.lines.length) continue;
    contourTolerance = Math.min(contourTolerance, Math.max(local, Math.min(WELD * local, tolerances.get(body)!)));
    result.push({ body, face, ...cap });
  }
  return { tolerance: Number.isFinite(contourTolerance) ? contourTolerance : tolerance, sources: sources.slice(0, size), weights: weights.slice(0, size * 9), corners: kept.slice(0, size * 9), crossed: crossed.slice(0, size), bodies: result };
}

/** 🧵️ Welds the contour segments of one body, keeps the closed ones as loops and fills them with trapezoids. */
function* assemble(frame: SectionFrame, tolerance: number, segments: readonly { segment: SectionSegment; tolerance: number }[]): Generator<void, { lines: SectionSegment[]; open: SectionSegment[]; loops: SectionPoint[][]; triangles: SectionTriangle[] }> {
  yield;
  const weld = WELD * tolerance;
  const ends: SectionPoint[] = [], radii: number[] = [];
  for (const { segment, tolerance } of segments) { ends.push(segment[0], segment[1]); radii.push(WELD * tolerance, WELD * tolerance); }
  const order = ends.map((_, index) => index).sort((a, b) => compare(ends[a]!, ends[b]!));
  const vertices: SectionPoint[] = [], vertexRadii: number[] = [];
  const ids = new Int32Array(ends.length);
  const cells = ends.length > SCANNED ? new Map<number, Map<string, number[]>>() : undefined;
  const near = (a: SectionPoint, b: SectionPoint, radius: number) => (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2 <= radius * radius;
  for (let done = 0; done < order.length; done++) {
    if (done % BUDGET === BUDGET - 1) yield;
    const point = ends[order[done]!]!, radius = radii[order[done]!]!;
    let id: number | undefined;
    if (cells) {
      for (const [level, grid] of cells) {
        const cellSize = 2 ** level, x = Math.floor(dot(point, frame.u) / cellSize), y = Math.floor(dot(point, frame.v) / cellSize);
        const reach = Math.min(2, Math.ceil(radius / cellSize));
        for (let dx = -reach; dx <= reach; dx++) for (let dy = -reach; dy <= reach; dy++) {
          for (const known of grid.get(`${x + dx},${y + dy}`) ?? []) if ((id === undefined || known < id) && near(vertices[known]!, point, Math.min(vertexRadii[known]!, radius))) id = known;
        }
      }
      if (id === undefined) {
        const level = Math.floor(Math.log2(radius)), cellSize = 2 ** level;
        let grid = cells.get(level);
        if (!grid) cells.set(level, (grid = new Map()));
        const key = `${Math.floor(dot(point, frame.u) / cellSize)},${Math.floor(dot(point, frame.v) / cellSize)}`;
        const cell = grid.get(key);
        if (cell) cell.push(vertices.length);
        else grid.set(key, [vertices.length]);
      }
    } else {
      for (let known = 0; known < vertices.length; known++) if (near(vertices[known]!, point, Math.min(vertexRadii[known]!, radius))) {
        id = known;
        break;
      }
    }
    if (id === undefined) { id = vertices.length; vertices.push(point); vertexRadii.push(radius); }
    else vertexRadii[id] = Math.min(vertexRadii[id]!, radius);
    ids[order[done]!] = id;
  }
  const size = vertices.length;
  const uses = new Map<number, number>();
  for (let index = 0; index < segments.length; index++) {
    const a = ids[index * 2]!, b = ids[index * 2 + 1]!;
    if (a === b) continue;
    const key = Math.min(a, b) * size + Math.max(a, b);
    uses.set(key, (uses.get(key) ?? 0) + 1);
  }
  const keys = [...uses.keys()].sort((a, b) => a - b);
  const lines = keys.map((key): SectionSegment => [vertices[Math.floor(key / size)]!, vertices[key % size]!]);
  const neighbours: Set<number>[] = vertices.map(() => new Set<number>());
  for (const key of keys) {
    if (uses.get(key)! % 2 === 0) continue;
    const a = Math.floor(key / size), b = key % size;
    neighbours[a]!.add(b);
    neighbours[b]!.add(a);
  }
  const unlink = (a: number, b: number) => {
    neighbours[a]!.delete(b);
    neighbours[b]!.delete(a);
  };
  for (let vertex = 0; vertex < size; vertex++) {
    for (let at = vertex; neighbours[at]!.size === 1; ) {
      const next = neighbours[at]!.values().next().value!;
      unlink(at, next);
      at = next;
    }
  }
  const visited = new Uint8Array(size);
  for (let start = 0; start < size; start++) {
    if (visited[start]) continue;
    const component = [start];
    visited[start] = 1;
    let odd = false;
    for (let index = 0; index < component.length; index++) {
      const around = neighbours[component[index]!]!;
      odd ||= around.size % 2 === 1;
      for (const next of around) if (!visited[next]) {
        visited[next] = 1;
        component.push(next);
      }
    }
    if (odd) for (const vertex of component) for (const next of [...neighbours[vertex]!]) unlink(vertex, next);
  }
  const edges: [number, number][] = [];
  for (let a = 0; a < size; a++) for (const b of neighbours[a]!) if (a < b) edges.push([a, b]);
  const closed = new Set(edges.map(([a, b]) => a * size + b));
  const loops: SectionPoint[][] = [];
  const emit = (ring: readonly number[]) => {
    const loop = straightened(ring.map((id) => vertices[id]!), weld);
    if (loop.length > 2) loops.push(loop);
  };
  for (let start = 0; start < size; start++) {
    while (neighbours[start]!.size) {
      yield;
      const path = [start];
      const place = new Map([[start, 0]]);
      for (let at = start, steps = 0; neighbours[at]!.size; steps++) {
        if (steps % BUDGET === BUDGET - 1) yield;
        let next = Infinity;
        for (const candidate of neighbours[at]!) if (candidate < next) next = candidate;
        unlink(at, next);
        const seen = place.get(next);
        if (seen === undefined) place.set(next, path.push(next) - 1);
        else {
          emit(path.slice(seen));
          for (const gone of path.splice(seen + 1)) place.delete(gone);
        }
        at = next;
      }
    }
  }
  const doubled = keys.flatMap((key, index) => (uses.get(key)! % 2 === 0 ? [index] : []));
  const { triangles, inside } = yield* trapezoids(frame, tolerance, edges.map(([a, b]) => [vertices[a]!, vertices[b]!] as const), doubled.map((index) => mix(...lines[index]!, 0.5)));
  const seams = new Set(inside.map((index) => doubled[index]!));
  return { lines: lines.filter((_, index) => !seams.has(index)), open: lines.filter((_, index) => !closed.has(keys[index]!) && !seams.has(index)), loops, triangles };
}

/** 📏️ Drops the vertices a closed loop passes straight through. */
export function straightened(loop: SectionPoint[], tolerance: number): SectionPoint[] {
  const straight = (a: SectionPoint, b: SectionPoint, c: SectionPoint) => {
    const along = subtract(c, a);
    return Math.hypot(...cross(subtract(b, a), along)) <= tolerance * Math.hypot(...along) && dot(subtract(b, a), subtract(c, b)) >= 0;
  };
  const kept: SectionPoint[] = [];
  for (const point of loop) {
    while (kept.length > 1 && straight(kept[kept.length - 2]!, kept[kept.length - 1]!, point)) kept.pop();
    kept.push(point);
  }
  while (kept.length > 2 && straight(kept[kept.length - 2]!, kept[kept.length - 1]!, kept[0]!)) kept.pop();
  let first = 0;
  while (kept.length - first > 2 && straight(kept[kept.length - 1]!, kept[first]!, kept[first + 1]!)) first++;
  return kept.slice(first);
}

/** 🪜️ The even-odd area of closed contours as triangles, slab by slab along `u`, and which of the points lie in it. */
function* trapezoids(frame: SectionFrame, tolerance: number, edges: readonly SectionSegment[], points: readonly SectionPoint[]): Generator<void, { triangles: SectionTriangle[]; inside: number[] }> {
  interface Side { readonly from: number; readonly to: number; readonly a: SectionPoint; readonly b: SectionPoint; height: number }
  const sides = edges.map(([a, b]): Side => {
    const x = dot(a, frame.u), y = dot(b, frame.u);
    return x <= y ? { from: x, to: y, a, b, height: 0 } : { from: y, to: x, a: b, b: a, height: 0 };
  }).sort((p, q) => p.from - q.from || compare(p.a, q.a) || compare(p.b, q.b));
  const stops: number[] = [];
  for (const value of sides.flatMap((side) => [side.from, side.to]).sort((a, b) => a - b)) {
    if (!stops.length || value - stops[stops.length - 1]! > tolerance) stops.push(value);
  }
  const triangles: SectionTriangle[] = [], inside: number[] = [];
  const queue = points.map((point, index) => ({ index, at: dot(point, frame.u), height: dot(point, frame.v) })).sort((p, q) => p.at - q.at || p.index - q.index);
  let active: Side[] = [], next = 0, work = 0, asked = 0;
  const at = (side: Side, value: number) => mix(side.a, side.b, Math.min(1, Math.max(0, (value - side.from) / (side.to - side.from))));
  const push = (a: SectionPoint, b: SectionPoint, c: SectionPoint) => {
    if (Math.hypot(...cross(subtract(b, a), subtract(c, a))) > tolerance * tolerance) triangles.push([a, b, c]);
  };
  const height = (side: Side, value: number) => dot(at(side, value), frame.v);
  const crossing = (left: number, middle: number, right: number) => {
    for (let index = 0; index + 1 < active.length; index++) {
      const low = active[index]!, top = active[index + 1]!, gap = top.height - low.height;
      for (const end of [left, right]) {
        const other = height(top, end) - height(low, end);
        const value = middle + ((end - middle) * gap) / (gap - other);
        if (other < -tolerance && value - left > tolerance && right - value > tolerance) return value;
      }
    }
    return undefined;
  };
  const fill = (left: number, right: number) => {
    const middle = (left + right) / 2;
    for (const side of active) side.height = height(side, middle);
    active.sort((p, q) => p.height - q.height);
    work += active.length + 1;
    const split = crossing(left, middle, right);
    if (split !== undefined) {
      fill(left, split);
      fill(split, right);
      return;
    }
    for (; asked < queue.length && queue[asked]!.at < right; asked++) {
      const point = queue[asked]!;
      if (point.at >= left && active.filter((side) => height(side, point.at) < point.height).length % 2 === 1) inside.push(point.index);
      work += active.length;
    }
    for (let index = 0; index + 1 < active.length; index += 2) {
      const low = active[index]!, top = active[index + 1]!;
      const a = at(low, left), b = at(low, right), c = at(top, right), d = at(top, left);
      push(a, b, c);
      push(a, c, d);
    }
  };
  for (let slab = 0; slab + 1 < stops.length; slab++) {
    const left = stops[slab]!, right = stops[slab + 1]!, middle = (left + right) / 2;
    while (next < sides.length && sides[next]!.from < middle) active.push(sides[next++]!);
    active = active.filter((side) => side.to > middle);
    fill(left, right);
    if (work >= BUDGET) {
      work = 0;
      yield;
    }
  }
  return { triangles, inside };
}

/** 🪜️ Triangulates verified analytic boundaries with the same even-odd rule as mesh sections. */
export function* triangulateSectionLoops(frame: SectionFrame, tolerance: number, edges: readonly SectionSegment[]): Generator<void, SectionTriangle[]> {
  const { triangles } = yield* trapezoids(frame, tolerance, edges, []);
  return triangles;
}

/**
 * 📏️ The separate pieces of an even-odd area whose contours do not cross, in the order of their outer contours: the loops
 * of an outer contour and its holes, and the piece's width: the shorter side of the rectangle with its area and the length
 * of its contours, or the root of its area where no rectangle has both.
 */
export function sectionPieces(loops: readonly (readonly SectionPoint2[])[]): { loops: number[]; width: number }[] {
  const boxes = loops.map((ring) => ring.reduce<HatchBounds>(([left, top, right, bottom], [x, y]) => [Math.min(left, x), Math.min(top, y), Math.max(right, x), Math.max(bottom, y)], [Infinity, Infinity, -Infinity, -Infinity]));
  const holds = (ring: number, [x, y]: SectionPoint2): boolean => {
    const [left, top, right, bottom] = boxes[ring]!, points = loops[ring]!;
    if (x < left || x > right || y < top || y > bottom) return false;
    let inside = false;
    for (let index = 0; index < points.length; index++) {
      const a = points[index]!, b = points[(index + 1) % points.length]!;
      if (a[1] > y !== b[1] > y && x < a[0] + ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1])) inside = !inside;
    }
    return inside;
  };
  const around = loops.map((ring, index) => {
    if (ring.length < 3) return [];
    const probe: SectionPoint2 = [(ring[0]![0] + ring[1]![0]) / 2, (ring[0]![1] + ring[1]![1]) / 2];
    return loops.map((_, other) => other).filter((other) => other !== index && holds(other, probe));
  });
  const members = new Map<number, number[]>();
  loops.forEach((ring, index) => {
    if (ring.length < 3) return;
    const depth = around[index]!.length;
    const outer = depth % 2 === 0 ? index : (around[index]!.find((other) => around[other]!.length + 1 === depth) ?? index);
    const list = members.get(outer);
    if (list) list.push(index);
    else members.set(outer, [index]);
  });
  return [...members.entries()].sort(([a], [b]) => a - b).map(([outer, rings]) => {
    let area = 0, length = 0;
    for (const ring of rings) {
      const points = loops[ring]!;
      let twice = 0;
      const origin = points[0]!;
      for (let index = 0; index < points.length; index++) {
        const a = points[index]!, b = points[(index + 1) % points.length]!;
        twice += (a[0] - origin[0]) * (b[1] - origin[1]) - (b[0] - origin[0]) * (a[1] - origin[1]);
        length += Math.hypot(b[0] - a[0], b[1] - a[1]);
      }
      area += (ring === outer ? 0.5 : -0.5) * Math.abs(twice);
    }
    const positive = Math.max(0, area), rest = length * length - 16 * positive;
    return { loops: rings, width: rest >= 0 ? (positive === 0 ? 0 : (4 * positive) / (length + Math.sqrt(rest))) : Math.sqrt(positive) };
  });
}

/** 🗺️ The rectangle hatch lines are limited to: minimum x, minimum y, maximum x, maximum y. */
export type HatchBounds = readonly [number, number, number, number];

/**
 * ▨️ Parallel lines `spacing` apart, counter-clockwise by `degrees` on a y-down sheet and anchored at its origin, clipped to
 * the even-odd area of closed loops. Yields once per line.
 */
export function* hatchSection(loops: readonly (readonly SectionPoint2[])[], spacing: number, degrees: number, bounds: HatchBounds): Generator<void, [SectionPoint2, SectionPoint2][]> {
  if (!(spacing > 0)) return [];
  const turn = (degrees * Math.PI) / 180;
  const direction: SectionPoint2 = [Math.cos(turn), -Math.sin(turn)];
  const across: SectionPoint2 = [Math.sin(turn), Math.cos(turn)];
  const offset = (p: SectionPoint2) => p[0] * across[0] + p[1] * across[1];
  const along = (p: SectionPoint2) => p[0] * direction[0] + p[1] * direction[1];
  const [left, top, right, bottom] = bounds;
  const window = [offset([left, top]), offset([right, top]), offset([left, bottom]), offset([right, bottom])];
  const first = Math.ceil(Math.min(...window) / spacing), last = Math.floor(Math.max(...window) / spacing);
  const crossings = new Map<number, number[]>();
  for (const loop of loops) {
    for (let index = 0; index < loop.length; index++) {
      const a = loop[index]!, b = loop[(index + 1) % loop.length]!;
      const x = offset(a), y = offset(b);
      if (x === y) continue;
      const low = Math.min(x, y), high = Math.max(x, y);
      for (let line = Math.max(first, Math.ceil(low / spacing)); line <= last && line * spacing < high; line++) {
        const t = (line * spacing - x) / (y - x);
        const list = crossings.get(line);
        const value = along(a) + (along(b) - along(a)) * t;
        if (list) list.push(value);
        else crossings.set(line, [value]);
      }
    }
    yield;
  }
  const segments: [SectionPoint2, SectionPoint2][] = [];
  for (const line of [...crossings.keys()].sort((a, b) => a - b)) {
    const values = crossings.get(line)!.sort((a, b) => a - b);
    const base: SectionPoint2 = [across[0] * line * spacing, across[1] * line * spacing];
    let enter = -Infinity, leave = Infinity;
    for (const [axis, from, to] of [[0, left, right], [1, top, bottom]] as const) {
      const speed = direction[axis];
      if (Math.abs(speed) < 1e-12) {
        if (base[axis] < from || base[axis] > to) leave = -Infinity;
        continue;
      }
      const a = (from - base[axis]) / speed, b = (to - base[axis]) / speed;
      enter = Math.max(enter, Math.min(a, b));
      leave = Math.min(leave, Math.max(a, b));
    }
    const point = (t: number): SectionPoint2 => [base[0] + direction[0] * t, base[1] + direction[1] * t];
    for (let index = 0; index + 1 < values.length; index += 2) {
      const from = Math.max(values[index]!, enter), to = Math.min(values[index + 1]!, leave);
      if (to - from > 1e-9) segments.push([point(from), point(to)]);
    }
    yield;
  }
  return segments;
}
