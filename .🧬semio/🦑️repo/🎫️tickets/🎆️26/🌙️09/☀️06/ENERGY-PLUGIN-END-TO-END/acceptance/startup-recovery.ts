/** 🧯️ Checks that an editor module that fails to load can be retried from the localized startup notice. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {pageScript} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/page-start.js";
import fixture from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";

import {browserHome} from "./browser-home.ts";

const scenario = fixture.startupRecovery;
const engine = process.argv[2] ?? "chromium";
assert(engine === "chromium" || engine === "firefox" || engine === "webkit", "Expected a managed browser engine");
const playwright = await loadPlaywrightV1(resolve(import.meta.dirname, "../../../../../../../.."));
const home = browserHome(engine, resolve(import.meta.dirname, "..", "🗑️generated"));
let entries = 0;
let preloads = 0;
let visits = 0;
let shortPreloads = 0;
let completedPreloads = 0;
const finishResumedDownload = Promise.withResolvers<void>();
const slowRequests: Array<{id: string | null; range: string | null}> = [];
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(request) {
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
    if (path === scenario.completedPreload.path) {
      completedPreloads += 1;
      return new Response(new Uint8Array(scenario.completedPreload.size));
    }
    if (path === scenario.slowPreload.path) {
      slowRequests.push({id: request.headers.get("x-semio-startup"), range: request.headers.get("range")});
      if (slowRequests.at(-1)?.id === slowRequests[0].id) {
        return new Response(new ReadableStream({start: controller => controller.enqueue(new Uint8Array(scenario.slowPreload.firstSize))}));
      }
      await finishResumedDownload.promise;
      return new Response(new Uint8Array(scenario.slowPreload.size));
    }
    if (path === "/storage-worker.js") return new Response("self.addEventListener('install', event => event.waitUntil(self.skipWaiting())); self.addEventListener('activate', event => event.waitUntil(self.clients.claim()));", {headers: {"content-type": "text/javascript"}});
    if (path === "/preload") visits += 1;
    const startup = new Map([["/", []], ["/preload", [scenario.preload]], ["/short-preload", [scenario.shortPreload]], ["/slow-preload", [scenario.completedPreload, scenario.slowPreload]]]);
    const files = startup.get(path);
    if (!files) return new Response(null, {status: 404});
    return new Response(`<!doctype html><html><body>${pageScript(scenario.entry, files)}</body></html>`, {headers: {"content-type": "text/html; charset=utf-8"}});
  },
});
const browser = await playwright[engine].launch({headless: true, ...(home ? {env: home.env} : {})}).catch(async error => {
  server.stop(true);
  await home?.close();
  throw error;
});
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
  await slow.addInitScript(path => {
    const attempts: Array<string | null> = [];
    Object.defineProperty(window, "startupAttempts", {value: attempts});
    const fetch = window.fetch.bind(window);
    window.fetch = (input, init) => {
      if (input === path) attempts.push(new Headers(init?.headers).get("x-semio-startup"));
      return fetch(input, init);
    };
  }, scenario.slowPreload.path);
  const started = () => slow.evaluate(() => (window as Window & {startupAttempts?: readonly (string | null)[]}).startupAttempts);
  const beforeSlow = entries;
  await slow.goto(new URL("/slow-preload", server.url).href);
  const progress = (percent: number) => slow.locator(`[role="progressbar"][aria-valuenow="${percent}"]`);
  await progress(scenario.cancelledProgress).waitFor({timeout: 7000});
  await slow.getByRole("button", {name: scenario.cancelButton}).click({timeout: 7000});
  const resume = slow.getByRole("status").filter({hasText: scenario.cancelledText}).getByRole("button", {name: scenario.resumeButton});
  await resume.waitFor({timeout: 7000});
  assert.equal(await resume.evaluate(element => element === document.activeElement), true);
  assert.equal(entries, beforeSlow);
  const first = slowRequests[0].id;
  assert.ok(first);
  assert.deepEqual(await started(), [first]);
  assert.ok(slowRequests.every(({id}) => id === first), JSON.stringify(slowRequests));
  await slow.keyboard.press("Enter");
  await progress(scenario.resumedProgress).waitFor({timeout: 7000});
  assert.equal(entries, beforeSlow);
  finishResumedDownload.resolve();
  await slow.locator("[data-semio-os-ready]").waitFor({state: "attached", timeout: 7000});
  const resumed = slowRequests.at(-1)?.id;
  assert.ok(resumed && resumed !== first, JSON.stringify(slowRequests));
  assert.deepEqual(await started(), [first, resumed]);
  const resumedIndex = slowRequests.findIndex(({id}) => id === resumed);
  assert.ok(slowRequests.every(({id, range}, index) => range === null && id === (index < resumedIndex ? first : resumed)), JSON.stringify(slowRequests));
  assert.equal(completedPreloads, 1);
  assert.equal(entries, beforeSlow + 1);
  console.log("PASS cancel an active download and resume from the keyboard before startup");
  await slow.context().close();

  for (const mode of ["missing", "throwing"] as const) {
    const temporary = await browser.newPage({locale: scenario.locale});
    const unexpected: Error[] = [];
    temporary.on("pageerror", error => unexpected.push(error));
    await temporary.addInitScript(mode => {
      Object.defineProperty(navigator, "serviceWorker", {
        value: mode === "missing" ? undefined : {
          register() { throw new DOMException("Test registration refusal", "SecurityError"); },
        },
      });
    }, mode);
    const before = entries;
    await temporary.goto(new URL("/preload", server.url).href);
    const notice = temporary.getByRole("alert").filter({hasText: scenario.temporarySessionText});
    await notice.waitFor({timeout: 7000}).catch(async error => {
      console.error(mode, await temporary.locator("body").innerText(), unexpected.map(String));
      throw error;
    });
    await temporary.locator("[data-semio-os-ready]").waitFor({state: "attached", timeout: 7000});
    assert.equal(await notice.locator("p").getAttribute("lang"), scenario.languageTag);
    assert.equal(await notice.locator("a").count(), 0);
    assert.equal(entries, before + 1);
    assert.equal(preloads, 2);
    assert.deepEqual(unexpected, []);
    console.log(`PASS temporary editor startup with ${mode} service worker registration`);
    await temporary.context().close();
  }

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
  finishResumedDownload.resolve();
  await browser.close();
  server.stop(true);
  await home?.close();
}
