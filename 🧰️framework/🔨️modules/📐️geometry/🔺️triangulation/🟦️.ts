/** 🔻️ Triangulation of one planar 3D face without holes, the TypeScript twin of the hole-free path of `🦀️.rs` and of the mesh
 * engine's face projection: the same ear clipping in the same order, so both sides answer the same triangles.
 * @see https://www.geometrictools.com/Documentation/TriangulationByEarClipping.pdf */
export type FacePoint = readonly [number, number, number];
export type FaceTriangles = readonly (readonly [number, number, number])[];
type Point = readonly [number, number];

const DISTANCE_TOLERANCE = 1e-9;
const COLLINEAR_TOLERANCE = 1e-6;
const COMPARISONS_PER_TURN = 2048;

const difference = (a: FacePoint, b: FacePoint): [number, number, number] => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross3 = (a: FacePoint, b: FacePoint): [number, number, number] => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const length = (a: FacePoint): number => Math.hypot(Math.hypot(a[0], a[1]), a[2]);
const cross2 = (a: Point, b: Point, c: Point): number => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
const enclosedArea = (ring: readonly Point[]): number => Math.abs(ring.reduce((sum, point, at) => sum + cross2(ring[0]!, point, ring[(at + 1) % ring.length]!), 0)) / 2;

function collinear(points: readonly FacePoint[]): boolean {
  const origin = points[0]!;
  const far = points.reduce((best, point) => (length(difference(point, origin)) > length(difference(best, origin)) ? point : best), origin);
  const axis = difference(far, origin), size = length(axis);
  return size === 0 || points.every((point) => length(cross3(axis, difference(point, origin))) <= COLLINEAR_TOLERANCE * size * size);
}

function extent(ring: readonly Point[]): number {
  const low = [Infinity, Infinity], high = [-Infinity, -Infinity];
  for (const [x, y] of ring) {
    low[0] = Math.min(low[0]!, x), low[1] = Math.min(low[1]!, y);
    high[0] = Math.max(high[0]!, x), high[1] = Math.max(high[1]!, y);
  }
  return Math.max(high[0]! - low[0]!, high[1]! - low[1]!, 0);
}

function side(a: Point, b: Point, p: Point, tolerance: number): number {
  const distance = cross2(a, b, p) / Math.hypot(b[0] - a[0], b[1] - a[1]);
  return distance > tolerance ? 1 : distance < -tolerance ? -1 : 0;
}

function* selfCrossing(ring: readonly Point[], tolerance: number): Generator<void, boolean, void> {
  const edges = ring.map((a, at) => [a, ring[(at + 1) % ring.length]!] as const).filter(([a, b]) => Math.hypot(b[0] - a[0], b[1] - a[1]) > tolerance).map(([a, b]) => ({ low: Math.min(a[0], b[0]), high: Math.max(a[0], b[0]), a, b }));
  edges.sort((left, right) => left.low - right.low);
  let compared = 0;
  for (let first = 0; first < edges.length; first++) {
    const { high, a, b } = edges[first]!;
    for (let second = first + 1; second < edges.length; second++) {
      if (++compared === COMPARISONS_PER_TURN) { compared = 0; yield; }
      const { low, a: c, b: d } = edges[second]!;
      if (low > high) break;
      if (side(a, b, c, tolerance) * side(a, b, d, tolerance) < 0 && side(c, d, a, tolerance) * side(c, d, b, tolerance) < 0) return true;
    }
  }
  return false;
}

const inTriangle = (a: Point, b: Point, c: Point, p: Point): boolean => cross2(a, b, p) >= 0 && cross2(b, c, p) >= 0 && cross2(c, a, p) >= 0;

function* clip(points: readonly Point[]): Generator<void, [number, number, number][] | null, void> {
  const count = points.length;
  const order = Array.from({ length: count }, (_, at) => at);
  const origin = points[0]!;
  const signed = points.reduce((sum, point, at) => {
    const next = points[(at + 1) % count]!;
    return sum + (point[0] - origin[0]) * (next[1] - origin[1]) - (point[1] - origin[1]) * (next[0] - origin[0]);
  }, 0);
  if (!(signed > 0)) order.reverse();
  const next = order.map((_, at) => (at + 1) % count), previous = order.map((_, at) => (at + count - 1) % count);
  const point = (node: number): Point => points[order[node]!]!;
  const corner = (node: number): [number, number, number] => [order[previous[node]!]!, order[node]!, order[next[node]!]!];
  const turn = (node: number): number => cross2(point(previous[node]!), point(node), point(next[node]!));
  const same = (a: Point, b: Point): boolean => a[0] === b[0] && a[1] === b[1];
  let compared = 0;
  const isEar = function* (ear: number): Generator<void, boolean, void> {
    if (turn(ear) <= 0) return false;
    const before = previous[ear]!, after = next[ear]!, a = point(before), b = point(ear), c = point(after);
    for (let node = next[after]!; node !== before; node = next[node]!) {
      if (++compared === COMPARISONS_PER_TURN) { compared = 0; yield; }
      const q = point(node);
      if (!same(a, q) && !same(b, q) && !same(c, q) && inTriangle(a, b, c, q) && turn(node) <= 0) return false;
    }
    return true;
  };
  const unlink = (node: number): number => {
    const before = previous[node]!, after = next[node]!;
    next[before] = after, previous[after] = before;
    return after;
  };
  const triangles: [number, number, number][] = [], removed: [number, number, number][] = [];
  let size = count, cursor = 0, idle = 0;
  while (size > 3) {
    if (++compared === COMPARISONS_PER_TURN) { compared = 0; yield; }
    if (turn(cursor) === 0) {
      removed.push(corner(cursor));
      cursor = unlink(cursor), size--, idle = 0;
    } else if (yield* isEar(cursor)) {
      triangles.push(corner(cursor));
      cursor = unlink(cursor), size--, idle = 0;
    } else {
      cursor = next[cursor]!;
      if (++idle > size) {
        let convex = cursor;
        while (turn(convex) <= 0 && next[convex] !== cursor) {
          if (++compared === COMPARISONS_PER_TURN) { compared = 0; yield; }
          convex = next[convex]!;
        }
        if (turn(convex) <= 0) break;
        triangles.push(corner(convex));
        cursor = unlink(convex), size--, idle = 0;
      }
    }
  }
  if (size === 3 && turn(cursor) > 0) triangles.push(corner(cursor));
  for (let at = removed.length - 1; at >= 0; at--) {
    const [a, v, b] = removed[at]!;
    for (let index = 0; index < triangles.length; index++) {
      if (++compared === COMPARISONS_PER_TURN) { compared = 0; yield; }
      const triangle = triangles[index]!;
      const k = [0, 1, 2].find((k) => triangle[k] === a && triangle[(k + 1) % 3] === b);
      if (k === undefined) continue;
      const c = triangle[(k + 2) % 3]!;
      triangles[index] = [a, v, c];
      triangles.push([v, b, c]);
      break;
    }
  }
  const covered = triangles.reduce((sum, [a, b, c]) => sum + cross2(points[a]!, points[b]!, points[c]!) / 2, 0);
  return Math.abs(covered - enclosedArea(points)) > DISTANCE_TOLERANCE * extent(points) ** 2 ? null : triangles;
}

/** 🧭️ Triangulates a face while yielding between batches of intersection and ear tests. */
export function* triangulateFaceSteps(corners: readonly FacePoint[]): Generator<void, FaceTriangles | null, void> {
  if (corners.length < 3 || collinear(corners)) return [];
  const origin = corners[0]!;
  const normal = [0, 0, 0];
  for (let at = 1; at < corners.length - 1; at++) cross3(difference(corners[at]!, origin), difference(corners[at + 1]!, origin)).forEach((value, axis) => (normal[axis]! += value));
  const axis = [1, 2].reduce((best, at) => (Math.abs(normal[at]!) > Math.abs(normal[best]!) ? at : best), 0);
  if (normal[axis] === 0) return null;
  const [u, v] = normal[axis]! > 0 ? [(axis + 1) % 3, (axis + 2) % 3] : [(axis + 2) % 3, (axis + 1) % 3];
  const flat = corners.map((corner): Point => [corner[u]!, corner[v]!]);
  const size = extent(flat), tolerance = DISTANCE_TOLERANCE * size;
  if (yield* selfCrossing(flat, tolerance)) return null;
  if (enclosedArea(flat) <= tolerance * size) return [];
  const triangles = yield* clip(flat);
  if (triangles === null) return null;
  const convex = flat.every((point, at) => cross2(point, flat[(at + 1) % flat.length]!, flat[(at + 2) % flat.length]!) > 0);
  return convex ? Array.from({ length: flat.length - 2 }, (_, at): [number, number, number] => [0, at + 1, at + 2]) : triangles;
}

/** 🔺️ Triangles over `corners`, wound like the face; none for a face without area, `null` for one no triangulation covers exactly. */
export function triangulateFace(corners: readonly FacePoint[]): FaceTriangles | null {
  const steps = triangulateFaceSteps(corners);
  let step = steps.next();
  while (!step.done) step = steps.next();
  return step.value;
}
