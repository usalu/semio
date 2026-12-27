import { canvasTextBoundsV1 } from "../../📐️Canvas2dHost/📷️text-framing/🟦️.ts";
import { drawSceneNode, paintCompositedLayers, type CanvasSceneNode } from "../../📐️Canvas2dHost/🎨️paint/🟦️.ts";
import { readCanvasInkPalette, type CanvasInkPalette } from "../../📐️Canvas2dHost/🖋️ink/🟦️.ts";
import { effectSpread } from "@semio-tech/framework/pixels/compositing";

/** 🎯️ Tests the painted pixel at a world quad's texture coordinate. */
export function worldDrawingAlphaHitV1(context: Pick<CanvasRenderingContext2D, "getImageData">, width: number, height: number, u: number, v: number): boolean {
  if (!Number.isFinite(u) || !Number.isFinite(v) || width < 1 || height < 1 || u < 0 || u > 1 || v < 0 || v > 1) return false;
  const x = Math.min(width - 1, Math.floor(u * width)), y = Math.min(height - 1, Math.floor((1 - v) * height));
  return Boolean(context.getImageData(x, y, 1, 1).data[3]);
}

/** ✂️ Separates disjoint, independently composited text so empty space costs no raster pixels. */
export function splitWorldDrawingLayersV1(layers: readonly CanvasSceneNode[], context: CanvasRenderingContext2D): readonly (readonly CanvasSceneNode[])[] {
  if (layers.length < 2 || layers.length > 64 || layers.some((layer) => layer.groups?.length || (layer.blendMode && layer.blendMode !== "normal"))) return [layers];
  const bounds = layers.map((layer) => canvasTextBoundsV1(layer, context));
  if (bounds.some((box) => box === null)) return [layers];
  for (let i = 0; i < bounds.length; i++) for (let j = i + 1; j < bounds.length; j++) {
    const a = bounds[i]!, b = bounds[j]!;
    if (a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]) return [layers];
  }
  return layers.map((layer) => [layer]);
}

/** 🎨️ Whether a drawing layer reads an ink from the active appearance. */
export function worldDrawingUsesInkV1(layer: CanvasSceneNode): boolean {
  return !!(layer.fill?.ink || layer.stroke?.ink || layer.stroke?.paint?.ink);
}

/** 🖌️ Paints measured drawing text with the same canvas painter used by the 2D host. */
export function paintWorldDrawingPlaneV1(layers: readonly CanvasSceneNode[], canvas: HTMLCanvasElement, pixelsPerUnit: number, allocate: (width: number, height: number) => HTMLCanvasElement = (width, height) => { const result = document.createElement("canvas"); result.width = width; result.height = height; return result; }, inks?: CanvasInkPalette): readonly [number, number, number, number] | null {
  if (!Number.isFinite(pixelsPerUnit) || pixelsPerUnit <= 0) throw new Error("Invalid world drawing raster scale");
  const context = canvas.getContext("2d");
  if (!context) throw new Error("World drawing canvas unavailable");
  let bounds: [number, number, number, number] | null = null;
  for (const layer of layers) {
    if (layer.visible === false) continue;
    const text = canvasTextBoundsV1(layer, context);
    if (text) bounds = bounds ? [Math.min(bounds[0], text[0]), Math.min(bounds[1], text[1]), Math.max(bounds[2], text[2]), Math.max(bounds[3], text[3])] : [...text];
  }
  if (!bounds) return null;
  const effect = layers.reduce((most, layer) => Math.max(most, (layer.groups ?? []).reduce((total, group) => total + (group.effect ? effectSpread(group.effect) : 0), 0)), 0);
  const extentX = bounds[2] - bounds[0] + 2 * effect, extentY = bounds[3] - bounds[1] + 2 * effect;
  pixelsPerUnit = Math.min(pixelsPerUnit, 4092 / Math.max(extentX, 1e-12), 4092 / Math.max(extentY, 1e-12), Math.sqrt(4_000_000 / Math.max(extentX * extentY, 1e-12)));
  const padding = 2 / pixelsPerUnit + effect;
  bounds = [bounds[0] - padding, bounds[1] - padding, bounds[2] + padding, bounds[3] + padding];
  const width = Math.ceil((bounds[2] - bounds[0]) * pixelsPerUnit), height = Math.ceil((bounds[3] - bounds[1]) * pixelsPerUnit);
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width < 1 || height < 1 || width > 4096 || height > 4096 || width * height > 4_100_000) throw new Error("World drawing raster exceeds its size limit");
  canvas.width = width;
  canvas.height = height;
  context.setTransform(pixelsPerUnit, 0, 0, pixelsPerUnit, -bounds[0] * pixelsPerUnit, -bounds[1] * pixelsPerUnit);
  const palette = inks ?? (layers.some(worldDrawingUsesInkV1) ? readCanvasInkPalette() : undefined);
  const images = new Map<string, HTMLImageElement>();
  paintCompositedLayers(context, layers, (target, layer) => drawSceneNode(target, layer, images, pixelsPerUnit, undefined, palette), (_depth, width, height) => {
    const surface = allocate(width, height), target = surface.getContext("2d");
    if (!target) throw new Error("World drawing compositing canvas unavailable");
    return target;
  });
  return [bounds[0], bounds[1], bounds[0] + width / pixelsPerUnit, bounds[1] + height / pixelsPerUnit];
}
