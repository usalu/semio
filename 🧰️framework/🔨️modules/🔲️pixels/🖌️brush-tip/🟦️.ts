/** 🖌️ Twin of `🦀️.rs`: shaped tips, spacing, flow, pen pressure and tilt, stabiliser and replicated copies. */

export type TipShape = "round" | "square" | "diamond";
export type Tip = { shape: TipShape; size: number; hardness: number; roundness: number; angle: number; spacing: number; flow: number; pressureSize: boolean; pressureFlow: boolean; tilt: boolean };
export type Pose = { x: number; y: number; pressure: number; tilt: readonly [number, number] };
export type Stamp = { center: [number, number]; radius: number; roundness: number; axis: [number, number]; flow: number };

export function heading(degrees: number): [number, number] {
  const turns = degrees / 90;
  const quarter = Math.floor(turns + 0.5);
  const angle = (turns - quarter) * (Math.PI / 2);
  const square = angle * angle;
  let cosine = 1, sine = 1;
  for (let term = 9; term >= 1; term--) {
    cosine = 1 - (cosine * square) / ((2 * term - 1) * (2 * term));
    sine = 1 - (sine * square) / (2 * term * (2 * term + 1));
  }
  sine *= angle;
  return ([[cosine, sine], [-sine, cosine], [-cosine, -sine], [sine, -cosine]] as [number, number][])[((quarter % 4) + 4) % 4]!;
}

export function stabilise(points: readonly Pose[], strength: number): Pose[] {
  const pull = 1 - Math.min(0.95, Math.max(0, strength));
  const snap = (value: number) => Math.floor(value * 64 + 0.5) / 64;
  const result: Pose[] = [];
  for (const point of points) {
    const last = result.at(-1);
    result.push(last ? { ...point, x: snap(last.x + (point.x - last.x) * pull), y: snap(last.y + (point.y - last.y) * pull) } : point);
  }
  const last = result.at(-1), end = points.at(-1);
  if (last && end && (last.x !== end.x || last.y !== end.y)) result.push(end);
  return result;
}

function stamp(tip: Tip, x: number, y: number, pressure: number, tilt: readonly [number, number]): Stamp {
  const force = pressure / 255;
  const radius = (tip.size / 2) * (tip.pressureSize ? force : 1);
  const flow = tip.flow * (tip.pressureFlow ? force : 1);
  const lean = Math.sqrt(tilt[0] * tilt[0] + tilt[1] * tilt[1]);
  const leaning = tip.tilt && lean > 0;
  return { center: [x, y], radius, roundness: leaning ? tip.roundness * (1 - 0.75 * Math.min(1, lean / 90)) : tip.roundness, axis: leaning ? [tilt[0] / lean, tilt[1] / lean] : heading(tip.angle), flow };
}

export function stamps(tip: Tip, points: readonly Pose[]): Stamp[] {
  if (!(tip.size >= 0.1 && tip.size <= 4096 && tip.hardness >= 0 && tip.hardness <= 1 && tip.roundness >= 0.05 && tip.roundness <= 1 && Math.abs(tip.angle) <= 360 && tip.spacing >= 0.01 && tip.spacing <= 5 && tip.flow >= 0 && tip.flow <= 1)) throw new RangeError("invalid tip");
  if (!points.length || !points.every((p) => Number.isFinite(p.x) && Number.isFinite(p.y))) throw new RangeError("invalid points");
  const step = Math.max(0.5, tip.spacing * tip.size);
  const first = points[0]!;
  const result = [stamp(tip, first.x, first.y, first.pressure, first.tilt)];
  let travelled = 0;
  for (let i = 1; i < points.length; i++) {
    const from = points[i - 1]!, to = points[i]!;
    const dx = to.x - from.x, dy = to.y - from.y;
    const length = Math.sqrt(dx * dx + dy * dy);
    let at = step - travelled;
    for (; at <= length; at += step) {
      if (result.length === 1 << 17) throw new RangeError("too many stamps");
      const t = at / length;
      result.push(stamp(tip, from.x + dx * t, from.y + dy * t, from.pressure + (to.pressure - from.pressure) * t, [from.tilt[0] + (to.tilt[0] - from.tilt[0]) * t, from.tilt[1] + (to.tilt[1] - from.tilt[1]) * t]));
    }
    travelled = length - (at - step);
  }
  return result;
}

export function replicate(drawn: readonly Stamp[], copy: (points: [number, number][]) => [number, number][][]): Stamp[] {
  const points = drawn.flatMap((s): [number, number][] => [s.center, [s.center[0] + s.axis[0] * 1024, s.center[1] + s.axis[1] * 1024]]);
  return copy(points).flatMap((moved) => drawn.map((s, i): Stamp => {
    const center = moved[i * 2]!, end = moved[i * 2 + 1]!;
    const x = end[0] - center[0], y = end[1] - center[1];
    const length = Math.sqrt(x * x + y * y);
    return { ...s, center, axis: [x / length, y / length] };
  }));
}

export function coverage(s: Stamp, shape: TipShape, hardness: number, px: number, py: number): number {
  const x = px - s.center[0], y = py - s.center[1];
  const along = x * s.axis[0] + y * s.axis[1];
  const across = (y * s.axis[0] - x * s.axis[1]) / s.roundness;
  const distance = shape === "round" ? Math.sqrt(along * along + across * across) : shape === "square" ? Math.max(Math.abs(along), Math.abs(across)) : Math.abs(along) + Math.abs(across);
  const soft = Math.max(1, s.radius * (1 - hardness));
  return Math.min(1, Math.max(0, (s.radius + 0.5 - distance) / soft));
}

export function accumulate(list: readonly Stamp[], shape: TipShape, hardness: number, left: number, top: number, width: number, accumulated: Float64Array): void {
  const height = accumulated.length / width;
  for (const s of list) {
    if (!(s.radius > 0 && s.flow > 0)) continue;
    const reach = s.radius * 1.5 + 1;
    const span = (center: number, origin: number, count: number): [number, number] => [Math.min(count, Math.max(0, Math.floor(center - reach - origin))), Math.min(count, Math.max(0, Math.ceil(center + reach - origin)))];
    const [y0, y1] = span(s.center[1], top, height), [x0, x1] = span(s.center[0], left, width);
    for (let row = y0; row < y1; row++) for (let column = x0; column < x1; column++) {
      const share = coverage(s, shape, hardness, left + column + 0.5, top + row + 0.5) * s.flow;
      accumulated[row * width + column]! += share * (1 - accumulated[row * width + column]!);
    }
  }
}
