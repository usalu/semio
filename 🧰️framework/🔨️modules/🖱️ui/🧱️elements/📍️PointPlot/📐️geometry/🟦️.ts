/** 📍️ The geometry, hit testing and editing law of a plot with draggable points, shared with `../🦀️.rs`.
 *
 * Points are `[x, y]` with strictly increasing `x`; `y` grows upwards. The `monotone` curve is the
 * [monotone cubic Hermite](https://en.wikipedia.org/wiki/Monotone_cubic_interpolation) with harmonic-mean inner slopes and
 * secant end slopes, flat outside the outer points.
 */

export type PlotPoint = readonly [number, number];
export type PlotInterpolation = "linear" | "monotone";
export type PlotRect = { readonly x: number; readonly y: number; readonly width: number; readonly height: number };
export type PlotSpec = {
  readonly domain: { readonly x: PlotPoint; readonly y: PlotPoint };
  readonly step: number;
  readonly interpolation: PlotInterpolation;
  readonly minimumPoints: number;
  readonly maximumPoints: number;
};
export type PlotEdit = { readonly points: readonly PlotPoint[]; readonly selected: number };
export type PlotSegment = readonly [PlotPoint, PlotPoint, PlotPoint, PlotPoint];

/** 🎯️ The pointer radius of one point, in pixels: a 24 px target. */
export const PLOT_HIT_RADIUS = 12;
/** ⏫️ How many steps an arrow key moves with Shift. */
export const PLOT_SHIFT_STEPS = 10;

const clamp = (value: number, low: number, high: number): number => Math.min(Math.max(value, low), high);
const snap = (value: number, origin: number, step: number): number => origin + Math.floor((value - origin) / step + 0.5) * step;

/** 📈️ The slope of the curve at every point. */
export function plotSlopes(points: readonly PlotPoint[]): number[] {
  const secants = points.slice(1).map(([x, y], index) => (y - points[index]![1]) / (x - points[index]![0]));
  return points.map((_, index) => {
    if (index === 0) return secants[0] ?? 0;
    if (index === points.length - 1) return secants[index - 1]!;
    const before = secants[index - 1]!;
    const after = secants[index]!;
    return (before > 0 && after > 0) || (before < 0 && after < 0) ? (2 * before * after) / (before + after) : 0;
  });
}

/** 🪡️ The curve as one cubic Bézier per gap between neighbouring points, in domain coordinates. */
export function plotSegments(points: readonly PlotPoint[], interpolation: PlotInterpolation): PlotSegment[] {
  const slopes = plotSlopes(points);
  return points.slice(1).map((end, index) => {
    const start = points[index]!;
    const third = (end[0] - start[0]) / 3;
    const secant = (end[1] - start[1]) / (end[0] - start[0]);
    const [out, into] = interpolation === "linear" ? [secant, secant] : [slopes[index]!, slopes[index + 1]!];
    return [start, [start[0] + third, start[1] + out * third], [end[0] - third, end[1] - into * third], end];
  });
}

/** 🔎️ The curve's value at `x`, not clamped to the domain. */
export function samplePlot(points: readonly PlotPoint[], interpolation: PlotInterpolation, x: number): number {
  const first = points[0]!;
  const last = points[points.length - 1]!;
  if (x <= first[0]) return first[1];
  if (x >= last[0]) return last[1];
  let index = 0;
  while (x > points[index + 1]![0]) index += 1;
  const [start, out, into, end] = plotSegments(points, interpolation)[index]!;
  const t = (x - start[0]) / (end[0] - start[0]);
  const u = 1 - t;
  return u * u * u * start[1] + 3 * u * u * t * out[1] + 3 * u * t * t * into[1] + t * t * t * end[1];
}

/** 🗺️ Domain coordinates to pixels inside `rect`. */
export function projectPlot(spec: PlotSpec, rect: PlotRect, [x, y]: PlotPoint): PlotPoint {
  const { x: xs, y: ys } = spec.domain;
  return [rect.x + ((x - xs[0]) / (xs[1] - xs[0])) * rect.width, rect.y + rect.height - ((y - ys[0]) / (ys[1] - ys[0])) * rect.height];
}

/** 🧭️ Pixels to the nearest step of the domain. */
export function unprojectPlot(spec: PlotSpec, rect: PlotRect, [px, py]: PlotPoint): PlotPoint {
  const { x: xs, y: ys } = spec.domain;
  const x = xs[0] + ((px - rect.x) / Math.max(rect.width, 1)) * (xs[1] - xs[0]);
  const y = ys[0] + ((rect.y + rect.height - py) / Math.max(rect.height, 1)) * (ys[1] - ys[0]);
  return [clamp(snap(x, xs[0], spec.step), xs[0], xs[1]), clamp(snap(y, ys[0], spec.step), ys[0], ys[1])];
}

/** 🎯️ The point under the pointer: the nearest within `radius`, the later of equals. */
export function hitPlot(spec: PlotSpec, rect: PlotRect, points: readonly PlotPoint[], pointer: PlotPoint, radius: number = PLOT_HIT_RADIUS): number | null {
  let found: number | null = null;
  let nearest = radius * radius;
  points.forEach((point, index) => {
    const [px, py] = projectPlot(spec, rect, point);
    const distance = (px - pointer[0]) ** 2 + (py - pointer[1]) ** 2;
    if (distance <= nearest) {
      nearest = distance;
      found = index;
    }
  });
  return found;
}

/** ✋️ Moves one point to `to`: `x` stays one step inside its neighbours, both stay inside the domain. */
export function movePlotPoint(spec: PlotSpec, points: readonly PlotPoint[], index: number, to: PlotPoint): readonly PlotPoint[] {
  const { x: xs, y: ys } = spec.domain;
  const low = index === 0 ? xs[0] : points[index - 1]![0] + spec.step;
  const high = index === points.length - 1 ? xs[1] : points[index + 1]![0] - spec.step;
  const next: PlotPoint = [clamp(snap(to[0], xs[0], spec.step), low, Math.max(low, high)), clamp(snap(to[1], ys[0], spec.step), ys[0], ys[1])];
  return points.map((point, at) => (at === index ? next : point));
}

/** ➕️ A new point at `at`, `null` when the plot is full or a point already holds that `x`. */
export function insertPlotPoint(spec: PlotSpec, points: readonly PlotPoint[], at: PlotPoint): PlotEdit | null {
  if (points.length >= spec.maximumPoints || points.some(([x]) => Math.abs(x - at[0]) < spec.step)) return null;
  const found = points.findIndex(([x]) => x > at[0]);
  const selected = found < 0 ? points.length : found;
  return { points: [...points.slice(0, selected), at, ...points.slice(selected)], selected };
}

/** ➗️ A new point on the curve halfway to the right of `selected`, else halfway into the widest gap (the first of equals). */
export function addPlotPoint(spec: PlotSpec, points: readonly PlotPoint[], selected: number | null): PlotEdit | null {
  const roomy = (index: number): boolean => index >= 0 && index + 1 < points.length && points[index + 1]![0] - points[index]![0] >= 2 * spec.step;
  let gap = selected !== null && roomy(selected) ? selected : -1;
  if (gap < 0) {
    points.forEach(([x], index) => {
      if (roomy(index) && (gap < 0 || points[index + 1]![0] - x > points[gap + 1]![0] - points[gap]![0])) gap = index;
    });
  }
  if (gap < 0) return null;
  const x = snap((points[gap]![0] + points[gap + 1]![0]) / 2, spec.domain.x[0], spec.step);
  const y = clamp(snap(samplePlot(points, spec.interpolation, x), spec.domain.y[0], spec.step), spec.domain.y[0], spec.domain.y[1]);
  return insertPlotPoint(spec, points, [x, y]);
}

/** ➖️ The plot without one point; the selection moves to its left neighbour's successor. */
export function removePlotPoint(spec: PlotSpec, points: readonly PlotPoint[], index: number): PlotEdit | null {
  if (points.length <= spec.minimumPoints || index < 0 || index >= points.length) return null;
  return { points: points.filter((_, at) => at !== index), selected: Math.min(index, points.length - 2) };
}

/** ⌨️ One key on the selected point, `null` for a key the plot does not take. `Tab` past either end is not taken, so focus
 * leaves the plot. A key that changes nothing is still taken and returns the same `points`. */
export function plotKey(spec: PlotSpec, points: readonly PlotPoint[], selected: number, key: string, shift: boolean): PlotEdit | null {
  const current = clamp(selected, 0, points.length - 1);
  const stay: PlotEdit = { points, selected: current };
  if (key === "Tab") {
    const next = current + (shift ? -1 : 1);
    return next < 0 || next >= points.length ? null : { points, selected: next };
  }
  const distance = spec.step * (shift ? PLOT_SHIFT_STEPS : 1);
  const offsets: Record<string, PlotPoint> = { ArrowLeft: [-distance, 0], ArrowRight: [distance, 0], ArrowUp: [0, distance], ArrowDown: [0, -distance] };
  const offset = offsets[key];
  if (offset) {
    const [x, y] = points[current]!;
    const moved = movePlotPoint(spec, points, current, [x + offset[0], y + offset[1]]);
    return moved[current]![0] === x && moved[current]![1] === y ? stay : { points: moved, selected: current };
  }
  if (key === "Delete" || key === "Backspace") return removePlotPoint(spec, points, current) ?? stay;
  if (key === "+" || key === "=" || key === "Insert") return addPlotPoint(spec, points, current) ?? stay;
  return null;
}

/** 🏷️ The name of one point from the producer's template. */
export function plotPointLabel(template: string, points: readonly PlotPoint[], index: number): string {
  const [x, y] = points[index]!;
  return template.replace("{number}", String(index + 1)).replace("{count}", String(points.length)).replace("{x}", String(x)).replace("{y}", String(y));
}

/** 📍️ The extension id a host registers the plot under. */
export const POINT_PLOT_EXTENSION_ID = "semio.ui.point-plot@1";

/** 🧾️ The props of the extension, as `../🧬️schema/🔣️.json` states them. */
export type PointPlotExtensionProps = PlotSpec & {
  readonly points: readonly PlotPoint[];
  readonly disabled: boolean;
  readonly hostContentHeight: number;
  readonly labels: { readonly plot: string; readonly point: string; readonly instructions: string };
};

const isPair = (value: unknown): value is PlotPoint => Array.isArray(value) && value.length === 2 && value.every(Number.isFinite);

/** 📖️ The props a plot node states, `null` for any other shape or for points that do not rise. */
export function parsePointPlotProps(value: unknown): PointPlotExtensionProps | null {
  const props = value as Partial<PointPlotExtensionProps> | null;
  if (typeof props !== "object" || props === null) return null;
  const { points, domain, step, interpolation, minimumPoints, maximumPoints, disabled, hostContentHeight, labels } = props;
  if (!Array.isArray(points) || points.length < 1 || points.length > 64 || !points.every(isPair) || points.some((point, index) => index > 0 && point[0] <= points[index - 1]![0])) return null;
  if (!domain || !isPair(domain.x) || !isPair(domain.y) || domain.x[1] <= domain.x[0] || domain.y[1] <= domain.y[0]) return null;
  if (!(typeof step === "number" && step > 0) || (interpolation !== "linear" && interpolation !== "monotone")) return null;
  if (!Number.isInteger(minimumPoints) || !Number.isInteger(maximumPoints) || typeof disabled !== "boolean" || !Number.isFinite(hostContentHeight)) return null;
  if (!labels || typeof labels.plot !== "string" || typeof labels.point !== "string" || typeof labels.instructions !== "string") return null;
  return props as PointPlotExtensionProps;
}
