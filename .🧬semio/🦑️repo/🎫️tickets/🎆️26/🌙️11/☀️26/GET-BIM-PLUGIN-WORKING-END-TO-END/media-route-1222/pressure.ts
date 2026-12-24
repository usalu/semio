/** 🩹️ Stand-in for `🧰️framework/🔨️modules/🔲️pixels/🖊️pressure/🟦️.ts`, which no origin had published on 22.12. at 18:20. It paints the round
 * brush the editing module drew itself before that module existed and ignores pen pressure. Delete it when the module arrives. */

/** 🖊️ The pen settings a brush may carry; this stand-in does not read them. */
export type StrokePen = Readonly<Record<string, unknown>>;

/** 🎨️ How strongly (0..255) one segment of a stroke covers a point. */
export function segmentCoverage(points: readonly (readonly [number, number])[], _pen: StrokePen | undefined, size: number, hardness: number, x: number, y: number, index: number): number {
  const from = points[Math.max(0, index - 1)]!, to = points[index]!;
  const dx = to[0] - from[0], dy = to[1] - from[1], length = dx * dx + dy * dy;
  const t = length === 0 ? 0 : Math.max(0, Math.min(1, ((x - from[0]) * dx + (y - from[1]) * dy) / length));
  const across = x - from[0] - t * dx, along = y - from[1] - t * dy;
  const distance = Math.sqrt(across * across + along * along), radius = size / 2, core = radius * hardness;
  return distance > radius ? 0 : distance <= core ? 255 : Math.round(Math.max(0, Math.min(255, (255 * (radius - distance)) / (radius - core))));
}
