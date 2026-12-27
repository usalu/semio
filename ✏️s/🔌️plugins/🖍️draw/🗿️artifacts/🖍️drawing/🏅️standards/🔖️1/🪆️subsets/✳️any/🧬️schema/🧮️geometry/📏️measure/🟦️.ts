/** 📏️ The distances shown while Alt is held: between the selection's box and the box under the pointer, and from a point to an outline; twin of the Rust module. */

/** 📦️ `[left, top, right, bottom]`. */
export type Box = readonly [number, number, number, number];
export type Point = readonly [number, number];
export type Distance = { readonly from: Point; readonly to: Point; readonly length: number };

const distance = (from: Point, to: Point): Distance => ({ from, to, length: Math.hypot(to[0] - from[0], to[1] - from[1]) });
const holds = (outer: Box, inner: Box): boolean => outer[0] <= inner[0] && outer[1] <= inner[1] && outer[2] >= inner[2] && outer[3] >= inner[3];
const middle = (aLow: number, aHigh: number, bLow: number, bHigh: number): number => {
  const low = Math.max(aLow, bLow), high = Math.min(aHigh, bHigh);
  return low <= high ? (low + high) / 2 : (aLow + aHigh) / 2;
};

/** 📏️ Four insets when one box holds the other, else the horizontal and vertical gaps; lines of no length are left out. */
export function boxDistances(selection: Box, target: Box): readonly Distance[] {
  const nested = holds(target, selection) ? { outer: target, inner: selection } : holds(selection, target) ? { outer: selection, inner: target } : null;
  if (nested) {
    const { outer, inner } = nested;
    const x = (inner[0] + inner[2]) / 2, y = (inner[1] + inner[3]) / 2;
    return [distance([outer[0], y], [inner[0], y]), distance([inner[2], y], [outer[2], y]), distance([x, outer[1]], [x, inner[1]]), distance([x, inner[3]], [x, outer[3]])].filter((line) => line.length > 0);
  }
  const lines: Distance[] = [];
  const y = middle(selection[1], selection[3], target[1], target[3]), x = middle(selection[0], selection[2], target[0], target[2]);
  if (selection[2] < target[0]) lines.push(distance([selection[2], y], [target[0], y]));
  else if (target[2] < selection[0]) lines.push(distance([target[2], y], [selection[0], y]));
  if (selection[3] < target[1]) lines.push(distance([x, selection[3]], [x, target[1]]));
  else if (target[3] < selection[1]) lines.push(distance([x, target[3]], [x, selection[1]]));
  return lines;
}

/** 🧿️ The shortest line from `point` to a flattened outline, `null` for an outline without points. */
export function outlineDistance(point: Point, outline: readonly Point[]): Distance | null {
  let best: Distance | null = null;
  for (let at = 0; at < outline.length; at += 1) {
    const a = outline[at]!, b = outline[Math.min(at + 1, outline.length - 1)]!;
    const dx = b[0] - a[0], dy = b[1] - a[1], squared = dx * dx + dy * dy;
    const t = squared === 0 ? 0 : Math.max(0, Math.min(1, ((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / squared));
    const line = distance(point, [a[0] + t * dx, a[1] + t * dy]);
    if (best === null || line.length < best.length) best = line;
  }
  return best;
}

/** 📐️ The line between two points: length, angle in degrees counter-clockwise on screen in (-180, 180], width and height. */
export type Span = { readonly length: number; readonly angle: number; readonly width: number; readonly height: number };

/** 📐️ Measures from `from` to `to` in document units, whose y axis points down. */
export function span(from: readonly [number, number], to: readonly [number, number]): Span {
  const [dx, dy] = [to[0] - from[0], to[1] - from[1]];
  const angle = dx === 0 && dy === 0 ? 0 : (Math.atan2(0 - dy, dx) * 180) / Math.PI;
  return { length: Math.hypot(dx, dy), angle, width: Math.abs(dx), height: Math.abs(dy) };
}
