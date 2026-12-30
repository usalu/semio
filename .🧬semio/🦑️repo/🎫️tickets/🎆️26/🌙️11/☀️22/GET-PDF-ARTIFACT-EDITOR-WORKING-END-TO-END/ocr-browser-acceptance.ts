import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";

const args = process.argv.slice(2);
if (args.includes("--help")) { console.log("Usage: ocr-browser-acceptance.ts --run <fresh-name> [--dry-run]"); process.exit(0); }
const positional = args.filter(value => value !== "--dry-run");
if (positional.length !== 2 || positional[0] !== "--run" || !/^[A-Za-z0-9][A-Za-z0-9_-]{0,23}$/.test(positional[1]!)) throw Error("A safe fresh --run name is required");
const generated = join(import.meta.dir, "🗑️generated");
const assets = join(generated, "ocr-proof");
const paths = ["expected.json", "en.png", "de.png", "eng.traineddata", "deu.traineddata", "node_modules/tesseract.js/dist/worker.min.js", "node_modules/tesseract.js-core/tesseract-core-lstm.wasm.js", "node_modules/tesseract.js-core/tesseract-core-simd-lstm.wasm.js", "node_modules/tesseract.js-core/tesseract-core-lstm.wasm", "node_modules/tesseract.js-core/tesseract-core-simd-lstm.wasm"];
for (const path of paths) assert(await Bun.file(join(assets, path)).exists(), "missing asset " + path);
if (args.includes("--dry-run")) { console.log(JSON.stringify({ output: join(generated, positional[1]!), assets: paths, browser: "chromium", mode: "offline-loopback" }, null, 2)); process.exit(0); }
const output = join(generated, positional[1]!);
await mkdir(output);
const allowed = new Map(paths.map(path => ["/assets/" + path, join(assets, path)]));
allowed.set("/ocr-browser-adapter.mjs", join(import.meta.dir, "ocr-browser-adapter.mjs"));
const csp = "default-src 'none'; script-src 'self' 'unsafe-inline' 'unsafe-eval'; connect-src 'self'; worker-src 'self'; img-src 'self' data: blob:";
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  if (request.method !== "GET") return new Response(null, { status: 405 });
  const pathname = new URL(request.url).pathname;
  if (pathname === "/") return new Response('<!doctype html><meta charset="utf-8"><title>Local OCR proof</title><script type="module">import { createRecognizer } from "/ocr-browser-adapter.mjs"; window.createRecognizer = createRecognizer;</script>', { headers: { "content-type": "text/html; charset=utf-8", "content-security-policy": csp } });
  const path = allowed.get(pathname);
  if (!path) return new Response(null, { status: 404 });
  const file = Bun.file(path);
  return new Response(file, { headers: { "content-type": pathname.endsWith(".mjs") ? "text/javascript" : file.type || "application/octet-stream", "content-security-policy": csp } });
} });
const require = createRequire(join(process.cwd(), "package.json"));
const { chromium } = require("playwright") as typeof import("playwright");
let browser: import("playwright").Browser | undefined;
const requests: string[] = [], blocked: string[] = [], errors: string[] = [];
try {
  browser = await chromium.launch();
  const context = await browser.newContext({ serviceWorkers: "block" });
  await context.route("**/*", route => { const url = route.request().url(); requests.push(url); if (new URL(url).origin !== server.url.origin) { blocked.push(url); return route.abort(); } return route.continue(); });
  const page = await context.newPage();
  page.on("pageerror", error => errors.push(error.message));
  await page.goto(server.url.href);
  await page.waitForFunction(() => typeof (window as any).createRecognizer === "function");
  assert(!requests.some(url => /traineddata|tesseract-core|worker\.min/.test(url)), "recognizer assets loaded before the first request");
  const result = await page.evaluate(async () => {
    const expected = await (await fetch("/assets/expected.json")).json();
    const adapter = (window as any).createRecognizer({ baseUrl: new URL("/assets/", location.href).href });
    const results = [];
    for (const reference of expected.cases) {
      const bytes = new Uint8Array(await (await fetch("/assets/" + reference.language + ".png")).arrayBuffer());
      const progress: unknown[] = [];
      const run = adapter.start({ id: "proof-" + reference.language, revision: "fixture-v1", language: reference.language, width: reference.width, height: reference.height, bytes }, { onProgress: (entry: unknown) => progress.push(entry) });
      const timer = setTimeout(() => run.cancel(), 120_000);
      let actual;
      try { actual = await run.result; } finally { clearTimeout(timer); }
      results.push({ reference, actual, progress });
    }
    const bytes = new Uint8Array(await (await fetch("/assets/en.png")).arrayBuffer());
    const cancelled = adapter.start({ id: "cancel-start", revision: "fixture-v1", language: "en", width: 1200, height: 360, bytes });
    const didCancel = cancelled.cancel();
    const cancelName = await cancelled.result.then(() => "resolved", (error: Error) => error.name);
    let inRecognition = false, during;
    during = adapter.start({ id: "cancel-recognition", revision: "fixture-v1", language: "en", width: 1200, height: 360, bytes }, { onProgress: (entry: { stage: string }) => { if (entry.stage === "recognize") { inRecognition = true; during.cancel(); } } });
    const timer = setTimeout(() => during.cancel(), 120_000);
    const duringName = await during.result.then(() => "resolved", (error: Error) => error.name);
    clearTimeout(timer);
    return { results, cancellation: { didCancel, cancelName, inRecognition, duringName } };
  });
  for (const row of result.results) {
    assert.equal(row.actual.id, "proof-" + row.reference.language);
    assert.equal(row.actual.revision, "fixture-v1");
    assert.equal(row.actual.words.length, row.reference.words.length);
    for (let i = 0; i < row.reference.words.length; i++) {
      const word = row.actual.words[i], expected = row.reference.words[i];
      assert.equal(word.text, expected.text);
      const [x0,y0,x1,y1] = word.box, [a,b,c,d] = expected.box;
      assert(x1 > a && x0 < c && y1 > b && y0 < d && x0 >= a-12 && x1 <= c+12 && y0 >= b-12 && y1 <= d+12, "word geometry differs from MuPDF fixture");
    }
    assert(row.progress.length > 0, "no real worker progress observed");
  }
  assert.deepEqual(result.cancellation, { didCancel: true, cancelName: "AbortError", inRecognition: true, duringName: "AbortError" });
  assert.equal(blocked.length, 0, "a nonlocal network request was attempted");
  assert.equal(errors.length, 0, "browser page error");
  assert(requests.some(url => url.includes("eng.traineddata")) && requests.some(url => url.includes("deu.traineddata")) && requests.some(url => url.includes("tesseract-core")), "local model/core was not fetched");
  await writeFile(join(output, "result.json"), JSON.stringify({ pass: true, result, requests, blocked, errors }, null, 2));
  console.log("PASS browser OCR English, German, offline and cancellation");
} catch (error) {
  await writeFile(join(output, "result.json"), JSON.stringify({ pass: false, error: String(error), requests, blocked, errors }, null, 2));
  throw error;
} finally { await browser?.close(); server.stop(true); }
