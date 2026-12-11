/** 🗜️ Measures fetch plus streaming compile of the real FEM core in headless Chromium through the repo's own file server: plain vs gzip, cold vs warm cache. Usage: bun fem-core-delivery-probe.mjs <core.wasm> <tag> */
import { createServer } from "node:http";
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { chromium } from "playwright";
import { serveFileWithValidatorsV1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/📤️file-serving/🟦️.ts";

const [core, tag = "probe"] = process.argv.slice(2);
const profile = join(import.meta.dir, "🗑️generated/boot", `${tag}-profile`);
rmSync(profile, { recursive: true, force: true }); mkdirSync(profile, { recursive: true });
const server = createServer((req, res) => {
  if (req.url === "/") { res.setHeader("Content-Type", "text/html"); res.end("<html><body>probe</body></html>"); return; }
  serveFileWithValidatorsV1(req, res, core, "application/wasm");
}).listen(0, "127.0.0.1");
await new Promise(resolve => server.once("listening", resolve));
const base = `http://127.0.0.1:${server.address().port}`;
const run = async (context, path, encoding) => {
  const page = await context.newPage();
  await page.goto(base + "/");
  const result = await page.evaluate(async (url) => { const t = performance.now(); const response = await fetch(url); const fetched = performance.now() - t; const module = await WebAssembly.compileStreaming(response); return { total: Math.round(performance.now() - t), headersMs: Math.round(fetched), exports: WebAssembly.Module.exports(module).length }; }, base + path);
  const entry = await page.evaluate(() => performance.getEntriesByType("resource").filter(r => r.name.includes("core")).map(r => ({ transfer: r.transferSize, encoded: r.encodedBodySize, decoded: r.decodedBodySize, ms: Math.round(r.duration) })));
  await page.close();
  return { path, ...result, entry };
};
try {
  const results = {};
  const context = await chromium.launchPersistentContext(profile, { headless: true, args: ["--disk-cache-size=2000000000"] });
  results.cold1 = await run(context, "/core.wasm?h=" + "ab".repeat(16));
  results.warm2 = await run(context, "/core.wasm?h=" + "ab".repeat(16));
  results.warm3 = await run(context, "/core.wasm?h=" + "ab".repeat(16));
  await context.close();
  console.log(JSON.stringify(results, null, 1));
} finally { server.close(); }
