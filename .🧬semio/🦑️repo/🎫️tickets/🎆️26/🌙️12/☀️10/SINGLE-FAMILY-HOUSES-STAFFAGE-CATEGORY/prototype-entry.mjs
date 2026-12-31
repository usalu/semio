import assert from "node:assert/strict";

const base = new URL("http://127.0.0.1:6076/");
async function read(address, mime) {
  const started = performance.now();
  const response = await fetch(new URL(address, base), { signal: AbortSignal.timeout(45_000) });
  const body = await response.text();
  assert.equal(response.status, 200, address + ": " + body.slice(0, 400));
  assert.match(response.headers.get("content-type") ?? "", mime, address);
  console.log(address, response.status, Buffer.byteLength(body), Math.round(performance.now() - started) + " ms");
  return body;
}

const html = await read("/", /text\/html/u);
const entry = [...html.matchAll(/<script[^>]+type="module"[^>]+src="([^"]+)"/gu)]
  .map(([, src]) => src).find((src) => src.endsWith(".ts"));
assert.ok(entry);
const code = await read(entry, /javascript/u);
const imports = [...code.matchAll(/^import (?:.*? from )?"([^"]+)";/gmu)].map(([, src]) => src);
const recovery = imports.find((src) => src.includes("recovery"));
const css = imports.find((src) => src.endsWith(".css"));
const mount = imports.find((src) => src.includes("app") && src.endsWith(".tsx"));
assert.ok(recovery && css && mount);
await read(recovery, /javascript/u);
const styling = await read(css, /javascript|text\/css/u);
assert.match(styling, /body|tailwind|vite\/client/u);
const app = await read(mount, /javascript/u);
assert.match(app, /mountArchive/u);
const graph = [...app.matchAll(/^import (?:.*? from )?"([^"]+)";/gmu)].map(([, src]) => src);
console.log("Application direct imports:", graph.length);
assert.ok(graph.length > 0);
