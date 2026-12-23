/** 🧫️ Regenerates the quick-mask fixture from the TypeScript kernel; the test's third-party oracles check the law. */
import { coveragePlane, paintQuickMask, planeSelection, quickMaskTiles, quickMaskOverlay } from "../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎭️quick-mask/🟦️.ts";
const stroke = (value: number, points: number[][], size: number, opacity = 1, hardness = 1) => ({ layerId: "layer-1", target: "pixels", width: 12, height: 8, value, size, opacity, hardness, points });
const cases = [
  { name: "a hard stroke selects on an empty selection", before: [], stroke: stroke(255, [[2.5, 3.5], [9.5, 3.5]], 3) },
  { name: "a half opaque soft stroke deselects from no selection", before: null, stroke: stroke(0, [[6, 4]], 7, 0.5, 0) },
  { name: "a stroke raises a partial span", before: [{ start: 24, length: 24, coverage: 100 }], stroke: stroke(255, [[0.5, 2.5], [11.5, 4.5]], 1.5) },
  { name: "painting everything selected ends without a selection", before: [{ start: 0, length: 10, coverage: 3 }], stroke: stroke(255, [[6, 4]], 40) },
  { name: "a stroke outside changes nothing", before: [{ start: 5, length: 2, coverage: 255 }], stroke: stroke(0, [[40, 40]], 4) },
];
const out = cases.map(item => {
  const s = item.stroke, rect = { x: 0, y: 0, width: s.width, height: s.height };
  const plane = coveragePlane(item.before, s.width, rect);
  paintQuickMask(plane, rect, s.width, s.height, { points: s.points as any, size: s.size, opacity: s.opacity, hardness: s.hardness, alpha: s.value });
  return { ...item, plane: Array.from({ length: s.height }, (_, y) => Buffer.from(plane.subarray(y * s.width, (y + 1) * s.width)).toString("hex")), after: planeSelection(plane) };
});
const overlay = { coverage: [0, 1, 127, 128, 254, 255], tint: [255, 0, 0, 128] as [number, number, number, number] };
const rgba = Array.from(quickMaskOverlay(Uint8Array.from(overlay.coverage), overlay.tint));
await Bun.write(new URL("../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎭️quick-mask/🧪️tests/🧫️fixtures/🔣️.json", import.meta.url).pathname.replace(/%[0-9A-F]{2}(%[0-9A-F]{2})*/g, decodeURIComponent), "{\n  \"cases\": [\n" + out.map(c => "    " + JSON.stringify(c)).join(",\n") + "\n  ],\n  \"overlay\": " + JSON.stringify({ ...overlay, rgba }) + ",\n  \"tiled\": { \"width\": 400, \"height\": 300, \"value\": 255, \"size\": 41, \"opacity\": 0.75, \"hardness\": 0.5, \"points\": [[20, 30], [250, 140], [130, 260], [390, 10]] },\n  \"reference\": { \"width\": 300, \"height\": 220, \"background\": 80, \"size\": 36, \"opacity\": 0.5, \"points\": [[40, 50], [220, 60], [120, 180]] }\n}\n");
