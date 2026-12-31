import { readTopology, type Frame } from "../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs";
import { recognizeConvexPolyhedron, type ConvexPolyhedron } from "./🔷️polyhedron/🟦️.ts";
import { certifyValidatedBox } from "./📦️box/🟦️.ts";
import { recognizeTorus, type TorusBand } from "./🍩️torus/🟦️.ts";
import { recognizeCone, type ConeBand } from "./🔺️cone/🟦️.ts";
import { recognizeCylinder, type CylinderBand } from "./🪈️cylinder/🟦️.ts";
import { decomposeSteps, split, type HPoint } from "./🧮️hull.ts";
import { trimBezier, type CurveHalfSpace } from "./✂️half-space/🟦️.ts";
// 🧊️ Authored trimmed curves and incremental screen-space sampling.
export type Point3 = [number, number, number];
export type Point2 = [number, number];
export type TrimmedCurve =
  | { kind: "line"; origin: Point3; direction: Point3; range: [number, number] }
  | { kind: "ellipse"; center: Point3; majorAxis: Point3; minorAxis: Point3; range: [number, number] }
  | { kind: "nurbs"; controlPoints: Point3[]; weights: number[]; degree: number; knots: number[]; range: [number, number] };

export function evaluate(curve: TrimmedCurve, t: number): Point3 | undefined {
  const [a, b] = curve.range;
  if (![a, b, t].every(Number.isFinite) || a === b || t < Math.min(a, b) || t > Math.max(a, b)) return;
  let p: number[];
  if (curve.kind === "line") p = curve.origin.map((x, i) => x + curve.direction[i] * t);
  else if (curve.kind === "ellipse") p = curve.center.map((x, i) => x + curve.majorAxis[i] * Math.cos(t) + curve.minorAxis[i] * Math.sin(t));
  else {
    const { controlPoints: cp, weights: w, degree: d, knots: k } = curve, n = cp.length;
    if (!Number.isInteger(d) || d < 1 || n <= d || w.length !== n || k.length !== n + d + 1 || w.some(x => !Number.isFinite(x) || x <= 0) || k.some((x, i) => !Number.isFinite(x) || (i > 0 && x < k[i - 1])) || t < k[d] || t > k[n]) return;
    let span = t === k[n] ? n - 1 : d;
    while (span < n && !(k[span] <= t && t < k[span + 1])) span++;
    if (span >= n) return;
    const points = Array.from({ length: d + 1 }, (_, j) => { const i = span - d + j; return [...cp[i].map(x => x * w[i]), w[i]]; });
    for (let r = 1; r <= d; r++) for (let j = d; j >= r; j--) {
      const i = span - d + j, denominator = k[i + d - r + 1] - k[i], alpha = denominator === 0 ? 0 : (t - k[i]) / denominator;
      points[j] = points[j].map((x, axis) => (1 - alpha) * points[j - 1][axis] + alpha * x);
    }
    const v = points[d];
    if (!(v[3] > 0)) return;
    p = v.slice(0, 3).map(x => x / v[3]);
  }
  return p.length === 3 && p.every(Number.isFinite) ? p as Point3 : undefined;
}

const euclidean = ([x, y, z, w]: HPoint): Point3 => [x/w, y/w, z/w];

export type SampleStep = { kind: "pending" } | { kind: "segment"; segment: [Point3, Point3] } | { kind: "done" } | { kind: "fault"; reason: string };
export class Sampler {
  private curve: TrimmedCurve;
  private transform: (point: HPoint) => HPoint;
  private viewport: Point2;
  private tolerance: number;
  private budget: number;
  private stack: { control: HPoint[]; trimmed: boolean }[] = [];
  private visits = 0;
  private fault?: string;
  private initialized = false;
  private preparation?: Generator<HPoint[] | null>;
  private readonly halfSpace?: CurveHalfSpace;
  constructor(curve: TrimmedCurve, transform: (point: HPoint) => HPoint, viewport: Point2, tolerance: number, budget: number, halfSpace?: CurveHalfSpace) {
    this.curve = curve; this.transform = transform; this.viewport = viewport; this.tolerance = tolerance; this.budget = budget; this.halfSpace = halfSpace;
    if (!(tolerance > 0 && Number.isFinite(tolerance)) || !viewport.every(x => Number.isFinite(x) && x > 0) || !Number.isSafeInteger(budget) || budget < 1) this.fault = "invalid sampling budget or tolerance";
    if (halfSpace && !(Number.isFinite(halfSpace.tolerance) && halfSpace.tolerance >= 0)) this.fault = "invalid section tolerance";
  }

  private subdivide(control: HPoint[], trimmed: boolean): SampleStep {
    const [left, right] = split(control, 0.5);
    if ([left, right].some((child) => child.every((point, index) => point.every((value, axis) => value === control[index]![axis])))) {
      return { kind: "fault", reason: this.fault = "sampling precision exhausted" };
    }
    this.stack.push({ control: right, trimmed }, { control: left, trimmed });
    return { kind: "pending" };
  }

  step(): SampleStep {
    if (this.fault) return { kind: "fault", reason: this.fault };
    if (!this.initialized) {
      this.initialized = true;
      if (this.curve.kind === "line") {
        const first = evaluate(this.curve, this.curve.range[0]), last = evaluate(this.curve, this.curve.range[1]);
        if (!first || !last) return { kind: "fault", reason: this.fault = "invalid curve or trim" };
        if (!this.halfSpace) return { kind: "segment", segment: [first, last] };
        const part = trimBezier([[...first, 1], [...last, 1]], this.halfSpace);
        if (part.kind === "drop") return { kind: "pending" };
        if (part.kind !== "keep") return { kind: "fault", reason: this.fault = "invalid section" };
        return { kind: "segment", segment: [euclidean(part.control[0]!), euclidean(part.control[1]!)] };
      }
      this.preparation = decomposeSteps(this.curve);
    }
    if (this.preparation) {
      try {
        const next = this.preparation.next();
        if (next.done) { this.preparation = undefined; this.stack.reverse(); }
        else if (next.value) this.stack.push({ control: next.value, trimmed: false });
      } catch { return { kind: "fault", reason: this.fault = "invalid curve or span budget" }; }
      return { kind: "pending" };
    }
    const span = this.stack.pop();
    if (!span) return { kind: "done" };
    if (++this.visits > this.budget) return { kind: "fault", reason: this.fault = "sampling budget exceeded" };
    let { control } = span;
    if (this.halfSpace && !span.trimmed) {
      const part = trimBezier(control, this.halfSpace);
      if (part.kind === "drop") return { kind: "pending" };
      if (part.kind === "fault") return { kind: "fault", reason: this.fault = "invalid section" };
      if (part.kind === "split") return this.subdivide(control, false);
      control = part.control;
    }
    const clip = control.map(this.transform);
    if (clip.some(p => p.length !== 4 || p.some(x => !Number.isFinite(x)))) return { kind: "fault", reason: this.fault = "invalid projection" };
    const distances = (p: number[]) => [p[3]+p[0],p[3]-p[0],p[3]+p[1],p[3]-p[1],p[3]+p[2],p[3]-p[2]];
    if ([0,1,2,3,4,5].some(i => clip.every(p => distances(p)[i] < 0))) return { kind: "pending" };
    const crossesEye = clip.some(p => p[3] <= 0);
    const projected = clip.map(([x, y, z, w]): Point3 => [x / w * this.viewport[0] / 2, y / w * this.viewport[1] / 2, z / w]);
    const first = projected[0], last = projected.at(-1)!;
    const dx = last[0] - first[0], dy = last[1] - first[1], dz = last[2] - first[2];
    const length2 = dx * dx + dy * dy;
    const outsideTolerance = projected.some(point => {
      const px = point[0] - first[0], py = point[1] - first[1];
      const parameter = length2 ? (px * dx + py * dy) / length2 : 0;
      const clamped = Math.max(0, Math.min(1, parameter));
      const distance = Math.hypot(px - clamped * dx, py - clamped * dy);
      const depthError = Math.abs(point[2] - first[2] - parameter * dz);
      return !(distance <= this.tolerance && depthError <= 2e-8);
    });
    if (!crossesEye && projected.every(point => point[0] === first[0] && point[1] === first[1])) return { kind: "pending" };
    if (crossesEye || outsideTolerance) return this.subdivide(control, true);
    return { kind: "segment", segment: [euclidean(control[0]!), euclidean(control.at(-1)!)] };
  }
}

/** 🌐️ A full sphere with validated singular poles and meridian trim. */
export interface SphereBand { readonly frame: Frame; readonly radius: number }

export interface Payload { version: 1 | 2; box?: Point3; polyhedron?: ConvexPolyhedron; sphere?: SphereBand; cone?: ConeBand; torus?: TorusBand; cylinder?: CylinderBand; edges: { id: string; curve: TrimmedCurve; layer?: string; periodicSeam?: boolean }[] }

function readSolidLinework(value: unknown): Payload {
  const topology = readTopology(value);
  const { vertices, curves3, edges } = topology;
  const extent = (coordinate: Point3, radius: number): Point3 => [coordinate[0] * radius, coordinate[1] * radius, coordinate[2] * radius];
  const agrees = (actual: Point3 | undefined, vertex: { position: Point3; tolerance: number }, tolerance: number) => {
    if (!actual) return false;
    const [x, y, z] = vertex.position;
    const distance = Math.hypot(actual[0] - x, actual[1] - y, actual[2] - z);
    const rounding = Math.max(...actual.map(Math.abs), ...vertex.position.map(Math.abs)) * 16 * Number.EPSILON;
    return Number.isFinite(distance) && distance <= Math.max(vertex.tolerance, tolerance, rounding);
  };
  const drawable = edges.filter(({ kind }) => kind !== "collapsed");
  const linework: Payload["edges"] = drawable.map(({ label, curve, range, start, end, tolerance }) => {
    const geometry = curves3[curve]!;
    let trim: TrimmedCurve;
    if (geometry.kind === "line") {
      if (!geometry.direction.some((component) => component !== 0)) throw new Error("Invalid BRep line direction");
      trim = { ...geometry, range };
    } else {
      const a = geometry.kind === "circle" ? geometry.radius : geometry.majorRadius;
      const b = geometry.kind === "circle" ? geometry.radius : geometry.minorRadius;
      trim = { kind: "ellipse", center: geometry.frame.origin, majorAxis: extent(geometry.frame.x, a), minorAxis: extent(geometry.frame.y, b), range };
    }
    if (!agrees(evaluate(trim, range[0]), vertices[start]!, tolerance) || !agrees(evaluate(trim, range[1]), vertices[end]!, tolerance)) {
      throw new Error("Analytic geometry disagrees with BRep edge endpoints");
    }
    return { id: label, curve: trim };
  });
  const cylinder = recognizeCylinder(topology);
  const box = certifyValidatedBox(topology);
  const polyhedron = box ? undefined : recognizeConvexPolyhedron(topology);
  const cone = recognizeCone(topology);
  const torus = recognizeTorus(topology);
  const solid = topology.solids[0], face = topology.faces[0];
  const surface = face && topology.surfaces[face.surface];
  const sphere = solid && !solid.inners.length && face && !face.flipped && surface?.kind === "sphere"
    && topology.solids.length === 1 && topology.faces.length === 1 && edges.length === 3 && drawable.length === 1
    ? { frame: surface.frame, radius: surface.radius } : undefined;
  if (cylinder || cone || torus || sphere) {
    const uses = new Map<number, number[]>();
    topology.faces.forEach((face, index) => {
      for (const loop of [face.outer, ...face.inners]) for (const coedge of topology.loops[loop]!.coedges) {
        const incident = uses.get(coedge.edge) ?? [];
        incident.push(index);
        uses.set(coedge.edge, incident);
      }
    });
    drawable.forEach((edge, index) => {
      const incident = uses.get(edges.indexOf(edge));
      if (incident?.length === 2 && incident[0] === incident[1]) linework[index] = { ...linework[index]!, periodicSeam: true };
    });
  }
  return { version: 2, edges: linework, ...(box ? { box } : {}), ...(polyhedron ? { polyhedron } : {}), ...(cylinder ? { cylinder } : {}), ...(cone ? { cone } : {}), ...(torus ? { torus } : {}), ...(sphere ? { sphere } : {}) };
}

export function decodePayload(bytes: Uint8Array): Payload {
  if (bytes.length > 262144) throw Error("BRep payload exceeds byte limit");
  const value: unknown = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  const record = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null && !Array.isArray(v);
  if (record(value) && value.version === 2) return readSolidLinework(value);
  const exact = (v: Record<string, unknown>, keys: string[]) => Object.keys(v).length === keys.length && keys.every(k => Object.hasOwn(v, k));
  const vector = (v: unknown, n: number): v is number[] => Array.isArray(v) && v.length === n && v.every(x => typeof x === "number" && Number.isFinite(x));
  const curve = (v: unknown): v is TrimmedCurve => {
    if (!record(v) || !vector(v.range, 2) || v.range[0] === v.range[1]) return false;
    if (v.kind === "line") return exact(v, ["kind", "origin", "direction", "range"]) && vector(v.origin, 3) && vector(v.direction, 3) && v.direction.some(x => x !== 0);
    if (v.kind === "ellipse") {
      if (!exact(v, ["kind", "center", "majorAxis", "minorAxis", "range"]) || !vector(v.center, 3) || !vector(v.majorAxis, 3) || !vector(v.minorAxis, 3)) return false;
      const a = v.majorAxis, b = v.minorAxis;
      return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]].some(x => Number.isFinite(x) && x !== 0);
    }
    if (v.kind !== "nurbs" || !exact(v, ["kind", "controlPoints", "weights", "degree", "knots", "range"]) || !Array.isArray(v.controlPoints) || v.controlPoints.length < 2 || v.controlPoints.length > 1024 || !v.controlPoints.every(p => vector(p, 3)) || !Array.isArray(v.weights) || v.weights.length !== v.controlPoints.length || !v.weights.every(x => typeof x === "number" && Number.isFinite(x) && x > 0) || !Number.isInteger(v.degree) || (v.degree as number) < 1 || (v.degree as number) > 16 || (v.degree as number) >= v.controlPoints.length || !Array.isArray(v.knots) || v.knots.length !== v.controlPoints.length + (v.degree as number) + 1 || !v.knots.every((x, i, a) => typeof x === "number" && Number.isFinite(x) && (i === 0 || x >= a[i - 1]))) return false;
    const k = v.knots as number[], degree = v.degree as number, n = v.controlPoints.length;
    return Math.min(...v.range) >= k[degree] && Math.max(...v.range) <= k[n] && k[degree] < k[n];
  };
  if (!record(value) || !exact(value, ["version", "edges"]) || value.version !== 1 || !Array.isArray(value.edges) || value.edges.length > 4096) throw Error("invalid BRep payload");
  const ids = new Set<string>();
  for (const edge of value.edges) {
    const layered = record(edge) && Object.hasOwn(edge, "layer");
    if (!record(edge) || !exact(edge, layered ? ["id", "curve", "layer"] : ["id", "curve"]) || (layered && (typeof edge.layer !== "string" || !edge.layer.length || Array.from(edge.layer).length > 256)) || typeof edge.id !== "string" || !edge.id.length || Array.from(edge.id).length > 256 || ids.has(edge.id) || !curve(edge.curve)) throw Error("invalid BRep edge");
    ids.add(edge.id);
  }
  return value as unknown as Payload;
}
