/** 🍰️ A surface index built in slices: a bounding volume hierarchy over triangle arrays whose construction yields often
 * enough to never hold the page for a frame, and a nearest-hit ray query over it, both faces counted.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | surface-raycast}; compared with a full triangle walk and three.js in `🧪️tests/🍰️sliced-index`.
 */

export type WorldTrianglesV1 = { readonly positions: ArrayLike<number>; readonly indices: ArrayLike<number> | null };

export type WorldSurfaceIndexV1 = {
  readonly triangles: WorldTrianglesV1;
  readonly boxes: Float64Array;
  /** 🌿️ Per node: the first child (the second follows), or `-1` for a leaf. */
  readonly children: Int32Array;
  readonly starts: Uint32Array;
  readonly counts: Uint32Array;
  readonly items: Uint32Array;
};

export type WorldRayV1 = { readonly origin: readonly [number, number, number]; readonly direction: readonly [number, number, number] };

export type WorldTriangleHitV1 = { readonly triangle: number; readonly distance: number };

const LEAF = 8;
/** 🧮️ Triangles handled between two chances to stop. */
export const WORLD_SURFACE_INDEX_STRIDE = 4096;

export function worldTriangleCountV1({ positions, indices }: WorldTrianglesV1): number {
  return Math.floor((indices && indices.length ? indices.length : positions.length / 3) / 3);
}

function vertexOf({ indices }: WorldTrianglesV1, at: number): number {
  return (indices && indices.length ? indices[at]! : at) * 3;
}

/** 📏️ The ray's distance to a triangle from either side, or `Infinity`; `direction` sets the unit of the distance. */
export function worldTriangleDistanceV1(triangles: WorldTrianglesV1, triangle: number, ray: WorldRayV1): number {
  const { positions } = triangles;
  const a = vertexOf(triangles, triangle * 3), b = vertexOf(triangles, triangle * 3 + 1), c = vertexOf(triangles, triangle * 3 + 2);
  const [ox, oy, oz] = ray.origin, [dx, dy, dz] = ray.direction;
  const ax = positions[a]!, ay = positions[a + 1]!, az = positions[a + 2]!;
  const e1x = positions[b]! - ax, e1y = positions[b + 1]! - ay, e1z = positions[b + 2]! - az;
  const e2x = positions[c]! - ax, e2y = positions[c + 1]! - ay, e2z = positions[c + 2]! - az;
  const px = dy * e2z - dz * e2y, py = dz * e2x - dx * e2z, pz = dx * e2y - dy * e2x;
  const spread = e1x * px + e1y * py + e1z * pz;
  if (Math.abs(spread) < 1e-14) return Infinity;
  const tx = ox - ax, ty = oy - ay, tz = oz - az;
  const u = (tx * px + ty * py + tz * pz) / spread;
  if (u < 0 || u > 1) return Infinity;
  const qx = ty * e1z - tz * e1y, qy = tz * e1x - tx * e1z, qz = tx * e1y - ty * e1x;
  const v = (dx * qx + dy * qy + dz * qz) / spread;
  if (v < 0 || u + v > 1) return Infinity;
  const distance = (e2x * qx + e2y * qy + e2z * qz) / spread;
  return distance > 0 ? distance : Infinity;
}

/** 📐️ Transforms a world ray through an affine matrix without translating its direction. */
export function worldAffineLocalRayV1(matrix: ArrayLike<number>, ray: WorldRayV1): WorldRayV1 | null {
  if (matrix[3] !== 0 || matrix[7] !== 0 || matrix[11] !== 0 || matrix[15] !== 1) return null;
  const a = matrix[0]!, b = matrix[4]!, c = matrix[8]!;
  const d = matrix[1]!, e = matrix[5]!, f = matrix[9]!;
  const g = matrix[2]!, h = matrix[6]!, i = matrix[10]!;
  const p = e * i - f * h, q = c * h - b * i, r = b * f - c * e;
  const u = f * g - d * i, v = a * i - c * g, w = c * d - a * f;
  const x = d * h - e * g, y = b * g - a * h, z = a * e - b * d;
  const determinant = a * p + b * u + c * x;
  if (!Number.isFinite(determinant) || determinant === 0) return null;
  const transform = (first: number, second: number, third: number): [number, number, number] => [
    (p * first + q * second + r * third) / determinant,
    (u * first + v * second + w * third) / determinant,
    (x * first + y * second + z * third) / determinant,
  ];
  return {
    origin: transform(ray.origin[0] - matrix[12]!, ray.origin[1] - matrix[13]!, ray.origin[2] - matrix[14]!),
    direction: transform(...ray.direction),
  };
}

/** 🎯️ Finds the nearest accepted triangle without preparing a hierarchy. */
export function raycastWorldTrianglesV1(triangles: WorldTrianglesV1, ray: WorldRayV1, keep?: (distance: number) => boolean): WorldTriangleHitV1 | null {
  let nearest = Infinity, hit = -1;
  for (let triangle = 0, count = worldTriangleCountV1(triangles); triangle < count; triangle++) {
    const distance = worldTriangleDistanceV1(triangles, triangle, ray);
    if (distance < nearest && (!keep || keep(distance))) { nearest = distance; hit = triangle; }
  }
  return hit < 0 ? null : { triangle: hit, distance: nearest };
}

/** 🏗️ Builds the index, yielding the share done (0 to 1) every {@link WORLD_SURFACE_INDEX_STRIDE} triangles. */
export function* buildWorldSurfaceIndexV1(
  triangles: WorldTrianglesV1, publishRoot?: (bounds: Float64Array) => void,
): Generator<number, WorldSurfaceIndexV1, void> {
  const count = worldTriangleCountV1(triangles);
  const { positions } = triangles;
  const bounds = new Float64Array(count * 6);
  const items = new Uint32Array(count);
  const root = publishRoot ? new Float64Array([Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity]) : undefined;
  let budget = WORLD_SURFACE_INDEX_STRIDE;
  for (let triangle = 0; triangle < count; triangle++) {
    items[triangle] = triangle;
    const a = vertexOf(triangles, triangle * 3), b = vertexOf(triangles, triangle * 3 + 1), c = vertexOf(triangles, triangle * 3 + 2);
    for (let axis = 0; axis < 3; axis++) {
      const p = positions[a + axis]!, q = positions[b + axis]!, r = positions[c + axis]!;
      const minimum = bounds[triangle * 6 + axis] = Math.min(p, q, r);
      const maximum = bounds[triangle * 6 + 3 + axis] = Math.max(p, q, r);
      if (root) {
        root[axis] = Math.min(root[axis]!, minimum);
        root[axis + 3] = Math.max(root[axis + 3]!, maximum);
      }
    }
    if (--budget === 0) {
      budget = WORLD_SURFACE_INDEX_STRIDE;
      yield (triangle / count) * 0.1;
    }
  }
  if (root?.every(Number.isFinite)) publishRoot?.(root);
  const nodes = Math.max(1, count * 2);
  const boxes = new Float64Array(nodes * 6), children = new Int32Array(nodes).fill(-1), starts = new Uint32Array(nodes), counts = new Uint32Array(nodes);
  counts[0] = count;
  let used = 1, settled = 0;
  const pending = [0];
  const low = [0, 0, 0], high = [0, 0, 0], middle = [0, 0, 0];
  while (pending.length) {
    const node = pending.pop()!;
    const start = starts[node]!, size = counts[node]!, end = start + size;
    low.fill(Infinity);
    high.fill(-Infinity);
    middle.fill(0);
    for (let at = start; at < end; at++) {
      const box = items[at]! * 6;
      for (let axis = 0; axis < 3; axis++) {
        low[axis] = Math.min(low[axis]!, bounds[box + axis]!);
        high[axis] = Math.max(high[axis]!, bounds[box + 3 + axis]!);
        middle[axis]! += bounds[box + axis]! + bounds[box + 3 + axis]!;
      }
      if (--budget === 0) {
        budget = WORLD_SURFACE_INDEX_STRIDE;
        yield 0.1 + 0.9 * (settled / Math.max(count, 1));
      }
    }
    for (let axis = 0; axis < 3; axis++) {
      boxes[node * 6 + axis] = low[axis]!;
      boxes[node * 6 + 3 + axis] = high[axis]!;
    }
    if (size <= LEAF) {
      settled += size;
      continue;
    }
    let axis = 0;
    for (let other = 1; other < 3; other++) if (high[other]! - low[other]! > high[axis]! - low[axis]!) axis = other;
    const split = middle[axis]! / size;
    let left = start, right = end - 1;
    while (left <= right) {
      const item = items[left]!;
      if (bounds[item * 6 + axis]! + bounds[item * 6 + 3 + axis]! < split) left++;
      else {
        items[left] = items[right]!;
        items[right--] = item;
      }
      if (--budget === 0) {
        budget = WORLD_SURFACE_INDEX_STRIDE;
        yield 0.1 + 0.9 * (settled / Math.max(count, 1));
      }
    }
    const cut = left === start || left === end ? start + (size >> 1) : left;
    children[node] = used;
    starts[used] = start;
    counts[used] = cut - start;
    starts[used + 1] = cut;
    counts[used + 1] = end - cut;
    pending.push(used, used + 1);
    used += 2;
  }
  return { triangles, boxes: boxes.slice(0, used * 6), children: children.slice(0, used), starts: starts.slice(0, used), counts: counts.slice(0, used), items };
}

function entry(boxes: Float64Array, node: number, origin: readonly number[], inverse: readonly number[], limit: number): number {
  let near = 0, far = limit;
  for (let axis = 0; axis < 3; axis++) {
    const minimum = boxes[node * 6 + axis]!, maximum = boxes[node * 6 + 3 + axis]!;
    const coordinate = origin[axis]!, reciprocal = inverse[axis]!;
    if (reciprocal === Infinity || reciprocal === -Infinity) {
      if (coordinate < minimum || coordinate > maximum) return Infinity;
      continue;
    }
    const a = (minimum - coordinate) * reciprocal;
    const b = (maximum - coordinate) * reciprocal;
    near = Math.max(near, a < b ? a : b);
    far = Math.min(far, a < b ? b : a);
  }
  return near <= far ? near : Infinity;
}

function inverseDirection(ray: WorldRayV1): readonly number[] {
  return [1 / ray.direction[0], 1 / ray.direction[1], 1 / ray.direction[2]];
}

/** 📦️ Tests the published broad-phase bounds up to the nearest accepted hit. */
export function worldRayMeetsBoundsV1(bounds: Float64Array, ray: WorldRayV1, limit = Infinity): boolean {
  return entry(bounds, 0, ray.origin, inverseDirection(ray), limit) !== Infinity;
}

/** 🎯️ The nearest triangle the ray meets among those `keep` accepts. */
export function raycastWorldSurfaceIndexV1(index: WorldSurfaceIndexV1, ray: WorldRayV1, keep?: (distance: number, triangle: number) => boolean): WorldTriangleHitV1 | null {
  const { boxes, children, starts, counts, items, triangles } = index;
  const inverse = inverseDirection(ray);
  let distance = Infinity, triangle = -1;
  const stack = [0];
  while (stack.length) {
    const node = stack.pop()!;
    if (entry(boxes, node, ray.origin, inverse, distance) === Infinity) continue;
    const first = children[node]!;
    if (first < 0) {
      for (let at = starts[node]!; at < starts[node]! + counts[node]!; at++) {
        const found = worldTriangleDistanceV1(triangles, items[at]!, ray);
        if (found < distance && (!keep || keep(found, items[at]!))) {
          distance = found;
          triangle = items[at]!;
        }
      }
      continue;
    }
    const near = entry(boxes, first, ray.origin, inverse, distance) <= entry(boxes, first + 1, ray.origin, inverse, distance) ? first : first + 1;
    stack.push(near === first ? first + 1 : first, near);
  }
  return triangle < 0 ? null : { triangle, distance };
}

//#region 🔖️Schedule
/** ⏱️ How long one slice of a build holds the page. */
export const WORLD_SURFACE_INDEX_SLICE_MS = 5;

type SurfaceReady = (index: WorldSurfaceIndexV1 | null) => void;

type Held = {
  index: WorldSurfaceIndexV1 | null;
  root: Float64Array | null;
  share: number;
  build: Generator<number, WorldSurfaceIndexV1, void> | null;
  timer: ReturnType<typeof setTimeout> | null;
  passive: boolean;
  readonly consumers: Map<AbortSignal, () => void>;
  readonly waiting: Set<SurfaceReady>;
};

const HELD = new WeakMap<object, { readonly revision: number; readonly held: Held }>();

function settle(held: Held, index: WorldSurfaceIndexV1 | null): void {
  if (held.timer !== null) clearTimeout(held.timer);
  held.timer = null;
  held.build = null;
  held.index = index;
  if (!index) held.root = null;
  held.share = index ? 1 : 0;
  for (const [signal, release] of held.consumers) signal.removeEventListener("abort", release);
  held.consumers.clear();
  for (const ready of held.waiting) ready(index);
}

function advance(held: Held): void {
  held.timer = null;
  const deadline = performance.now() + WORLD_SURFACE_INDEX_SLICE_MS;
  while (held.build && performance.now() < deadline) {
    const build = held.build;
    const step = build.next();
    if (held.build !== build) return;
    if (step.done) return settle(held, step.value);
    held.share = step.value;
  }
  if (held.build) held.timer = setTimeout(advance, 0, held);
}

/** 🗂️ Builds one index per source revision. An owner may retire its wait with a signal; the last owner retires unfinished work. */
export function worldSurfaceIndexV1(key: object, revision: number, triangles: () => WorldTrianglesV1, signal?: AbortSignal): { readonly index: WorldSurfaceIndexV1 | null; readonly root: Float64Array | null; readonly share: number; readonly ready: () => Promise<WorldSurfaceIndexV1 | null> } {
  if (signal?.aborted) return { index: null, root: null, share: 0, ready: async () => null };
  let known = HELD.get(key);
  if (!known || known.revision !== revision) {
    if (known) settle(known.held, null);
    const held: Held = { index: null, root: null, share: 0, build: null, timer: null, passive: false, consumers: new Map(), waiting: new Set() };
    held.build = buildWorldSurfaceIndexV1(triangles(), bounds => { held.root = bounds; });
    HELD.set(key, (known = { revision, held }));
    held.timer = setTimeout(advance, 0, held);
  }
  const { held } = known;
  if (held.build && !signal) held.passive = true;
  if (held.build && signal && !held.consumers.has(signal)) {
    const release = () => {
      held.consumers.delete(signal);
      if (held.passive || held.consumers.size) return;
      if (HELD.get(key)?.held === held) HELD.delete(key);
      settle(held, null);
    };
    held.consumers.set(signal, release);
    signal.addEventListener("abort", release, { once: true });
  }
  return {
    get index() { return held.index; },
    get root() { return held.root; },
    get share() { return held.share; },
    ready: () => {
      if (signal?.aborted || !held.build) return Promise.resolve(signal?.aborted ? null : held.index);
      return new Promise(resolve => {
        const ready: SurfaceReady = index => {
          held.waiting.delete(ready);
          signal?.removeEventListener("abort", cancel);
          resolve(index);
        };
        const cancel = () => ready(null);
        held.waiting.add(ready);
        signal?.addEventListener("abort", cancel, { once: true });
      });
    },
  };
}
//#endregion 🔖️Schedule
