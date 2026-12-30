import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { servePagesStatic } from "./serve-pages-static.ts";
import fixture from "./static-server-surface.json" with { type: "json" };

const root = await mkdtemp(join(import.meta.dir, "🗑️generated", "surf-"));
const manifestName = ".semio-pdf-pages.json";
const digest = value => createHash("sha256").update(value).digest("hex");
const put = async (name, body) => {
  const file = join(root, name);
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, body);
};
const path = name => name.split("/").map(encodeURIComponent).join("/");
try {
  await mkdir(join(root, ".git"));
  for (const [name, body] of Object.entries({ ...fixture.files, ...fixture.excluded })) await put(name, body);
  const manifest = Object.fromEntries(Object.entries(fixture.files).map(([name, body]) => [name, digest(body)]));
  await put(manifestName, JSON.stringify(manifest));
  const server = await servePagesStatic(root);
  try {
    assert.equal(await (await fetch(server.url)).text(), fixture.files["index.html"]);
    for (const [name, body] of Object.entries(fixture.files)) {
      const url = new URL(path(name), server.url);
      const get = await fetch(url);
      assert.equal(get.status, 200);
      assert.equal(await get.text(), body);
      const head = await fetch(url, { method: "HEAD" });
      assert.equal(head.status, 200);
      assert.equal(Number(head.headers.get("content-length")), Buffer.byteLength(body));
    }
    await put("new-after-start.txt", "a fresh local note");
    const observed = {};
    for (const name of [...Object.keys(fixture.excluded), manifestName, "new-after-start.txt"]) {
      observed[name] = (await fetch(new URL(path(name), server.url))).status;
    }
    assert.ok(Object.values(observed).every(status => status === 404), JSON.stringify(observed));
    const changed = "assets/a b.js";
    await put(changed, fixture.files[changed].replace("true", "null"));
    assert.equal((await fetch(new URL(path(changed), server.url))).status, 409);
    assert.equal((await fetch(server.url)).status, 200);
  } finally { server.stop(true); }
  await put(manifestName, JSON.stringify({ ...manifest, "README.md": digest("Checkout notes") }));
  await assert.rejects(servePagesStatic(root), /deployment inventory/u);
  await rm(join(root, manifestName));
  await assert.rejects(servePagesStatic(root), /deployment inventory/u);
} finally { await rm(root,{recursive:true,force:true}); }
console.log("The loopback checkout serves only declared installed assets");
