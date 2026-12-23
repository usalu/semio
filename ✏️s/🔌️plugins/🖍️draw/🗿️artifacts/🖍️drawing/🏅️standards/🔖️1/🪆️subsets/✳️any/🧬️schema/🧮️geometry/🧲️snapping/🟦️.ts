/** 🧲️ Snapping of moving anchors to candidate lines indexed once per gesture, and to a grid. */

/** 📏️ Snap tolerance in screen pixels. */
export const SNAP_TOLERANCE_PX = 6;
const COINCIDENCE = 1e-7;

const SPACING_SCAN = 64;

type Line = [number, number, number];
type Span = [number, number, number, number];
type Run = { lines: [Line[], Line[]]; starts: [Span[], Span[]]; ends: [Span[], Span[]] };
export type SnapIndex = { runs: Run[] };
export type Snap = { delta: [number, number]; guides: [number, number, number, number][] };
type Cost = { distance: number; line: number; delta: number };
type Gap = { box: Span; from: number; to: number };

function sorted(lines: Line[]): Line[] {
  const merged: Line[] = [];
  for (const line of lines.filter(line => line.every(Number.isFinite)).sort((a, b) => a[0] - b[0])) {
    const kept = merged[merged.length - 1];
    if (kept !== undefined && kept[0] === line[0]) {
      kept[1] = Math.min(kept[1], line[1]);
      kept[2] = Math.max(kept[2], line[2]);
    } else merged.push([...line]);
  }
  return merged;
}

function lowerBound<T>(rows: readonly T[], under: (row: T) => boolean): number {
  let low = 0, high = rows.length;
  while (low < high) {
    const middle = (low + high) >> 1;
    if (under(rows[middle]!)) low = middle + 1;
    else high = middle;
  }
  return low;
}

function neighbours(lines: readonly Line[], value: number): readonly Line[] {
  const at = lowerBound(lines, line => line[0] < value);
  return lines.slice(Math.max(at - 1, 0), at + 1);
}

const overlaps = (span: Span, low: number, high: number): boolean => span[2] < high && span[3] > low;

/** ➕️ Indexes one more chunk of `[x, y, width, height]` boxes and points as its own run. */
export function extendSnapIndex(index: SnapIndex, boxes: readonly (readonly number[])[], points: readonly (readonly number[])[]): void {
  if (boxes.length === 0 && points.length === 0) return;
  const x: Line[] = [], y: Line[] = [], across: Span[] = [], down: Span[] = [];
  for (const box of boxes as readonly Span[]) {
    const [left, top, width, height] = box;
    for (const at of [left, left + width / 2, left + width]) x.push([at + 0, top, top + height]);
    for (const at of [top, top + height / 2, top + height]) y.push([at + 0, left, left + width]);
    if (box.every(Number.isFinite)) {
      across.push([left, left + width, top, top + height]);
      down.push([top, top + height, left, left + width]);
    }
  }
  for (const [px, py] of points as readonly [number, number][]) {
    x.push([px + 0, py, py]);
    y.push([py + 0, px, px]);
  }
  const by = (column: 0 | 1) => (spans: Span[]) => [...spans].sort((a, b) => a[column] - b[column]);
  index.runs.push({ lines: [sorted(x), sorted(y)], starts: [by(0)(across), by(0)(down)], ends: [by(1)(across), by(1)(down)] });
}

/** ➖️ Indexes authored candidate lines `[at, low, high]` per axis as their own run. */
export function extendSnapIndexLines(index: SnapIndex, [x, y]: readonly [Line[], Line[]]): void {
  index.runs.push({ lines: [sorted(x), sorted(y)], starts: [[], []], ends: [[], []] });
}

/** 🔗️ Takes over the runs of `other` without sorting them again. */
export function appendSnapIndex(index: SnapIndex, other: SnapIndex): void {
  for (const run of other.runs) index.runs.push(run);
}

/** 🏗️ Indexes the edges and centres of `[x, y, width, height]` boxes and the given points. */
export function snapIndex(boxes: readonly (readonly number[])[], points: readonly (readonly number[])[]): SnapIndex {
  const index: SnapIndex = { runs: [] };
  extendSnapIndex(index, boxes, points);
  return index;
}

function better(cost: Cost, best: Cost | undefined, tolerance: number): boolean {
  return cost.distance <= tolerance && (best === undefined || cost.distance < best.distance || (cost.distance === best.distance && cost.line < best.line));
}

function before(index: SnapIndex, axis: 0 | 1, limit: number, low: number, high: number): Span | undefined {
  let best: Span | undefined;
  for (const run of index.runs) {
    const spans = run.ends[axis], at = lowerBound(spans, span => span[1] <= limit);
    for (let next = at - 1; next >= Math.max(at - SPACING_SCAN, 0); next--) {
      const span = spans[next]!;
      if (!overlaps(span, low, high)) continue;
      if (best === undefined || span[1] > best[1] || (span[1] === best[1] && span[0] > best[0])) best = span;
      break;
    }
  }
  return best;
}

function after(index: SnapIndex, axis: 0 | 1, limit: number, low: number, high: number): Span | undefined {
  let best: Span | undefined;
  for (const run of index.runs) {
    const spans = run.starts[axis], at = lowerBound(spans, span => span[0] < limit);
    const span = spans.slice(at, at + SPACING_SCAN).find(span => overlaps(span, low, high));
    if (span !== undefined && (best === undefined || span[0] < best[0] || (span[0] === best[0] && span[1] < best[1]))) best = span;
  }
  return best;
}

function spacing(index: SnapIndex, axis: 0 | 1, moving: readonly number[], tolerance: number): { delta: number; guides: [number, number, number, number][] } | undefined {
  const start = moving[axis]!, size = moving[2 + axis]!;
  const low = moving[1 - axis]!, high = low + moving[3 - axis]!;
  const left = before(index, axis, start + tolerance, low, high), right = after(index, axis, start + size - tolerance, low, high);
  let best: { delta: number; target: number; gaps: [Gap, Gap] } | undefined;
  const offer = (target: number, first: Gap, second: Gap) => {
    const delta = target - start;
    if (Math.abs(delta) <= tolerance && (best === undefined || Math.abs(delta) < Math.abs(best.delta) || (Math.abs(delta) === Math.abs(best.delta) && target < best.target))) best = { delta, target, gaps: [first, second] };
  };
  if (left && right && right[0] - left[1] >= size) {
    const target = (left[1] + right[0] - size) / 2;
    offer(target, { box: left, from: left[1], to: target }, { box: right, from: target + size, to: right[0] });
  }
  if (left) {
    const outer = before(index, axis, left[0], low, high), gap = outer ? left[0] - outer[1] : 0;
    if (outer && gap > 0) offer(left[1] + gap, { box: outer, from: outer[1], to: left[0] }, { box: left, from: left[1], to: left[1] + gap });
  }
  if (right) {
    const outer = after(index, axis, right[1], low, high), gap = outer ? outer[0] - right[1] : 0;
    if (outer && gap > 0) offer(right[0] - gap - size, { box: right, from: right[0] - gap, to: right[0] }, { box: outer, from: right[1], to: outer[0] });
  }
  if (!best) return undefined;
  const guides = best.gaps.map(({ box, from, to }): [number, number, number, number] => {
    const lower = Math.max(low, box[2]), upper = Math.min(high, box[3]);
    const cross = lower < upper ? (lower + upper) / 2 : (low + high) / 2;
    return axis === 0 ? [from, cross, to, cross] : [cross, from, cross, to];
  });
  return { delta: best.delta, guides };
}

/** 🧲️ Snaps the moving x and y positions: per axis the nearest candidate line within `tolerancePx` screen pixels at `zoom`, else equal spacing of the `moving` box, else the nearest grid line; ties take the smaller line, then the earlier anchor. */
export function snap(index: SnapIndex, anchors: readonly [readonly number[], readonly number[]], grid: number | null, tolerancePx: number, zoom: number, moving: readonly number[] | null = null): Snap {
  const tolerance = tolerancePx / Math.max(zoom, 1e-6), result: Snap = { delta: [0, 0], guides: [] };
  if (!Number.isFinite(tolerance) || tolerance < 0) return result;
  const aligned = [false, false], spaced: [number, number, number, number][] = [];
  for (const axis of [0, 1] as const) {
    let best: Cost | undefined;
    for (const value of anchors[axis]) for (const run of index.runs) for (const line of neighbours(run.lines[axis], value)) {
      const cost = { distance: Math.abs(line[0] - value), line: line[0], delta: line[0] - value };
      if (better(cost, best, tolerance)) best = cost;
    }
    aligned[axis] = best !== undefined;
    const equal = best === undefined && moving !== null ? spacing(index, axis, moving, tolerance) : undefined;
    if (equal) spaced.push(...equal.guides);
    if (best === undefined && equal === undefined && grid !== null && Number.isFinite(grid) && grid > 0) for (const value of anchors[axis]) {
      const line = Math.floor(value / grid + 0.5) * grid;
      const cost = { distance: Math.abs(line - value), line, delta: line - value };
      if (better(cost, best, tolerance)) best = cost;
    }
    result.delta[axis] = equal?.delta ?? best?.delta ?? 0;
  }
  for (const axis of [0, 1] as const) {
    if (!aligned[axis]) continue;
    const other = axis === 0 ? 1 : 0;
    const moved = anchors[other].map(value => value + result.delta[other]);
    const emitted = new Set<number>();
    for (const value of anchors[axis]) {
      const target = value + result.delta[axis];
      const lines = index.runs.flatMap(run => neighbours(run.lines[axis], target)).filter(line => Math.abs(line[0] - target) <= COINCIDENCE);
      if (lines.length === 0 || emitted.has(lines[0]![0])) continue;
      const at = lines[0]![0];
      emitted.add(at);
      const low = moved.reduce((a, b) => Math.min(a, b), Math.min(...lines.map(line => line[1])));
      const high = moved.reduce((a, b) => Math.max(a, b), Math.max(...lines.map(line => line[2])));
      result.guides.push(axis === 0 ? [at, low, at, high] : [low, at, high, at]);
    }
  }
  result.guides.push(...spaced);
  return result;
}
