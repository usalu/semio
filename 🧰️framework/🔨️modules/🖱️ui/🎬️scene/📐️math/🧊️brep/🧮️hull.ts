// 🧮️ Rational Bézier decomposition for conservative projected bounds.
import type { TrimmedCurve } from "./🟦️.ts";
export type HPoint = [number, number, number, number];
const mix = (a: HPoint, b: HPoint, t: number): HPoint => a.map((v, i) => v * (1 - t) + b[i] * t) as HPoint;

export function split(control: HPoint[], t: number): [HPoint[], HPoint[]] {
  const left = [control[0]], right = [control[control.length - 1]];
  let row = control;
  while (row.length > 1) {
    row = row.slice(1).map((p, i) => mix(row[i], p, t));
    left.push(row[0]);
    right.push(row[row.length - 1]);
  }
  return [left, right.reverse()];
}

export function* decomposeSteps(curve: TrimmedCurve): Generator<HPoint[] | null> {
  if (curve.kind === "line") {
    const point = (t: number): HPoint => [...curve.origin.map((x, i) => x + curve.direction[i] * t), 1] as HPoint;
    yield [point(curve.range[0]), point(curve.range[1])];
    return;
  }
  if (curve.kind === "ellipse") {
    const [start, end] = curve.range, count = Math.ceil(Math.abs(end - start) / (Math.PI / 2));
    if (!Number.isSafeInteger(count) || count > 4096) throw Error("ellipse span budget exceeded");
    for (let i = 0; i < count; i++) {
      const a = start + (end - start) * i / count, b = start + (end - start) * (i + 1) / count, w = Math.cos((b - a) / 2);
      const radial = (t: number, j: number) => curve.majorAxis[j] * Math.cos(t) + curve.minorAxis[j] * Math.sin(t);
      yield [
        [...curve.center.map((v, j) => v + radial(a, j)), 1] as HPoint,
        [...curve.center.map((v, j) => v * w + (radial(a, j) + radial(b, j)) / (2 * w)), w] as HPoint,
        [...curve.center.map((v, j) => v + radial(b, j)), 1] as HPoint,
      ];
    }
    return;
  }
  const degree = curve.degree, knots = [...curve.knots];
  let points: HPoint[] = curve.controlPoints.map((p, i) => [p[0] * curve.weights[i], p[1] * curve.weights[i], p[2] * curve.weights[i], curve.weights[i]]);
  const lo = Math.min(...curve.range), hi = Math.max(...curve.range);
  const boundaries = [...new Set([lo, ...knots.filter(k => lo < k && k < hi), hi])];
  for (const u of boundaries) {
    while (knots.filter(k => k === u).length < degree) {
      const n = points.length - 1, span = knots.findIndex((k, i) => i <= n && k <= u && u < knots[i + 1]);
      if (span < degree) throw Error("invalid NURBS trim");
      const multiplicity = knots.filter(k => k === u).length, next = new Array<HPoint>(points.length + 1);
      for (let i = 0; i <= span - degree; i++) next[i] = points[i];
      for (let i = span - multiplicity; i <= n; i++) next[i + 1] = points[i];
      for (let i = span - degree + 1; i <= span - multiplicity; i++) next[i] = mix(points[i - 1], points[i], (u - knots[i]) / (knots[i + degree] - knots[i]));
      knots.splice(span + 1, 0, u);
      points = next;
      yield null;
    }
  }
  const spans: HPoint[][] = [];
  for (let i = degree; i < points.length; i++) if (lo <= knots[i] && knots[i] < knots[i + 1] && knots[i + 1] <= hi) spans.push(points.slice(i - degree, i + 1));
  if (!spans.length) throw Error("empty NURBS trim");
  for (const span of curve.range[0] <= curve.range[1] ? spans : spans.reverse().map(p => p.reverse())) yield span;
}

