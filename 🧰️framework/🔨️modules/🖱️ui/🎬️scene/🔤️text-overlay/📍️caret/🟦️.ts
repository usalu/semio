/** 📍️ Caret and selection geometry over the engine's published line stops, in UTF-16 offsets and field-local units. Stops with a frame lie on a curve: the caret stands along the normal, a selection is one piece per cluster and a point reads by arc length. */
import type { TextOverlayLine, TextOverlayStop } from "../🟦️.ts";

/** 🔷️ A point in field-local units. */
export type TextOverlayPoint = readonly [number, number];

/** 📍️ Where the caret of one offset stands. */
export interface TextOverlayCaret { readonly line: number; readonly x: number; readonly top: number; readonly height: number }

const first = (line: TextOverlayLine): number => line.stops[0]?.offset ?? 0;
const last = (line: TextOverlayLine): number => line.stops[line.stops.length - 1]?.offset ?? 0;

/** 🧵️ The line an offset is shown on: the last one starting at or before it. */
export function textOverlayLine(lines: readonly TextOverlayLine[], offset: number): number {
  for (let index = lines.length - 1; index >= 0; index -= 1) if (first(lines[index]!) <= offset) return index;
  return 0;
}

function xAt(line: TextOverlayLine, offset: number): number {
  let x = line.stops[0]?.x ?? 0;
  for (const stop of line.stops) if (stop.offset <= offset) x = stop.x;
  return x;
}

export function textOverlayCaret(lines: readonly TextOverlayLine[], offset: number): TextOverlayCaret | null {
  const index = textOverlayLine(lines, offset), line = lines[index];
  return line ? { line: index, x: xAt(line, offset), top: line.top, height: line.height } : null;
}

/** ↔️ The first and last offset the caret can take on one line; a wrapped line's end belongs to the next line. */
export function textOverlayLineBounds(lines: readonly TextOverlayLine[], index: number): [number, number] {
  const line = lines[index];
  if (!line) return [0, 0];
  const next = lines[index + 1];
  const wrapped = next !== undefined && first(next) === last(line);
  return [first(line), wrapped ? (line.stops[line.stops.length - 2]?.offset ?? first(line)) : last(line)];
}

const curved = (lines: readonly TextOverlayLine[]): boolean => lines.some((line) => line.stops.some((stop) => stop.frame));

/** 📐️ The caret of one stop from its top end to its bottom end. */
function upright(line: TextOverlayLine, stop: TextOverlayStop): [TextOverlayPoint, TextOverlayPoint] {
  if (!stop.frame) return [[stop.x, line.top], [stop.x, line.top + line.height]];
  const [x, y, tx, ty] = stop.frame;
  return [[x, y], [x - ty * line.height, y + tx * line.height]];
}

/** 🧭️ The distance from a point to one line's mid curve and the arc length of its nearest point. */
function nearestArc(line: TextOverlayLine, point: TextOverlayPoint): [number, number] {
  const middle = (stop: TextOverlayStop): TextOverlayPoint => {
    const [top, bottom] = upright(line, stop);
    return [(top[0] + bottom[0]) / 2, (top[1] + bottom[1]) / 2];
  };
  let found: [number, number] = [Infinity, 0];
  line.stops.forEach((stop, index) => {
    const next = line.stops[index + 1] ?? (line.stops.length === 1 ? stop : undefined);
    if (!next) return;
    const from = middle(stop), to = middle(next);
    const dx = to[0] - from[0], dy = to[1] - from[1], length = dx * dx + dy * dy;
    const along = length > 0 ? Math.min(1, Math.max(0, ((point[0] - from[0]) * dx + (point[1] - from[1]) * dy) / length)) : 0;
    const distance = Math.hypot(point[0] - from[0] - dx * along, point[1] - from[1] - dy * along);
    if (distance < found[0]) found = [distance, stop.x + (next.x - stop.x) * along];
  });
  return found;
}

/** 🧲️ The stop of line `index` whose arc length is nearest to `x`. */
function stopAt(lines: readonly TextOverlayLine[], index: number, x: number, cluster = false): number {
  const line = lines[index]!;
  const [, end] = textOverlayLineBounds(lines, index);
  if (cluster) {
    for (let at = 0; at + 1 < line.stops.length; at += 1) {
      const stop = line.stops[at]!, next = line.stops[at + 1]!;
      if (stop.offset <= end && x >= Math.min(stop.x, next.x) && x < Math.max(stop.x, next.x)) return stop.offset;
    }
  }
  let offset = first(line), distance = Infinity;
  for (const stop of line.stops) {
    if (stop.offset <= end && Math.abs(stop.x - x) < distance) [offset, distance] = [stop.offset, Math.abs(stop.x - x)];
  }
  return offset;
}

/** 🎯️ The nearest caret offset, or the containing cluster for a word press. */
export function textOverlayOffsetAt(lines: readonly TextOverlayLine[], point: TextOverlayPoint, cluster = false): number {
  if (curved(lines)) {
    let best: [number, number, number] = [Infinity, 0, 0];
    lines.forEach((line, index) => {
      const [distance, arc] = nearestArc(line, point);
      if (distance < best[0]) best = [distance, arc, index];
    });
    return stopAt(lines, best[2], best[1], cluster);
  }
  let index = lines.findIndex((line) => point[1] < line.top + line.height);
  if (index < 0) index = lines.length - 1;
  return lines[index] ? stopAt(lines, index, point[0], cluster) : 0;
}

/** ↕️ The offset one or more lines up or down, keeping the column `goal`; past the first or last line, the text's start or end. */
export function textOverlayVertical(lines: readonly TextOverlayLine[], offset: number, delta: number, goal: number): number {
  const target = textOverlayLine(lines, offset) + delta;
  if (target < 0) return lines[0] ? first(lines[0]) : 0;
  if (lines[target]) return stopAt(lines, target, goal);
  const end = lines[lines.length - 1];
  return end ? last(end) : 0;
}

/** 🟦️ One `[x, y, width, height]` per line the range covers; a selected line break shows as a quarter line height. */
export function textOverlaySelection(lines: readonly TextOverlayLine[], from: number, to: number): [number, number, number, number][] {
  const low = Math.min(from, to), high = Math.max(from, to);
  return lines.flatMap((line, index): [number, number, number, number][] => {
    const start = Math.max(low, first(line)), end = Math.min(high, last(line));
    const next = lines[index + 1];
    const broken = low <= last(line) && next !== undefined && first(next) > last(line) && high >= first(next);
    if (start >= end && !broken) return [];
    const a = xAt(line, start), b = xAt(line, end);
    return [[Math.min(a, b), line.top, Math.abs(b - a) + (broken ? line.height / 4 : 0), line.height]];
  });
}

/** 📍️ The caret as a segment from its top end to its bottom end. */
export function textOverlayCaretSegment(lines: readonly TextOverlayLine[], offset: number): [TextOverlayPoint, TextOverlayPoint] | null {
  const line = lines[textOverlayLine(lines, offset)];
  if (!line) return null;
  const stop = [...line.stops].reverse().find((entry) => entry.offset <= offset) ?? line.stops[0];
  return stop ? upright(line, stop) : null;
}

/** 🧩️ The selection as quads `[top start, top end, bottom end, bottom start]`: one per line, or one per cluster along a curve. */
export function textOverlaySelectionPieces(lines: readonly TextOverlayLine[], from: number, to: number): TextOverlayPoint[][] {
  if (!curved(lines)) return textOverlaySelection(lines, from, to).map(([x, y, width, height]) => [[x, y], [x + width, y], [x + width, y + height], [x, y + height]]);
  const low = Math.min(from, to), high = Math.max(from, to);
  return lines.flatMap((line) => line.stops.slice(0, -1).flatMap((stop, index) => {
    const next = line.stops[index + 1]!;
    if (stop.offset < low || next.offset > high) return [];
    const [top, bottom] = upright(line, stop), [nextTop, nextBottom] = upright(line, next);
    return [[top, nextTop, nextBottom, bottom]];
  }));
}
