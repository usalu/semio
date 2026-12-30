import assert from "node:assert/strict";
import { drawings, files, load } from "../../☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/🧰️turned-paint-order/common.ts";
globalThis.document = { fonts: { addEventListener() {} } };
globalThis.OffscreenCanvas = class { getContext() { return { font: "", measureText(text) { return { width: text.length * 140 }; } }; } };
const pipeline = await load("../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🟦️.ts");
const { drawingWindow } = await load("../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🎥️framing/🟦️.ts");
const { detailWindow, createDetailWorker } = await load("../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🏁️detail/🟦️.ts");
await load("../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🏁️detail/worker.ts");
const { loaded } = await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT, undefined, new Set(["reclaimed-cast-iron-bathtub"]));
const asset = loaded[0].asset;
const styling = (await drawings(loaded[0])).find(x => x.id === "retro").styling;
const request = { style: "retro", scale: { denominator: 50 }, language: "en", viewpoint: "front" };
const anchorOptions = pipeline.depictionOptions({ ...request, view: "dark-line" });
const activeOptions = pipeline.depictionOptions({ ...request, view: "light-solid" });
const figureOptions = { ...activeOptions, transparent: true };
for (const query of [{ kind: "pose", pose: asset.presentation.defaultPose }, { kind: "clip", clip: asset.presentation.defaultClip, timeS: 0 }]) {
  const replies = [];
  globalThis.postMessage = value => replies.push(structuredClone(value));
  await globalThis.onmessage({ data: { kind: "start", asset, input: { query, anchorOptions, activeOptions, figureOptions, styling, flowing: false } } });
  const reply = replies.at(-1);
  assert.equal(reply.kind, "result", JSON.stringify(reply));
  const result = reply.payload;
  assert.deepEqual(detailWindow(result.anchorSamples), drawingWindow(asset, query, anchorOptions, styling));
  assert.deepEqual(detailWindow(result.activeSamples), drawingWindow(asset, query, activeOptions, styling));
  const state = pipeline.evaluateState(asset, query, figureOptions.representation, styling);
  assert.deepEqual(result.scene, pipeline.sceneOf(state, figureOptions));
  assert.equal(result.markup, pipeline.inlineSvg(result.scene));
  assert.deepEqual(result.loads, state.loads);
  assert.ok(replies.some(x => x.kind === "progress"));
}
console.log("Detail worker pose and clip parity passed");

const repeated = [];
globalThis.postMessage = value => repeated.push(structuredClone(value));
await globalThis.onmessage({ data: { kind: "start", input: { query: { kind: "clip", clip: asset.presentation.defaultClip, timeS: 0.1 }, anchorOptions, activeOptions, figureOptions, styling, flowing: false } } });
assert.equal(repeated.at(-1).kind, "result");
assert.equal(repeated.at(-1).payload.anchorSamples, undefined);
assert.equal(repeated.at(-1).payload.activeSamples, undefined);
console.log("Repeated clip omits cached framing samples");
let port;
globalThis.Worker = class {
  constructor() { port = this; this.terminated = false; }
  postMessage() {}
  terminate() { this.terminated = true; }
};
const client = createDetailWorker(asset);
const abort = new AbortController();
const pending = client.request({ query: { kind: "pose", pose: asset.presentation.defaultPose }, anchorOptions, activeOptions, figureOptions, styling, flowing: false }, abort.signal);
abort.abort();
await assert.rejects(pending, { name: "AbortError" });
assert.equal(port.terminated, true);
console.log("Detail worker cancellation passed");
process.exit(0);
