/** 🧩️ Composites a layer tree with groups and adjustment layers, on the page and in the worker. */
import { exp2 } from "../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import { applyEffect } from "../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";
import type { AdjustParams, Blend, Kind } from "./doc.ts";

export const composite = (blend: Blend): GlobalCompositeOperation => (blend === "normal" ? "source-over" : (blend.replace(/[A-Z]/g, c => "-" + c.toLowerCase()) as GlobalCompositeOperation));
export type Node = { id: number; parent: number; kind: Kind; visible: boolean; opacity: number; blend: Blend; x: number; y: number; adjust: AdjustParams | null; source?: CanvasImageSource; paint?: (context: Context) => void };
export type Context = CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D;

export function lookup(adjust: AdjustParams): [Uint8Array, Uint8Array, Uint8Array] {
  const ramp = new Uint8Array(256 * 4);
  for (let v = 0; v < 256; v++) ramp.set([v, v, v, 255], v * 4);
  let out: Uint8Array = ramp;
  const rect = { x: 0, y: 0, width: 256, height: 1 };
  if (adjust.type === "levels") out = applyEffect({ kind: "levels", channel: "rgb", ...adjust, inputBlack: Math.min(adjust.inputBlack, adjust.inputWhite - 1) }, rect, ramp);
  else if (adjust.type === "curves") out = applyEffect({ kind: "curves", channel: adjust.channel, points: adjust.points }, rect, ramp);
  const tables: [Uint8Array, Uint8Array, Uint8Array] = [new Uint8Array(256), new Uint8Array(256), new Uint8Array(256)];
  for (let v = 0; v < 256; v++)
    for (let c = 0; c < 3; c++) {
      let value = out[v * 4 + c]!;
      if (adjust.type === "invert") value = 255 - v;
      if (adjust.type === "brightnessContrast") value = Math.round(Math.max(0, Math.min(255, (Math.max(0, Math.min(255, Math.round(v + (adjust.brightness / 100) * 255))) - 127.5) * exp2((adjust.contrast / 100) * 4) + 127.5)));
      tables[c]![v] = value;
    }
  return tables;
}

function adjustPixels(context: Context, adjust: AdjustParams, opacity: number): void {
  const { width, height } = context.canvas;
  const image = context.getImageData(0, 0, width, height);
  const data = image.data, [r, g, b] = lookup(adjust);
  for (let i = 0; i < data.length; i += 4) {
    if (!data[i + 3]) continue;
    data[i] = data[i]! + (r![data[i]!]! - data[i]!) * opacity;
    data[i + 1] = data[i + 1]! + (g![data[i + 1]!]! - data[i + 1]!) * opacity;
    data[i + 2] = data[i + 2]! + (b![data[i + 2]!]! - data[i + 2]!) * opacity;
  }
  context.putImageData(image, 0, 0);
}

export function compose<C extends Context>(context: C, nodes: readonly Node[], scratch: () => C, parent = 0): void {
  for (const node of nodes) {
    if (node.parent !== parent || !node.visible || node.opacity === 0) continue;
    if (node.kind === "adjustment") {
      adjustPixels(context, node.adjust!, node.opacity);
      continue;
    }
    context.globalAlpha = node.opacity;
    context.globalCompositeOperation = composite(node.blend);
    if (node.kind === "group") {
      const inner = scratch();
      inner.setTransform(context.getTransform());
      inner.imageSmoothingEnabled = context.imageSmoothingEnabled;
      compose(inner, nodes, scratch, node.id);
      context.save();
      context.setTransform(1, 0, 0, 1, 0, 0);
      context.drawImage(inner.canvas, 0, 0);
      context.restore();
    } else if (node.paint) node.paint(context);
    else context.drawImage(node.source!, node.x, node.y);
  }
  context.globalAlpha = 1;
  context.globalCompositeOperation = "source-over";
}
