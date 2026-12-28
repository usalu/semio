/** 🎞️ Painting a canvas in horizontal bands: which rows a band holds and which rows of a shape it needs, so that shapes and effects keep their unbanded geometry. Twin of the Rust module. */

/** 📐️ One tile row of the banded compositor, and a multiple of the JPEG unit height. */
export const BAND_ROWS = 256;

/** 📦️ The canvas rows `top .. top + rows`. */
export type Band = { readonly top: number; readonly rows: number };

export const bandCount = (height: number): number => Math.ceil(height / BAND_ROWS);

export function band(height: number, index: number): Band | null {
  if (index >= bandCount(height)) return null;
  const top = index * BAND_ROWS;
  return { top, rows: Math.min(BAND_ROWS, height - top) };
}

/** ✂️ The rows of a shape covering the canvas rows `top .. bottom` that a band needs with `margin` rows around it: the first one counted from `top`, and how many. */
export function shapeRows(top: number, bottom: number, held: Band, margin: number): { readonly first: number; readonly count: number } | null {
  const low = Math.max(top, held.top - margin);
  const high = Math.min(bottom, held.top + held.rows + margin);
  return high > low ? { first: low - top, count: high - low } : null;
}
