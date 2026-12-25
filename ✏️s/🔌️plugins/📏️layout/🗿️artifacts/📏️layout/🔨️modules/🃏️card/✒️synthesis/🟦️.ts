/** ✒️ Weight and slant synthesised from one regular face, the TypeScript side of the card contract's synthesis. */
export const EMBOLDEN = 0.03;
export const SLANT = 0.2;

/** 🔁️ Where each copy of a glyph's contours sits, in embolden offsets with y pointing down. */
export function weightOffsets(bold: boolean): readonly (readonly [number, number])[] {
  return bold ? [[0, 0], [1, 0], [0, -1], [1, -1]] : [[0, 0]];
}
