/** ✂️ Segments where triangle surfaces pass through or stand on each other, found in bounded steps. */

export type Point = readonly [number, number, number];
export type Triangle = readonly [Point, Point, Point];

export interface IntersectionSegment {
  points: [Point, Point];
  bodies: [number, number];
  triangles: [number, number];
}

export type IntersectionStep = { kind: "pending" } | { kind: "segments"; segments: IntersectionSegment[] } | { kind: "finished" };

export interface IntersectionLimits {
  triangles: number;
  work: number;
  segments: number;
}

export type IntersectionFailure = "triangle-limit" | "work-limit" | "segment-limit" | "sealed";

/** 🚧 Refusal of input or work beyond the configured limits. */
export class IntersectionError extends Error {
  readonly reason: IntersectionFailure;
  constructor(reason: IntersectionFailure) {
    super(`surface intersection: ${reason}`);
    this.reason = reason;
  }
}

const DEFAULT_LIMITS: IntersectionLimits = { triangles: 2_000_000, work: 500_000_000, segments: 1_000_000 };
const WORK_PER_STEP = 4096;
const NARROW_WORK = 8;
const RELATIVE_TOLERANCE = 1e-7;
/** 📏️ Noise floor in `f32` roundings of the largest coordinate: model vertices carry `f32` precision, whatever precision places them. */
const ULP_TOLERANCE = 4 * 2 ** -23;
/** 🧭️ Edge lengths beyond which a coordinate counts as a translation, which adds no noise to the distances inside a model. */
const ULP_REACH = 256;
const MORTON_CELLS = 65535;

/** 🧱️ Faces in flat arrays: nine coordinates with the vertices in canonical order, longest edge and magnitude per face. */
interface Faces {
  values: Float64Array;
  bodies: Int32Array;
  indices: Int32Array;
  codes: Float64Array;
  count: number;
}

type Phase =
  | { kind: "code"; next: number }
  | { kind: "sort"; pass: number; next: number; stage: "count" | "place" }
  | { kind: "tie"; next: number }
  | { kind: "tree"; level: number; next: number }
  | { kind: "query"; depth: number }
  | { kind: "finished" }
  | { kind: "failed"; reason: IntersectionFailure };

const STRIDE = 11;
const LONGEST = 9;
const MAGNITUDE = 10;
const RADIX_BITS = 16;
const RADIX = 1 << RADIX_BITS;
const PASSES = 3;
const STACK = 1024;

const tolerance = (longest: number, magnitude: number) => Math.max(RELATIVE_TOLERANCE * longest, ULP_TOLERANCE * Math.min(magnitude, ULP_REACH * longest));
const subtract = (a: Point, b: Point): Point => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: Point, b: Point) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: Point, b: Point): Point => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const length = (a: Point) => Math.sqrt(dot(a, a));
const comparePoints = (a: Point, b: Point) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2];

function compareFaces({ values, bodies, indices }: Faces, a: number, b: number): number {
  let order = bodies[a]! - bodies[b]!;
  for (let at = 0; order === 0 && at < 9; at++) order = values[a * STRIDE + at]! - values[b * STRIDE + at]!;
  return order || indices[a]! - indices[b]!;
}

function unit(a: Point): Point | undefined {
  const size = length(a);
  return size > 0 && Number.isFinite(size) ? [a[0] / size, a[1] / size, a[2] / size] : undefined;
}

function section(points: Triangle, sides: Point): [Point, Point] | undefined {
  const found: Point[] = [];
  for (let side = 0; side < 3; side++) {
    const next = (side + 1) % 3;
    const a = sides[side]!, b = sides[next]!, from = points[side]!, to = points[next]!;
    if (a === 0) found.push(from);
    if ((a < 0 && b > 0) || (a > 0 && b < 0)) {
      const t = a / (a - b);
      found.push([from[0] + t * (to[0] - from[0]), from[1] + t * (to[1] - from[1]), from[2] + t * (to[2] - from[2])]);
    }
  }
  return found.length === 2 ? [found[0]!, found[1]!] : undefined;
}

/** 🎯️ Whether the plane distances leave no segment: all on one side, all on the plane, or one corner touching it. */
function misses(a: number, b: number, c: number): boolean {
  if (a === 0) return (b === 0 && c === 0) || b * c > 0;
  if (b === 0) return c === 0 ? false : a * c > 0;
  if (c === 0) return a * b > 0;
  return (a > 0 && b > 0 && c > 0) || (a < 0 && b < 0 && c < 0);
}

/** 🤝️ The contact of two faces; all rejections happen before anything is allocated. */
function contact({ values }: Faces, first: number, second: number): [Point, Point] | undefined {
  const f = first * STRIDE, s = second * STRIDE;
  const limit = tolerance(Math.min(values[f + LONGEST]!, values[s + LONGEST]!), Math.max(values[f + MAGNITUDE]!, values[s + MAGNITUDE]!));
  let shared = 0;
  for (let i = f; i < f + 9; i += 3) {
    for (let j = s; j < s + 9; j += 3) {
      const x = values[i]! - values[j]!;
      if (x > limit || x < -limit) continue;
      const y = values[i + 1]! - values[j + 1]!, z = values[i + 2]! - values[j + 2]!;
      if (Math.sqrt(x * x + y * y + z * z) <= limit) {
        if (++shared === 2) return undefined;
        break;
      }
    }
  }
  const ox = values[f]!, oy = values[f + 1]!, oz = values[f + 2]!;
  const ux = values[f + 3]! - ox, uy = values[f + 4]! - oy, uz = values[f + 5]! - oz, vx = values[f + 6]! - ox, vy = values[f + 7]! - oy, vz = values[f + 8]! - oz;
  let nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
  const size = Math.sqrt(nx * nx + ny * ny + nz * nz);
  if (!(size > 0 && Number.isFinite(size))) return undefined;
  nx /= size;
  ny /= size;
  nz /= size;
  let p = nx * (values[s]! - ox) + ny * (values[s + 1]! - oy) + nz * (values[s + 2]! - oz);
  let q = nx * (values[s + 3]! - ox) + ny * (values[s + 4]! - oy) + nz * (values[s + 5]! - oz);
  let r = nx * (values[s + 6]! - ox) + ny * (values[s + 7]! - oy) + nz * (values[s + 8]! - oz);
  if (Math.abs(p) <= limit) p = 0;
  if (Math.abs(q) <= limit) q = 0;
  if (Math.abs(r) <= limit) r = 0;
  if (misses(p, q, r)) return undefined;
  const bx = values[s]! - ox, by = values[s + 1]! - oy, bz = values[s + 2]! - oz;
  const px = values[s + 3]! - ox - bx, py = values[s + 4]! - oy - by, pz = values[s + 5]! - oz - bz, qx = values[s + 6]! - ox - bx, qy = values[s + 7]! - oy - by, qz = values[s + 8]! - oz - bz;
  let mx = py * qz - pz * qy, my = pz * qx - px * qz, mz = px * qy - py * qx;
  const width = Math.sqrt(mx * mx + my * my + mz * mz);
  if (!(width > 0 && Number.isFinite(width))) return undefined;
  mx /= width;
  my /= width;
  mz /= width;
  let i = mx * (0 - bx) + my * (0 - by) + mz * (0 - bz);
  let j = mx * (ux - bx) + my * (uy - by) + mz * (uz - bz);
  let k = mx * (vx - bx) + my * (vy - by) + mz * (vz - bz);
  if (Math.abs(i) <= limit) i = 0;
  if (Math.abs(j) <= limit) j = 0;
  if (Math.abs(k) <= limit) k = 0;
  if (misses(i, j, k)) return undefined;
  const local = (at: number): Point => [values[at]! - ox, values[at + 1]! - oy, values[at + 2]! - oz];
  const a: Triangle = [local(f), local(f + 3), local(f + 6)], b: Triangle = [local(s), local(s + 3), local(s + 6)];
  const normalA: Point = [nx, ny, nz], normalB: Point = [mx, my, mz];
  const sideA: Point = [i, j, k];
  const direction = unit(cross(normalA, normalB));
  if (!direction) return undefined;
  const one = section(a, sideA), two = section(b, [p, q, r]);
  if (!one || !two) return undefined;
  for (const segment of [one, two]) if (dot(segment[0], direction) > dot(segment[1], direction)) segment.reverse();
  const start = dot(two[0], direction) > dot(one[0], direction) ? two[0] : one[0];
  const end = dot(two[1], direction) < dot(one[1], direction) ? two[1] : one[1];
  if (dot(subtract(end, start), direction) <= limit) return undefined;
  const world = (point: Point): Point => [point[0] + ox, point[1] + oy, point[2] + oz];
  const from = world(start), to = world(end);
  const order = comparePoints(from, to);
  return order === 0 ? undefined : order > 0 ? [to, from] : [from, to];
}

function spread(value: number): number {
  value = (value | (value << 16)) & 0x030000ff;
  value = (value | (value << 8)) & 0x0300f00f;
  value = (value | (value << 4)) & 0x030c30c3;
  return (value | (value << 2)) & 0x09249249;
}

function morton(x: number, y: number, z: number): number {
  const part = (shift: number) => (spread((x >>> shift) & 1023) | (spread((y >>> shift) & 1023) << 1) | (spread((z >>> shift) & 1023) << 2)) >>> 0;
  return part(6) * 262144 + (part(0) & 0x3ffff);
}

const digit = (code: number, pass: number) => (pass === 0 ? code % RADIX : pass === 1 ? Math.floor(code / RADIX) % RADIX : Math.floor(code / (RADIX * RADIX)));

/** 🕸️ Finds surface contacts through a Morton-ordered bounding volume hierarchy. */
export class Intersections {
  private readonly limits: IntersectionLimits;
  private faces: Faces;
  private order = new Int32Array(0);
  private merged = new Int32Array(0);
  private buckets = new Int32Array(0);
  private levels: Float64Array[] = [];
  private readonly stack = new Int32Array(STACK);
  private readonly low = [Infinity, Infinity, Infinity];
  private readonly high = [-Infinity, -Infinity, -Infinity];
  private inserted = 0;
  private work = 0;
  private emitted = 0;
  private phase: Phase = { kind: "code", next: 0 };

  /** 📏️ `expected` is the number of triangles to make room for at once. */
  constructor(limits: Partial<IntersectionLimits> = {}, expected = 64) {
    this.limits = { ...DEFAULT_LIMITS, ...limits };
    const room = Math.max(64, expected);
    this.faces = { values: new Float64Array(room * STRIDE), bodies: new Int32Array(room), indices: new Int32Array(room), codes: new Float64Array(0), count: 0 };
  }

  /** ➕ Adds a world triangle; its index counts every call, while degenerate or non-finite triangles never touch anything. */
  insert([p, q, r]: Triangle, body: number): void {
    this.insertCorners([p[0], p[1], p[2], q[0], q[1], q[2], r[0], r[1], r[2]], 0, body);
  }

  /** 🔺️ Adds the triangle whose nine coordinates start at `from`. */
  insertCorners(corners: ArrayLike<number>, from: number, body: number): void {
    if (this.phase.kind !== "code" || this.phase.next !== 0) throw new IntersectionError("sealed");
    if (this.inserted >= this.limits.triangles) throw new IntersectionError("triangle-limit");
    const index = this.inserted++;
    const before = (a: number, b: number) => (corners[a]! - corners[b]! || corners[a + 1]! - corners[b + 1]! || corners[a + 2]! - corners[b + 2]!) > 0;
    let p = from, q = from + 3, r = from + 6, magnitude = 0;
    for (let at = from; at < from + 9; at++) {
      const value = Math.abs(corners[at]!);
      if (!(value < Infinity)) return;
      if (value > magnitude) magnitude = value;
    }
    if (before(p, q)) [p, q] = [q, p];
    if (before(q, r)) [q, r] = [r, q];
    if (before(p, q)) [p, q] = [q, p];
    const px = corners[p]!, py = corners[p + 1]!, pz = corners[p + 2]!, qx = corners[q]!, qy = corners[q + 1]!, qz = corners[q + 2]!, rx = corners[r]!, ry = corners[r + 1]!, rz = corners[r + 2]!;
    const ux = qx - px, uy = qy - py, uz = qz - pz, vx = rx - px, vy = ry - py, vz = rz - pz, wx = rx - qx, wy = ry - qy, wz = rz - qz;
    const longest = Math.max(Math.sqrt(ux * ux + uy * uy + uz * uz), Math.sqrt(vx * vx + vy * vy + vz * vz), Math.sqrt(wx * wx + wy * wy + wz * wz));
    const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
    const height = Math.sqrt(nx * nx + ny * ny + nz * nz) / longest;
    if (!Number.isFinite(height) || height <= tolerance(longest, magnitude)) return;
    const { low, high, faces } = this, x = (px + qx + rx) / 3, y = (py + qy + ry) / 3, z = (pz + qz + rz) / 3;
    low[0] = Math.min(low[0]!, x);
    low[1] = Math.min(low[1]!, y);
    low[2] = Math.min(low[2]!, z);
    high[0] = Math.max(high[0]!, x);
    high[1] = Math.max(high[1]!, y);
    high[2] = Math.max(high[2]!, z);
    const at = faces.count++;
    if (at === faces.bodies.length) {
      const values = new Float64Array(faces.values.length * 2), bodies = new Int32Array(at * 2), indices = new Int32Array(at * 2);
      values.set(faces.values);
      bodies.set(faces.bodies);
      indices.set(faces.indices);
      Object.assign(faces, { values, bodies, indices });
    }
    const { values } = faces, base = at * STRIDE;
    values[base] = px; values[base + 1] = py; values[base + 2] = pz;
    values[base + 3] = qx; values[base + 4] = qy; values[base + 5] = qz;
    values[base + 6] = rx; values[base + 7] = ry; values[base + 8] = rz;
    values[base + LONGEST] = longest;
    values[base + MAGNITUDE] = magnitude;
    faces.bodies[at] = body;
    faces.indices[at] = index;
  }

  /** ⏳ Advances preparation or the pair search by one bounded amount of work. */
  step(): IntersectionStep {
    const phase = this.phase;
    switch (phase.kind) {
      case "code": this.code(phase.next); break;
      case "sort": this.sort(phase); break;
      case "tie": this.tie(phase.next); break;
      case "tree": this.tree(phase); break;
      case "query": return this.query(phase);
      case "finished": return { kind: "finished" };
      case "failed": throw new IntersectionError(phase.reason);
    }
    return { kind: "pending" };
  }

  /** 🧹 Releases one retained buffer per call and returns true once empty. */
  closeStep(): boolean {
    this.phase = { kind: "finished" };
    if (this.levels.pop()) return false;
    if (this.order.length > 0) { this.order = new Int32Array(0); return false; }
    if (this.merged.length > 0) { this.merged = new Int32Array(0); this.buckets = new Int32Array(0); return false; }
    this.faces = { values: new Float64Array(0), bodies: new Int32Array(0), indices: new Int32Array(0), codes: new Float64Array(0), count: 0 };
    return true;
  }

  private code(next: number) {
    const faces = this.faces;
    if (next === 0) {
      faces.codes = new Float64Array(faces.count);
      this.order = new Int32Array(faces.count);
      this.merged = new Int32Array(faces.count);
    }
    const extent = Math.max(0, ...this.high.map((value, axis) => value - this.low[axis]!));
    const scale = extent > 0 ? MORTON_CELLS / extent : 0;
    const { values } = faces;
    const end = Math.min(faces.count, next + WORK_PER_STEP);
    for (let position = next; position < end; position++) {
      const at = position * STRIDE;
      const cell = (axis: number) => Math.floor(Math.min(MORTON_CELLS, Math.max(0, ((values[at + axis]! + values[at + 3 + axis]! + values[at + 6 + axis]!) / 3 - this.low[axis]!) * scale))) || 0;
      faces.codes[position] = morton(cell(0), cell(1), cell(2));
      this.order[position] = position;
    }
    this.buckets = new Int32Array(RADIX);
    this.phase = end < faces.count ? { kind: "code", next: end } : { kind: "sort", pass: 0, next: 0, stage: "count" };
  }

  private sort({ pass, next, stage }: { pass: number; next: number; stage: "count" | "place" }) {
    const { codes, count } = this.faces;
    const end = Math.min(count, next + WORK_PER_STEP);
    for (let position = next; position < end; position++) {
      const face = this.order[position]!;
      const bucket = digit(codes[face]!, pass);
      if (stage === "count") this.buckets[bucket]!++;
      else this.merged[this.buckets[bucket]!++] = face;
    }
    if (end < count) {
      this.phase = { kind: "sort", pass, next: end, stage };
    } else if (stage === "count") {
      for (let bucket = 0, total = 0; bucket < RADIX; bucket++) {
        const size = this.buckets[bucket]!;
        this.buckets[bucket] = total;
        total += size;
      }
      this.phase = { kind: "sort", pass, next: 0, stage: "place" };
    } else {
      [this.order, this.merged] = [this.merged, this.order];
      this.buckets.fill(0);
      this.phase = pass + 1 < PASSES ? { kind: "sort", pass: pass + 1, next: 0, stage: "count" } : { kind: "tie", next: 0 };
    }
  }

  /** 🪢️ Orders each run of equal codes by geometry, so that insertion order decides nothing. */
  private tie(next: number) {
    const faces = this.faces;
    const { codes, count } = faces;
    let start = next;
    for (let work = 0; work < WORK_PER_STEP && start < count; ) {
      let end = start + 1;
      while (end < count && codes[this.order[end]!] === codes[this.order[start]!]) end++;
      if (end - start > 1) this.order.subarray(start, end).sort((a, b) => compareFaces(faces, a, b));
      work += end - start;
      start = end;
    }
    if (start < count) {
      this.phase = { kind: "tie", next: start };
    } else {
      this.merged = new Int32Array(0);
      this.buckets = new Int32Array(0);
      this.levels = [new Float64Array(count * 6)];
      this.phase = { kind: "tree", level: 0, next: 0 };
    }
  }

  private tree({ level, next }: { level: number; next: number }) {
    const nodes = this.levels[level]!;
    const size = nodes.length / 6;
    const end = Math.min(size, next + WORK_PER_STEP);
    if (level === 0) {
      const { values } = this.faces;
      for (let position = next; position < end; position++) {
        const at = this.order[position]! * STRIDE;
        const pad = tolerance(values[at + LONGEST]!, values[at + MAGNITUDE]!);
        for (let axis = 0; axis < 3; axis++) {
          const a = values[at + axis]!, b = values[at + 3 + axis]!, c = values[at + 6 + axis]!;
          nodes[position * 6 + axis] = Math.min(a, b, c) - pad;
          nodes[position * 6 + 3 + axis] = Math.max(a, b, c) + pad;
        }
      }
    } else {
      const below = this.levels[level - 1]!;
      const children = below.length / 6;
      for (let node = next; node < end; node++) {
        const left = 2 * node * 6, right = 2 * node + 1 < children ? left + 6 : left;
        for (let axis = 0; axis < 3; axis++) {
          nodes[node * 6 + axis] = Math.min(below[left + axis]!, below[right + axis]!);
          nodes[node * 6 + 3 + axis] = Math.max(below[left + 3 + axis]!, below[right + 3 + axis]!);
        }
      }
    }
    if (end < size) {
      this.phase = { kind: "tree", level, next: end };
    } else if (size > 1) {
      this.levels.push(new Float64Array(Math.ceil(size / 2) * 6));
      this.phase = { kind: "tree", level: level + 1, next: 0 };
    } else {
      this.stack[0] = this.levels.length - 1;
      this.stack[1] = 0;
      this.stack[2] = 0;
      this.phase = { kind: "query", depth: this.faces.count > 1 ? 3 : 0 };
    }
  }

  /** 👯️ Descends the tree against itself: each pair of nodes on a level is split into the pairs of their children, so every pair of faces is met once. */
  private query(phase: { depth: number }): IntersectionStep {
    const { stack, levels, order, faces } = this;
    let { depth } = phase;
    const segments: IntersectionSegment[] = [];
    let work = 0;
    while (work < WORK_PER_STEP && depth > 0) {
      const right = stack[--depth]!, left = stack[--depth]!, level = stack[--depth]!;
      work++;
      if (level > 0) {
        const bounds = levels[level - 1]!, children = bounds.length / 6;
        for (let i = Math.min(2 * left + 1, children - 1); i >= 2 * left; i--) {
          const a = i * 6, minX = bounds[a]!, minY = bounds[a + 1]!, minZ = bounds[a + 2]!, maxX = bounds[a + 3]!, maxY = bounds[a + 4]!, maxZ = bounds[a + 5]!;
          for (let j = Math.min(2 * right + 1, children - 1), stop = left === right ? i : 2 * right; j >= stop; j--) {
            if (i === j) {
              if (level === 1) continue;
            } else {
              const b = j * 6;
              if (minX > bounds[b + 3]! || bounds[b]! > maxX || minY > bounds[b + 4]! || bounds[b + 1]! > maxY || minZ > bounds[b + 5]! || bounds[b + 2]! > maxZ) continue;
            }
            stack[depth++] = level - 1;
            stack[depth++] = i;
            stack[depth++] = j;
          }
        }
        continue;
      }
      work += NARROW_WORK;
      let first = order[left]!, second = order[right]!;
      if (compareFaces(faces, first, second) > 0) [first, second] = [second, first];
      const points = contact(faces, first, second);
      if (points) {
        if (this.emitted >= this.limits.segments) this.fail("segment-limit");
        this.emitted++;
        segments.push({ points, bodies: [faces.bodies[first]!, faces.bodies[second]!], triangles: [faces.indices[first]!, faces.indices[second]!] });
      }
    }
    this.work += work;
    if (this.work > this.limits.work) this.fail("work-limit");
    const done = depth === 0;
    this.phase = done ? { kind: "finished" } : { kind: "query", depth };
    if (segments.length > 0) return { kind: "segments", segments };
    return { kind: done ? "finished" : "pending" };
  }

  private fail(reason: IntersectionFailure): never {
    this.phase = { kind: "failed", reason };
    throw new IntersectionError(reason);
  }
}
