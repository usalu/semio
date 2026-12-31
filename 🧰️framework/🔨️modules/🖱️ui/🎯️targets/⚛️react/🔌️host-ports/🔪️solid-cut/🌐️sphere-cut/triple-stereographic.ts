import type { SphereCutVector as Point } from "./🟦️.ts";

type Options = { maxAngle: number; maxTriangles: number; maxChecks: number };
type Progress = { completed: number; total: number };
type Result = { points: Point[]; indices: number[]; checks: number };
type Plane = readonly [number, number];
const dot = (a: Point, b: Point) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const sub = (a: Point, b: Point): Point => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a: Point, b: Point): Point => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: Point): Point => { const n = Math.hypot(...a); return [a[0] / n, a[1] / n, a[2] / n]; };
const cross2 = (a: Plane, b: Plane) => a[0] * b[1] - a[1] * b[0];

/** 🌐 Tessellates the convex stereographic wedge bounded by two ordered circle arcs. */
export function* generateStereographicPatch(first: readonly Point[], second: readonly Point[], options: Options): Generator<Progress, Result, void> {
  const { maxAngle, maxTriangles, maxChecks } = options;
  if (!(maxAngle > 0 && maxAngle <= Math.PI / 2) || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0 || !Number.isSafeInteger(maxChecks) || maxChecks <= 0 || first.length < 3 || first.length !== second.length) throw new RangeError("Invalid stereographic patch input or budget");
  const n = first.length - 1;
  if ([...first, ...second].some(p => !p.every(Number.isFinite) || Math.abs(Math.hypot(...p) - 1) > 2e-6) || [0, n].some(i => first[i]!.some((x, j) => x !== second[i]![j]))) throw new RangeError("Invalid stereographic seam endpoints");
  let checks = 0;
  const charge = (count: number) => { checks += count; if (checks > maxChecks) throw new RangeError("Stereographic patch exceeds work budget"); };
  const pole = unit(first[n]!);
  const base = unit(first[0]!);
  const axis = unit(cross(pole, Math.abs(pole[0]) < 0.8 ? [1, 0, 0] : [0, 1, 0]));
  const other = cross(pole, axis);
  const project = (point: Point): Plane => {
    const p = unit(point), d = 1 - dot(p, pole);
    if (!(d > 1e-14)) throw new RangeError("Stereographic seam meets projection pole early");
    return [dot(p, axis) / d, dot(p, other) / d];
  };
  const origin = project(base);
  const projected = [first, second].map(seam => seam.slice(0, n).map(project));
  const rays = projected.map(row => [row[1]![0] - origin[0], row[1]![1] - origin[1]] as Plane);
  const turn = cross2(rays[0]!, rays[1]!);
  if (!(Math.abs(turn) > 1e-12 * Math.hypot(...rays[0]!) * Math.hypot(...rays[1]!))) throw new RangeError("Degenerate stereographic wedge");
  for (const [j, row] of projected.entries()) {
    let previous = 0;
    const ray = rays[j]!, magnitude = Math.hypot(...ray);
    for (let i = 1; i < n; i++) {
      charge(1);
      const p: Plane = [row[i]![0] - origin[0], row[i]![1] - origin[1]];
      const distance = (p[0] * ray[0] + p[1] * ray[1]) / magnitude;
      if (!(distance > previous) || Math.abs(cross2(ray, p)) > 2e-5 * magnitude * Math.hypot(...p)) throw new RangeError("Stereographic seam is not a monotone circle arc");
      previous = distance;
    }
  }
  const inverse = ([x, y]: Plane): Point => {
    const d = 1 + x * x + y * y;
    return [(2 * x * axis[0] + 2 * y * other[0] + (d - 2) * pole[0]) / d, (2 * x * axis[1] + 2 * y * other[1] + (d - 2) * pole[1]) / d, (2 * x * axis[2] + 2 * y * other[2] + (d - 2) * pole[2]) / d];
  };
  for (let columns = 1; ; columns *= 2) {
    const triangleCount = 2 * columns * (n - 1);
    if (!Number.isSafeInteger(triangleCount) || triangleCount > maxTriangles) throw new RangeError("Stereographic patch exceeds triangle budget");
    const points: Point[] = [...first, ...second.slice(1, n)];
    const indices: number[] = [];
    let previous = [0], valid = true, folded = false, orientation = 0;
    const signedArea = (a: number, b: number, c: number) => dot(cross(sub(points[b]!, points[a]!), sub(points[c]!, points[a]!)), points[a]!);
    const append = (a: number, b: number, c: number) => {
      charge(4);
      const pa = points[a]!, pb = points[b]!, pc = points[c]!;
      const outward = signedArea(a, b, c);
      const sign = Math.sign(outward);
      if (!Number.isFinite(outward) || Math.abs(outward) < 1e-18 || (orientation && sign !== orientation)) folded = true;
      if (!orientation && sign) orientation = sign;
      for (const [x, y] of [[pa, pb], [pb, pc], [pc, pa]] as const) {
        const angle = Math.atan2(Math.hypot(...cross(x, y)), dot(x, y));
        if (angle > maxAngle + 1e-7) valid = false;
      }
      if (sign > 0) indices.push(a, b, c); else indices.push(a, c, b);
    };
    for (let row = 1; row < n; row++) {
      const current = [row];
      const a = projected[0]![row]!, b = projected[1]![row]!;
      for (let col = 1; col < columns; col++) {
        const t = col / columns;
        current.push(points.length);
        points.push(inverse([a[0] * (1 - t) + b[0] * t, a[1] * (1 - t) + b[1] * t]));
      }
      current.push(n + row);
      if (row === 1) for (let col = 0; col < columns; col++) append(0, current[col]!, current[col + 1]!);
      else for (let col = 0; col < columns; col++) {
        const a = previous[col]!, b = current[col]!, c = current[col + 1]!, d = previous[col + 1]!;
        charge(4);
        const firstScore = Math.min(orientation * signedArea(a, b, c), orientation * signedArea(a, c, d));
        const secondScore = Math.min(orientation * signedArea(a, b, d), orientation * signedArea(b, c, d));
        if (firstScore <= 1e-18 && secondScore <= 1e-18) folded = true;
        if (firstScore >= secondScore) { append(a, b, c); append(a, c, d); }
        else { append(a, b, d); append(b, c, d); }
      }
      previous = current;
      yield { completed: row, total: n };
    }
    for (let col = 0; col < columns; col++) append(previous[col]!, n, previous[col + 1]!);
    yield { completed: n, total: n };
    if (valid && !folded) return { points, indices, checks };
  }
}
