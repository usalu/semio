/** 📐️ Clips projected mesh edges and classifies their spans against opaque faces. */

export type ClipPoint = readonly [number, number, number, number];
export type Point = readonly [number, number, number];
export type Edge = readonly [Point, Point];
type Triangle = readonly [Point, Point, Point];
type Interval = [number, number];
type Bounds = readonly [number, number, number, number];

const DEPTH_TOLERANCE = 64 * Number.EPSILON;
const PARAMETER_TOLERANCE = 1e-12;
const TILE_LEVELS = 6;
const FACES_PER_STEP = 1024;
const OUTLINE_OFFSET = 0.25;
const OUTLINE_MINIMUM = 2;
const FAR_DEPTH = 1;

function planeDistance(point: ClipPoint, plane: number): number {
  return point[3] + (plane % 2 === 0 ? 1 : -1) * point[Math.floor(plane / 2)]!;
}

function interpolate(a: ClipPoint, b: ClipPoint, t: number): ClipPoint {
  return [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2]), a[3] + t * (b[3] - a[3])];
}

export function clipEdge([a, b]: readonly [ClipPoint, ClipPoint]): [ClipPoint, ClipPoint] | undefined {
  for (let plane = 0; plane < 6; plane++) {
    const da = planeDistance(a, plane), db = planeDistance(b, plane);
    if (da < 0 && db < 0) return undefined;
    if (da < 0) a = interpolate(a, b, da / (da - db));
    else if (db < 0) b = interpolate(a, b, da / (da - db));
  }
  return [a, b];
}

export function clipTriangle(points: readonly [ClipPoint, ClipPoint, ClipPoint]): ClipPoint[] {
  let polygon = [...points];
  for (let plane = 0; plane < 6 && polygon.length > 0; plane++) {
    const output: ClipPoint[] = [];
    for (let index = 0; index < polygon.length; index++) {
      const a = polygon[index]!, b = polygon[(index + 1) % polygon.length]!;
      const da = planeDistance(a, plane), db = planeDistance(b, plane);
      if (da >= 0) output.push(a);
      if ((da < 0 && db > 0) || (da > 0 && db < 0)) output.push(interpolate(a, b, da / (da - db)));
    }
    polygon = output;
  }
  return polygon;
}

export function projectPoint(point: ClipPoint, width: number, height: number): Point {
  return [(point[0] / point[3]) * width * 0.5, (-point[1] / point[3]) * height * 0.5, point[2] / point[3]];
}

export function signedArea(a: Point, b: Point, point: Point): number {
  return (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0]);
}

function intersectPositive(interval: Interval, a: number, b: number): boolean {
  if (a < 0 && b < 0) return false;
  if (a < 0) interval[0] = Math.max(interval[0], a / (a - b));
  if (b < 0) interval[1] = Math.min(interval[1], a / (a - b));
  return interval[1] - interval[0] > PARAMETER_TOLERANCE;
}

function hiddenInterval(edge: Edge, [a, b, c]: Triangle, area: number): Interval | undefined {
  const weights = ([p, q]: Edge, u: Point, v: Point) => [signedArea(u, v, p) / area, signedArea(u, v, q) / area] as const;
  const wa = weights(edge, b, c), wb = weights(edge, c, a), wc = weights(edge, a, b);
  const interval: Interval = [0, 1];
  if (!intersectPositive(interval, ...wa) || !intersectPositive(interval, ...wb) || !intersectPositive(interval, ...wc)) return undefined;
  const near = (i: 0 | 1) => edge[i][2] - (wa[i] * a[2] + wb[i] * b[2] + wc[i] * c[2]);
  const start = near(0), end = near(1);
  const maxGap = Math.max(...interval.map((t) => start + t * (end - start)));
  return maxGap > DEPTH_TOLERANCE && intersectPositive(interval, start, end) ? interval : undefined;
}

function bounds(points: readonly Point[]): Bounds {
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
  for (const [x, y] of points) {
    minX = Math.min(minX, x); minY = Math.min(minY, y);
    maxX = Math.max(maxX, x); maxY = Math.max(maxY, y);
  }
  return [minX, minY, maxX, maxY];
}

function overlaps(a: Bounds, b: Bounds): boolean {
  return a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3];
}

function contains(a: Bounds, b: Bounds): boolean {
  return a[0] <= b[0] && a[1] <= b[1] && b[2] <= a[2] && b[3] <= a[3];
}

function tiles([minX, minY, maxX, maxY]: Bounds): Bounds[] {
  const midX = (minX + maxX) * 0.5, midY = (minY + maxY) * 0.5;
  return [[minX, minY, midX, midY], [midX, minY, maxX, midY], [minX, midY, midX, maxY], [midX, midY, maxX, maxY]];
}

export class Occluders {
  private readonly buckets = new Map<number, { points: Triangle; box: Bounds; area: number }[]>();
  private readonly frame: Bounds;

  constructor(width: number, height: number) {
    this.frame = [-width * 0.5, -height * 0.5, width * 0.5, height * 0.5];
  }

  add(points: Triangle) {
    const area = signedArea(...points);
    if (!Number.isFinite(area) || area === 0) return;
    const box = bounds(points);
    let tile = this.frame, node = 0;
    for (let level = 0; level < TILE_LEVELS; level++) {
      const children = tiles(tile);
      const child = children.findIndex((candidate) => contains(candidate, box));
      if (child < 0) break;
      if (!this.buckets.has(node)) this.buckets.set(node, []);
      node = node * 4 + child + 1;
      tile = children[child]!;
    }
    const bucket = this.buckets.get(node) ?? [];
    bucket.push({ points, box, area });
    this.buckets.set(node, bucket);
  }

  *classify(edge: Edge): Generator<void, { range: Interval; hidden: boolean }[]> {
    const box = bounds(edge);
    const events = new Map([[1, 0]]);
    let work = 0;
    const visit: { node: number; tile: Bounds }[] = [{ node: 0, tile: this.frame }];
    while (visit.length > 0) {
      const { node, tile } = visit.pop()!;
      const bucket = this.buckets.get(node);
      if (!bucket) continue;
      for (const face of bucket) {
        if (++work % FACES_PER_STEP === 0) yield;
        if (!overlaps(box, face.box)) continue;
        const interval = hiddenInterval(edge, face.points, face.area);
        if (!interval) continue;
        const [start, end] = interval;
        events.set(start, (events.get(start) ?? 0) + 1);
        events.set(end, (events.get(end) ?? 0) - 1);
      }
      for (const [index, child] of tiles(tile).entries()) {
        const childNode = node * 4 + index + 1;
        if (this.buckets.has(childNode) && overlaps(box, child)) visit.push({ node: childNode, tile: child });
      }
    }
    const spans: { range: Interval; hidden: boolean }[] = [];
    let start = 0, covering = 0;
    for (const [end, delta] of [...events].sort(([a], [b]) => a - b)) {
      const hidden = covering > 0;
      covering += delta;
      if (end !== 1 && hidden === (covering > 0)) continue;
      if (end - start > PARAMETER_TOLERANCE) spans.push({ range: [start, end], hidden });
      start = end;
    }
    return spans;
  }
}

/** 🖍️ Splits a visible span into the parts that border the background and the rest, both as span parameters. */
export function* classifyOutline(occluders: Occluders, [a, b]: Edge): Generator<void, { outline: Interval[]; rest: Interval[] }> {
  const dx = b[0] - a[0], dy = b[1] - a[1];
  const length = Math.hypot(dx, dy);
  if (!(length > 0)) return { outline: [], rest: [[0, 1]] };
  const uncovered: Interval[] = [];
  for (const side of [OUTLINE_OFFSET, -OUTLINE_OFFSET]) {
    const offset = (point: Point): Point => [point[0] - (dy / length) * side, point[1] + (dx / length) * side, FAR_DEPTH];
    for (const span of yield* occluders.classify([offset(a), offset(b)])) {
      if (!span.hidden) uncovered.push(span.range);
    }
  }
  const union: Interval[] = [];
  for (const [start, end] of uncovered.sort(([x], [y]) => x - y)) {
    const last = union[union.length - 1];
    if (last && start - last[1] <= PARAMETER_TOLERANCE) last[1] = Math.max(last[1], end);
    else union.push([start, end]);
  }
  const outline = union.filter(([start, end]) => (start <= PARAMETER_TOLERANCE && end >= 1 - PARAMETER_TOLERANCE) || (end - start) * length >= OUTLINE_MINIMUM);
  const rest: Interval[] = [];
  let cursor = 0;
  for (const [start, end] of [...outline, [1, 1] as Interval]) {
    if (start - cursor > PARAMETER_TOLERANCE) rest.push([cursor, start]);
    cursor = end;
  }
  return { outline, rest };
}

/** 🪶 Finds view-dependent silhouettes omitted by the one-degree crease extractor. */
export class SmoothSilhouettes {
  private readonly edges = new Map<string, { incidents: { points: Edge; normal: Point; facing: number; forward: boolean }[]; emitted: boolean }>();

  add(points: Triangle, facing: number): Edge[] {
    const scan = this.addSteps(points, facing);
    let step = scan.next();
    while (!step.done) step = scan.next();
    return step.value;
  }

  /** 🪜 Adds a face while yielding during high-valence comparisons. */
  *addSteps(points: Triangle, facing: number): Generator<void, Edge[]> {
    let work = 0;
    const [a, b, c] = points;
    const u = a.map((value, i) => b[i]! - value), v = a.map((value, i) => c[i]! - value);
    const n: Point = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
    const length = Math.hypot(...n);
    if (!length || !Number.isFinite(length) || !Number.isFinite(facing)) return [];
    const normal: Point = [n[0] / length, n[1] / length, n[2] / length];
    const key = (point: Point) => point.map((value) => value === 0 ? 0 : value).join(",");
    const result: Edge[] = [];
    for (let i = 0; i < 3; i++) {
      const from = points[i]!, to = points[(i + 1) % 3]!;
      const a = key(from), b = key(to);
      if (a === b) continue;
      const forward = a < b;
      const name = forward ? a + ":" + b : b + ":" + a;
      const entry = this.edges.get(name) ?? { incidents: [], emitted: false };
      if (!entry.emitted) {
        for (const prior of entry.incidents) {
          if (++work % FACES_PER_STEP === 0) yield;
          const orientation = forward === prior.forward ? -1 : 1;
          const dot = orientation * (normal[0] * prior.normal[0] + normal[1] * prior.normal[1] + normal[2] * prior.normal[2]);
          if (facing * prior.facing * orientation <= 0 && (facing !== 0 || prior.facing !== 0) && dot > Math.cos(Math.PI / 180)) {
            result.push(prior.points);
            entry.emitted = true;
            break;
          }
        }
        if (!entry.emitted) entry.incidents.push({ points: [from, to], normal, facing, forward });
      }
      this.edges.set(name, entry);
    }
    return result;
  }

  /** 🧵 Streams exact boundary and crease edges, excluding emitted silhouettes. */
  *boundariesAndCreases(): Generator<Edge | undefined> {
    let work = 0;
    for (const entry of this.edges.values()) {
      if (entry.emitted || entry.incidents.length === 0) { yield undefined; continue; }
      const incidents = entry.incidents;
      let crease = incidents.length === 1;
      for (let i = 0; i < incidents.length && !crease; i++) {
        for (let j = i + 1; j < incidents.length; j++) {
          if (++work % FACES_PER_STEP === 0) yield undefined;
          const a = incidents[i]!, b = incidents[j]!;
          const direction = a.forward === b.forward ? -1 : 1;
          const dot = direction * (a.normal[0] * b.normal[0] + a.normal[1] * b.normal[1] + a.normal[2] * b.normal[2]);
          if (dot <= Math.cos(Math.PI / 180)) { crease = true; break; }
        }
      }
      yield crease ? incidents[0]!.points : undefined;
    }
  }
}
