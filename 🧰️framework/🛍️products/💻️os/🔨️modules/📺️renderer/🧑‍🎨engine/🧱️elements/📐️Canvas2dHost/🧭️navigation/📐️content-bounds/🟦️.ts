/** 📐️ Computes canvas fit bounds from authored world points and transformed local geometry. */
import { includePathExtremaV1 } from "../../../../../../../../../🔨️modules/◻️2d/🛤️path/📐️bounds/🟦️.ts";
import { canvasImageSizeV1 } from "../../🎨️paint/🟦️.ts";
import { layerBounds, type CanvasLayerRecord } from "../../🖍️layer-paint/🟦️.ts";

type Bounds = readonly [number, number, number, number];

/** 🖼️ The world bounds of a picture as drawn by the canvas paint path. */
export function canvasImageBoundsV1(layer: CanvasLayerRecord): Bounds | null {
  let bounds: Bounds;
  if (layer.image?.assetId !== undefined || layer.image?.src) {
    const [width, height] = canvasImageSizeV1(layer);
    const [a = 1, b = 0, c = 0, d = 1, e = 0, f = 0] = layer.transform ?? [];
    const ax = a * width, ay = b * width, bx = c * height, by = d * height;
    bounds = [
      e + Math.min(0, ax) + Math.min(0, bx),
      f + Math.min(0, ay) + Math.min(0, by),
      e + Math.max(0, ax) + Math.max(0, bx),
      f + Math.max(0, ay) + Math.max(0, by),
    ];
  } else {
    if (layer.kind !== "image" && !layer.documentOriginal) return null;
    const rect = layerBounds(layer);
    if (!rect) return null;
    const { x, y, width, height } = rect;
    const cx = x + width / 2, cy = y + height / 2;
    const angle = layer.rotation || 0, cos = Math.cos(angle), sin = Math.sin(angle);
    const dx = (Math.abs(width * cos) + Math.abs(height * sin)) / 2;
    const dy = (Math.abs(width * sin) + Math.abs(height * cos)) / 2;
    bounds = [cx - dx, cy - dy, cx + dx, cy + dy];
  }
  return bounds.every(Number.isFinite) ? bounds : null;
}

/** 🖼️ The world rectangle around visible layers or the provided selection. */
export function canvasContentBoundsV1(layers: readonly CanvasLayerRecord[], ids?: ReadonlySet<string>): Bounds | null {
  let bounds: [number, number, number, number] | null = null;
  const include = (x: number, y: number) => {
    if (!Number.isFinite(x) || !Number.isFinite(y)) return;
    if (bounds === null) {
      bounds = [x, y, x, y];
      return;
    }
    bounds[0] = Math.min(bounds[0], x);
    bounds[1] = Math.min(bounds[1], y);
    bounds[2] = Math.max(bounds[2], x);
    bounds[3] = Math.max(bounds[3], y);
  };
  for (const layer of layers) {
    if (layer.role === "meta" || (layer.role === "overlay" && layer.framing !== true) || layer.visible === false || layer.viewportAnchored || (ids && !(layer.id && ids.has(layer.id)))) continue;
    for (const [x, y] of layer.points ?? []) include(x, y);
    const x = layer.x ?? layer.base?.x, y = layer.y ?? layer.base?.y;
    const imageBounds = canvasImageBoundsV1(layer);
    if (imageBounds) {
      include(imageBounds[0], imageBounds[1]);
      include(imageBounds[2], imageBounds[3]);
    } else if (x !== undefined && y !== undefined) {
      include(x, y);
      include(x + (layer.width ?? layer.base?.width ?? 0), y + (layer.height ?? layer.base?.height ?? 0));
    }
    if (layer.x0 !== undefined && layer.y0 !== undefined) include(layer.x0, layer.y0);
    if (layer.x1 !== undefined && layer.y1 !== undefined) include(layer.x1, layer.y1);
    const [a = 1, b = 0, c = 0, d = 1, e = 0, f = 0] = layer.transform ?? [];
    const project = (x: number, y: number) => include(a * x + c * y + e, b * x + d * y + f);
    if (!imageBounds && layer.image?.width !== undefined && layer.image.height !== undefined) {
      const { width, height } = layer.image;
      project(0, 0);
      project(width, 0);
      project(0, height);
      project(width, height);
    }
    if (layer.segments?.length) includePathExtremaV1(layer.segments, [a, b, c, d, e, f], include);
  }
  return bounds;
}
