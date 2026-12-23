/** 🖊️ The pen-pressure law of a brush stroke, twin of the Rust `segment_coverage`: one pressure byte per point, interpolated
 * along each segment, scaling the brush radius, the coverage or both. */

/** 💪️ The pressure of a mouse, a keyboard and every device that reports none. */
export const FULL_PRESSURE = 255;

/** ✒️ The pressures of a stroke's points and what they scale. */
export type StrokePen = { readonly pressures: readonly number[]; readonly size: boolean; readonly opacity: boolean };

/** 🔢️ A device pressure in `0..1` as the byte a stroke stores; a value that is no number is full pressure. */
export function quantizePressure(value: number): number {
  return Number.isFinite(value) ? Math.round(Math.max(0, Math.min(1, value)) * 255) : FULL_PRESSURE;
}

/** 🖌️ The coverage byte of the pixel centred at `px`, `py` under the segment that ends at point `index`. */
export function segmentCoverage(points: readonly (readonly [number, number])[], pen: StrokePen | undefined, size: number, hardness: number, px: number, py: number, index: number): number {
  const start = Math.max(0, index - 1), from = points[start]!, to = points[index]!, reach = size / 2;
  if (px < Math.min(from[0], to[0]) - reach || px > Math.max(from[0], to[0]) + reach || py < Math.min(from[1], to[1]) - reach || py > Math.max(from[1], to[1]) + reach) return 0;
  const dx = to[0] - from[0], dy = to[1] - from[1], length = dx * dx + dy * dy;
  const t = length === 0 ? 0 : Math.max(0, Math.min(1, ((px - from[0]) * dx + (py - from[1]) * dy) / length));
  const across = px - from[0] - t * dx, along = py - from[1] - t * dy, distance = Math.sqrt(across * across + along * along);
  const first = pen?.pressures[start] ?? FULL_PRESSURE, pressure = first + ((pen?.pressures[index] ?? FULL_PRESSURE) - first) * t;
  const radius = pen?.size ? (reach * pressure) / 255 : reach;
  if (radius <= 0 || distance > radius) return 0;
  const core = radius * hardness;
  const amount = distance <= core ? 255 : Math.round(Math.max(0, Math.min(255, (255 * (radius - distance)) / (radius - core))));
  return pen?.opacity ? Math.round((amount * pressure) / 255) : amount;
}
