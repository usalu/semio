import { createServer } from "node:http";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import Ajv from "ajv";
const root = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(root, "generation-retention.json"), "utf8"));
const schema = JSON.parse(readFileSync(join(root, "generation-retention.schema.json"), "utf8"));
const validate = new Ajv().compile(schema); assert(validate(fixture), JSON.stringify(validate.errors));
const [old, next] = fixture.generations; assert.notEqual(old.id, next.id);
const files = new Map();
const path = (generation, file) => `/generations/${generation.id}/plugin-modules/${file}`;
for (const generation of fixture.generations) for (const file of fixture.paths) files.set(path(generation, file), `${generation.tag}:${file}`);
let pointer = old.id;
const server = createServer((request, response) => {
  const url = new URL(request.url, "http://127.0.0.1"), value = url.pathname === "/current" ? pointer : files.get(url.pathname);
  response.writeHead(value === undefined ? 404 : 200, { "content-type": "text/plain", "cache-control": "no-store" }); response.end(value ?? "missing");
});
await new Promise(ok => server.listen(0, "127.0.0.1", ok));
try {
  const origin = `http://127.0.0.1:${server.address().port}`, get = async url => { const response = await fetch(url); return [response.status, await response.text()]; };
  const oldPointer = (await get(origin + "/current"))[1]; assert.equal(oldPointer, old.id);
  const bridge = new URL(path(old, "note/bridge.js"), origin);
  const references = [["./component.js", "note/component.js"], ["./receipt.json", "note/receipt.json"], ["./descriptor.bin", "note/descriptor.bin"], ["./core.wasm.gz.bin?h=old", "note/core.wasm.gz.bin"], ["../vendor/shim.js", "vendor/shim.js"], ["../shard/worker.js", "shard/worker.js"]];
  pointer = next.id;
  assert.equal((await get(origin + "/current"))[1], next.id);
  for (const [relative, name] of references) { assert.deepEqual(await get(new URL(relative, bridge)), [200, `old:${name}`]); assert.deepEqual(await get(origin + path(next, name)), [200, `new:${name}`]); }
  for (const file of fixture.paths) files.delete(path(old, file));
  for (const [relative] of references) assert.equal((await get(new URL(relative, bridge)))[0], 404);
  assert.deepEqual(await get(origin + path(next, "note/component.js")), [200, "new:note/component.js"]);
  console.log(JSON.stringify({ cases: references.length, oldRetained: true, removalReturns404: true, newStillAvailable: true }));
} finally { await new Promise((ok, fail) => server.close(error => error ? fail(error) : ok())); }
