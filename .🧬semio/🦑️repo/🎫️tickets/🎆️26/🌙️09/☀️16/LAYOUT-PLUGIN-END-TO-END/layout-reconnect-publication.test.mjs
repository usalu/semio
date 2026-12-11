/** 🧪️ Exercises the publication gate against an isolated loopback fixture. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { verifyReconnectPublication } from "./layout-reconnect-publication.mjs";
const ticket = dirname(fileURLToPath(import.meta.url));
const cases = JSON.parse(await readFile(join(ticket,"layout-reconnect-publication-cases.json"),"utf8")).cases;
const generated = join(ticket,"🗑️generated");
await mkdir(generated,{recursive:true});
const path = join(generated,"reconnect-publication-test-"+process.pid+".json");
const hash = value => createHash("sha256").update(value).digest("hex");
const data = "published bytes";
const names = ["semio_hub_layout_component.js","semio_hub_layout_component.core.wasm","🔣️.json","🌉️bridge.js","🟨️.js"];
let tamper = "none";
const server = createServer((request,response) => {
  const route = decodeURIComponent(new URL(request.url,"http://localhost").pathname);
  response.end(tamper === "worker" && route.includes("frame-worker") || tamper === "renderer" && route.endsWith("_bg.wasm") ? "changed" : data);
});
await new Promise((resolve,reject) => server.once("error",reject).listen(0,"127.0.0.1",resolve));
try {
  for (const row of cases) {
    tamper = row.tamper;
    const proof = Object.fromEntries(names.filter(name => tamper !== "core" || !name.endsWith(".wasm")).map(name => [name,hash(data)]));
    const bytes = JSON.stringify(proof);
    await writeFile(path,bytes);
    const env = { SEMIO_LAYOUT_MODULE_PROOF:path, SEMIO_LAYOUT_MODULE_PROOF_SHA256:tamper === "proof" ? hash("different") : hash(bytes), SEMIO_WGPU_WORKER_SHA256:hash(data), SEMIO_WGPU_RENDERER_SHA256:hash(data), SEMIO_WGPU_RENDERER_GLUE_SHA256:hash(data) };
    const result = await verifyReconnectPublication("http://127.0.0.1:"+server.address().port+"/?plugin=layout",env).then(() => true,() => false);
    assert.equal(result,row.pass,row.name);
  }
  await writeFile(path, JSON.stringify(Object.fromEntries(names.map(name => [name,hash(data)]))));
  const cancelled = new AbortController();
  cancelled.abort();
  await assert.rejects(verifyReconnectPublication("http://127.0.0.1:"+server.address().port+"/?plugin=layout", { SEMIO_LAYOUT_MODULE_PROOF:path, SEMIO_LAYOUT_MODULE_PROOF_SHA256:hash(await readFile(path)), SEMIO_WGPU_WORKER_SHA256:hash(data), SEMIO_WGPU_RENDERER_SHA256:hash(data), SEMIO_WGPU_RENDERER_GLUE_SHA256:hash(data) }, cancelled.signal));
  console.log(cases.length+" publication gate cases and cancellation passed");
} finally {
  await new Promise(resolve => server.close(resolve));
  await rm(path,{force:true});
}
