/** 🔺️ Rational arcs of a cone section trimmed by its base. */
import { Vector3, Vector4, type Matrix4 } from "three";
import type { SectionBody, SectionPoint } from "../../../✂️section-cut/🟦️.ts";
import { conicArc, makeCap, matchingLoop, type CutModelBody, type SectionView } from "../📐️conic/🟦️.ts";

interface Parameters {
  readonly apex: Vector3;
  readonly axis: Vector3;
  readonly along: Vector3;
  readonly across: Vector3;
  readonly normal: Vector3;
  readonly flare: number;
  readonly depth: number;
  readonly radial: number;
  readonly axial: number;
  readonly base: number;
}

function firstHeight(offset: number, rise: number, flare: number, base: number): number | undefined {
  let first = 0, last = base;
  for (const [slope, bound] of [[flare + rise, offset], [flare - rise, -offset]] as const) {
    if (slope > 0) first = Math.max(first, bound / slope);
    else if (slope < 0) last = Math.min(last, bound / slope);
    else if (bound > 0) return;
  }
  if (last === base && first < last) return first;
}

/** ✂️ Connects two cone section arcs or generators by a straight chord on the base. */
export async function baseTrimmedConeCap(view: SectionView, projection: Matrix4, body: CutModelBody, { apex, axis, along, across, normal, flare, depth, radial, axial, base }: Parameters): Promise<SectionBody | undefined> {
  const loop = body.loops[0], cut = view.model.section;
  if (!cut || !loop || loop.length < 3 || loop.length > 4096 || body.loops.length !== 1 || body.open.length || !(radial > 0)) return;
  const offset = depth / radial, rise = axial / radial, low = firstHeight(offset, rise, flare, base);
  if (low === undefined) return;
  const span = base - low;
  const plus = flare + rise, minus = flare - rise;
  const linear = plus * Math.max(0, minus * low + offset) + minus * Math.max(0, plus * low - offset);
  const quadratic = plus * minus;
  const end = linear + quadratic * span, radius = Math.sqrt(end * span);
  if (!(radius > 0) || !Number.isFinite(radius)) return;
  const direction = axis.clone().addScaledVector(along, -rise);
  const length = direction.clone().multiplyScalar(span), width = across.clone().multiplyScalar(radius);
  const start = apex.clone().addScaledVector(along, offset).addScaledVector(direction, low);
  const centre = start.clone().addScaledVector(length, 0.5);
  const margin = 1e-5 * Math.max(base, flare * base, radius);
  const matches = (x: number, y: number) => {
    if (x < -1e-5 || x > 1 + 1e-5) return false;
    const height = low + span * x;
    const distance = Math.hypot(offset - rise * height, radius * y), envelope = flare * height;
    return distance <= envelope + margin && (x >= 1 - 1e-5 || distance + margin >= 0.49 * envelope);
  };
  if (!matchingLoop(loop, start, length, width, [0.5, 0], matches)) return;
  const baseCentre = start.clone().add(length);
  const positiveEnd = baseCentre.clone().add(width), negativeEnd = baseCentre.clone().sub(width);
  const points: SectionPoint[] = [start.toArray(), positiveEnd.toArray(), negativeEnd.toArray()];
  if (linear > 0) {
    const weight = linear / end;
    const arc = (side: number, finish: Vector3) => conicArc(view, projection, [
      new Vector4(...start.toArray(), 1),
      new Vector4(...start.clone().addScaledVector(width, side * weight / 2).toArray(), 1),
      new Vector4(...finish.clone().multiplyScalar(weight).toArray(), weight),
    ]);
    const left = await arc(1, positiveEnd), right = await arc(-1, negativeEnd);
    if (!left || !right) return;
    points.splice(0, points.length, ...left, ...right.slice(1).reverse());
  }
  if (length.cross(width).dot(normal) > 0) points.reverse();
  return makeCap(body, points, centre.toArray(), view.slices);
}
