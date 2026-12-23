/** 🔬️ Reads what the 2D preview canvases and the flow graph of the mounted app show. */
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";

function sampleRectangleEdges(selector: string, width: number, height: number): number[] | null {
  const canvas = Array.from(document.querySelectorAll<HTMLCanvasElement>(selector))
    .find(candidate => candidate.clientWidth > 0 && candidate.clientHeight > 0);
  const context = canvas?.getContext("2d");
  if (!canvas || !context) return null;
  const scale = canvas.width / canvas.clientWidth;
  const centerX = canvas.width / 2;
  const centerY = canvas.height / 2;
  const radius = Math.max(1, Math.ceil(scale / 2));
  const darkest = (x: number, y: number): number => {
    const left = Math.floor(centerX + x * scale) - radius;
    const top = Math.floor(centerY + y * scale) - radius;
    const side = radius * 2 + 1;
    const pixels = context.getImageData(left, top, side, side).data;
    let minimum = 255;
    for (let offset = 0; offset < pixels.length; offset += 4) {
      minimum = Math.min(minimum, (pixels[offset]! + pixels[offset + 1]! + pixels[offset + 2]!) / 3);
    }
    return minimum;
  };
  return [
    darkest(-width / 2, 0) - darkest(width / 2, 0),
    darkest(-width / 2, height) - darkest(width / 2, height),
    darkest(0, -height / 2) - darkest(0, height / 2),
    darkest(width, -height / 2) - darkest(width, height / 2),
  ];
}

/** 🖼️ The outline contrasts of a `width` × `height` rectangle at the origin of one preview surface: top, bottom, left and right edge. */
export function probeRectangleEdgesV1(page: MatrixPageV1, surfaceId: string, width: number, height: number): Promise<number[] | null> {
  const selector = `[data-surface-id="${surfaceId}"] canvas`;
  return page.probe<number[] | null>(`(${sampleRectangleEdges.toString()})(${JSON.stringify(selector)},${width},${height})`);
}

/** 🖊️ Requires all four outline edges of the rectangle to be painted. */
export async function requireRectangleV1(page: MatrixPageV1, surfaceId: string, width: number, height: number): Promise<void> {
  const contrasts = await probeRectangleEdgesV1(page, surfaceId, width, height);
  if (contrasts === null || contrasts.some(contrast => contrast < 4)) {
    throw Error(`The ${width} × ${height} rectangle outline has not been painted (edge contrasts: ${JSON.stringify(contrasts)})`);
  }
}

function sampleInkBounds(selector: string): [number, number, number, number] | null {
  const canvas = Array.from(document.querySelectorAll<HTMLCanvasElement>(selector))
    .find(candidate => candidate.clientWidth > 0 && candidate.clientHeight > 0);
  const context = canvas?.getContext("2d");
  if (!canvas || !context) return null;
  const scale = canvas.width / canvas.clientWidth;
  const pixels = context.getImageData(0, 0, canvas.width, canvas.height).data;
  let bounds: [number, number, number, number] | null = null;
  for (let offset = 0; offset < pixels.length; offset += 4) {
    if (pixels[offset + 3]! < 128 || (pixels[offset]! + pixels[offset + 1]! + pixels[offset + 2]!) / 3 >= 160) continue;
    const x = ((offset / 4) % canvas.width - canvas.width / 2) / scale;
    const y = (Math.floor(offset / 4 / canvas.width) - canvas.height / 2) / scale;
    bounds = bounds ? [Math.min(bounds[0], x), Math.min(bounds[1], y), Math.max(bounds[2], x), Math.max(bounds[3], y)] : [x, y, x, y];
  }
  return bounds;
}

/** 📦️ The box of the dark pixels of one preview surface in drawing units around its centre: left, top, right, bottom. */
export function probeInkBoundsV1(page: MatrixPageV1, surfaceId: string): Promise<[number, number, number, number] | null> {
  return page.probe<[number, number, number, number] | null>(`(${sampleInkBounds.toString()})(${JSON.stringify(`[data-surface-id="${surfaceId}"] canvas`)})`);
}

/** 🕸️ The widgets and wires of the graph the flow window shows, or `null` before it is mounted. */
export function probeFlowGraphV1(page: MatrixPageV1): Promise<Readonly<{ widgets: readonly Readonly<{ id: string }>[]; synapses: readonly Readonly<{ from: string; to: string; toPort: string }>[] }> | null> {
  return page.probe(`(()=>{const json=document.querySelector('[data-surface-id="generation2d.play.main"][data-host-snapshot-json]')?.getAttribute("data-host-snapshot-json");return json?JSON.parse(json):null;})()`);
}
