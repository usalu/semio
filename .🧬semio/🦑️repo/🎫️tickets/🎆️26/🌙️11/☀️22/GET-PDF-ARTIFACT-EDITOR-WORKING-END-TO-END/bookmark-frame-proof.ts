import { fitCanvasFrame } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎬️scene/📷️framing/🟦️.ts";
import assert from "node:assert/strict";
for (const [rotate, width, height, h, v] of [[0, 200, 300, 100, 50], [90, 300, 200, 200, 50], [180, 200, 300, 200, 150], [270, 300, 200, 100, 150]] as const) {
  const quarter = rotate % 180 !== 0;
  const horizontal = quarter ? { bounds: [h, height / 2, h + width, height / 2] as const, pin: { x: true, y: false, zoom: 0 } } : { bounds: [0, h, width, h] as const, pin: { x: false, y: true, zoom: 0 } };
  const vertical = quarter ? { bounds: [width / 2, v, width / 2, v + height] as const, pin: { x: false, y: true, zoom: 0 } } : { bounds: [v, 0, v, height] as const, pin: { x: true, y: false, zoom: 0 } };
  for (const [kind, request] of [["H", horizontal], ["V", vertical]] as const) {
    const offset = [17, 103] as const;
    const [x0, y0, x1, y1] = request.bounds;
    const camera = fitCanvasFrame({ ...request, bounds: [x0 + offset[0], y0 + offset[1], x1 + offset[0], y1 + offset[1]], revision: 1, padding: 0 }, 900, 500)!;
    assert.ok(Math.abs(camera.zoom - (kind === "H" ? 900 / width : 500 / height)) < 1e-8);
    const onX = kind === "H" ? quarter : !quarter; const coordinate = (kind === "H" ? h : v) + (onX ? offset[0] : offset[1]);
    const edge = onX ? (coordinate - camera.x) * camera.zoom + 450 : (coordinate - camera.y) * camera.zoom + 250;
    assert.ok(Math.abs(edge) < 1e-8);
  }
}
console.log("8 framing cases passed");
