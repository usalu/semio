/** 🛂️ Confirms a static Layout host admits its prepared catalog and requests its guest bridge. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const [candidate, ...rest] = process.argv.slice(2);
assert.ok(candidate && !rest.length, "Pass exactly one private Pages candidate");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const host = await serveStaticSite(resolve(candidate));
let browser;
try {
  browser = await chromium.launch({ channel: "chromium", headless: true });
  const context = await browser.newContext({ viewport: { width: 1440, height: 1000 }, locale: "en-US" });
  await context.addInitScript(() => {
    window.layoutCatalogWitness = [];
    window.addEventListener("semio:catalog-progress", event => window.layoutCatalogWitness.push(event.detail));
  });
  const page = await context.newPage();
  const errors = [], network = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => {
    if (["error", "warning"].includes(message.type())) errors.push(message.text().slice(0, 500));
  });
  context.on("response", response => {
    const path = new URL(response.url()).pathname;
    if (response.status() >= 400 || /(?:wasm|plugin-modules|chunk|entry-)/u.test(path)) network.push({ path, status: response.status() });
  });
  const route = "/🔌️plugin-modules/📏️layout/🌉️bridge.js";
  const request = context.waitForEvent("response", {
    timeout: 45_000,
    predicate: response => new URL(response.url()).href === new URL(route, host.origin).href,
  });
  const url = new URL("/?plugin=layout&example=demo", host.origin).href;
  const terminal = page.waitForFunction(() => document.documentElement.hasAttribute("data-semio-os-error"), undefined, { timeout: 45_000 })
    .then(() => { throw Error("Layout rehearsal entered the reported boot failure state"); });
  const [navigation, response] = await Promise.all([page.goto(url, { waitUntil: "domcontentloaded", timeout: 45_000 }), Promise.race([request, terminal])])
    .catch(async failure => {
      const startup = await page.evaluate(() => ({
        body: document.body?.innerText.slice(0, 1200),
        detail: document.documentElement.getAttribute("data-semio-os-error-detail"),
        progress: window.layoutCatalogWitness?.slice(-4),
        workers: performance.getEntriesByType("resource").filter(entry => /worker|wasm/u.test(entry.name)).map(entry => entry.name).slice(-12),
      })).catch(() => undefined);
      throw new Error(JSON.stringify({ ...startup, errors: errors.slice(-12), network: network.slice(-20) }), { cause: failure });
    });
  assert.ok(navigation?.ok());
  assert.equal(response.status(), 200);
  assert.match(response.headers()["content-type"], /java|ecmascript/u);
  const witness = await page.evaluate(() => window.layoutCatalogWitness);
  assert.ok(witness.some(({ completed, total }) => completed === total && total > 0), "Prepared catalog admission reached completion");
  console.log(JSON.stringify({ files: route, progressEvents: witness.length, status: response.status() }));
} finally {
  await browser?.close();
  host.server.closeAllConnections();
  await new Promise(finish => host.server.close(finish));
}
