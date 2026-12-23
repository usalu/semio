/** 🖼️ Artboard frames `[x, y, width, height]`: presets, gestures, membership, placement, naming and export selection. */

export type ArtboardFrame = readonly [number, number, number, number];
export type ArtboardPreset = { readonly id: string; readonly en: string; readonly de: string; readonly width: number; readonly height: number };

/** 📏️ The smallest artboard edge a gesture may author. */
export const ARTBOARD_EDGE_MINIMUM = 1;
/** ↔️ The space left between an artboard and its duplicate. */
export const ARTBOARD_DUPLICATE_GAP = 100;

const preset = (id: string, en: string, de: string, width: number, height: number): ArtboardPreset => ({ id, en, de, width, height });

/** 📇️ The offered presets in menu order; paper sizes are points, as the PDF writer maps one unit to one point. */
export const ARTBOARD_PRESETS: readonly ArtboardPreset[] = [
  preset("square", "Square", "Quadrat", 1024, 1024),
  preset("a4", "A4", "A4", 595, 842),
  preset("a3", "A3", "A3", 842, 1191),
  preset("letter", "Letter", "US-Letter", 612, 792),
  preset("fullHd", "Full HD screen", "Full-HD-Bildschirm", 1920, 1080),
  preset("laptop", "Laptop screen", "Laptop-Bildschirm", 1440, 900),
  preset("hd", "HD screen", "HD-Bildschirm", 1280, 720),
  preset("tablet", "Tablet screen", "Tablet-Bildschirm", 768, 1024),
  preset("phone", "Phone screen", "Telefon-Bildschirm", 390, 844),
];

/** ✏️ The frame of a create drag, `null` while either edge is below the minimum. */
export function artboardDragFrame(start: readonly [number, number], end: readonly [number, number], square: boolean, centred: boolean): ArtboardFrame | null {
  let delta: [number, number] = [end[0] - start[0], end[1] - start[1]];
  if (square) {
    const side = Math.max(Math.abs(delta[0]), Math.abs(delta[1]));
    delta = [delta[0] < 0 ? -side : side, delta[1] < 0 ? -side : side];
  }
  const axis = (at: 0 | 1): [number, number] => centred ? [start[at] - Math.abs(delta[at]), 2 * Math.abs(delta[at])] : [Math.min(start[at], start[at] + delta[at]), Math.abs(delta[at])];
  const [[x, width], [y, height]] = [axis(0), axis(1)];
  return [x, y, width, height].every(Number.isFinite) && width >= ARTBOARD_EDGE_MINIMUM && height >= ARTBOARD_EDGE_MINIMUM ? [x, y, width, height] : null;
}

/** 🎛️ The frame after an axis-aligned handle matrix, mirrored drags normalised and edges kept at the minimum. */
export function artboardTransformedFrame([x, y, width, height]: ArtboardFrame, [a, , , d, e, f]: readonly [number, number, number, number, number, number]): ArtboardFrame | null {
  const span = (low: number, high: number): [number, number] => [Math.min(low, high), Math.max(Math.abs(high - low), ARTBOARD_EDGE_MINIMUM)];
  const [left, across] = span(a * x + e, a * (x + width) + e);
  const [top, down] = span(d * y + f, d * (y + height) + f);
  return [left, top, across, down].every(Number.isFinite) ? [left + 0, top + 0, across, down] : null;
}

/** 🎯️ The topmost artboard under a world point. */
export function artboardAt(frames: readonly ArtboardFrame[], [px, py]: readonly [number, number]): number | null {
  for (let index = frames.length - 1; index >= 0; index--) {
    const [x, y, width, height] = frames[index]!;
    if (px >= x && px <= x + width && py >= y && py <= y + height) return index;
  }
  return null;
}

/** 🏠️ The artboard a layer belongs to: the topmost one holding the centre of its bounds. */
export function artboardOf(frames: readonly ArtboardFrame[], [x, y, width, height]: ArtboardFrame): number | null {
  return artboardAt(frames, [x + width / 2, y + height / 2]);
}

/** 📦️ Whether bounds lie fully inside a frame, which makes a layer move and duplicate with it. */
export function artboardContains([x, y, width, height]: ArtboardFrame, [left, top, across, down]: ArtboardFrame): boolean {
  return left >= x && top >= y && left + across <= x + width && top + down <= y + height;
}

/** 🌐️ The frame around every artboard, `null` without any. */
export function artboardUnion(frames: readonly ArtboardFrame[]): ArtboardFrame | null {
  if (frames.length === 0) return null;
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const [x, y, width, height] of frames) [x0, y0, x1, y1] = [Math.min(x0, x), Math.min(y0, y), Math.max(x1, x + width), Math.max(y1, y + height)];
  return [x0, y0, x1 - x0, y1 - y0];
}

/** 📋️ Where the duplicate of `frames[index]` goes: right of every artboard, at the same height. */
export function artboardDuplicateOrigin(frames: readonly ArtboardFrame[], index: number): [number, number] | null {
  const source = frames[index];
  if (!source) return null;
  return [frames.reduce((right, frame) => Math.max(right, frame[0] + frame[2]), -Infinity) + ARTBOARD_DUPLICATE_GAP, source[1]];
}

/** 🔢️ The first unused `stem n` name, counting from one. */
export function artboardNextName(names: readonly string[], stem: string): string {
  const used = new Set(names);
  let number = 1;
  while (used.has(`${stem} ${number}`)) number++;
  return `${stem} ${number}`;
}

/** 📤️ The document-order indices of the requested artboards; empty requests none and an unknown id refuses. */
export function artboardExportSelection(ids: readonly string[], requested: readonly string[]): number[] | null {
  const known = new Map(ids.map((id, index) => [id, index]));
  const indices = new Set<number>();
  for (const id of requested) {
    const index = known.get(id);
    if (index === undefined) return null;
    indices.add(index);
  }
  return [...indices].sort((a, b) => a - b);
}
