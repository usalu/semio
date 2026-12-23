/** 🧱️ A layer placement `[a, b, c, d, x, y]` in parent coordinates. */
export type Affine = readonly [number, number, number, number, number, number];

const PIVOTS: Record<string, readonly [number, number]> = { topLeft: [-1, -1], top: [0, -1], topRight: [1, -1], left: [-1, 0], center: [0, 0], right: [1, 0], bottomLeft: [-1, 1], bottom: [0, 1], bottomRight: [1, 1] };

/** 📍️ The layer-local point a pivot preset names on a layer centred on its origin. */
export function pivotPoint(preset: string, width: number, height: number): [number, number] | null {
  const unit = PIVOTS[preset];
  return unit ? [(unit[0] * width) / 2, (unit[1] * height) / 2] : null;
}

/** 🔗️ `next` with the other axis scaled by the same factor as the one `field` rewrote. */
export function proportional(previous: Affine, next: Affine, field: string): Affine {
  if (field !== "transformScaleX" && field !== "transformScaleY") return next;
  const [edited, partner] = field === "transformScaleX" ? [0, 2] : [2, 0];
  const length = previous[edited]! ** 2 + previous[edited + 1]! ** 2;
  if (length === 0) return next;
  const ratio = (next[edited]! * previous[edited]! + next[edited + 1]! * previous[edited + 1]!) / length;
  const result: number[] = [...next];
  result[partner]! *= ratio;
  result[partner + 1]! *= ratio;
  return result as unknown as Affine;
}

/** 📌️ `next` moved so `pivot` lands where `previous` put it. */
export function pinned(previous: Affine, next: Affine, pivot: readonly [number, number]): Affine {
  const [x, y] = pivot;
  return [next[0], next[1], next[2], next[3], previous[0] * x + previous[2] * y + previous[4] - next[0] * x - next[2] * y, previous[1] * x + previous[3] * y + previous[5] - next[1] * x - next[3] * y];
}

/** 📐️ `previous` skewed vertically by `degrees`; `null` at or beyond 89 degrees. */
export function skewedVertically(previous: Affine, degrees: number): Affine | null {
  if (!Number.isFinite(degrees) || Math.abs(degrees) >= 89) return null;
  const slope = Math.tan((degrees * Math.PI) / 180);
  const [a, b, c, d, x, y] = previous;
  return [a, b + slope * a, c, d + slope * c, x, y];
}
