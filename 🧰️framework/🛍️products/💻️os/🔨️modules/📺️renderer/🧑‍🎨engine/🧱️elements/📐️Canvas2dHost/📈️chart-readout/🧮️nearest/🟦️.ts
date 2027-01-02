/** 🧮️ The pure half of the chart readout: parsing the meta records, the nearest point of a pointer and the keyboard walk. */

export type ChartPointV1 = readonly [x: number, top: number, bottom: number, at: string, value: string];
export type ChartSeriesV1 = { readonly name: string; readonly points: readonly ChartPointV1[] };
type PreparedChartSeriesV1 = ChartSeriesV1 & { readonly ascendingX: boolean };
export type ChartReadoutV1 = { readonly plot: readonly [number, number, number, number]; readonly label: string; readonly hint: string; readonly series: readonly PreparedChartSeriesV1[] };
export type ChartCursorV1 = { readonly series: number; readonly point: number };
export type ChartStepV1 = { readonly cursor: ChartCursorV1 | null };

export const CHART_HOVER_TOLERANCE = 12;
export const CHART_LARGE_STEP = 10;

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);

function readHeader(value: unknown): Omit<ChartReadoutV1, "series"> | null {
  if (!isRecord(value) || typeof value.label !== "string" || typeof value.hint !== "string") return null;
  const {plot, label, hint} = value;
  if (!Array.isArray(plot) || plot.length !== 4 || !Number.isFinite(plot[0]) || !Number.isFinite(plot[1]) || !Number.isFinite(plot[2]) || !Number.isFinite(plot[3])) return null;
  return {plot: [plot[0], plot[1], plot[2], plot[3]], label, hint};
}

function prepareSeries(value: unknown): PreparedChartSeriesV1 | null {
  if (!isRecord(value) || typeof value.name !== "string" || !Array.isArray(value.points) || value.points.length === 0) return null;
  let previous = -Infinity, ascendingX = true;
  for (const point of value.points) {
    if (!Array.isArray(point) || point.length !== 5) return null;
    const [x, top, bottom, at, label] = point;
    if (!Number.isFinite(x) || !Number.isFinite(top) || !Number.isFinite(bottom) || typeof at !== "string" || typeof label !== "string") return null;
    if (x < previous) ascendingX = false;
    previous = x;
  }
  return {name: value.name, points: value.points, ascendingX};
}

/** 🔎️ Reads valid chart metadata while the other canvas layers keep their original records. */
export function chartReadoutV1(records: readonly unknown[]): ChartReadoutV1 | null {
  let header: Omit<ChartReadoutV1, "series"> | null = null;
  const series: PreparedChartSeriesV1[] = [];
  for (const record of records) {
    if (!isRecord(record) || record.role !== "meta") continue;
    header ??= readHeader(record.chartReadout);
    const prepared = prepareSeries(record.chartSeries);
    if (prepared) series.push(prepared);
  }
  return header && series.length > 0 ? {...header, series} : null;
}

/** 🔬️ The earliest sample at the minimum distance, including ties that round to the same floating-point distance. */
function nearestInAscendingX(points: readonly ChartPointV1[], x: number): number {
  let first = 0;
  let end = points.length;
  while (first < end) {
    const middle = Math.floor((first + end) / 2);
    if (points[middle]![0] < x) first = middle + 1;
    else end = middle;
  }
  const right = first;
  if (right === 0) return 0;
  const leftDistance = Math.abs(points[right - 1]![0] - x);
  if (right < points.length && Math.abs(points[right]![0] - x) < leftDistance) return right;

  first = 0;
  end = right - 1;
  while (first < end) {
    const middle = Math.floor((first + end) / 2);
    if (Math.abs(points[middle]![0] - x) > leftDistance) first = middle + 1;
    else end = middle;
  }
  return first;
}

function nearestInX(series: PreparedChartSeriesV1, x: number): number {
  const { points, ascendingX } = series;
  if (ascendingX && Number.isFinite(x)) return nearestInAscendingX(points, x);
  let best = 0;
  for (let index = 1; index < points.length; index += 1) if (Math.abs(points[index]![0] - x) < Math.abs(points[best]![0] - x)) best = index;
  return best;
}

/** 🎯️ The point a pointer at `(x, y)` in chart pixels reads: per series the closest sample along x, among those the closest
 * along y; `null` outside the plot. */
export function chartNearestV1(chart: ChartReadoutV1, x: number, y: number, tolerance = CHART_HOVER_TOLERANCE): ChartCursorV1 | null {
  const [left, top, right, bottom] = chart.plot;
  if (x < left - tolerance || x > right + tolerance || y < top - tolerance || y > bottom + tolerance) return null;
  let best: ChartCursorV1 | null = null;
  let distance: readonly [number, number] = [Infinity, Infinity];
  chart.series.forEach((series, at) => {
    const index = nearestInX(series, x);
    const [px, high, low] = series.points[index]!;
    const next = [Math.max(high - y, y - low, 0), Math.abs(px - x)] as const;
    if (next[0] < distance[0] || (next[0] === distance[0] && next[1] < distance[1])) {
      best = { series: at, point: index };
      distance = next;
    }
  });
  return best;
}

/** 🧷️ `cursor` held inside a chart that may have changed under it. */
export function chartClampV1(chart: ChartReadoutV1, cursor: ChartCursorV1): ChartCursorV1 {
  const series = Math.min(cursor.series, chart.series.length - 1);
  return { series, point: Math.min(cursor.point, chart.series[series]!.points.length - 1) };
}

/** ⌨️ What one key does, `null` for keys left to the app. Left and right walk the points, up and down the series, or the points when there is one series. */
export function chartStepV1(chart: ChartReadoutV1, cursor: ChartCursorV1 | null, key: string, shiftKey: boolean): ChartStepV1 | null {
  if (key === "Escape") return cursor ? { cursor: null } : null;
  const along: Readonly<Record<string, number>> = { ArrowLeft: shiftKey ? -CHART_LARGE_STEP : -1, ArrowRight: shiftKey ? CHART_LARGE_STEP : 1, PageDown: -CHART_LARGE_STEP, PageUp: CHART_LARGE_STEP, Home: -Infinity, End: Infinity };
  const across: Readonly<Record<string, number>> = { ArrowUp: 1, ArrowDown: -1 };
  const stride = key in along ? along[key]! : chart.series.length === 1 ? across[key] : undefined;
  if (stride === undefined && !(key in across)) return null;
  if (!cursor) return { cursor: { series: 0, point: key === "End" ? chart.series[0]!.points.length - 1 : 0 } };
  const held = chartClampV1(chart, cursor);
  const points = chart.series[held.series]!.points;
  if (stride !== undefined) return { cursor: { series: held.series, point: Math.min(Math.max(held.point + stride, 0), points.length - 1) } };
  const series = Math.min(Math.max(held.series + across[key]!, 0), chart.series.length - 1);
  return { cursor: { series, point: series === held.series ? held.point : nearestInX(chart.series[series]!, points[held.point]![0]) } };
}

/** 🗣️ The sentence of one point; the series is named only when there is more than one. */
export function chartSentenceV1(chart: ChartReadoutV1, cursor: ChartCursorV1): string {
  const held = chartClampV1(chart, cursor);
  const series = chart.series[held.series]!;
  const [, , , at, value] = series.points[held.point]!;
  return chart.series.length > 1 ? `${series.name}, ${at}: ${value}` : `${at}: ${value}`;
}
