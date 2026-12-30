/** 🧪️ Drives an isolated real Chromium profile through Original custody restart. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const compiled = await Bun.build({ entrypoints: [fileURLToPath(new URL("./original-custody-browser.ts", import.meta.url))], target: "browser", write: false });
assert.ok(compiled.success, compiled.logs.join("\n"));
const code = await compiled.outputs[0].text();
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  return new URL(request.url).pathname === "/witness.js"
    ? new Response(code, { headers: { "Content-Type": "text/javascript" } })
    : new Response("<!doctype html><title>Original custody witness</title>", { headers: { "Content-Type": "text/html" } });
} });
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const out = await mkdtemp(join(generated, "original-custody-"));
let browser;
try {
  const start = () => chromium.launchPersistentContext(out, { channel: "chromium", headless: true });
  const pageFor = async context => {
    const page = await context.newPage();
    await page.goto(server.url.href);
    return page;
  };
  browser = await start();
  const source = await pageFor(browser);
  const prepared = await source.evaluate(async () => (await import("/witness.js")).prepare());
  await browser.close();
  browser = await start();
  const destination = await pageFor(browser);
  const settled = await destination.evaluate(async key => (await import("/witness.js")).reopen(key), prepared.key);
  assert.deepEqual(settled, { state: "committed", digest: prepared.hash, byteLength: 170_000, pending: 0 });
  console.log(JSON.stringify({ oldDatabaseRecordsPreserved: true, profileRestart: true, ...settled }));
} finally {
  await browser?.close();
  server.stop(true);
  await rm(out, { recursive: true, force: true });
}
