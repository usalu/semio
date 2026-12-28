/** 🌀️ The curvature tool: a smooth cubic path through every clicked point by Hobby's method (METAFONT, tension 1, curl 1); twin of the Rust module. https://doi.org/10.1007/BF02187690 */
import { type PathGeometrySegment } from "../../🟦️.ts";

type Point = [number, number];
/** 📍️ One clicked point; a corner lets the curve break there. */
export interface CurvaturePoint { readonly point: Point; readonly corner: boolean }
/** 👻️ The path of a draft and the index of the segment that ends at the pointer. */
export interface CurvatureDraft { readonly segments: PathGeometrySegment[]; readonly pointer: number | null }

/** 🔢️ Most points of one draft; further ones are ignored. */
export const CURVATURE_CAPACITY = 256;
const COINCIDENT = 1e-9;
const STRAIGHT = 1e-9;
const MAXIMUM_VELOCITY = 4;

type Row = [below: number, diagonal: number, above: number, right: number];
type Angles = [departure: number, arrival: number];

const distance = (a: Point, b: Point): number => Math.hypot(a[0] - b[0], a[1] - b[1]);
const difference = (to: Point, from: Point): Point => [to[0] - from[0], to[1] - from[1]];
const turned = ([x, y]: Point, angle: number): Point => [x * Math.cos(angle) - y * Math.sin(angle), x * Math.sin(angle) + y * Math.cos(angle)];

function turn(before: Point, here: Point, after: Point): number {
  const a = difference(here, before), b = difference(after, here);
  const cross = a[0] * b[1] - a[1] * b[0], dot = a[0] * b[0] + a[1] * b[1];
  return cross === 0 && dot < 0 ? Math.PI : Math.atan2(cross, dot);
}

function cleaned(points: readonly CurvaturePoint[], closed: boolean): CurvaturePoint[] {
  const kept: CurvaturePoint[] = [];
  for (const next of points.slice(0, CURVATURE_CAPACITY).filter((next) => next.point.every(Number.isFinite))) {
    const last = kept.at(-1);
    if (last && distance(last.point, next.point) <= COINCIDENT) kept[kept.length - 1] = { point: last.point, corner: last.corner || next.corner };
    else kept.push(next);
  }
  while (closed && kept.length > 1 && distance(kept[0]!.point, kept.at(-1)!.point) <= COINCIDENT) {
    const last = kept.pop()!;
    kept[0] = { point: kept[0]!.point, corner: kept[0]!.corner || last.corner };
  }
  return kept;
}

function tridiagonal(rows: readonly Row[]): number[] {
  const upper: number[] = [], solution: number[] = [];
  let carriedUpper = 0, carried = 0;
  rows.forEach(([below, diagonal, above, right], at) => {
    const lower = at === 0 ? 0 : below, pivot = diagonal - lower * carriedUpper;
    carriedUpper = above / pivot;
    carried = (right - lower * carried) / pivot;
    upper.push(carriedUpper);
    solution.push(carried);
  });
  for (let at = rows.length - 2; at >= 0; at -= 1) solution[at] = solution[at]! - upper[at]! * solution[at + 1]!;
  return solution;
}

function openAngles(run: readonly Point[]): Angles[] {
  const chords = run.length - 1;
  if (chords === 1) return [[0, 0]];
  const length = run.slice(1).map((point, at) => distance(run[at]!, point));
  const psi = run.map((point, at) => (at === 0 || at === chords ? 0 : turn(run[at - 1]!, point, run[at + 1]!)));
  const rows: Row[] = [[0, 1, 1, -psi[1]!]];
  for (let at = 1; at < chords; at += 1) {
    const below = 1 / length[at - 1]!, above = 1 / length[at]!, right = -2 * psi[at]! * below - psi[at + 1]! * above;
    rows.push(at === chords - 1 ? [below, 2 * below + above, 0, right] : [below, 2 * (below + above), above, right]);
  }
  const theta = tridiagonal(rows);
  return Array.from({ length: chords }, (_, at): Angles => [theta[at]!, at === chords - 1 ? theta[at]! : -psi[at + 1]! - theta[at + 1]!]);
}

function closedAngles(run: readonly Point[]): Angles[] {
  const count = run.length;
  if (count === 2) return [[-Math.PI / 2, -Math.PI / 2], [-Math.PI / 2, -Math.PI / 2]];
  const length = run.map((point, at) => distance(point, run[(at + 1) % count]!));
  const psi = run.map((point, at) => turn(run[(at + count - 1) % count]!, point, run[(at + 1) % count]!));
  const rows = run.map((_, at): Row => {
    const below = 1 / length[(at + count - 1) % count]!, above = 1 / length[at]!;
    return [below, 2 * (below + above), above, -2 * psi[at]! * below - psi[(at + 1) % count]! * above];
  });
  const top = rows[0]![0], bottom = rows[count - 1]![2], gamma = -rows[0]![1];
  rows[0]![1] -= gamma;
  rows[count - 1]![1] -= (bottom * top) / gamma;
  rows[count - 1]![2] = 0;
  const plain = tridiagonal(rows);
  const correction = tridiagonal(rows.map(([below, diagonal, above], at): Row => [below, diagonal, above, at === 0 ? gamma : at === count - 1 ? bottom : 0]));
  const factor = (plain[0]! + (top * plain[count - 1]!) / gamma) / (1 + correction[0]! + (top * correction[count - 1]!) / gamma);
  const theta = plain.map((value, at) => value - factor * correction[at]!);
  return theta.map((value, at): Angles => [value, -psi[(at + 1) % count]! - theta[(at + 1) % count]!]);
}

function velocity(theta: number, phi: number): number {
  const st = Math.sin(theta), ct = Math.cos(theta), sp = Math.sin(phi), cp = Math.cos(phi), root = Math.sqrt(5);
  const numerator = 2 + Math.SQRT2 * (st - sp / 16) * (sp - st / 16) * (ct - cp);
  const denominator = 3 * (1 + 0.5 * (root - 1) * ct + 0.5 * (3 - root) * cp);
  return denominator <= 1e-9 ? MAXIMUM_VELOCITY : Math.min(MAXIMUM_VELOCITY, Math.max(0, numerator / denominator));
}

function segment(from: Point, to: Point, [theta, phi]: Angles): PathGeometrySegment {
  if (Math.abs(theta) <= STRAIGHT && Math.abs(phi) <= STRAIGHT) return { kind: "line", to };
  const chord = difference(to, from), out = turned(chord, theta), back = turned(chord, -phi);
  const first = velocity(theta, phi), second = velocity(phi, theta);
  return { kind: "cubic", ctrl1: [from[0] + out[0] * first, from[1] + out[1] * first], ctrl2: [to[0] - back[0] * second, to[1] - back[1] * second], to };
}

function path(points: readonly CurvaturePoint[], closed: boolean): PathGeometrySegment[] {
  const count = points.length;
  if (count === 0) return [];
  const segments: PathGeometrySegment[] = [{ kind: "move", to: points[0]!.point }];
  if (count < 2) return segments;
  const chords = closed ? count : count - 1;
  const breaks = points.flatMap((point, at) => (point.corner || (!closed && (at === 0 || at === count - 1)) ? [at] : []));
  let angles: Angles[] = new Array<Angles>(chords);
  if (breaks.length === 0) angles = closedAngles(points.map((point) => point.point));
  else {
    const runs = closed ? breaks.length : breaks.length - 1;
    for (let at = 0; at < runs; at += 1) {
      const start = breaks[at]!, end = breaks[(at + 1) % breaks.length]!, span = ((end + count - start - 1) % count) + 1;
      openAngles(Array.from({ length: span + 1 }, (_, step) => points[(start + step) % count]!.point)).forEach((pair, step) => (angles[(start + step) % count] = pair));
    }
  }
  for (let at = 0; at < chords; at += 1) segments.push(segment(points[at]!.point, points[(at + 1) % count]!.point, angles[at]!));
  if (closed) segments.push({ kind: "close" });
  return segments;
}

/** 🌀️ The path through `points`: empty without a point, a `move` alone for one, lines where a run is straight. */
export const curvaturePath = (points: readonly CurvaturePoint[], closed: boolean): PathGeometrySegment[] => path(cleaned(points, closed), closed);

/** 👻️ The path as it would be with a smooth point at `pointer`; no pointer segment when it adds nothing. */
export function curvaturePreview(points: readonly CurvaturePoint[], pointer: Point | null, closed: boolean): CurvatureDraft {
  const before = cleaned(points, closed).length;
  const kept = cleaned(pointer ? [...points, { point: pointer, corner: false }] : points, closed);
  return { segments: path(kept, closed), pointer: before > 0 && kept.length > before ? kept.length - 1 : null };
}

/** 🎯️ The nearest draft point within `tolerance`, the later one on a tie. */
export function curvatureHit(points: readonly CurvaturePoint[], at: Point, tolerance: number): number | null {
  let best: number | null = null, nearest = tolerance;
  points.slice(0, CURVATURE_CAPACITY).forEach((next, index) => {
    const away = distance(next.point, at);
    if (away <= nearest) { nearest = away; best = index; }
  });
  return best;
}
