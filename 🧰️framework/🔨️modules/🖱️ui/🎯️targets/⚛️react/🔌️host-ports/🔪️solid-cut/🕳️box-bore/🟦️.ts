/** 🕳️ Samples a strictly contained, axis-aligned through bore in a box. */
import { solidFaces, type CutPoint } from "../🟦️.ts";

export type BoxBoreStock = { lower: CutPoint; upper: CutPoint };
export type BoxBoreCutter = { center: CutPoint; axis: 0 | 1 | 2; radius: number; min: number; max: number };
export type BoxBoreOptions = { maxAngle: number; maxTriangles: number };
export type BoxBoreProgress = { completed: number; total: number };
export type BoxBoreResult = {
  origin: CutPoint;
  positions: number[];
  subjectIndices: number[];
  cutterIndices: number[];
  bore: BoxBoreStock & Pick<BoxBoreCutter, "center" | "axis" | "radius">;
  sampling: { segments: number; maxAngle: number; clearance: number };
};
export type BoxBlindBoreResult = Omit<BoxBoreResult, "bore"> & { bore: BoxBoreResult["bore"] & { min: number; max: number; open: "lower" | "upper" } };

/** 🧱️ Emits a welded display shell while retaining the exact analytic bore descriptor. */
export function* generateBoxBore(stock: BoxBoreStock, cutter: BoxBoreCutter, options: BoxBoreOptions): Generator<BoxBoreProgress, BoxBoreResult, void> {
  return yield* generateBore(stock, cutter, options, false);
}

/** 🕳️ Samples a recess crossing exactly one cap and retaining an interior end disk. */
export function* generateBoxBlindBore(stock: BoxBoreStock, cutter: BoxBoreCutter, options: BoxBoreOptions): Generator<BoxBoreProgress, BoxBlindBoreResult, void> {
  return yield* generateBore(stock, cutter, options, true);
}

/** 🧭️ Proves that the circular tool leaves representable material and opens at one or both stock ends. */
export function boxBoreOpening(stock: BoxBoreStock, cutter: BoxBoreCutter): "through" | "lower" | "upper" | undefined {
  const { lower, upper } = stock;
  const { center, axis, radius, min, max } = cutter;
  if (![...lower, ...upper, ...center, radius, min, max].every(Number.isFinite) || ![0, 1, 2].includes(axis) || !(radius > 0) || !(min < max) || lower.some((value, dimension) => !(upper[dimension]! > value))) return;
  const size = upper.map((value, dimension) => value - lower[dimension]!);
  const margin = 32 * (Math.max(...size, radius) * 2 ** -23 + 2 ** -149);
  if (!Number.isFinite(margin)) return;
  const u = (axis + 1) % 3, v = (axis + 2) % 3;
  const clearance = Math.min(center[u]! - lower[u]!, upper[u]! - center[u]!, center[v]! - lower[v]!, upper[v]! - center[v]!) - radius;
  if (!(clearance > margin)) return;
  const lo = lower[axis]!, hi = upper[axis]!;
  const lowerOpen = lo - min > margin, upperOpen = max - hi > margin;
  if (lowerOpen && upperOpen) return "through";
  if (lowerOpen && max - lo > margin && hi - max > margin) return "lower";
  if (upperOpen && min - lo > margin && hi - min > margin) return "upper";
}

function generateBore(stock: BoxBoreStock, cutter: BoxBoreCutter, options: BoxBoreOptions, blind: false): Generator<BoxBoreProgress, BoxBoreResult, void>;
function generateBore(stock: BoxBoreStock, cutter: BoxBoreCutter, options: BoxBoreOptions, blind: true): Generator<BoxBoreProgress, BoxBlindBoreResult, void>;
function* generateBore(stock: BoxBoreStock, cutter: BoxBoreCutter, options: BoxBoreOptions, blind: boolean): Generator<BoxBoreProgress, BoxBoreResult | BoxBlindBoreResult, void> {
  const lower: CutPoint = [...stock.lower], upper: CutPoint = [...stock.upper], center: CutPoint = [...cutter.center];
  const { axis, radius, min, max } = cutter, { maxAngle, maxTriangles } = options;
  if (![...lower, ...upper, ...center, radius, min, max, maxAngle, maxTriangles].every(Number.isFinite) || ![0, 1, 2].includes(axis) || radius <= 0 || maxAngle <= 0 || maxAngle > Math.PI / 2 || !Number.isSafeInteger(maxTriangles) || maxTriangles <= 0 || lower.some((x, i) => !(upper[i]! > x))) throw new RangeError("Invalid box bore input or budget");
  const u = (axis + 1) % 3, v = (axis + 2) % 3;
  const size = upper.map((x, i) => x - lower[i]!), c = center.map((x, i) => x - lower[i]!);
  const opening = boxBoreOpening({ lower, upper }, { center, axis, radius, min, max });
  if (!opening || (opening === "through") === blind) throw new RangeError("Box bore requires representable side and end clearance");
  const lowerOpen = opening !== "upper", upperOpen = opening !== "lower";
  const margin = 32 * (Math.max(...size, radius) * 2 ** -23 + 2 ** -149);
  const clearance = Math.min(c[u]! - radius, size[u]! - c[u]! - radius, c[v]! - radius, size[v]! - c[v]! - radius);
  const start = lowerOpen ? 0 : min - lower[axis]!, end = upperOpen ? size[axis]! : max - lower[axis]!;
  const count = Math.max(4, Math.ceil(2 * Math.PI / maxAngle));
  if (!Number.isSafeInteger(count) || count > 4096 || 8 * (count + 4) > maxTriangles) throw new RangeError("Box bore sampling exceeds work budget");
  const tau = 2 * Math.PI;
  const angles = Array.from({ length: count }, (_, i) => ({ angle: tau * i / count, corner: undefined as [number, number] | undefined }));
  for (const x of [0, size[u]!]) for (const y of [0, size[v]!]) {
    let angle = Math.atan2(y - c[v]!, x - c[u]!); if (angle < 0) angle += tau;
    angles.push({ angle, corner: [x, y] });
  }
  angles.sort((a, b) => a.angle - b.angle || Number(!!b.corner) - Number(!!a.corner));
  const rays = angles.filter((entry, i) => i === 0 || entry.angle - angles[i - 1]!.angle > 1e-12);
  const n = rays.length, positions: number[] = [], subjectIndices: number[] = [], cutterIndices: number[] = [];
  const append = (a: number, x: number, y: number) => {
    const p = [0, 0, 0]; p[axis] = a; p[u] = x; p[v] = y;
    const rounded = p.map(Math.fround);
    if (!rounded.every(Number.isFinite)) throw new RangeError("Box bore exceeds Float32 range");
    positions.push(...rounded);
  };
  for (const [i, ray] of rays.entries()) {
    const dx = Math.cos(ray.angle), dy = Math.sin(ray.angle);
    const t = Math.min(dx > 0 ? (size[u]! - c[u]!) / dx : dx < 0 ? -c[u]! / dx : Infinity, dy > 0 ? (size[v]! - c[v]!) / dy : dy < 0 ? -c[v]! / dy : Infinity);
    const [x, y] = ray.corner ?? [c[u]! + t * dx, c[v]! + t * dy];
    append(start, c[u]! + radius * dx, c[v]! + radius * dy);
    append(end, c[u]! + radius * dx, c[v]! + radius * dy);
    append(0, x, y); append(size[axis]!, x, y);
    if (i % 64 === 63) yield { completed: i + 1, total: n * 2 + 1 };
  }
  const capCenter = positions.length / 3;
  if (blind) { append(lowerOpen ? size[axis]! : 0, c[u]!, c[v]!); append(lowerOpen ? end : start, c[u]!, c[v]!); }
  for (let i = 0; i < n; i++) {
    const j = (i + 1) % n, a = 4 * i, b = 4 * j;
    if (lowerOpen) subjectIndices.push(a, b + 2, a + 2, a, b, b + 2);
    else subjectIndices.push(capCenter, b + 2, a + 2);
    if (upperOpen) subjectIndices.push(a + 1, a + 3, b + 3, a + 1, b + 3, b + 1);
    else subjectIndices.push(capCenter, a + 3, b + 3);
    subjectIndices.push(a + 2, b + 2, b + 3, a + 2, b + 3, a + 3);
    cutterIndices.push(a, b + 1, b, a, a + 1, b + 1);
    if (blind) {
      if (lowerOpen) cutterIndices.push(capCenter + 1, b + 1, a + 1);
      else cutterIndices.push(capCenter + 1, a, b);
    }
    if (i % 64 === 63) yield { completed: n + i + 1, total: n * 2 + 1 };
  }
  const indices = [...subjectIndices, ...cutterIndices];
  const point = (index: number): CutPoint => [positions[3 * index]!, positions[3 * index + 1]!, positions[3 * index + 2]!];
  const triangles = [];
  for (let i = 0; i < indices.length; i += 3) {
    triangles.push({ points: [point(indices[i]!), point(indices[i + 1]!), point(indices[i + 2]!)] as const, source: 0 });
    if (i % 192 === 0) yield { completed: n * 2, total: n * 2 + 1 };
  }
  const check = solidFaces(triangles);
  for (let step = check.next(); !step.done; step = check.next()) yield { completed: n * 2, total: n * 2 + 1 };
  yield { completed: n * 2 + 1, total: n * 2 + 1 };
  const bore = { lower, upper, center, axis, radius };
  const result: BoxBoreResult = { origin: lower, positions, subjectIndices, cutterIndices, bore, sampling: { segments: n, maxAngle, clearance } };
  if (blind) return { ...result, bore: { ...bore, min: lowerOpen ? lower[axis]! : min, max: upperOpen ? upper[axis]! : max, open: lowerOpen ? "lower" : "upper" } };
  return result;
}
