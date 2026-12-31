/** 🍩️ Exact oblique torus branches sampled between analytic angular roots. */
import { Vector3, type Matrix4 } from "three";
import { sectionPieces, triangulateSectionLoops, type SectionBody, type SectionPoint, type SectionSegment } from "../../../✂️section-cut/🟦️.ts";
import { MAX_SIDES, PIXEL_ERROR, planeCoordinates, type CutModelBody, type SectionView } from "../📐️conic/🟦️.ts";
import { torusCutIntervals, type TorusCutArc } from "./intervals.ts";
import { projectedBend } from "./offset.ts";

interface TiltedSection {
  readonly origin: Vector3;
  readonly radialDirection: Vector3;
  readonly along: Vector3;
  readonly axis: Vector3;
  readonly major: number;
  readonly minor: number;
  readonly radial: number;
  readonly axial: number;
  readonly depth: number;
}

const TURN = 2 * Math.PI;

async function branch(view: SectionView, projection: Matrix4, section: TiltedSection, lift: Vector3, arc: TorusCutArc, sign: -1 | 1): Promise<SectionPoint[] | undefined> {
  const { origin, radialDirection, along, axis, major, minor, radial, axial, depth } = section;
  const direction = along.clone().multiplyScalar(sign);
  const span = arc.upper - arc.lower, stop = arc.full ? TURN : Math.PI;
  const chart = (t: number) => arc.full ? arc.lower + t : t <= Math.PI / 2
    ? arc.lower + span * Math.sin(t / 2) ** 2
    : arc.upper - span * Math.cos(t / 2) ** 2;
  const factor = (arc.full ? 1 : span / 2) / radial;
  const sine = (t: number) => arc.full ? 1 : t === stop ? 0 : Math.sin(t);
  const sample = (t: number) => {
    const v = chart(t), h = minor * Math.sin(v);
    const x = (depth - axial * h) / radial;
    const q = factor * sine(t) * Math.sqrt(arc.product(v, v)[0]);
    return origin.clone().addScaledVector(radialDirection, x).addScaledVector(axis, h).addScaledVector(direction, q);
  };
  const error = (a: number, b: number, centre: Vector3) => {
    const [min, max, slope, bend] = arc.product(chart(a), chart(b));
    if (!(min > 0) || !Number.isFinite(max)) return Infinity;
    const root = Math.sqrt(min), maximum = Math.sqrt(max);
    const first = arc.full ? 1 : span / 2, second = arc.full ? 0 : span / 2;
    const rate = slope * first;
    const rootSlope = rate / (2 * root);
    const rootBend = (bend * first ** 2 + slope * second) / (2 * root) + (rate / min) ** 2 * root / 4;
    const qSlope = factor * (arc.full ? rootSlope : maximum + rootSlope);
    const qBend = factor * (arc.full ? rootBend : maximum + 2 * rootSlope + rootBend);
    const hSlope = minor * first, hBend = minor * (first ** 2 + second);
    const half = (b - a) / 2;
    return projectedBend(view, projection, centre, direction, lift)(
      [Math.min(major + minor, qSlope * half), qSlope, qBend],
      [Math.min(2 * minor, hSlope * half), hSlope, hBend],
    );
  };
  const points: SectionPoint[] = [];
  const step = stop / 4;
  const pending: [number, number][] = [[3 * step, stop], [2 * step, 3 * step], [step, 2 * step], [0, step]];
  let visited = 0;
  while (pending.length) {
    if (view.slices.due()) await view.slices.pause();
    if (++visited > 2 * MAX_SIDES) return;
    const [a, b] = pending.pop()!, mid = (a + b) / 2;
    if (error(a, b, sample(mid)) * (b - a) ** 2 <= 8 * PIXEL_ERROR) {
      const point = sample(a);
      if (!Number.isFinite(point.lengthSq())) return;
      points.push(point.toArray());
    } else {
      if (mid === a || mid === b) return;
      pending.push([mid, b], [a, mid]);
    }
  }
  if (!arc.full) points.push(sample(stop).toArray());
  return points;
}

async function corroborates(view: SectionView, body: CutModelBody, loops: readonly SectionPoint[][], section: TiltedSection, lift: Vector3): Promise<boolean> {
  if (body.loops.length !== loops.length || !view.model.section) return false;
  const { origin, along, axis, radialDirection, major, minor, radial, axial, depth } = section;
  const normalLength = Math.hypot(radial, axial);
  const anchorX = depth / normalLength * (radial / normalLength), anchorH = depth / normalLength * (axial / normalLength);
  const anchor = origin.clone().addScaledVector(radialDirection, anchorX).addScaledVector(axis, anchorH);
  const coordinates = planeCoordinates(anchor, along, lift);
  if (!coordinates) return false;
  const { frame, tolerance } = view.model.section;
  const project = ([x, y, z]: SectionPoint) => [frame.u[0] * x + frame.u[1] * y + frame.u[2] * z, frame.v[0] * x + frame.v[1] * y + frame.v[2] * z] as const;
  const widths = (rings: readonly (readonly SectionPoint[])[]) => sectionPieces(rings.map(loop => loop.map(project))).map(piece => piece.width).sort((a, b) => a - b);
  const analytic = widths(loops), mesh = widths(body.loops);
  if (analytic.length !== mesh.length || analytic.some((width, i) => Math.abs(width - mesh[i]!) > 0.35 * width + tolerance)) return false;
  const minimumContraction = Math.cos(Math.PI / 8), maximumTube = minor / minimumContraction;
  for (const loop of body.loops) for (const point of loop) {
    if (view.slices.due()) await view.slices.pause();
    const [y, dh] = coordinates(point), h = anchorH + dh, x = anchorX - axial / radial * dh;
    const ring = Math.hypot(x, y), inner = ring - major, outer = ring / minimumContraction - major;
    if (Math.hypot(Math.max(0, inner, -outer), h) > maximumTube || Math.hypot(Math.max(Math.abs(inner), Math.abs(outer)), h) < 0.49 * minor) return false;
  }
  return true;
}

/** ✂️ Joins paired branches at finite angular roots, preserving holes in the cap. */
export async function obliqueTorusCap(view: SectionView, projection: Matrix4, body: CutModelBody, section: TiltedSection): Promise<SectionBody | undefined> {
  const { major, minor, radial, axial, depth, axis, radialDirection } = section;
  const arcs = torusCutIntervals(major, minor, radial, axial, depth);
  const cut = view.model.section;
  if (!cut || !arcs?.length) return;
  const lift = axis.clone().addScaledVector(radialDirection, -axial / radial);
  const loops: SectionPoint[][] = [];
  for (const arc of arcs) {
    const positive = await branch(view, projection, section, lift, arc, 1);
    const negative = await branch(view, projection, section, lift, arc, -1);
    if (!positive || !negative) return;
    if (arc.full) loops.push(positive, negative);
    else loops.push([...positive, ...negative.slice(1, -1).reverse()]);
  }
  if (loops.some(loop => loop.length < 3) || !(await corroborates(view, body, loops, section, lift))) return;
  const lines = loops.flatMap(loop => loop.map((point, index): SectionSegment => [point, loop[(index + 1) % loop.length]!]));
  const triangles = await view.slices.drain(triangulateSectionLoops(cut.frame, cut.tolerance, lines));
  if (!triangles.length) return;
  return { ...body, loops, lines, triangles };
}
