/** 🧫️ Regenerates the symmetry fixture from the TypeScript kernel; the test's third-party oracles check the law. */
import { SymmetricStroke, symmetryCopies } from "../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🪞️symmetry/🟦️.ts";
const copyCases = [
  { symmetry: { kind: "none" }, points: [[3, 4]] },
  { symmetry: { kind: "mirror", axis: "vertical", center: [8, 8] }, points: [[3, 4], [5, 6.5]] },
  { symmetry: { kind: "mirror", axis: "horizontal", center: [8, 8] }, points: [[3, 4]] },
  { symmetry: { kind: "mirror", axis: "both", center: [8, 8] }, points: [[3, 4]] },
  { symmetry: { kind: "radial", count: 4, mirrored: false, center: [10, 10] }, points: [[14, 10], [16, 11]] },
  { symmetry: { kind: "radial", count: 3, mirrored: false, center: [100, 100] }, points: [[140, 100]] },
  { symmetry: { kind: "radial", count: 3, mirrored: true, center: [100, 100] }, points: [[140, 110]] },
  { symmetry: { kind: "radial", count: 7, mirrored: false, center: [64.5, 64.5] }, points: [[90, 20.25]] },
].map((item: any) => ({ ...item, copies: symmetryCopies(item.symmetry, item.points) }));
const paint = [
  { name: "a mirrored brush paints both sides once", width: 12, height: 6, color: [200, 40, 10, 255], erase: false, size: 3, opacity: 0.5, hardness: 1, symmetry: { kind: "mirror", axis: "vertical", center: [6, 3] }, points: [[2.5, 2.5], [6, 2.5]] },
  { name: "a radial eraser takes alpha in four places", width: 10, height: 10, color: [0, 0, 0, 255], erase: true, size: 3, opacity: 0.75, hardness: 0, symmetry: { kind: "radial", count: 4, mirrored: false, center: [5, 5] }, points: [[7.5, 5]] },
].map((item: any) => {
  const pixels = new Uint8Array(item.width * item.height * 4);
  for (let at = 0; at < pixels.length; at += 4) pixels.set([20, 80, 160, 200], at);
  new SymmetricStroke(item, item.symmetry, item.width, item.height).paint(pixels, { x: 0, y: 0, width: item.width, height: item.height });
  return { ...item, rows: Array.from({ length: item.height }, (_, y) => Buffer.from(pixels.subarray(y * item.width * 4, (y + 1) * item.width * 4)).toString("hex")) };
});
const line = (list: unknown[]) => list.map(item => "    " + JSON.stringify(item)).join(",\n");
await Bun.write(new URL("../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🪞️symmetry/🧪️tests/🧫️fixtures/🔣️.json", import.meta.url).pathname.replace(/%[0-9A-F]{2}(%[0-9A-F]{2})*/g, decodeURIComponent), `{\n  "background": [20, 80, 160, 200],\n  "copies": [\n${line(copyCases)}\n  ],\n  "paint": [\n${line(paint)}\n  ],\n  "tiled": { "width": 420, "height": 390, "color": [250, 200, 30, 220], "erase": false, "size": 23, "opacity": 0.8, "hardness": 0.4, "symmetry": { "kind": "radial", "count": 5, "mirrored": true, "center": [210, 195] }, "points": [[230, 60], [300, 90], [320, 180]] },\n  "reference": { "width": 320, "height": 300, "size": 18, "symmetry": { "kind": "radial", "count": 6, "mirrored": true, "center": [160, 150] }, "points": [[180, 40], [230, 90], [200, 120]] }\n}\n`);
