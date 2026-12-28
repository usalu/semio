/** 🧪️ A published core compiles from a plain static server and from one that declares `content-encoding`, under Node or bun. */
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { once } from "node:events";
import { gzipSync } from "node:zlib";
import { test } from "node:test";
import { compilePublishedCoreModuleV1 } from "../🟦️.ts";
import fixture from "../../🏷️release/🧪️tests/🔣️.json" with { type: "json" };

test("compiles gzip payloads with and without content-encoding, raw wasm, and refuses a missing file", async () => {
  const wasm = Buffer.from(fixture.moduleHex, "hex");
  const server = createServer((request, response) => {
    const route = request.url!.slice(1);
    if (route === "missing") return void response.writeHead(404).end();
    response.writeHead(200, { "content-type": "application/octet-stream", ...(route === "encoded" ? { "content-encoding": "gzip" } : {}) });
    response.end(route === "raw" ? wasm : gzipSync(wasm));
  }).listen(0, "127.0.0.1");
  await once(server, "listening");
  const origin = `http://127.0.0.1:${(server.address() as { port: number }).port}/`;
  try {
    for (const route of ["plain", "encoded", "raw"]) for (const memory of [undefined, 1]) {
      const module = await compilePublishedCoreModuleV1(await fetch(origin + route), origin + route, memory, bytes => bytes as BufferSource);
      const instance = await WebAssembly.instantiate(module);
      assert.equal((instance.exports[fixture.exportName] as () => number)(), fixture.result, route);
    }
    await assert.rejects(compilePublishedCoreModuleV1(await fetch(origin + "missing"), "missing", undefined, bytes => bytes as BufferSource), /404/);
  } finally {
    server.closeAllConnections();
    server.close();
  }
});
