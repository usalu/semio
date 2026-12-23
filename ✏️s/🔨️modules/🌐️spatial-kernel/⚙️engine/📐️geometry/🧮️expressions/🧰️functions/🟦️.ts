/** 🧰️ The closed, pure and total function set of the interaction expression language: a bad operand gives `null`, never a throw. */

import { bsplinePoints, interpolatedPoints } from "./🌀️splines/🟦️.ts";

type Point = readonly [number, number, number];

/** 🔢️ A finite number, or `null`. */
export function finiteOrNull(value: unknown): number | null {
  return typeof value === "number" && Number.isFinite(value) ? value : null;
}

/** 📍️ A triple of finite numbers, or `null`. */
export function vec3OrNull(value: unknown): [number, number, number] | null {
  if (!Array.isArray(value) || value.length !== 3) return null;
  return value.every((n) => typeof n === "number" && Number.isFinite(n)) ? (value.slice() as [number, number, number]) : null;
}

/** 📍️ A list of triples of finite numbers, or `null` when any entry is not one. */
export function pointListOrNull(value: unknown): [number, number, number][] | null {
  if (!Array.isArray(value)) return null;
  const out: [number, number, number][] = [];
  for (const entry of value) {
    const point = vec3OrNull(entry);
    if (!point) return null;
    out.push(point);
  }
  return out;
}

const add = (a: Point, b: Point): [number, number, number] => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: Point, b: Point): [number, number, number] => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const scale = (a: Point, s: number): [number, number, number] => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: Point, b: Point): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: Point, b: Point): [number, number, number] => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const length = (a: Point): number => Math.hypot(a[0], a[1], a[2]);
const roundHalfAway = (value: number): number => Math.sign(value) * Math.round(Math.abs(value));

/** 📏️ Position of the point on segment `a`-`b` closest to `p`, as a fraction clamped to 0..1. */
export function segmentParameter(p: Point, a: Point, b: Point): number {
  const direction = sub(b, a);
  const squared = dot(direction, direction);
  return squared === 0 ? 0 : Math.min(1, Math.max(0, dot(sub(p, a), direction) / squared));
}

/** 📐️ Area, perimeter and centroid of a closed polygon given in plan; a polygon of zero area has no centroid. */
export function polygonMeasures(points: readonly Point[]): { readonly area: number; readonly perimeter: number; readonly centroid: [number, number, number] | null } {
  let twice = 0;
  let cx = 0;
  let cy = 0;
  let z = 0;
  let perimeter = 0;
  const count = points.length;
  for (let i = 0; i < count; i++) {
    const a = points[i]!;
    const b = points[(i + 1) % count]!;
    const weight = a[0] * b[1] - b[0] * a[1];
    twice += weight;
    cx += (a[0] + b[0]) * weight;
    cy += (a[1] + b[1]) * weight;
    z += a[2];
    perimeter += length(sub(b, a));
  }
  return { area: Math.abs(twice) / 2, perimeter, centroid: Math.abs(twice) <= 1e-12 ? null : [cx / (3 * twice), cy / (3 * twice), z / count] };
}

const MERGE = 1e-6;
const FLATNESS = 1e-4;

/** 🧭️ Twice the vector area of a ring, by the right hand along its order. */
function areaVector(points: readonly Point[]): [number, number, number] {
  let total: [number, number, number] = [0, 0, 0];
  for (let i = 1; i < points.length - 1; i++) total = add(total, cross(sub(points[i]!, points[0]!), sub(points[i + 1]!, points[0]!)));
  return total;
}

/** 🚧️ Why a ring encloses no plane area: `nonPlanar`, `selfIntersecting`, or empty when sound or degenerate. */
export function polygonDefect(points: readonly Point[]): "" | "nonPlanar" | "selfIntersecting" {
  const ring = points.filter((point, i) => length(sub(point, points[(i + points.length - 1) % points.length]!)) > MERGE);
  if (ring.length < 3) return "";
  const longest = (vectors: readonly [number, number, number][]): [number, number, number] => vectors.reduce((best, next) => (length(next) > length(best) ? next : best));
  let normal = areaVector(ring);
  if (length(normal) <= 1e-9) {
    const arm = longest(ring.map((point) => sub(point, ring[0]!)));
    normal = longest(ring.map((point) => cross(arm, sub(point, ring[0]!))));
  }
  if (length(normal) <= 1e-9) return "";
  const unit = scale(normal, 1 / length(normal));
  const centre = scale(ring.reduce<Point>((sum, point) => add(sum, point), [0, 0, 0]), 1 / ring.length);
  if (ring.some((point) => Math.abs(dot(sub(point, centre), unit)) > FLATNESS)) return "nonPlanar";
  const drop = [0, 1, 2].reduce((best, i) => (Math.abs(unit[i]!) > Math.abs(unit[best]!) ? i : best), 0);
  const flat = ring.map((point) => point.filter((_, i) => i !== drop) as [number, number]);
  const side = (p: readonly number[], q: readonly number[], r: readonly number[]): number => (q[0]! - p[0]!) * (r[1]! - p[1]!) - (q[1]! - p[1]!) * (r[0]! - p[0]!);
  const n = flat.length;
  for (let i = 0; i < n; i++) {
    for (let j = i + 2; j < n - (i === 0 ? 1 : 0); j++) {
      const [a, b, c, d] = [flat[i]!, flat[(i + 1) % n]!, flat[j]!, flat[(j + 1) % n]!];
      if (side(a, b, c) * side(a, b, d) < -1e-18 && side(c, d, a) * side(c, d, b) < -1e-18) return "selfIntersecting";
    }
  }
  return "";
}

/** 📐️ Area in the ring's own plane and its unit normal; `null` with a defect, the normal also without area. */
export function planarArea(points: readonly Point[]): { readonly area: number; readonly normal: [number, number, number] | null } | null {
  if (polygonDefect(points) !== "") return null;
  const doubled = areaVector(points);
  const size = length(doubled);
  return { area: size / 2, normal: size <= MERGE * MERGE ? null : scale(doubled, 1 / size) };
}

const polygon = (measure: "perimeter" | "centroid"): FunctionDef => def(["p"], (points: Point[]) => (points.length < 3 ? null : polygonMeasures(points)[measure]));

/** 🕳️ A rectangular hole of a host element: its run along the host's axis and its height range. */
export interface Opening {
  readonly from: number;
  readonly to: number;
  readonly sill: number;
  readonly head: number;
}

/** 🕳️ Whether `value` has all four sides of an opening as finite numbers. */
export function isOpening(value: unknown): value is Opening {
  const row = value as Partial<Record<keyof Opening, unknown>> | null;
  return !!row && [row.from, row.to, row.sill, row.head].every((side) => finiteOrNull(side) !== null);
}

/** 🚧️ Whether two openings share more than 1e-6 on both axes; touching edges do not count. */
export function openingsOverlap(a: unknown, b: Opening): boolean {
  const row = a as Partial<Opening> | null;
  if (!isOpening(row)) return false;
  return Math.min(row.to, b.to) - Math.max(row.from, b.from) > 1e-6 && Math.min(row.head, b.head) - Math.max(row.sill, b.sill) > 1e-6;
}

/** 🆓️ The ascending run starts at which a run of `width` fits on a host of `length` beside the openings that share its height range. */
function freeIntervals(openings: readonly Opening[], length: number, width: number, sill: number, head: number): readonly (readonly [number, number])[] {
  if (width > length + 1e-6) return [];
  const end = Math.max(0, length - width);
  const blocked = openings
    .filter((o) => Math.min(head, o.head) - Math.max(sill, o.sill) > 1e-6)
    .map((o) => [o.from - width, o.to] as const)
    .sort((a, b) => a[0] - b[0]);
  const out: [number, number][] = [];
  let cursor = 0;
  const keep = (until: number): void => {
    const low = Math.min(cursor, end);
    if (cursor <= end + 1e-6 && until >= cursor - 1e-6) out.push([low, Math.max(low, Math.min(until, end))]);
  };
  for (const [from, to] of blocked) {
    keep(from);
    cursor = Math.max(cursor, to);
  }
  keep(Number.POSITIVE_INFINITY);
  return out;
}

/** 🎯️ The interval closest to `value`, ties to the lower one; `null` without any or with a malformed one. */
function nearestInterval(intervals: readonly unknown[], value: number): readonly number[] | null {
  const pairs = intervals.filter((row): row is readonly [number, number] => Array.isArray(row) && row.length === 2 && row.every((side) => finiteOrNull(side) !== null));
  if (pairs.length !== intervals.length) return null;
  const gap = ([low, high]: readonly [number, number]) => Math.max(low - value, value - high, 0);
  return pairs.reduce<readonly [number, number] | null>((best, pair) => (!best || gap(pair) < gap(best) - 1e-9 || (gap(pair) <= gap(best) + 1e-9 && pair[0] < best[0]) ? pair : best), null);
}

type Kind = "n" | "v" | "l" | "p" | "i" | "s" | "r" | "b";

interface FunctionDef {
  readonly params: readonly Kind[];
  readonly variadic?: boolean;
  readonly run: (...args: never[]) => unknown;
}

const def = <A extends unknown[]>(params: readonly Kind[], run: (...args: A) => unknown, variadic = false): FunctionDef => ({ params, run: run as FunctionDef["run"], variadic });
const numeric = (run: (value: number) => number): FunctionDef => def(["n"], run);

const FUNCTIONS = {
  sqrt: numeric(Math.sqrt),
  sin: numeric(Math.sin),
  cos: numeric(Math.cos),
  tan: numeric(Math.tan),
  atan2: def(["n", "n"], (y: number, x: number) => Math.atan2(y, x)),
  round: numeric(roundHalfAway),
  floor: numeric(Math.floor),
  ceil: numeric(Math.ceil),
  sign: numeric(Math.sign),
  min: def(["n"], (...values: number[]) => Math.min(...values), true),
  max: def(["n"], (...values: number[]) => Math.max(...values), true),
  clamp: def(["n", "n", "n"], (value: number, low: number, high: number) => (low > high ? null : Math.min(high, Math.max(low, value)))),
  radians: numeric((degrees) => (degrees * Math.PI) / 180),
  degrees: numeric((radians) => (radians * 180) / Math.PI),
  snapTo: def(["n", "n"], (value: number, step: number) => (step > 0 ? roundHalfAway(value / step) * step : null)),
  add: def(["v", "v"], add),
  sub: def(["v", "v"], sub),
  scale: def(["v", "n"], scale),
  dot: def(["v", "v"], dot),
  cross: def(["v", "v"], cross),
  length: def(["v"], length),
  normalize: def(["v"], (v: Point) => (length(v) === 0 ? null : scale(v, 1 / length(v)))),
  distance: def(["v", "v"], (a: Point, b: Point) => length(sub(a, b))),
  midpoint: def(["v", "v"], (a: Point, b: Point) => scale(add(a, b), 0.5)),
  lerp: def(["v", "v", "n"], (a: Point, b: Point, t: number) => add(a, scale(sub(b, a), t))),
  component: def(["v", "i"], (v: Point, index: number) => v[index] ?? null),
  rotateZ: def(["v", "n"], (v: Point, angle: number) => [v[0] * Math.cos(angle) - v[1] * Math.sin(angle), v[0] * Math.sin(angle) + v[1] * Math.cos(angle), v[2]]),
  perpendicular2d: def(["v"], (v: Point) => [v[1] === 0 ? 0 : -v[1], v[0], 0]),
  projectOnSegment: def(["v", "v", "v"], (p: Point, a: Point, b: Point) => (length(sub(b, a)) === 0 ? null : add(a, scale(sub(b, a), segmentParameter(p, a, b))))),
  parameterOnSegment: def(["v", "v", "v"], (p: Point, a: Point, b: Point) => (length(sub(b, a)) === 0 ? null : segmentParameter(p, a, b))),
  angle2d: def(["v", "v"], (a: Point, b: Point) => (a[0] === b[0] && a[1] === b[1] ? null : Math.atan2(b[1] - a[1], b[0] - a[0]))),
  field: def(["r", "s"], (record: Record<string, unknown>, name: string) => (Object.prototype.hasOwnProperty.call(record, name) ? record[name] : null)),
  count: def(["l"], (list: unknown[]) => list.length),
  item: def(["l", "i"], (list: unknown[], index: number) => list[index] ?? null),
  last: def(["l"], (list: unknown[]) => list[list.length - 1] ?? null),
  flatten: def(["l"], (list: unknown[]) => list.flatMap((member) => (Array.isArray(member) ? member : [member]))),
  bsplinePoints: def(["p", "i", "b", "i"], bsplinePoints),
  interpolatedPoints: def(["p", "b", "i"], interpolatedPoints),
  polygonArea: def(["p"], (points: Point[]) => (points.length < 3 ? null : (planarArea(points)?.area ?? null))),
  polygonDefect: def(["p"], (points: Point[]) => (points.length < 3 ? null : polygonDefect(points))),
  overlaps: def(["l", "n", "n", "n", "n"], (openings: readonly unknown[], from: number, to: number, sill: number, head: number) => (openings.every(isOpening) ? openings.some((opening) => openingsOverlap(opening, { from, to, sill, head })) : null)),
  sum: def(["l"], (members: readonly unknown[]) => (members.every((member) => finiteOrNull(member) !== null) ? (members as readonly number[]).reduce((total, member) => total + member, 0) : null)),
  freeIntervals: def(["l", "n", "n", "n", "n"], (openings: readonly unknown[], length: number, width: number, sill: number, head: number) => (openings.every(isOpening) ? freeIntervals(openings, length, width, sill, head) : null)),
  nearestInterval: def(["l", "n"], nearestInterval),
  polygonPerimeter: polygon("perimeter"),
  polygonCentroid: polygon("centroid"),
} satisfies Record<string, FunctionDef>;

export type ExprFunctionName = keyof typeof FUNCTIONS;

/** 📜️ The closed set of `call` function names. */
export const EXPR_FUNCTION_NAMES = Object.keys(FUNCTIONS) as readonly ExprFunctionName[];

const ADMIT: Record<Kind, (value: unknown) => unknown> = {
  n: finiteOrNull,
  i: (value) => (Number.isInteger(value) ? value : null),
  b: (value) => (typeof value === "boolean" ? value : null),
  v: vec3OrNull,
  l: (value) => (Array.isArray(value) ? value : null),
  p: pointListOrNull,
  s: (value) => (typeof value === "string" ? value : null),
  r: (value) => (value !== null && typeof value === "object" && !Array.isArray(value) ? value : null),
};

/** 🚿️ Replaces every non-finite number in a result with `null`. */
export function totalValue(value: unknown): unknown {
  if (typeof value === "number") return Number.isFinite(value) ? value : null;
  if (Array.isArray(value)) return value.map(totalValue);
  return value === undefined ? null : value;
}

/** 🌋️ A triple of numbers of which one left the finite range, so the whole vector is unusable. */
const isOverflowedVector = (value: unknown): boolean => Array.isArray(value) && value.length === 3 && value.every((part) => typeof part === "number") && !value.every(Number.isFinite);

/** 📞️ Applies one function of the closed set; `null` on an unknown name, a wrong arity or a bad operand. */
export function callExprFunction(name: string, args: readonly unknown[]): unknown {
  if (!Object.prototype.hasOwnProperty.call(FUNCTIONS, name)) return null;
  const fn: FunctionDef = FUNCTIONS[name as ExprFunctionName];
  if (fn.variadic ? args.length < 1 : args.length !== fn.params.length) return null;
  const admitted: unknown[] = [];
  for (let i = 0; i < args.length; i++) {
    const value = ADMIT[fn.params[fn.variadic ? 0 : i]!](args[i]);
    if (value === null) return null;
    admitted.push(value);
  }
  const result = fn.run(...(admitted as never[]));
  return isOverflowedVector(result) ? null : totalValue(result);
}
