/** ✂️ Intersects a rational Bézier span with a kept half-space before projecting its chords. */
import { split, type HPoint } from "../🧮️hull.ts";

export interface CurveHalfSpace {
  /** 📐️ Evaluates signed plane distance multiplied by the homogeneous weight. */
  readonly evaluate: (point: HPoint) => number;
  readonly tolerance: number;
}

type Trim =
  | { kind: "keep"; control: HPoint[] }
  | { kind: "split" }
  | { kind: "drop" }
  | { kind: "fault" };

function oneRoot(values: readonly number[], startSign: number): number {
  const work = new Float64Array(values.length);
  let lower = 0, upper = 1;
  for (let iteration = 0; iteration < 48; iteration++) {
    const at = (lower + upper) / 2;
    work.set(values);
    for (let length = work.length - 1; length > 0; length--) {
      for (let index = 0; index < length; index++) work[index] = work[index]! * (1 - at) + work[index + 1]! * at;
    }
    const sign = Math.sign(work[0]!);
    if (sign === 0) return at;
    if (sign === startSign) lower = at;
    else upper = at;
  }
  return (lower + upper) / 2;
}

function linearTrim(first: HPoint, last: HPoint, halfSpace: CurveHalfSpace, firstSign: number): Trim {
  const scale = (point: HPoint): HPoint => {
    const magnitude = Math.max(...point.map(Math.abs));
    return point.map(coordinate => coordinate / magnitude) as HPoint;
  };
  const a = scale(first), b = scale(last);
  const aDistance = halfSpace.evaluate(a), bDistance = halfSpace.evaluate(b);
  if (!Number.isFinite(aDistance) || !Number.isFinite(bDistance) || Math.sign(aDistance) !== firstSign || Math.sign(bDistance) !== -firstSign) return { kind: "fault" };
  const magnitude = Math.max(Math.abs(aDistance), Math.abs(bDistance));
  const aWeight = Math.abs(bDistance) / magnitude, bWeight = Math.abs(aDistance) / magnitude;
  const denominator = aWeight + bWeight;
  const crossing = a.map((coordinate, axis) => (aWeight * coordinate + bWeight * b[axis]!) / denominator) as HPoint;
  if (!(crossing[3] > 0) || !crossing.every(Number.isFinite)) return { kind: "fault" };
  return { kind: "keep", control: firstSign < 0 ? [first, crossing] : [crossing, last] };
}

/** ✂️ Uses the Bernstein hull and sign variation to separate kept spans and isolate crossings. */
export function trimBezier(control: HPoint[], halfSpace: CurveHalfSpace): Trim {
  if (!(halfSpace.tolerance >= 0) || !Number.isFinite(halfSpace.tolerance) || control.length < 2
    || control.some(point => !(point[3] > 0) || !point.every(Number.isFinite))) return { kind: "fault" };
  const values = control.map(halfSpace.evaluate);
  if (!values.every(Number.isFinite)) return { kind: "fault" };
  if (values.every((value, index) => value <= halfSpace.tolerance * control[index]![3])) return { kind: "keep", control };
  let first = 0, previous = 0, changes = 0;
  for (const value of values) {
    const sign = Math.sign(value);
    if (!sign) continue;
    if (!first) first = sign;
    if (previous && sign !== previous) changes++;
    previous = sign;
  }
  if (!changes) return { kind: "drop" };
  if (changes > 1) return { kind: "split" };
  if (control.length === 2) return linearTrim(control[0]!, control[1]!, halfSpace, first);
  const [before, after] = split(control, oneRoot(values, first));
  return { kind: "keep", control: first < 0 ? before : after };
}
