import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import Ajv from "ajv";
import { verifyBridge, verifySelection, verifyShard } from "./verify-fcd-site-transport.mjs";

const fixture = JSON.parse(await readFile(new URL("./fcd-transport-selection.fixture.json", import.meta.url), "utf8"));
const valid = new Ajv().compile({ type: "object", required: ["schema", "cases", "bridge", "shard", "foreignShard"], additionalProperties: false, properties: { schema: { const: "fcd-transport-selection/v1" }, bridge: { type: "string", minLength: 1 }, shard: { type: "string", minLength: 1 }, foreignShard: { type: "string", minLength: 1 }, cases: { type: "array", minItems: 11, items: { type: "object", required: ["name", "mode", "change", "accept"], additionalProperties: false, properties: { name: { type: "string" }, mode: { enum: ["2d", "full"] }, change: { enum: ["none", "3d-available", "3d-first-load", "extra-component", "missing-core", "missing-engine", "unlisted", "duplicate", "channel", "3d-unavailable"] }, accept: { type: "boolean" } } } } } });
assert(valid(fixture), JSON.stringify(valid.errors));

const components = { procedural: "plugin/procedural", flow: "plugin/flow", "flow-extension-draw": "extension/draw", "flow-extension-brep": "extension/brep", "flow-extension-math": "extension/math" };
function listing(mode) {
  const ids = mode === "full" ? Object.keys(components) : ["procedural", "flow", "flow-extension-draw"];
  const selected = ids.map((id) => ({ id, directory: components[id] }));
  const core = (id) => `${components[id]}/fixture.core.wasm.gz.bin`;
  const engine = "assets/flow_core_bg-fixture.wasm";
  const files = selected.flatMap(({ id, directory }) => [core(id), `${directory}/🔣️.json`, `${directory}/🌉️bridge.js`]).concat(engine, "🔌️plugin-modules/🧵️shard/🟨️shard-worker.js").map((path) => ({ path, bytes: 1 }));
  return { trial: true, appChannel: 27, editors: ["generation2d", "generation3d"], components: selected, files, availability: { generation2d: true, generation3d: mode === "full" }, firstLoad: { generation2d: [core("procedural"), core("flow"), core("flow-extension-draw"), engine], generation3d: mode === "full" ? [core("procedural"), core("flow"), core("flow-extension-brep"), core("flow-extension-math"), engine] : [] } };
}

for (const row of fixture.cases) test(row.name, () => {
  const value = listing(row.mode);
  if (row.change === "3d-available") value.availability.generation3d = true;
  if (row.change === "3d-first-load") value.firstLoad.generation3d.push(value.firstLoad.generation2d[0]);
  if (row.change === "3d-unavailable") { value.availability.generation3d = false; value.firstLoad.generation3d = []; }
  if (row.change === "extra-component") value.components.push({ id: "flow-extension-brep", directory: components["flow-extension-brep"] });
  if (row.change === "missing-core") value.firstLoad.generation2d = value.firstLoad.generation2d.filter((path) => !path.startsWith(components.flow + "/"));
  if (row.change === "missing-engine") value.firstLoad.generation2d = value.firstLoad.generation2d.filter((path) => !path.startsWith("assets/"));
  if (row.change === "unlisted") value.firstLoad.generation2d.push("unlisted.wasm");
  if (row.change === "duplicate") value.files.push(value.files[0]);
  if (row.change === "channel") value.appChannel = 28;
  if (row.accept) assert.doesNotThrow(() => verifySelection(value, row.mode));
  else assert.throws(() => verifySelection(value, row.mode));
});

test("full remains the default and cannot admit a 2D selection", () => assert.throws(() => verifySelection(listing("2d"))));
test("both modes share exact fcd bridge and shard checks", () => {
  assert.doesNotThrow(() => verifyBridge("flow", 27, Buffer.from(fixture.bridge), fixture.bridge));
  assert.throws(() => verifyBridge("flow", 28, Buffer.from(fixture.bridge), fixture.bridge));
  assert.throws(() => verifyBridge("flow", 27, Buffer.from(fixture.bridge + "different"), fixture.bridge));
  assert.doesNotThrow(() => verifyShard(Buffer.from(fixture.shard), fixture.shard));
  assert.throws(() => verifyShard(Buffer.from(fixture.foreignShard), fixture.shard), /Captured shard worker/);
});
