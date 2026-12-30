import assert from "node:assert/strict";
import { setTimeout } from "node:timers/promises";
import type { Browser } from "playwright";
import { launchAcceptanceBrowserV1 } from "./playwright-engine.ts";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

/** ⏳ Observes request overlap under the same split-core response delay. */
async function observe(browser: Browser, directory: string) {
  const { origin, server } = await serveStaticSite(directory);
  try {
    const response = await fetch(new URL("/semio-site.json", origin));
    assert.ok(response.ok);
    const manifest = await response.json() as { release: string; files: { load: string; sha256: string; parts: { path: string; bytes: number }[] }[] };
    const startup = manifest.files.filter(row => row.load === "startup");
    assert.equal(startup.length, 1);
    const core = startup[0]!;
    const parts = core.parts.map(part => part.path);
    assert.equal(parts.length, 3);

    const context = await browser.newContext({ locale: "en-GB", viewport: { width: 1440, height: 900 } });
    try {
      let pending = 0;
      let peak = 0;
      const requested: string[] = [];
      await context.route(url => url.origin === origin && parts.includes(url.pathname), async route => {
        requested.push(new URL(route.request().url()).pathname);
        pending++;
        peak = Math.max(peak, pending);
        await setTimeout(300);
        pending--;
        await route.continue();
      });
      const page = await context.newPage();
      const errors: string[] = [];
      page.on("pageerror", error => errors.push(error.message));
      const started = performance.now();
      await page.goto(new URL("/?example=demo", origin).href, { waitUntil: "domcontentloaded" });
      await page.locator('[data-shell-id][data-shell-ready] [data-graph-outline-node]').first().waitFor({ timeout: 60_000 });
      const graphMs = Math.round(performance.now() - started);
      assert.deepEqual(errors, []);
      assert.deepEqual(requested, parts);
      return { graphMs, peak, release: manifest.release, sha256: core.sha256, parts: core.parts.map(part => [part.path.split("/").at(-1), part.bytes]) };
    } finally { await context.close(); }
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

const [baselineDirectory, stageDirectory] = process.argv.slice(2);
assert.ok(baselineDirectory && stageDirectory);
const browser = await launchAcceptanceBrowserV1();
try {
  const before = await observe(browser, baselineDirectory);
  const after = await observe(browser, stageDirectory);
  console.log(JSON.stringify({ delayMs: 300, before, after }));
  assert.notEqual(before.release, after.release);
  assert.equal(before.sha256, after.sha256);
  assert.deepEqual(before.parts, after.parts);
  assert.equal(before.peak, 2);
  assert.equal(after.peak, 2);
} finally { await browser.close(); }
