/** 🧊️ Depth ordering of the shapes of one view: which shapes a part that moves behind (or in front of) another really paints under (over).
 *
 * The authored paint order (`z`, then authored position) is the truth at rest and in the default pose: the author drew what hides what. In a pose or at a clip instant a pair of shapes of different bones changes its paint
 * order only when the physical depth along the view direction reverses against the rest pose, by more than {@link DEPTH_TOLERANCE_M}. The depth is the `nearness` of the camera of the view (`../🔭️views`: nearer is higher
 * in the plan, further forward in the front and on the right of the asset, the smaller lateral z, in the elevation) of the nearest point of the shape carried by the 3D frames of its bone (`shapeDepth`), so broad and
 * rotated shapes are ranked by their extent and the lateral position of a bone beside the symmetry plane counts at rest too.
 *
 * Shapes of one bone keep their authored order, unless their bone is turned: the view direction in its rest frame differs by more than {@link TURN_DEG} from that of the rest pose and of the default pose (moving and turning
 * about the view direction change nothing). The authored order says nothing about a turned bone, so every pair of shapes with a volume of their own (`body`, `loft`, `member`, `solid`; a flat shape has no depth of its own and
 * keeps the rules above) with a shape of such a bone is decided by the pose: the faces of the two shapes (`shapeFaces`) are compared
 * point by point where they cover each other, the one that is nearer on the larger part is painted over the other and equal parts keep their authored order. Whatever lies only on the face turned away is hidden by the
 * body in front of it. A stroke (an unfilled shape with an `extruded` solid) has no area of its own: it is read as a line at the nearer end of its sweep and painted over every body it lies on or before, under every body that stands before it. Ground shapes always keep their authored order, and a view without a turned bone is ordered as if this paragraph did not exist.
 *
 * @see ../../🧮️evaluation/🟦️.ts — `shapeDepth`, `restShapeDepth`, `shapeFaces`, `strokeEnds`
 * @see ../🔭️views/🟦️.ts — `CAMERAS`, `nearness`
 */
import type { Asset, PlanarViewpoint, Shape, Slug } from "../../../🧬️schema/🟦️.ts";
import type { EvaluatedShape, EvaluatedState } from "../../🔗️contracts/🟦️.ts";
import { TURN_DEG, restShapeDepth, shapeDepth, shapeFaces, strokeEnds, turnedBone, type ShapeFace } from "../../🧮️evaluation/🟦️.ts";
import { CAMERAS, nearness } from "../🔭️views/🟦️.ts";

/** 📏️ The depth difference in metres below which two shapes count as level and keep their authored order. */
export const DEPTH_TOLERANCE_M = 0.002;

export { TURN_DEG };

const RASTER = 384;
const LEVEL_M = 0.0001;

type Vec3 = readonly [number, number, number];
type Raster = { readonly x0: number; readonly y0: number; readonly w: number; readonly h: number; readonly near: Float64Array };
type Edge = { readonly from: number; readonly to: number; readonly weight: number; readonly kept: boolean };

/** 🧲️ The bones of a view that are turned ({@link turnedBone}). */
function turnedBones(state: EvaluatedState, viewpoint: PlanarViewpoint, bones: ReadonlySet<Slug>): ReadonlySet<Slug> {
  const triple = (v: { readonly x: number; readonly y: number; readonly z: number }): Vec3 => [v.x, v.y, v.z];
  return new Set([...bones].filter((id) => {
    const now = state.bones[id]?.frame;
    return now !== undefined && turnedBone(state.asset, id, { u: triple(now.u), v: triple(now.v), w: triple(now.w) }, viewpoint);
  }));
}

/** 🗜️ The faces of a shape in the cells of the paper plane of a view, the nearness as third coordinate. */
function flattened(faces: readonly ShapeFace[], viewpoint: PlanarViewpoint, step: number): Vec3[][][] {
  const { paperX, paperUp } = CAMERAS[viewpoint];
  const axis = { x: 0, y: 1, z: 2 } as const;
  return faces.map((face) => face.map((ring) => ring.map((p): Vec3 => [(paperX.sign * p[axis[paperX.axis]]) / step, (paperUp.sign * p[axis[paperUp.axis]]) / step, nearness(viewpoint, { x: p[0], y: p[1], z: p[2] })])));
}

/** 📉️ The nearness of a flat face at any point of its area (clamped to its own range), `null` for a face seen edge-on. */
function planeOf(face: readonly (readonly Vec3[])[]): { readonly depthAt: (x: number, y: number) => number; readonly box: readonly [number, number, number, number] } | null {
  let [nx, ny, nz, low, high, left, right, bottom, top] = [0, 0, 0, Infinity, -Infinity, Infinity, -Infinity, Infinity, -Infinity];
  for (const ring of face)
    for (let i = 0; i < ring.length; i++) {
      const [ax, ay, ad] = ring[i]!;
      const [bx, by, bd] = ring[(i + 1) % ring.length]!;
      nx += (ay - by) * (ad + bd);
      ny += (ad - bd) * (ax + bx);
      nz += (ax - bx) * (ay + by);
      [low, high, left, right, bottom, top] = [Math.min(low, ad), Math.max(high, ad), Math.min(left, ax), Math.max(right, ax), Math.min(bottom, ay), Math.max(top, ay)];
    }
  if (Math.abs(nz) < 1e-9) return null;
  const [px, py, pd] = face[0]![0]!;
  return { depthAt: (x, y) => Math.min(Math.max(pd - (nx * (x - px) + ny * (y - py)) / nz, low), high), box: [left, bottom, right, top] };
}

/** ↔️ Where the row at height `y` crosses the edges of a face, sorted: it lies inside between the first and the second, the third and the fourth and so on. */
function crossingsOf(face: readonly (readonly Vec3[])[], y: number): number[] {
  const crossings: number[] = [];
  for (const ring of face)
    for (let i = 0; i < ring.length; i++) {
      const [ax, ay] = ring[i]!;
      const [bx, by] = ring[(i + 1) % ring.length]!;
      if (ay <= y !== by <= y) crossings.push(ax + ((bx - ax) * (y - ay)) / (by - ay));
    }
  return crossings.sort((a, b) => a - b);
}

/** 🏁️ The nearness of the nearest face of a shape at every cell centre of a square grid of side `step` in the paper plane of the view. */
function rasterOf(faces: readonly ShapeFace[], viewpoint: PlanarViewpoint, step: number): Raster {
  const flat = flattened(faces, viewpoint, step);
  let [minX, minY, maxX, maxY] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const face of flat) for (const ring of face) for (const [x, y] of ring) [minX, minY, maxX, maxY] = [Math.min(minX, x), Math.min(minY, y), Math.max(maxX, x), Math.max(maxY, y)];
  if (!(maxX >= minX)) return { x0: 0, y0: 0, w: 0, h: 0, near: new Float64Array(0) };
  const [x0, y0] = [Math.floor(minX), Math.floor(minY)];
  const [w, h] = [Math.ceil(maxX) - x0 + 1, Math.ceil(maxY) - y0 + 1];
  const near = new Float64Array(w * h).fill(-Infinity);
  for (const face of flat) {
    const plane = planeOf(face);
    if (plane === null) continue;
    const [, bottom, , top] = plane.box;
    for (let y = Math.ceil(bottom - 0.5); y + 0.5 <= top; y++) {
      const cy = y + 0.5;
      const crossings = crossingsOf(face, cy);
      for (let k = 0; k + 1 < crossings.length; k += 2)
        for (let x = Math.ceil(crossings[k]! - 0.5); x + 0.5 <= crossings[k + 1]!; x++) {
          const depth = plane.depthAt(x + 0.5, cy);
          const cell = (y - y0) * w + x - x0;
          if (depth > near[cell]!) near[cell] = depth;
        }
    }
  }
  return { x0, y0, w, h, near };
}

/** 🥊️ The cells two rasters share: how many there are and on how many the first or the second is nearer. */
function compare(a: Raster, b: Raster): { readonly shared: number; readonly first: number; readonly second: number } {
  let [shared, first, second] = [0, 0, 0];
  for (let y = Math.max(a.y0, b.y0); y < Math.min(a.y0 + a.h, b.y0 + b.h); y++)
    for (let x = Math.max(a.x0, b.x0); x < Math.min(a.x0 + a.w, b.x0 + b.w); x++) {
      const p = a.near[(y - a.y0) * a.w + x - a.x0]!;
      const q = b.near[(y - b.y0) * b.w + x - b.x0]!;
      if (p === -Infinity || q === -Infinity) continue;
      shared++;
      if (p - q > LEVEL_M) first++;
      else if (q - p > LEVEL_M) second++;
    }
  return { shared, first, second };
}

/** 📍️ The points at which a stroke is compared, about one per cell along its lines: of the two ends of its sweep the nearer one, both when they are level. */
function samplesOf(ends: NonNullable<ReturnType<typeof strokeEnds>>, viewpoint: PlanarViewpoint, step: number): Vec3[] {
  return ends.flatMap((pair) => {
    const lines = flattened(pair.map((line) => [line]), viewpoint, step).map((face) => face[0]!);
    const depths = lines.map((line) => line.reduce((sum, p) => sum + p[2], 0) / line.length);
    return lines
      .filter((_, end) => depths[end]! >= Math.max(...depths) - LEVEL_M)
      .flatMap((line) =>
        line.slice(1).flatMap((b, i) => {
          const a = line[i]!;
          const count = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1])));
          return Array.from({ length: count }, (_, k): Vec3 => {
            const t = (k + 0.5) / count;
            return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
          });
        }),
      );
  });
}

/** 🛝️ How a stroke lies to the surface of a body: on how many of its points that the body covers it lies on or before it (`first`) and behind it (`second`). */
function lying(samples: readonly Vec3[], surface: readonly (readonly (readonly Vec3[])[])[]): { readonly first: number; readonly second: number } {
  const near = samples.map(() => -Infinity);
  for (const face of surface) {
    const plane = planeOf(face);
    if (plane === null) continue;
    const [left, bottom, right, top] = plane.box;
    samples.forEach(([x, y], i) => {
      if (x < left || x > right || y < bottom || y > top) return;
      const crossings = crossingsOf(face, y);
      if (crossings.filter((crossing) => crossing < x).length % 2 === 1) near[i] = Math.max(near[i]!, plane.depthAt(x, y));
    });
  }
  let [first, second] = [0, 0];
  samples.forEach(([, , depth], i) => {
    if (near[i] === -Infinity) return;
    if (near[i]! - depth > LEVEL_M) second++;
    else first++;
  });
  return { first, second };
}

/** 📦️ Whether a shape has a depth of its own: a flat shape has none, the drawing only lends it one. */
const hasVolume = (shape: Shape): boolean => shape.kind === "body" || shape.kind === "loft" || shape.kind === "member" || shape.solid !== undefined;

/** 🗺️ The extent of the drawn rings of a shape in the metres of its view. */
function extentOf(item: EvaluatedShape): readonly [number, number, number, number] {
  let [minX, minY, maxX, maxY] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const ring of item.rings) for (const { x, y } of ring) [minX, minY, maxX, maxY] = [Math.min(minX, x), Math.min(minY, y), Math.max(maxX, x), Math.max(maxY, y)];
  return [minX, minY, maxX, maxY];
}

const depthOf = (state: EvaluatedState, shape: Shape, viewpoint: PlanarViewpoint): { readonly now: number; readonly then: number } | null =>
  shape.role === "ground" || state.bones[shape.bone] === undefined ? null : { now: shapeDepth(state, shape, viewpoint), then: restShapeDepth(state.asset, shape, viewpoint, state.representation, state.styled) };

/** 🚦️ The topological order of the constraints, among the shapes that nothing holds back the lowest authored index first; `undefined` when they close a cycle. */
function sorted(count: number, edges: readonly Edge[]): number[] | undefined {
  const after: number[][] = Array.from({ length: count }, () => []);
  const waiting = new Int32Array(count);
  for (const { from, to } of edges) {
    after[from]!.push(to);
    waiting[to]!++;
  }
  const order: number[] = [];
  while (order.length < count) {
    const pick = waiting.indexOf(0);
    if (pick < 0) return undefined;
    order.push(pick);
    waiting[pick] = -1;
    for (const next of after[pick]!) waiting[next]!--;
  }
  return order;
}

/** 🗳️ The constraints that can hold together: taken one by one, those of shapes without a turned bone that cover each other first, then by the number of cells they decide and last, in authored order, those of pairs the pose does not decide; one that would close a cycle is dropped. A weak constraint therefore never reorders what a strong one decides, from frame to frame either. */
function acyclic(count: number, edges: readonly Edge[]): Edge[] {
  const words = (count + 31) >> 5;
  const reach = new Uint32Array(count * words);
  const reaches = (from: number, to: number): boolean => (reach[from * words + (to >> 5)]! & (1 << (to & 31))) !== 0;
  return [...edges]
    .sort((a, b) => Number(b.kept) - Number(a.kept) || b.weight - a.weight || a.from - b.from || a.to - b.to)
    .filter(({ from, to }) => {
      if (reaches(to, from)) return false;
      if (reaches(from, to)) return true;
      for (let before = 0; before < count; before++) {
        if (before !== from && !reaches(before, from)) continue;
        for (let word = 0; word < words; word++) reach[before * words + word]! |= reach[to * words + word]!;
        reach[before * words + (to >> 5)]! |= 1 << (to & 31);
      }
      return true;
    });
}

/** 🎨️ The indices of `items` in paint order, farthest first: the authored order of `items` with every pair that reversed its depth against the rest pose painted the other way round, and every pair with a turned bone ordered by the depth of the pose.
 * Constraint cycles (three shapes that each hide the next) are broken deterministically, so equal inputs give equal orders: without a turned bone the unpainted shape with the lowest authored index is painted next, with one the weakest constraint of the cycle gives way ({@link acyclic}). */
export function depthOrder(state: EvaluatedState, viewpoint: PlanarViewpoint, items: readonly EvaluatedShape[]): number[] {
  const identity = items.map((_, index) => index);
  const depths = items.map(({ shape }) => depthOf(state, shape, viewpoint));
  const bones = turnedBones(state, viewpoint, new Set(items.flatMap(({ shape }, index) => (depths[index] === null ? [] : [shape.bone]))));
  const turned = bones.size > 0;
  const extents = turned ? items.map(extentOf) : [];
  const spans = [0, 1].map((k) => Math.max(...extents.map((e) => e[k + 2]!).filter(Number.isFinite)) - Math.min(...extents.map((e) => e[k]!).filter(Number.isFinite)));
  const step = turned ? Math.max(...spans, 1e-6) / RASTER : 1;
  const rasters: (Raster | undefined)[] = [];
  const raster = (index: number): Raster => (rasters[index] ??= rasterOf(shapeFaces(state, items[index]!.shape, viewpoint), viewpoint, step));
  const covering = (i: number, j: number): ReturnType<typeof compare> => {
    const [a, b] = [extents[i]!, extents[j]!];
    return Math.min(a[2], b[2]) > Math.max(a[0], b[0]) && Math.min(a[3], b[3]) > Math.max(a[1], b[1]) ? compare(raster(i), raster(j)) : { shared: 0, first: 0, second: 0 };
  };
  const strokes: (Vec3[] | null | undefined)[] = [];
  const stroke = (index: number): Vec3[] | null => {
    if (strokes[index] === undefined) {
      const ends = strokeEnds(state, items[index]!.shape);
      strokes[index] = ends === null ? null : samplesOf(ends, viewpoint, step);
    }
    return strokes[index]!;
  };
  const surfaces: Vec3[][][][] = [];
  const surface = (index: number): Vec3[][][] => (surfaces[index] ??= flattened(shapeFaces(state, items[index]!.shape, viewpoint), viewpoint, step));
  const sides = (i: number, j: number): { readonly first: number; readonly second: number } => {
    const [a, b] = [stroke(i), stroke(j)];
    if (a !== null && b === null) return lying(a, surface(j));
    if (a === null && b !== null) {
      const { first, second } = lying(b, surface(i));
      return { first: second, second: first };
    }
    return covering(i, j);
  };
  const edges: Edge[] = [];
  let changed = false;
  for (let i = 0; i < items.length; i++)
    for (let j = i + 1; j < items.length; j++) {
      const a = depths[i];
      const b = depths[j];
      if (a !== null && b !== null && (bones.has(items[i]!.shape.bone) || bones.has(items[j]!.shape.bone)) && hasVolume(items[i]!.shape) && hasVolume(items[j]!.shape)) {
        const { first, second } = sides(i, j);
        const clear = Math.abs(first - second) * 3 > first + second;
        const reversed = clear && first > second;
        if (reversed) changed = true;
        edges.push({ from: reversed ? j : i, to: reversed ? i : j, weight: clear ? Math.abs(first - second) : 0, kept: false });
        continue;
      }
      const flip = a !== null && b !== null && items[i]!.shape.bone !== items[j]!.shape.bone && a.now - b.now > DEPTH_TOLERANCE_M && a.then - b.then <= DEPTH_TOLERANCE_M;
      if (flip) changed = true;
      const weight = turned ? covering(i, j).shared : 1;
      edges.push({ from: flip ? j : i, to: flip ? i : j, weight, kept: weight > 0 });
    }
  if (!changed) return identity;
  const order = sorted(items.length, edges);
  if (order !== undefined) return order;
  if (turned) return sorted(items.length, acyclic(items.length, edges))!;
  const after: number[][] = identity.map(() => []);
  for (const { from, to } of edges) after[from]!.push(to);
  const waiting = identity.map(() => 0);
  for (const targets of after) for (const target of targets) waiting[target]!++;
  const done = new Set<number>();
  const broken: number[] = [];
  while (broken.length < items.length) {
    let pick = identity.find((index) => !done.has(index) && waiting[index] === 0);
    pick ??= identity.find((index) => !done.has(index))!;
    done.add(pick);
    broken.push(pick);
    for (const target of after[pick]!) waiting[target]!--;
  }
  return broken;
}
