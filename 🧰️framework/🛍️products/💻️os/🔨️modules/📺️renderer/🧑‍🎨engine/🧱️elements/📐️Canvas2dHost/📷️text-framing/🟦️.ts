/** 📷️ Measured text ink transformed into the canvas world, for fitting and coarse geometry. */
import { drawingTextLines, DRAWING_TEXT_LINE_HEIGHT } from "@semio-tech/framework/2d";
import type { CanvasSceneNode } from "../🎨️paint/🟦️.ts";

/** 📐️ The painted text bounds, measured once with the same font and line baselines as the canvas painter. */
export function canvasTextBoundsV1(layer: CanvasSceneNode, context: CanvasRenderingContext2D): readonly [number, number, number, number] | null {
  const text = layer.text;
  if (!text?.content) return null;
  const size = text.size ?? 14;
  if (!Number.isFinite(size) || size <= 0) return null;
  const [a = 1, b = 0, c = 0, d = 1, e = 0, f = 0] = layer.transform ?? [];
  if (![a,b,c,d,e,f].every(Number.isFinite)) return null;
  let result: [number,number,number,number] | null = null, index = 0;
  context.save();
  try {
    context.font = `${size}px "${text.fontFamily}"`;
    context.textBaseline = "alphabetic";
    context.textAlign = "left";
    for (const line of drawingTextLines(text.content)) {
      const baseline = (layer.y ?? 0) + size + index++ * size * DRAWING_TEXT_LINE_HEIGHT;
      if (!line) continue;
      const metrics = context.measureText(line), x = layer.x ?? 0;
      const left = x - metrics.actualBoundingBoxLeft, right = x + Math.max(metrics.width, metrics.actualBoundingBoxRight);
      const top = baseline - metrics.actualBoundingBoxAscent, bottom = baseline + metrics.actualBoundingBoxDescent;
      const stroke = layer.stroke, width = stroke?.width ?? 0, miter = stroke?.join === undefined || stroke.join === "miter" ? stroke?.miterLimit ?? 10 : 1;
      const pad = Number.isFinite(width) && Number.isFinite(miter) ? Math.max(0, width) * Math.max(1, miter) / 2 : 0;
      for (const [px,py] of [[left-pad,top-pad],[right+pad,top-pad],[left-pad,bottom+pad],[right+pad,bottom+pad]]) {
        const wx = a*px + c*py + e, wy = b*px + d*py + f;
        if (!Number.isFinite(wx) || !Number.isFinite(wy)) continue;
        result = result ? [Math.min(result[0],wx),Math.min(result[1],wy),Math.max(result[2],wx),Math.max(result[3],wy)] : [wx,wy,wx,wy];
      }
    }
  } finally { context.restore(); }
  return result;
}

/** 🪟️ Includes measured text in a producer's geometric framing without revisiting it during camera gestures. */
export function canvasTextFramingV1(layers: readonly CanvasSceneNode[], context: CanvasRenderingContext2D, bounds: readonly [number, number, number, number]): readonly [number, number, number, number] {
  let result = bounds;
  for (const layer of layers) {
    const text = canvasTextBoundsV1(layer, context);
    if (text) result = [Math.min(result[0],text[0]),Math.min(result[1],text[1]),Math.max(result[2],text[2]),Math.max(result[3],text[3])];
  }
  return result;
}
