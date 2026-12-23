/** 🧫️ Regenerates the pattern fixture from the TypeScript kernel; the test's third-party oracles check the law. */
import { PatternFill } from "../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🧶️pattern/🟦️.ts";
const checker = { width: 2, height: 2, rgba: [255, 0, 0, 255, 0, 0, 255, 255, 0, 255, 0, 128, 0, 0, 0, 0] };
const cases = [
  { name: "a pattern repeats from the image origin", width: 8, height: 4, background: [40, 40, 40, 255], pattern: checker, scale: 1, offset: [0, 0], opacity: 1, target: "pixels", selection: null },
  { name: "a scaled pattern follows a negative offset", width: 9, height: 6, background: [200, 200, 200, 100], pattern: checker, scale: 3, offset: [-2, 5], opacity: 0.5, target: "pixels", selection: null },
  { name: "a selection limits the fill", width: 8, height: 4, background: [0, 0, 0, 0], pattern: checker, scale: 2, offset: [1, 1], opacity: 1, target: "pixels", selection: [{ start: 9, length: 6, coverage: 255 }, { start: 18, length: 4, coverage: 60 }] },
  { name: "on a mask the grey of the pattern is the coverage", width: 8, height: 2, background: [255, 255, 255, 100], pattern: { width: 4, height: 1, rgba: [255, 255, 255, 255, 0, 0, 0, 255, 255, 0, 0, 255, 255, 255, 255, 0] }, scale: 1, offset: [0, 0], opacity: 1, target: "mask", selection: null },
].map((item: any) => {
  const pixels = new Uint8Array(item.width * item.height * 4);
  for (let at = 0; at < pixels.length; at += 4) pixels.set(item.background, at);
  let selection: Uint8Array | undefined;
  if (item.selection) { selection = new Uint8Array(item.width * item.height); for (const s of item.selection) selection.fill(s.coverage, s.start, s.start + s.length); }
  new PatternFill({ width: item.pattern.width, height: item.pattern.height, pixels: Uint8Array.from(item.pattern.rgba) }, item).paint(pixels, { x: 0, y: 0, width: item.width, height: item.height }, selection);
  return { ...item, rows: Array.from({ length: item.height }, (_, y) => Buffer.from(pixels.subarray(y * item.width * 4, (y + 1) * item.width * 4)).toString("hex")) };
});
await Bun.write(new URL("../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🧶️pattern/🧪️tests/🧫️fixtures/🔣️.json", import.meta.url).pathname.replace(/%[0-9A-F]{2}(%[0-9A-F]{2})*/g, decodeURIComponent), `{\n  "cases": [\n${cases.map(c => "    " + JSON.stringify(c)).join(",\n")}\n  ],\n  "tiled": { "width": 410, "height": 300, "background": [30, 60, 90, 255], "pattern": { "width": 37, "height": 23 }, "scale": 3, "offset": [-11, 7], "opacity": 0.7, "target": "pixels", "selection": { "x": 100, "y": 90, "width": 240, "height": 150, "coverage": 180 } }\n}\n`);
