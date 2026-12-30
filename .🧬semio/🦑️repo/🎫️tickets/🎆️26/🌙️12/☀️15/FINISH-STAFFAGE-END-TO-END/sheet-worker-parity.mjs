import assert from "node:assert/strict";
import { files, load } from "../../☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/🧰️turned-paint-order/common.ts";
const pipeline = await load("../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🟦️.ts");
const { drawingWindow } = await load("../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🎥️framing/🟦️.ts");
const { detailWindow } = await load("../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🏁️detail/🟦️.ts");
await load("../🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🏁️detail/sheet-worker.ts");
const { loaded } = await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT, undefined, new Set(["reclaimed-cast-iron-bathtub"]));
const asset = loaded[0].asset;
const query = { kind: "pose", pose: asset.presentation.defaultPose };
const cells = Object.fromEntries(["elevation", "front", "plan"].map(viewpoint => { const base = { viewpoint, style: "realistic", scale: { denominator: 50 }, language: "en" }; return [viewpoint, { anchorOptions: pipeline.depictionOptions({ ...base, view: "dark-line" }), activeOptions: pipeline.depictionOptions({ ...base, view: "light-solid" }), figureOptions: pipeline.depictionOptions({ ...base, view: "light-solid", transparent: true }) }]; }));
const replies = [];
globalThis.postMessage = value => replies.push(structuredClone(value));
await globalThis.onmessage({ data: { asset, input: { query, cells, flowing: false } } });
const result = replies.at(-1); assert.equal(result.kind, "result", JSON.stringify(result));
for (const view of Object.keys(cells)) { const cell = result.payload.cells[view], settings = cells[view]; assert.equal(cell.kind, "ready"); assert.deepEqual(detailWindow(cell.anchorSamples), drawingWindow(asset, query, settings.anchorOptions)); assert.deepEqual(detailWindow(cell.activeSamples), drawingWindow(asset, query, settings.activeOptions)); const scene = pipeline.sceneOf(pipeline.evaluateState(asset, query, settings.figureOptions.representation), settings.figureOptions); assert.deepEqual(cell.scene, scene); assert.equal(cell.markup, pipeline.inlineSvg(scene)); }
const missing = { ...cells, plan: null, front: { ...cells.front, anchorOptions: { ...cells.front.anchorOptions, viewpoint: "bad" } } };
replies.length = 0;
await globalThis.onmessage({ data: { input: { query, cells: missing, flowing: false } } });
assert.equal(replies.at(-1).kind, "result"); assert.equal(replies.at(-1).payload.cells.plan, null); assert.equal(replies.at(-1).payload.cells.elevation.kind, "ready"); assert.equal(replies.at(-1).payload.cells.front.kind, "failed");
const clip = { kind: "clip", clip: asset.presentation.defaultClip, timeS: 0.2 };
replies.length = 0;
await globalThis.onmessage({ data: { input: { query: clip, cells, flowing: true } } });
const batch = replies.at(-1); assert.equal(batch.kind, "result");
for (const view of Object.keys(cells)) { const cell = batch.payload.cells[view]; assert.equal(cell.kind, "ready"); assert.deepEqual(detailWindow(cell.anchorSamples), drawingWindow(asset, clip, cells[view].anchorOptions)); assert.deepEqual(detailWindow(cell.activeSamples), drawingWindow(asset, clip, cells[view].activeOptions, undefined, true)); assert.deepEqual(cell.scene.metadata.query, clip); }
console.log("Sheet batch parity and independent failure passed"); process.exit(0);
