import assert from "node:assert/strict";
import { once } from "node:events";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { createPagesSmokeServer } from "./pages-smoke.mjs";

test("the Pages smoke origin advertises exact identity-transfer lengths", async () => {
  const parent = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(parent, { recursive: true });
  const dir = await mkdtemp(join(parent, "pages-smoke-origin-"));
  const body = Uint8Array.of(0, 1, 2, 255);
  const missing = new TextEncoder().encode("<p>Missing</p>");
  const files = new Map([["asset.glb", body.length], ["404.html", missing.length]]);
  const server = createPagesSmokeServer(dir, files, true);
  try {
    await Promise.all([
      writeFile(join(dir, "asset.glb"), body),
      writeFile(join(dir, "404.html"), missing),
      writeFile(join(dir, "unlisted.glb"), body),
    ]);
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    const origin = "http://127.0.0.1:" + server.address().port;
    const asset = await fetch(origin + "/asset.glb");
    assert.equal(asset.status, 200);
    assert.equal(asset.headers.get("content-length"), String(body.length));
    assert.deepEqual(new Uint8Array(await asset.arrayBuffer()), body);
    const head = await fetch(origin + "/asset.glb", { method: "HEAD" });
    assert.equal(head.headers.get("content-length"), String(body.length));
    assert.equal(await head.text(), "");
    const fallback = await fetch(origin + "/unlisted.glb", { headers: { accept: "text/html" } });
    assert.equal(fallback.status, 404);
    assert.equal(fallback.headers.get("content-length"), String(missing.length));
    assert.deepEqual(new Uint8Array(await fallback.arrayBuffer()), missing);
  } finally {
    await new Promise(resolve => {
      server.close(resolve);
      server.closeAllConnections();
    });
    await rm(dir, { recursive: true, force: true });
  }
});
