/** 🧯️ Checks that an editor module that fails to load can be retried from the localized startup notice. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {pageScript} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/page-start.js";
import fixture from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";

const scenario = fixture.startupRecovery;
const {chromium} = await loadPlaywrightV1(resolve(import.meta.dirname, "../../../../../../../.."));
let entries = 0;
let preloads = 0;
let visits = 0;
let shortPreloads = 0;
let slowPreloads = 0;
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const path = new URL(request.url).pathname;
    if (path === scenario.entry) {
      entries += 1;
      return entries === 1 ? new Response(null, {status: 503}) : new Response(scenario.module, {headers: {"content-type": "text/javascript"}});
    }
    if (path === scenario.preload.path) {
      preloads += 1;
      return preloads === 1 ? new Response(null, {status: 503}) : new Response(new Uint8Array(scenario.preload.size));
    }
    if (path === scenario.shortPreload.path) {
      shortPreloads += 1;
      return new Response(new Uint8Array(shortPreloads === 1 ? scenario.shortPreload.firstSize : scenario.shortPreload.size));
    }
    if (path === scenario.slowPreload.path) {
      slowPreloads += 1;
      return slowPreloads === 1
        ? new Response(new ReadableStream({start: controller => controller.enqueue(new Uint8Array(scenario.slowPreload.firstSize))}))
        : new Response(new Uint8Array(scenario.slowPreload.size));
    }
    if (path === "/storage-worker.js") return new Response("self.addEventListener('install', event => event.waitUntil(self.skipWaiting())); self.addEventListener('activate', event => event.waitUntil(self.clients.claim()));", {headers: {"content-type": "text/javascript"}});
    if (path === "/preload") visits += 1;
    const startup = new Map([["/", []], ["/preload", [scenario.preload]], ["/short-preload", [scenario.shortPreload]], ["/slow-preload", [scenario.slowPreload]]]);
    const files = startup.get(path);
    if (!files) return new Response(null, {status: 404});
    return new Response(`<!doctype html><html><body>${pageScript(scenario.entry, files)}</body></html>`, {headers: {"content-type": "text/html"}});
  },
});
const browser = await chromium.launch({headless: true});
try {
  const page = await browser.newPage({locale: scenario.locale, serviceWorkers: "block"});
  page.on("pageerror", error => console.error(error));
  await page.goto(server.url.href);
  const alert = page.getByRole("alert").filter({hasText: scenario.failureText});
  await alert.waitFor({timeout: 7000}).catch(async error => {
    console.error(await page.locator("body").innerText(), `entry requests: ${entries}`);
    throw error;
  });
  const retry = alert.getByRole("button", {name: scenario.retryButton});
  assert.equal(await page.locator("html").getAttribute("lang"), scenario.languageTag);
  assert.equal(await retry.evaluate(element => element === document.activeElement), true);
  await page.keyboard.press("Enter");
  await page.locator("[data-semio-os-ready]").waitFor({state: "attached", timeout: 7000});
  assert.equal(entries, 2);
  assert.equal(await alert.count(), 0);
  console.log("PASS localized keyboard recovery after the entry module failed");
  await page.context().close();

  const preload = await browser.newPage({locale: scenario.locale});
  await preload.goto(new URL("/preload", server.url).href);
  const outage = preload.getByRole("alert").filter({hasText: scenario.connectionText});
  await outage.getByRole("button", {name: scenario.retryButton}).click({timeout: 7000});
  await preload.locator("[data-semio-os-ready]").waitFor({state: "attached", timeout: 7000});
  assert.equal(preloads, 2);
  assert.equal(visits, 1);
  await preload.locator("#semio-loading").waitFor({state: "detached", timeout: 7000});
  console.log("PASS retry after a transient preload failure without reloading the document");
  await preload.context().close();

  const short = await browser.newPage({locale: scenario.locale});
  const beforeShort = entries;
  await short.goto(new URL("/short-preload", server.url).href);
  const shortRetry = short.getByRole("alert").filter({hasText: scenario.connectionText}).getByRole("button", {name: scenario.retryButton});
  await shortRetry.waitFor({timeout: 7000});
  assert.equal(entries, beforeShort);
  await shortRetry.click();
  await short.locator("[data-semio-os-ready]").waitFor({state: "attached", timeout: 7000});
  assert.equal(shortPreloads, 2);
  console.log("PASS a complete HTTP response carrying a short engine is retried before startup");
  await short.context().close();

  const slow = await browser.newPage({locale: scenario.locale});
  const beforeSlow = entries;
  await slow.goto(new URL("/slow-preload", server.url).href);
  await slow.locator('[role="progressbar"][aria-valuenow="50"]').waitFor({timeout: 7000});
  await slow.getByRole("button", {name: scenario.cancelButton}).click({timeout: 7000});
  const resume = slow.getByRole("status").filter({hasText: scenario.cancelledText}).getByRole("button", {name: scenario.resumeButton});
  await resume.waitFor({timeout: 7000});
  assert.equal(await resume.evaluate(element => element === document.activeElement), true);
  assert.equal(entries, beforeSlow);
  await slow.keyboard.press("Enter");
  await slow.locator("[data-semio-os-ready]").waitFor({state: "attached", timeout: 7000});
  assert.equal(slowPreloads, 2);
  assert.equal(entries, beforeSlow + 1);
  console.log("PASS cancel an active download and resume from the keyboard before startup");
  await slow.context().close();

  const unsupported = await browser.newPage({locale: scenario.locale});
  await unsupported.addInitScript(() => Object.defineProperty(WebAssembly, "Suspending", {value: undefined}));
  const delivered = entries;
  await unsupported.goto(new URL("/preload", server.url).href);
  await unsupported.getByRole("alert").filter({hasText: scenario.unsupportedText}).waitFor({timeout: 7000});
  assert.equal(entries, delivered);
  assert.equal(preloads, 2);
  console.log("PASS unsupported browsers see the missing feature before downloading the engine");
  await unsupported.context().close();

  const other = await browser.newPage({locale: scenario.otherLocale});
  await other.addInitScript(() => Object.defineProperty(WebAssembly, "Suspending", {value: undefined}));
  await other.goto(new URL("/preload", server.url).href);
  const translated = other.getByRole("alert").filter({hasText: scenario.unsupportedText});
  await translated.waitFor({timeout: 7000});
  assert.equal(await other.locator("html").getAttribute("lang"), null);
  assert.deepEqual(await translated.locator("p[lang]").evaluateAll(paragraphs => paragraphs.map(node => node.getAttribute("lang"))), ["en", "de"]);
  assert.equal(preloads, 2);
  console.log("PASS an unlisted browser language receives both marked translations without a document default");
} finally {
  await browser.close();
  await server.stop(true);
}
