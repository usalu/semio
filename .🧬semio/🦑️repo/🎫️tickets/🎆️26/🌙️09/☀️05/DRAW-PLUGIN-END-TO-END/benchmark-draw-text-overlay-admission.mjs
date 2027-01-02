import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { canvas2dLayerRecords, parseTextOverlay, rememberCanvas2dLayerChunks } from "@semio-tech/framework";

const path = resolve(process.argv[2], "🔤️text-overlay/🟦️.tsx");
const { parseCanvas2dTextOverlay } = await import(pathToFileURL(path));
const corpus = "🧰️framework/🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay/🧪️tests/🧫️fixtures/🔣️.json";
const { overlay } = JSON.parse(readFileSync(corpus, "utf8"));
const paths = JSON.stringify(Array.from({ length: 12000 }, (_, i) => ({ id: "shape-" + i, kind: "path" })));
const text = JSON.stringify([{ role: "meta", textEdit: {
  ...overlay,
  lines: Array.from({ length: 240 }, (_, i) => ({ top: 20 * i, height: 20, stops: Array.from({ length: 48 }, (_, j) => ({ offset: i * 48 + j, x: j * 10 })) })),
} }]);
const scene = Array.from({ length: 8 }, (_, i) => "canvas2d:picture:overlay-bench-" + i);
for (const name of scene) rememberCanvas2dLayerChunks(name, [paths, text]);
const old = (name) => parseTextOverlay(canvas2dLayerRecords(name).find(record => record.role === "meta" && record.textEdit !== undefined)?.textEdit);
const run = (parse) => {
  const started = performance.now();
  let stops = 0;
  for (let frame = 0; frame < 240; frame++) {
    for (let lookup = 0; lookup < 3; lookup++) stops += parse(scene[frame % scene.length]).lines.at(-1).stops.length;
  }
  assert.equal(stops, 240 * 3 * 48);
  return performance.now() - started;
};
run(old);
run(parseCanvas2dTextOverlay);
const samples = { prior: [], current: [] };
for (let sample = 0; sample < 5; sample++) {
  samples.prior.push(run(old));
  samples.current.push(run(parseCanvas2dTextOverlay));
}
const median = values => values.sort((a, b) => a - b)[2];
console.log(JSON.stringify({ records: 12000, stops: 11520, frames: 240, queriesPerFrame: 3, previousMilliseconds: median(samples.prior), currentMilliseconds: median(samples.current) }));
