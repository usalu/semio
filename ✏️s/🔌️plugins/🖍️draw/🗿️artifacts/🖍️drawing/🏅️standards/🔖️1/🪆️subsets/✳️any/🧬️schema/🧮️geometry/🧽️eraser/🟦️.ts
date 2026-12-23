/** 🧽️ Erasing along a trail, the twin of the Rust module. */
import type { PathSegment } from "@semio-tech/framework/2d";

type Point = [number, number];

const PROBE_CAPACITY = 256;

const mix = (a: Point, b: Point, t: number): Point => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];

function blossom(controls: Point[], parameters: number[]): Point {
  const points = [...controls];
  parameters.forEach((t, level) => {
    for (let index = 0; index < points.length - 1 - level; index++) points[index] = mix(points[index]!, points[index + 1]!, t);
  });
  return points[0]!;
}

function part(controls: Point[], from: number, to: number): Point[] {
  const degree = controls.length - 1;
  return Array.from({ length: degree + 1 }, (_, index) => blossom(controls, Array.from({ length: degree }, (_, slot) => slot < degree - index ? from : to)));
}

/** 📏️ The distance of `point` to the trail polyline. */
export function trailDistance(point: Point, trail: Point[]): number {
  if (trail.length === 1) return Math.hypot(point[0] - trail[0]![0], point[1] - trail[0]![1]);
  let best = Number.POSITIVE_INFINITY;
  for (let index = 1; index < trail.length; index++) {
    const from = trail[index - 1]!, to = trail[index]!;
    const edge: Point = [to[0] - from[0], to[1] - from[1]], offset: Point = [point[0] - from[0], point[1] - from[1]];
    const length = edge[0] * edge[0] + edge[1] * edge[1];
    const at = length > 0 ? Math.min(1, Math.max(0, (offset[0] * edge[0] + offset[1] * edge[1]) / length)) : 0;
    best = Math.min(best, Math.hypot(offset[0] - edge[0] * at, offset[1] - edge[1] * at));
  }
  return best;
}

const overlaps = (edge: Point[], hull: Point[], radius: number) => [0, 1].every(axis => Math.min(...edge.map(point => point[axis]!)) <= Math.max(...hull.map(point => point[axis]!)) + radius && Math.max(...edge.map(point => point[axis]!)) >= Math.min(...hull.map(point => point[axis]!)) - radius);

function kept(controls: Point[], trail: Point[], radius: number): [number, number][] {
  const near = Array.from({ length: Math.max(1, trail.length - 1) }, (_, index) => [trail[index]!, trail[Math.min(index + 1, trail.length - 1)]!]).filter(edge => overlaps(edge, controls, radius));
  if (near.length === 0) return [[0, 1]];
  let span = 0;
  for (let index = 1; index < controls.length; index++) span += Math.hypot(controls[index]![0] - controls[index - 1]![0], controls[index]![1] - controls[index - 1]![1]);
  const probes = Math.min(PROBE_CAPACITY, Math.max(8, Math.ceil(span / radius * 4)));
  const erased = (t: number) => near.some(edge => trailDistance(blossom(controls, Array(controls.length - 1).fill(t)), edge) < radius);
  const runs: [number, number][] = [];
  let open: number | null = erased(0) ? null : 0, previous = 0;
  for (let probe = 1; probe <= probes; probe++) {
    const t = probe / probes;
    if (erased(t) !== (open === null)) {
      let low = previous, high = t;
      for (let step = 0; step < 32; step++) {
        const middle = (low + high) / 2;
        if (erased(middle) === (open === null)) low = middle;
        else high = middle;
      }
      if (open === null) open = high;
      else { runs.push([open, low]); open = null; }
    }
    previous = t;
  }
  if (open !== null) runs.push([open, 1]);
  return runs;
}

const segment = (points: Point[]): PathSegment => points.length === 2 ? { kind: "line", to: points[1]! } : points.length === 3 ? { kind: "quad", ctrl: points[1]!, to: points[2]! } : { kind: "cubic", ctrl1: points[1]!, ctrl2: points[2]!, to: points[3]! };

/** 🧽️ Erases the band of `radius` around `trail`; `null` when the trail touches nothing. */
export function eraseContours(segments: PathSegment[], trail: Point[], radius: number): PathSegment[] | null {
  if (trail.length === 0 || !(radius > 0)) return null;
  const contours: PathSegment[][] = [];
  for (const item of segments) {
    if (item.kind === "move" || contours.length === 0) contours.push([]);
    contours[contours.length - 1]!.push(item);
  }
  const output: PathSegment[] = [];
  let touched = false;
  for (const contour of contours) {
    const head = contour[0]!;
    if (head.kind !== "move") { output.push(...contour); continue; }
    const start = head.to as Point;
    let at = start, joined = false, cut = false, closed = false;
    const pieces: PathSegment[][] = [];
    for (const item of contour.slice(1)) {
      let controls: Point[];
      if (item.kind === "quad") controls = [at, item.ctrl as Point, item.to as Point];
      else if (item.kind === "cubic") controls = [at, item.ctrl1 as Point, item.ctrl2 as Point, item.to as Point];
      else if (item.kind === "close") { closed = true; controls = [at, start]; }
      else if (item.kind === "move") continue;
      else controls = [at, item.to as Point];
      at = controls[controls.length - 1]!;
      const runs = kept(controls, trail, radius);
      cut ||= !(runs.length === 1 && runs[0]![0] === 0 && runs[0]![1] === 1);
      for (const [from, to] of runs) {
        const piece = part(controls, from, to);
        if (!(joined && from === 0)) pieces.push([{ kind: "move", to: piece[0]! }]);
        pieces[pieces.length - 1]!.push(segment(piece));
        joined = to === 1;
      }
      if (runs.length === 0 || runs[runs.length - 1]![1] < 1) joined = false;
    }
    if (!cut) { output.push(...contour); continue; }
    touched = true;
    const first = pieces[0]?.[0];
    if (closed && joined && pieces.length > 1 && first?.kind === "move" && first.to[0] === start[0] && first.to[1] === start[1]) pieces[pieces.length - 1]!.push(...pieces.shift()!.slice(1));
    output.push(...pieces.flat());
  }
  return touched ? output : null;
}
