/**
 * 🧩️ Unites the cut faces of touching or overlapping bodies, see https://en.wikipedia.org/wiki/Boolean_operations_on_polygons;
 * the TypeScript twin of the projection crate's `union` module.
 *
 * Corners of different bodies that lie within the section tolerance become one, then the arrangement of all contours is
 * labelled and only borders between covered and open areas remain. Corners of the input keep their exact position.
 */
import { Regions } from "../🗺️fill-regions/🟦️.ts";
import { straightened, type SectionBody, type SectionFrame, type SectionPoint } from "../✂️section-cut/🟦️.ts";

/** 🏝️ One connected area; the first loop is its outline, further loops are holes. */
export type SectionRegion = SectionPoint[][];

type Face = Pick<SectionBody, "loops" | "triangles">;

/** 📏️ Section tolerances per unit of the snap grid, and grid units per pixel of the region kernel. */
const UNIT = 2;
const SCALE = 1024;
const WELD_SQUARED = 4;
const BUDGET = 1024;

/** 🫂️ Groups faces of equal keys whose boxes in the plane touch; groups and their members ascend. */
export function* touchingSections(frame: SectionFrame, tolerance: number, faces: readonly Face[], keys: readonly string[]): Generator<void, number[][]> {
  const reach = UNIT * tolerance;
  const boxes: { index: number; low: [number, number]; high: [number, number] }[] = [];
  for (const [index, { loops }] of faces.entries()) {
    if (index % BUDGET === BUDGET - 1) yield;
    const low: [number, number] = [Infinity, Infinity], high: [number, number] = [-Infinity, -Infinity];
    for (const loop of loops) for (const point of loop) for (const axis of [0, 1] as const) {
      const value = along(point, axis === 0 ? frame.u : frame.v);
      low[axis] = Math.min(low[axis], value - reach);
      high[axis] = Math.max(high[axis], value + reach);
    }
    boxes.push({ index, low, high });
  }
  const parents = faces.map((_, index) => index);
  const root = (index: number) => {
    while (parents[index] !== index) index = parents[index] = parents[parents[index]!]!;
    return index;
  };
  const active = new Map<string, typeof boxes>();
  for (const [done, box] of boxes.filter(({ low, high }) => low[0] <= high[0]).sort((a, b) => a.low[0] - b.low[0] || a.index - b.index).entries()) {
    if (done % 64 === 63) yield;
    const key = keys[box.index]!;
    const open = (active.get(key) ?? []).filter(({ high }) => high[0] >= box.low[0]);
    for (const { index, low, high } of open) {
      if (low[1] > box.high[1] || high[1] < box.low[1]) continue;
      const a = root(index), b = root(box.index);
      parents[Math.max(a, b)] = Math.min(a, b);
    }
    open.push(box);
    active.set(key, open);
  }
  const groups = new Map<number, number[]>();
  for (let index = 0; index < faces.length; index++) {
    const first = root(index), group = groups.get(first);
    if (group) group.push(index);
    else groups.set(first, [index]);
  }
  return [...groups.values()];
}

/** 🤝️ The areas that at least one of the faces covers; the area of a face is the even-odd area of its loops. */
export function* uniteSections(frame: SectionFrame, tolerance: number, faces: readonly Face[]): Generator<void, SectionRegion[]> {
  const unit = UNIT * tolerance;
  const corners: SectionPoint[] = faces.flatMap(({ loops }) => loops.flat());
  if (!corners.length) return [];
  const low = [Infinity, Infinity], high = [-Infinity, -Infinity];
  for (const corner of corners) for (const [axis, direction] of [frame.u, frame.v].entries()) {
    const value = along(corner, direction);
    low[axis] = Math.min(low[axis]!, value);
    high[axis] = Math.max(high[axis]!, value);
  }
  const middle = [(low[0]! + high[0]!) / 2, (low[1]! + high[1]!) / 2] as const;
  const snap = (point: SectionPoint, axis: 0 | 1) => Math.floor((along(point, axis === 0 ? frame.u : frame.v) - middle[axis]) / unit + 0.5);
  yield;
  const grid = corners.map((point) => [snap(point, 0), snap(point, 1)] as const);
  const order = corners.map((_, index) => index).sort((a, b) => grid[a]![0] - grid[b]![0] || grid[a]![1] - grid[b]![1] || compare(corners[a]!, corners[b]!));
  const cells = new Map<string, number[]>(), kept = new Map<string, SectionPoint>();
  const welded = new Int32Array(corners.length);
  for (const [done, index] of order.entries()) {
    if (done % BUDGET === BUDGET - 1) yield;
    const [x, y] = grid[index]!;
    let found: number | undefined;
    for (let column = (x - 2) >> 2; column <= (x + 2) >> 2; column++) for (let row = (y - 2) >> 2; row <= (y + 2) >> 2; row++) {
      for (const known of cells.get(`${column},${row}`) ?? []) {
        if ((found === undefined || known < found) && (grid[order[known]!]![0] - x) ** 2 + (grid[order[known]!]![1] - y) ** 2 <= WELD_SQUARED) found = known;
      }
    }
    if (found === undefined) {
      found = done;
      const cell = `${x >> 2},${y >> 2}`, members = cells.get(cell);
      if (members) members.push(done);
      else cells.set(cell, [done]);
      kept.set(`${x},${y}`, corners[index]!);
    }
    welded[index] = order[found]!;
  }
  const size = [0, 1].map((axis) => Math.ceil(((high[axis]! - low[axis]!) / 2 / unit + 4) / (SCALE / 2)));
  const regions = new Regions(size[0]!, size[1]!);
  const pixel = ([x, y]: readonly [number, number]) => [x / SCALE, y / SCALE] as const;
  let first = 0, work = 0;
  for (const { loops, triangles } of faces) {
    for (const loop of loops) {
      for (let index = 0; index < loop.length; index++) {
        if (++work % BUDGET === 0) yield;
        regions.addBoundary([pixel(grid[welded[first + index]!]!), pixel(grid[welded[first + ((index + 1) % loop.length)]!]!)], true);
      }
      first += loop.length;
    }
    for (const triangle of triangles) {
      if (++work % BUDGET === 0) yield;
      const [a, b, c] = triangle.map((point) => [...pixel([snap(point, 0), snap(point, 1)]), 0] as const);
      regions.addSurface([a!, b!, c!], 0);
    }
  }
  for (;;) {
    yield;
    const step = regions.step();
    if (step.state === "pending") continue;
    const world = ([x, y]: readonly [number, number]): SectionPoint => kept.get(`${x * SCALE},${y * SCALE}`) ?? raised(frame, middle[0] + x * SCALE * unit, middle[1] + y * SCALE * unit);
    return step.regions.flatMap(({ loops }) => {
      const wide = loops.filter((loop) => !sliver(loop)).map((loop) => straightened(loop.map(world), 2 * unit)).filter((loop) => loop.length > 2);
      return sliver(loops[0]!) || !wide.length ? [] : [wide];
    });
  }
}

const along = (point: SectionPoint, direction: SectionPoint) => point[0] * direction[0] + point[1] * direction[1] + point[2] * direction[2];
const compare = (a: SectionPoint, b: SectionPoint) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2];

/** 📌️ The point of the plane at two coordinates of its basis. */
function raised({ u, v, normal, height }: SectionFrame, x: number, y: number): SectionPoint {
  return [u[0] * x + v[0] * y + normal[0] * height, u[1] * x + v[1] * y + normal[1] * height, u[2] * x + v[2] * y + normal[2] * height];
}

/** 🪡️ Whether a loop is nowhere wider than the welding distance on average: the seam of two contours, not an area. */
function sliver(loop: readonly (readonly [number, number])[]): boolean {
  let area = 0, length = 0;
  for (let index = 0; index < loop.length; index++) {
    const a = loop[index]!, b = loop[(index + 1) % loop.length]!;
    area += (a[0] - loop[0]![0]) * (b[1] - loop[0]![1]) - (a[1] - loop[0]![1]) * (b[0] - loop[0]![0]);
    length += Math.hypot(b[0] - a[0], b[1] - a[1]);
  }
  return Math.abs(area) * SCALE <= 2 * length;
}
