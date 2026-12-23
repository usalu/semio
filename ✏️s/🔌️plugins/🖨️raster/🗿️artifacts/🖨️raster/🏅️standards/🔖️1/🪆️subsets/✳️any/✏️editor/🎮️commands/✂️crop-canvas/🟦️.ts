/** ✂️ The TypeScript twin of the crop commit: the canvas becomes a rectangle of document space; pixels stay. */
export type Canvas = { x: number; y: number; width: number; height: number };

const extent = (value: number): boolean => Number.isInteger(value) && value >= 1 && value <= 16384;

/** ✂️ The canvas change of `expected`; `null` when the rectangle stays, an error code when no compositor covers it. */
export function cropChange(payload: Canvas, expected: Canvas): { expected: Canvas; canvas: Canvas } | null | "raster.transform.invalid" {
  const { x, y, width, height } = payload;
  const origin = Number.isFinite(x) && Number.isFinite(y) && Math.abs(x) <= 1e6 && Math.abs(y) <= 1e6;
  if (!origin || !extent(width) || !extent(height) || width * height > 64 * 1024 * 1024) return "raster.transform.invalid";
  const same = x === expected.x && y === expected.y && width === expected.width && height === expected.height;
  return same ? null : { expected, canvas: { x, y, width, height } };
}
