import { strict as assert } from "node:assert";
import Ajv from "ajv";
import fixture from "./wgpu-plugin-store-worker-cases.json";
import { WGPU_PLUGIN_STORE_WORKER_V1, isWgpuPluginStoreWorkerRequestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/👷️plugin-store-worker/🌐️scope/🟦️.ts";

const schema = { type: "object", additionalProperties: false, required: ["version", "cases", "contexts"], properties: { version: { const: 1 }, cases: { type: "array", items: { type: "object", additionalProperties: false, required: ["method", "url", "header", "allowed"], properties: { method: { type: "string" }, url: { type: "string" }, header: { type: "string" }, allowed: { type: "boolean" } } } }, contexts: { type: "array", items: { type: "string" } } } };
assert.equal(new Ajv().validate(schema, fixture), true);
const oracle = new Ajv().compile({ type: "object", required: ["method", "path", "header"], properties: { method: { const: "GET" }, path: { const: WGPU_PLUGIN_STORE_WORKER_V1.scriptRoute }, header: { const: "script" } } });
for (const row of fixture.cases) {
  let path: string | null = null;
  try { path = decodeURIComponent(row.url); } catch {}
  assert.equal(oracle({ method: row.method, path, header: row.header }), row.allowed, JSON.stringify(row));
  assert.equal(isWgpuPluginStoreWorkerRequestV1(row.method, row.url, row.header), row.allowed, JSON.stringify(row));
}
const urls = fixture.contexts.map(context => new URL(WGPU_PLUGIN_STORE_WORKER_V1.scriptRoute, new URL(context).origin).href);
assert.equal(urls[0], urls[1]);
assert.equal(new URL(urls[0]!).origin, "http://127.0.0.1:5173");
assert.equal(decodeURIComponent(new URL(urls[0]!).pathname), WGPU_PLUGIN_STORE_WORKER_V1.scriptRoute);
console.log(`Passed ${fixture.cases.length} exact script request cases and ${urls.length} boot contexts against the actual policy`);
