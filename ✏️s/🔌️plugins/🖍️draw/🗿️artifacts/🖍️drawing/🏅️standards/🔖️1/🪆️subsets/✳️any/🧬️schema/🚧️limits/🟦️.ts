/** 🚧️ Mirrors `🦀️.rs`: nothing created on this copy takes a drawing past a limit; replay, remote edits and loads are not judged. */

export const DRAWING_SHOWN_LAYERS = 1_024;
export const DRAWING_SHOWN_ASSETS = 1_024;
export const DRAWING_SHOWN_SEGMENTS = 65_536;
export const DRAWING_EDITABLE_ITEMS = 4_096;

export interface DrawingSize { readonly layers: number; readonly roots: number; readonly assets: number; readonly segments: number }
export interface DrawingExcess { readonly code: "drawing.layer.too-many" | "drawing.asset.too-many" | "drawing.path.too-many-segments" | "drawing.layer.too-many-items"; readonly count: number; readonly limit: number }
export type DrawingSizedLayer = { readonly kind: string; readonly children?: readonly unknown[]; readonly segments?: readonly unknown[] };

/** 📏️ Counts every layer, the ones nested in groups included; a Boolean names its operands and nests none. */
export function drawingSize(layers: readonly DrawingSizedLayer[], assets: number): DrawingSize {
  const pending = [...layers];
  let count = 0;
  let segments = 0;
  for (let node = pending.pop(); node !== undefined; node = pending.pop()) {
    count += 1;
    if (node.kind === "group") for (const child of node.children ?? []) pending.push(child as DrawingSizedLayer);
    if (node.kind === "path") segments += node.segments?.length ?? 0;
  }
  return { layers: count, roots: layers.length, assets, segments };
}

/** 🚨️ The first limit that going from `before` to `after` passes: a count may reach its limit or stay where it already is. */
export function drawingExcess(before: DrawingSize, after: DrawingSize): DrawingExcess | null {
  const rows = [
    ["drawing.layer.too-many", before.layers, after.layers, DRAWING_SHOWN_LAYERS],
    ["drawing.asset.too-many", before.assets, after.assets, DRAWING_SHOWN_ASSETS],
    ["drawing.path.too-many-segments", before.segments, after.segments, DRAWING_SHOWN_SEGMENTS],
    ["drawing.layer.too-many-items", before.roots + before.assets, after.roots + after.assets, DRAWING_EDITABLE_ITEMS],
  ] as const;
  const passed = rows.find(([, held, count, limit]) => count > Math.max(held, limit));
  return passed === undefined ? null : { code: passed[0], count: passed[2], limit: passed[3] };
}
