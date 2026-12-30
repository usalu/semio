import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, rm, symlink, unlink, writeFile } from "node:fs/promises";
import { request } from "node:http";
import { createServer } from "node:net";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { gunzipSync } from "node:zlib";

const here = dirname(fileURLToPath(import.meta.url));
const generated = join(here, "..", "🗑️generated"); await mkdir(generated, { recursive: true });
const work = await mkdtemp(join(generated, "server-proof-"));
const probe = createServer(); await new Promise(resolve => probe.listen(0, "127.0.0.1", resolve));
const port = probe.address().port; await new Promise(resolve => probe.close(resolve));
let child;
const get = (path, method = "GET") => new Promise((resolve, reject) => {
  const req = request({ host: "127.0.0.1", port, path, method, headers: { "accept-encoding": "identity" } }, res => { const chunks = []; res.on("data", chunk => chunks.push(chunk)); res.on("end", () => resolve({ status: res.statusCode, body: Buffer.concat(chunks).toString() })); });
  req.on("error", reject); req.end();
});
const headers = (path, method, values = {}) => new Promise((resolve, reject) => {
  const req = request({ host: "127.0.0.1", port, path, method, headers: values }, res => { const chunks = []; res.on("data", chunk => chunks.push(chunk)); res.on("end", () => resolve({ status: res.statusCode, headers: res.headers, body: Buffer.concat(chunks) })); });
  req.on("error", reject); req.end();
});
try {
  const old = join(work, "old"), next = join(work, "next"), current = join(work, "current");
  await mkdir(join(old, ".git"), { recursive: true }); await mkdir(join(old, "assets")); await mkdir(next);
  await writeFile(join(old, "index.html"), "old"); await writeFile(join(old, "assets", "emoji-🧬.js"), "asset"); await writeFile(join(old, ".git", "config"), "private"); await writeFile(join(work, "outside"), "secret"); await writeFile(join(next, "index.html"), "new");
  await symlink(join(work, "outside"), join(old, "escape")); await symlink(old, current);
  child = spawn(process.execPath, [join(here, "pages-server.mjs"), current, String(port), join(work, "log"), "0", "0"], { stdio: "ignore" });
  let ready = false; for (let i = 0; i < 100; i++) { try { await get("/"); ready = true; break; } catch { await new Promise(resolve => setTimeout(resolve, 20)); } } assert.ok(ready, "server did not start");
  assert.deepEqual(await get("/"), { status: 200, body: "old" });
  assert.deepEqual(await get("/assets/emoji-%F0%9F%A7%AC.js"), { status: 200, body: "asset" });
  const zipped = await headers("/assets/emoji-%F0%9F%A7%AC.js", "GET", { "accept-encoding": "gzip" });
  assert.equal(zipped.headers["content-encoding"], "gzip"); assert.equal(gunzipSync(zipped.body).toString(), "asset");
  assert.equal((await headers("/assets/emoji-%F0%9F%A7%AC.js", "GET", { "if-none-match": zipped.headers.etag })).status, 304);
  const part = await headers("/assets/emoji-%F0%9F%A7%AC.js", "GET", { range: "bytes=1-3", "accept-encoding": "gzip" }); assert.equal(part.status, 206); assert.equal(part.headers["content-range"], "bytes 1-3/5"); assert.equal(part.body.toString(), "sse"); assert.equal(part.headers["content-encoding"], undefined);
  const invalid = await headers("/assets/emoji-%F0%9F%A7%AC.js", "GET", { range: "bytes=9-" }); assert.equal(invalid.status, 416); assert.equal(invalid.headers["content-range"], "bytes */5");
  const head = await headers("/assets/emoji-%F0%9F%A7%AC.js", "HEAD"); assert.equal(head.status, 200); assert.equal(head.body.length, 0);
  for (const path of ["/.git/config", "/%2egit/config", "/.GIT/config", "/%2e%2e%2foutside", "/assets/../index.html", "/%2F.git/config", "/%5c.git%5cconfig", "/%", "/escape"]) assert.equal((await get(path)).status, 404, path);
  await unlink(current); await symlink(next, current); assert.deepEqual(await get("/"), { status: 200, body: "new" });
  console.log("PASS: metadata, malformed paths and symlink escape refused; release assets and root switching served");
} finally { if (child) { child.kill(); await new Promise(resolve => child.once("exit", resolve)); } await rm(work, { recursive: true, force: true }); }
