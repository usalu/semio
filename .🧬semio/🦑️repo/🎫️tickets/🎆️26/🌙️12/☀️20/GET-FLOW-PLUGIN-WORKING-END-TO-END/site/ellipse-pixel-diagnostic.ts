import { JsonLayersCanvasSession } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";

/** 🖼️ Compare real Canvas2D frames with the same camera, grid and canvas. */
export async function inspectEllipsePixels(): Promise<{ inside: number; outside: number }> {
  const canvas = document.createElement("canvas");
  canvas.width = 240; canvas.height = 180;
  document.body.appendChild(canvas);
  const sentinel = { id: "hidden-baseline", visible: false, segments: [{ kind: "move", to: [0, 0] }] };
  const ellipse = { id: "ellipse", segments: [
    { kind: "move", to: [-10, 0] },
    { kind: "arc", rx: 10, ry: 5, rotation: 0, largeArc: false, sweep: true, to: [10, 0] },
    { kind: "arc", rx: 10, ry: 5, rotation: 0, largeArc: false, sweep: true, to: [-10, 0] },
    { kind: "close" },
  ], fill: { color: [0.1, 0.4, 0.8, 1] } };
  let layers = JSON.stringify([sentinel]);
  const session = new JsonLayersCanvasSession(() => layers, { x: 0, y: 0, zoom: 4 }, () => {});
  try {
    await session.attachCanvas(canvas, 240, 180, 1);
    const ctx = canvas.getContext("2d");
    if (!ctx) throw new Error("2D canvas unavailable");
    const baseline = ctx.getImageData(0, 0, 240, 180).data;
    layers = JSON.stringify([sentinel, ellipse]);
    session.syncLayersJson();
    const painted = ctx.getImageData(0, 0, 240, 180).data;
    let inside = 0, outside = 0;
    for (let y = 0; y < 180; y++) for (let x = 0; x < 240; x++) {
      const at = (y * 240 + x) * 4;
      if (!painted.subarray(at, at + 4).some((value, i) => value !== baseline[at + i])) continue;
      if (x >= 78 && x < 162 && y >= 68 && y < 112) inside++; else outside++;
    }
    const projectedArea = Math.PI * 40 * 20;
    if (inside < projectedArea * 0.9 || inside > projectedArea * 1.1 || outside !== 0) throw new Error(`ellipse difference: inside=${inside}, outside=${outside}`);
    return { inside, outside };
  } finally { session.detachGpu(); canvas.remove(); }
}
