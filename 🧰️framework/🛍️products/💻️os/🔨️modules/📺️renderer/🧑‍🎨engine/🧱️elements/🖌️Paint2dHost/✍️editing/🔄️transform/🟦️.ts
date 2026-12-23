/** 🕹️ What the move, free transform and crop tools act on, read from the paint scene: the TypeScript twin of the subjects in
 * `🗺️surface/🎨️paint/🕹️transform-tool/🦀️.rs`. */
import { apply, IDENTITY, multiply, type CropRect, type Frame, type Matrix } from "../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/🔄️transform-gesture/🟦️.ts";
import { maskLayers, pixelLayers } from "../🟦️.ts";

export type TransformTool = "transformMove" | "transformFree" | "transformCrop";
export const isTransformTool = (utility: string): utility is TransformTool => utility === "transformMove" || utility === "transformFree" || utility === "transformCrop";
export type SelectionSpans = Readonly<{ layerId: string; target: "pixels" | "mask"; width: number; height: number; spans: readonly Readonly<{ start: number; length: number; coverage: number }>[] }>;
export type Picture = Readonly<{ key: string; placement: Matrix }>;
export type Subject = Readonly<{ layerId: string; selection: "pixels" | "mask" | null; frame: Frame; world: Matrix; images: readonly Picture[] }>;
type Layer = { kind?: string; id?: string; visible?: boolean; locked?: boolean; width?: number; height?: number; imageKey?: string; transform?: { x: number; y: number; a: number; b: number; c: number; d: number }; children?: Layer[] };
type Extents = Record<string, { width?: number | null; height?: number | null } | undefined>;
type Bounds = [number, number, number, number];

const matrixOf = (layer: Layer): Matrix => (layer.transform ? [layer.transform.a, layer.transform.b, layer.transform.c, layer.transform.d, layer.transform.x, layer.transform.y] : IDENTITY);
const emptyBounds = (): Bounds => [Infinity, Infinity, -Infinity, -Infinity];
const rootLayers = (documentJson: string): Layer[] => {
  try { return (JSON.parse(documentJson) as { layers?: Layer[] }).layers ?? []; } catch { return []; }
};

function find(layers: readonly Layer[], id: string, parent: Matrix): { parent: Matrix; layer: Layer } | null {
  for (const layer of layers) {
    if (layer.visible === false || layer.locked === true) continue;
    if (layer.id === id && (layer.kind === "pixel" || layer.kind === "group")) return { parent, layer };
    if (layer.kind === "group") {
      const found = find(layer.children ?? [], id, multiply(parent, matrixOf(layer)));
      if (found) return found;
    }
  }
  return null;
}

function pictures(layer: Layer, into: Matrix, extents: Extents, images: Picture[], bounds: Bounds): void {
  if (layer.visible === false) return;
  if (layer.kind === "pixel" && layer.id) {
    const key = layer.imageKey ?? `layer:${layer.id}`, asset = layer.imageKey ? extents[layer.imageKey] : undefined;
    const width = layer.width ?? asset?.width ?? 512, height = layer.height ?? asset?.height ?? 512;
    const sourceWidth = asset?.width ?? width, sourceHeight = asset?.height ?? height;
    const placement = multiply(into, [width / sourceWidth, 0, 0, height / sourceHeight, -width / 2, -height / 2]);
    for (const corner of [[0, 0], [sourceWidth, 0], [sourceWidth, sourceHeight], [0, sourceHeight]] as const) {
      const [x, y] = apply(placement, corner);
      bounds[0] = Math.min(bounds[0], x); bounds[1] = Math.min(bounds[1], y); bounds[2] = Math.max(bounds[2], x); bounds[3] = Math.max(bounds[3], y);
    }
    images.push({ key, placement });
  }
  if (layer.kind === "group") for (const child of layer.children ?? []) pictures(child, multiply(into, matrixOf(child)), extents, images, bounds);
}

/** ✂️ The smallest pixel rectangle that holds every covered pixel of a selection. */
export function spanBounds(selection: SelectionSpans): CropRect | null {
  const { width, height } = selection;
  let left = width, top = height, right = 0, bottom = 0;
  for (const span of selection.spans) {
    if (!(span.coverage > 0 && span.length > 0)) continue;
    const last = span.start + span.length - 1, firstRow = Math.floor(span.start / width), lastRow = Math.floor(last / width);
    const whole = firstRow !== lastRow;
    left = Math.min(left, whole ? 0 : span.start % width); right = Math.max(right, whole ? width : (last % width) + 1);
    top = Math.min(top, firstRow); bottom = Math.max(bottom, lastRow + 1);
  }
  return right > left && bottom > top ? { x: left, y: top, width: right - left, height: bottom - top } : null;
}

export function transformSubjects(documentJson: string, assetExtentsJson: string, selectedIds: readonly string[], tool: TransformTool, target: "pixels" | "mask", selection: SelectionSpans | null): Subject[] {
  const first = selectedIds[0];
  if (!first || tool === "transformCrop") return [];
  if (selection && selection.layerId === first && selection.target === target) {
    let layer;
    try { layer = (target === "mask" ? maskLayers : pixelLayers)(documentJson, assetExtentsJson).find(entry => entry.id === first); } catch { layer = undefined; }
    const box = spanBounds(selection);
    if (box && layer && layer.visible && !layer.locked && layer.width === selection.width && layer.height === selection.height) {
      return [{ layerId: first, selection: target, frame: { ...box, placement: IDENTITY }, world: layer.matrix as unknown as Matrix, images: target === "pixels" && layer.imageKey ? [{ key: layer.imageKey, placement: [1, 0, 0, 1, box.x, box.y] }] : [] }];
    }
  }
  const layers = rootLayers(documentJson);
  const extents = JSON.parse(assetExtentsJson || "{}") as Extents;
  return selectedIds.slice(0, tool === "transformMove" ? selectedIds.length : 1).flatMap(id => {
    const found = find(layers, id, IDENTITY);
    if (!found) return [];
    const images: Picture[] = [], bounds = emptyBounds();
    pictures(found.layer, IDENTITY, extents, images, bounds);
    return bounds[2] > bounds[0] && bounds[3] > bounds[1]
      ? [{ layerId: id, selection: null, frame: { x: bounds[0], y: bounds[1], width: bounds[2] - bounds[0], height: bounds[3] - bounds[1], placement: matrixOf(found.layer) }, world: found.parent, images }]
      : [];
  });
}

/** 🖼️ The document canvas in whole pixels: the crop tool's first rectangle and the frame a preview is dimmed outside of. */
export function documentCanvas(documentJson: string): CropRect | null {
  try {
    const canvas = (JSON.parse(documentJson) as { canvas?: CropRect }).canvas;
    return canvas && canvas.width > 0 && canvas.height > 0 ? { x: canvas.x, y: canvas.y, width: canvas.width, height: canvas.height } : null;
  } catch {
    return null;
  }
}

/** 🕳️ The image key of a previewed layer's pixels without the lifted selection. */
export const REMAINDER_KEY = "transform:remainder";
/** 🎭️ What a preview takes out of the composite: whole layers, or the selected pixels of one layer (`png` is what stays). */
export type TransformPreview = Readonly<{ hidden: readonly string[]; punched: Readonly<{ layerId: string; png: Uint8Array }> | null }>;

/** 🕳️ The paint document with one layer showing the image uploaded under `REMAINDER_KEY`. */
export function punchPreviewed(documentJson: string, layerId: string): string {
  const punch = (layers: Layer[]): Layer[] => layers.map(layer => ({ ...layer, ...(layer.id === layerId && layer.kind === "pixel" ? { imageKey: REMAINDER_KEY } : {}), ...(layer.children ? { children: punch(layer.children) } : {}) }));
  try {
    const document = JSON.parse(documentJson) as { layers?: Layer[] };
    return JSON.stringify({ ...document, layers: punch(document.layers ?? []) });
  } catch {
    return documentJson;
  }
}

/** 🙈️ The paint document with the previewed layers hidden, so only their preview shows. */
export function hidePreviewed(documentJson: string, ids: readonly string[]): string {
  if (!ids.length) return documentJson;
  const hide = (layers: Layer[]): Layer[] => layers.map(layer => ({ ...layer, ...(layer.id && ids.includes(layer.id) ? { visible: false } : {}), ...(layer.children ? { children: hide(layer.children) } : {}) }));
  try {
    const document = JSON.parse(documentJson) as { layers?: Layer[] };
    return JSON.stringify({ ...document, layers: hide(document.layers ?? []) });
  } catch {
    return documentJson;
  }
}
