import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { once } from "node:events";
import { join } from "node:path";

const [checkout, pin, mode, ...extra] = process.argv.slice(2);
assert.ok(checkout && /^[0-9a-f]{64}$/u.test(pin ?? ""));
assert.ok(extra.length === 0 && [undefined, "--block-worker", "--fail-worker-response"].includes(mode));
function sha256(bytes) { return createHash("sha256").update(bytes).digest("hex"); }
const allowed = new Map([
  ["index.html", "text/html; charset=utf-8"], ["404.html", "text/html; charset=utf-8"],
  ["app.js", "text/javascript; charset=utf-8"], ["loader.js", "text/javascript; charset=utf-8"],
  ["edition-worker.js", "text/javascript; charset=utf-8"], ["wall.ifc", "application/x-ifc"],
  ["CNAME", "text/plain"], [".nojekyll", "text/plain"],
]);
const manifest = await readFile(join(checkout, ".ifc-poc.json"));
assert.equal(sha256(manifest), pin);
const files = new Map();
for (const item of JSON.parse(manifest).files) {
  assert.ok(allowed.has(item.path) && !files.has(item.path));
  const bytes = await readFile(join(checkout, item.path));
  assert.equal(sha256(bytes), item.sha256, item.path);
  assert.equal(bytes.length, item.bytes, item.path);
  files.set(item.path, bytes);
}
assert.equal(files.size, allowed.size);
const server = createServer((request, response) => {
  const path = new URL(request.url, "http://127.0.0.1").pathname;
  const name = path === "/" ? "index.html" : path.slice(1);
  const known = files.has(name);
  const source = known ? name : "404.html";
  const headers = { "Content-Type": allowed.get(source), "Cache-Control": "no-store" };
  if (name === "index.html" && mode === "--block-worker") headers["Content-Security-Policy"] = "worker-src 'none'";
  if (name === "edition-worker.js" && mode === "--fail-worker-response") {
    response.writeHead(503, { "Content-Type": "text/plain", "Cache-Control": "no-store" });
    response.end("Test worker startup failure");
    return;
  }
  response.writeHead(known ? 200 : 404, headers);
  response.end(files.get(source));
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
console.log(JSON.stringify({ url: "http://127.0.0.1:" + server.address().port + "/", pin, files: files.size }));
