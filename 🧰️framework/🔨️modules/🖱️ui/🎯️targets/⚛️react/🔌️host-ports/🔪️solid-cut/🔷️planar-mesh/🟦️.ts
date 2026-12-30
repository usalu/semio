/** 🔷️ Verifies a tessellation against a certified convex planar boundary. */
import type { CutPoint } from "../🟦️.ts";

export interface ConvexBoundary {
  readonly faces: readonly { readonly ring: readonly CutPoint[]; readonly normal: CutPoint }[];
  readonly min: CutPoint;
  readonly max: CutPoint;
  readonly tolerance: number;
}
export type CoverTriangle = readonly [CutPoint, CutPoint, CutPoint];

type Range = readonly [number, number];
type Cell = readonly [Range, Range, Range];
type Point = { readonly point: CutPoint; readonly borders: ReadonlyMap<number, number> };
type Edge = { readonly origin: CutPoint; readonly direction: CutPoint; readonly inward: CutPoint; readonly reversed: boolean };

const MAX_CHECKS = 2_000_000;
const MIN_FLOAT = 2 ** -149;
const floats = new Float32Array(1), bits = new Uint32Array(floats.buffer);
const key = (point: CutPoint) => point.join(",");
const dot = (a: CutPoint, b: CutPoint) => a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const difference = (a: CutPoint, b: CutPoint): CutPoint => [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
const shift = (origin: CutPoint, vector: CutPoint, amount: number): CutPoint => [origin[0]+vector[0]*amount, origin[1]+vector[1]*amount, origin[2]+vector[2]*amount];
const cross = (a: CutPoint, b: CutPoint): CutPoint => [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
const same = (a: CutPoint, b: CutPoint) => a.every((value, axis) => value === b[axis]);
const rounded = (point: CutPoint): CutPoint => [Math.fround(point[0]), Math.fround(point[1]), Math.fround(point[2])];

function neighbor(value: number, direction: -1 | 1): number {
  if (value === 0) return direction * MIN_FLOAT;
  floats[0] = value;
  bits[0] = bits[0]! + (value > 0 ? direction : -direction);
  return floats[0]!;
}

function roundingCell(value: number): Range {
  return [(value + neighbor(value, -1)) / 2, (value + neighbor(value, 1)) / 2];
}

function planePoint(point: CutPoint, cell: Cell, origin: CutPoint, normal: CutPoint): CutPoint | undefined {
  const offset = dot(difference(point, origin), normal);
  if (offset === 0) return point;
  const toward = normal.map((component, axis) => cell[axis]![component * offset > 0 ? 0 : 1] - point[axis]!) as unknown as CutPoint;
  const reach = -dot(toward, normal);
  const fraction = offset / reach;
  if (!(fraction > 0 && fraction <= 1)) return;
  const snapped = shift(point, toward, fraction);
  if (same(rounded(snapped), point)) return snapped;
}

function edgePoint(point: CutPoint, cell: Cell, edge: Edge): { snapped: CutPoint; parameter: number } | undefined {
  let min = 0, max = 1;
  for (let axis = 0; axis < 3; axis++) {
    const start = edge.origin[axis]!, delta = edge.direction[axis]!;
    if (delta === 0) {
      if (Math.fround(start) !== point[axis]) return;
      continue;
    }
    const [lower, upper] = cell[axis]!;
    const a = (lower - start) / delta, b = (upper - start) / delta;
    min = Math.max(min, Math.min(a, b));
    max = Math.min(max, Math.max(a, b));
  }
  if (!(min <= max)) return;
  const parameter = min + (max - min) / 2;
  const snapped = shift(edge.origin, edge.direction, parameter);
  if (same(rounded(snapped), point)) return { snapped, parameter: edge.reversed ? 1 - parameter : parameter };
}

class FaceCoverage {
  readonly origin: CutPoint;
  readonly normal: CutPoint;
  private readonly edges: Edge[];
  private readonly corners = new Map<string, Point>();
  private readonly points = new Map<string, Point>();
  private readonly borders: Map<number, number>[];
  private readonly interior = new Map<string, number>();
  private open = 0;

  constructor({ ring, normal }: ConvexBoundary["faces"][number]) {
    this.origin = ring[0]!;
    this.normal = normal;
    this.borders = ring.map(() => new Map());
    this.edges = ring.map((a, index) => {
      const previous = (ring.length + index - 1) % ring.length;
      this.corners.set(key(rounded(a)), { point: a, borders: new Map([[previous, 1], [index, 0]]) });
      const b = ring[(index + 1) % ring.length]!, direction = difference(b, a);
      const side = cross(normal, direction), inward = shift([0, 0, 0], side, 1 / Math.hypot(...side));
      const reversed = key(a) > key(b);
      return reversed ? { origin: b, direction: difference(a, b), inward, reversed } : { origin: a, direction, inward, reversed };
    });
  }

  accepts([a, b, c]: CoverTriangle, winding: CutPoint, tolerance: number): boolean {
    return dot(winding, this.normal) > 0
      && [a, b, c].every(point => Math.abs(dot(difference(point, this.origin), this.normal)) <= tolerance);
  }

  snap(raw: CutPoint, tolerance: number): Point | undefined {
    const label = key(raw), known = this.points.get(label) ?? this.corners.get(label);
    if (known) return known;
    const cell: Cell = [roundingCell(raw[0]), roundingCell(raw[1]), roundingCell(raw[2])];
    let border: Point | undefined;
    for (const [index, edge] of this.edges.entries()) {
      if (Math.abs(dot(difference(raw, edge.origin), edge.inward)) > tolerance) continue;
      const match = edgePoint(raw, cell, edge);
      if (!match) continue;
      if (border) return;
      border = { point: match.snapped, borders: new Map([[index, match.parameter]]) };
    }
    if (!border) {
      const position = planePoint(raw, cell, this.origin, this.normal);
      if (!position || this.edges.some(edge => !(dot(difference(position, edge.origin), edge.inward) > 0))) return;
      border = { point: position, borders: new Map() };
    }
    this.points.set(label, border);
    return border;
  }

  add(a: Point, b: Point): boolean {
    for (const [index, start] of a.borders) {
      const end = b.borders.get(index);
      if (end === undefined) continue;
      const spans = this.borders[index]!;
      if (!(start < end) || spans.has(start)) return false;
      spans.set(start, end);
      return true;
    }
    const first = key(a.point), last = key(b.point), forward = first < last;
    const pair = forward ? `${first}/${last}` : `${last}/${first}`, sign = forward ? 1 : -1;
    const seen = this.interior.get(pair);
    if (seen === undefined) {
      this.interior.set(pair, sign);
      this.open++;
    } else {
      if (seen !== -sign) return false;
      this.interior.set(pair, 0);
      this.open--;
    }
    return true;
  }

  *complete(): Generator<void, boolean> {
    if (this.open) return false;
    for (const spans of this.borders) {
      let position = 0;
      for (let remaining = spans.size; remaining > 0; remaining--) {
        yield;
        const next = spans.get(position);
        if (next === undefined) return false;
        position = next;
      }
      if (position !== 1) return false;
    }
    return true;
  }
}

/** 🪡️ Recovers authored points inside their Float32 rounding cells and verifies a single oriented cover on every face. */
export function* projectPolyhedronMesh(boundary: ConvexBoundary, triangles: readonly CoverTriangle[]): Generator<void, CoverTriangle[] | undefined> {
  const { faces, min, max } = boundary;
  const corners = Math.max(...faces.map(face => face.ring.length));
  if (!faces.length || triangles.length < faces.length || triangles.length * (faces.length + 3 * corners) > MAX_CHECKS) return;
  const magnitude = Math.max(...min.map(Math.abs), ...max.map(Math.abs));
  const tolerance = Math.max(boundary.tolerance, magnitude * 2 ** -21);
  const positions = new Map<string, CutPoint>();
  for (const { ring } of faces) for (const vertex of ring) {
    const label = key(rounded(vertex)), other = positions.get(label);
    if (other && !same(other, vertex)) return;
    positions.set(label, vertex);
  }
  const cover = faces.map(face => new FaceCoverage(face)), snapped: CoverTriangle[] = [];
  let checks = 0;
  for (const triangle of triangles) {
    yield;
    if (triangle.some(point => !same(rounded(point), point) || !point.every(Number.isFinite))) return;
    const [a, b, c] = triangle;
    const direction = cross(difference(b, a), difference(c, a));
    let match: FaceCoverage | undefined;
    for (const face of cover) {
      if (++checks % 64 === 0) yield;
      if (!face.accepts(triangle, direction, tolerance)) continue;
      if (match) return;
      match = face;
    }
    if (!match) return;
    const first = match.snap(a, tolerance), second = match.snap(b, tolerance), third = match.snap(c, tolerance);
    if (!first || !second || !third) return;
    const points: CoverTriangle = [first.point, second.point, third.point];
    if (!(dot(cross(difference(points[1], points[0]), difference(points[2], points[0])), match.normal) > 0)) return;
    for (const [index, point] of points.entries()) {
      const label = key(triangle[index]!), other = positions.get(label);
      if (other && !same(other, point)) return;
      positions.set(label, point);
    }
    if (!match.add(first, second) || !match.add(second, third) || !match.add(third, first)) return;
    snapped.push(points);
  }
  for (const face of cover) if (!(yield* face.complete())) return;
  return snapped;
}
