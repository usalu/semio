import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { join, relative, resolve, sep } from "node:path";
import { chromium, expect, firefox, webkit } from "@playwright/test";
import { publishBrowserProof } from "./browser-proof.mjs";
import { firefoxAppDataV1 } from "./poc-firefox-app-data.mjs";

const [, , mode, rootPath, artifactPath] = process.argv;
assert.equal(mode, "--candidate");
const root = resolve(rootPath);
const artifact = resolve(artifactPath);
const previewPath = "/poc/";
const useFirefox = process.argv.includes("--firefox"), useWebkit = process.argv.includes("--webkit");
assert(!(useFirefox && useWebkit), "Choose one browser engine.");
const engine = useFirefox ? "firefox" : useWebkit ? "webkit" : "chromium";
const listing = JSON.parse(await readFile(join(artifact, "🔣️site.json"), "utf8"));
assert.equal(listing.components.length, 0);
const routeRoot = (path) => path.startsWith(previewPath) ? artifact : root;
const resourcePath = (path) => {
  const relativePath = path.startsWith(previewPath) ? path.slice(previewPath.length) : path.slice(1);
  return relativePath.endsWith("/") || !relativePath ? relativePath + "index.html" : relativePath;
};

const serverRequests = [];
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, async fetch(request) {
  const url = new URL(request.url);
  const path = decodeURIComponent(url.pathname);
  if (path.startsWith(previewPath)) serverRequests.push({ path, query: url.search, destination: request.headers.get("sec-fetch-dest") });
  const scope = routeRoot(path);
  const file = resolve(scope, resourcePath(path));
  const inside = relative(scope, file);
  if (inside === ".." || inside.startsWith(".." + sep)) return new Response("Forbidden", { status: 403 });
  const body = Bun.file(file);
  return await body.exists()
    ? new Response(body, { headers: { "Cache-Control": "no-store" } })
    : new Response("Not found", { status: 404 });
} });

let browser, browserDiagnostic, scratch;
try {
  if (useFirefox) {
    const generated = join(import.meta.dirname, "🗑️generated");
    await mkdir(generated, { recursive: true });
    scratch = await mkdtemp(join(generated, "fx-"));
  }
  const launch = scratch ? await firefoxAppDataV1(scratch) : useWebkit ? {} : { args: ["--disable-gpu"] };
  browser = await (useFirefox ? firefox : useWebkit ? webkit : chromium).launch(launch);
  const context = await browser.newContext({ locale: "de-DE", viewport: { width: 390, height: 844 } });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("requestfailed", request => errors.push(request.url() + " " + request.failure()?.errorText));
  browserDiagnostic = async () => ({ errors, page: await page.evaluate(async () => ({
    status: { ...document.documentElement.dataset },
    controller: navigator.serviceWorker?.controller?.scriptURL ?? null,
    scopes: (await navigator.serviceWorker.getRegistrations()).map(r => ({ scope: r.scope, active: r.active?.scriptURL ?? null, activeState: r.active?.state ?? null })),
    caches: await caches.keys(),
  })) });
  const controller = () => page.evaluate(() => navigator.serviceWorker.controller ? new URL(navigator.serviceWorker.controller.scriptURL).pathname : null);
  await page.goto(server.url.href);
  await page.evaluate(async () => { await navigator.serviceWorker.register("/sw.js", { scope: "/" }); });
  await expect.poll(controller).toBe("/sw.js");
  await page.addInitScript(() => {
    const controllerPath = () => navigator.serviceWorker.controller ? new URL(navigator.serviceWorker.controller.scriptURL).pathname : null;
    window.proceduralPreviewEntryController = controllerPath();
    window.proceduralPreviewControllerChanges = [];
    navigator.serviceWorker.addEventListener("controllerchange", () => {
      window.proceduralPreviewControllerChanges.push(controllerPath());
    });
  });
  const requested = [], offlineResponses = [];
  let offline = false;
  page.on("request", (request) => requested.push(decodeURIComponent(new URL(request.url()).pathname)));
  page.on("response", (response) => {
    const path = decodeURIComponent(new URL(response.url()).pathname);
    if (!offline || !path.startsWith(previewPath)) return;
    if (!["document", "font"].includes(response.request().resourceType()) && !/\.(?:js|css)$/.test(path)) return;
    offlineResponses.push((async () => {
      const expected = await readFile(join(artifact, resourcePath(path)));
      const actual = await response.body();
      assert.equal(response.status(), 200);
      assert(response.fromServiceWorker(), path + " was not supplied by a worker");
      assert(actual.equals(expected), path + " differs from the selected artifact");
      return { path, bytes: actual.length, worker: true };
    })().then(row => ({ row }), error => ({ error })));
  });

  const started = performance.now();
  await page.goto(new URL(previewPath + "?locale=de", server.url).href);
  await expect(page.locator('meta[name="semio-trial-identity"]')).toHaveAttribute("content", listing.trialIdentity);
  const width = page.getByRole("slider", { name: "Breite", exact: true });
  const rotation = page.getByRole("slider", { name: "Ansicht drehen", exact: true });
  await expect(width).toHaveValue("30");
  const controlsReadyMs = Math.round(performance.now() - started);
  await width.press("ArrowRight");
  await expect(width).toHaveValue("31");
  await expect.poll(() => page.evaluate(async () => {
    const ready = await navigator.serviceWorker.getRegistration("/poc/");
    return ready?.active?.state === "activated" ? new URL(ready.scope).pathname : null;
  }), { timeout: 15000 }).toBe(previewPath);
  await expect.poll(() => page.evaluate(async () => {
    const response = await caches.match(new URL("__current", new URL("/poc/", location.href)).href, { cacheName: "procedural-site@%2Fpoc%2F-meta" });
    return response?.text() ?? null;
  }), { timeout: 35000 }).toBe(listing.build);
  await expect(page.locator("html")).toHaveAttribute("data-preview-offline", "ready", { timeout: 35000 });
  await expect(page.locator("html")).toHaveAttribute("data-preview-offline-build", listing.build);
  const cacheReadyMs = Math.round(performance.now() - started);
  await expect(width).toHaveValue("31");
  const onlineController = await page.evaluate(() => window.proceduralPreviewEntryController);
  assert(onlineController === "/sw.js" || useFirefox && onlineController === null, "Preview entered with an unexpected controller");
  assert.equal(await controller(), onlineController);
  assert.deepEqual(await page.evaluate(() => window.proceduralPreviewControllerChanges), []);
  await expect(rotation).toHaveValue("0");
  await rotation.press("ArrowRight");
  await expect(rotation).toHaveValue("1");

  offline = true;
  await context.setOffline(true);
  const response = await page.reload({ waitUntil: "load", timeout: 15000 });
  assert.equal(response?.status(), 200);
  assert(response?.fromServiceWorker());
  assert.equal(await controller(), "/poc/sw.js");
  await expect(page.locator('meta[name="semio-trial-identity"]')).toHaveAttribute("content", listing.trialIdentity);
  await expect(width).toHaveValue("30");
  await width.press("ArrowRight");
  await expect(width).toHaveValue("31");
  await expect(rotation).toHaveValue("0");
  await rotation.press("ArrowRight");
  await expect(rotation).toHaveValue("1");
  await page.evaluate(() => document.fonts.ready.then(() => undefined));
  const responses = (await Promise.all(offlineResponses)).map(({ row, error }) => {
    if (error) throw error;
    return row;
  });
  assert(responses.some(row => row.path === previewPath));
  assert(responses.some(row => row.path.endsWith(".js")));
  assert(responses.some(row => row.path.endsWith(".css")));
  assert(!requested.some(path => path.startsWith(previewPath) && /\.wasm(?:\.gz\.bin)?$/.test(path)));
  const screenshot = await page.screenshot({ fullPage: true });
  const corruption = {};
  if (process.argv.includes("--corruption")) {
    const asset = listing.previewStartup.find(row => row.path.endsWith(".woff2"));
    assert(asset, "The preview manifest must declare a font to test orphaned startup assets.");
    const cachedFont = new URL(previewPath + asset.path.split("/").map(encodeURIComponent).join("/"), server.url).href;
    const cacheName = "procedural-site@%2Fpoc%2F:" + listing.build;
    assert(await page.evaluate(async ({ url, cacheName }) => {
      const existing = await caches.match(url, { cacheName });
      return Boolean(existing) && (await caches.open(cacheName)).delete(url);
    }, { url: cachedFont, cacheName }));
    let refusal;
    try {
      const response = await page.reload({ waitUntil: "load", timeout: 15000 });
      assert(response && response.status() >= 400, "A partial preview must not replay its document.");
      refusal = { status: response.status() };
    } catch (error) {
      if (!/net::ERR_(?:FAILED|INTERNET_DISCONNECTED)/.test(String(error))) throw error;
      refusal = { error: String(error) };
    }
    offline = false;
    await context.setOffline(false);
    await page.goto(new URL(previewPath + "?locale=de", server.url).href);
    await expect(width).toHaveValue("30");
    await expect.poll(() => page.evaluate(async ({ url, cacheName }) => Boolean(await caches.match(url, { cacheName })), { url: cachedFont, cacheName }), { timeout: 35000 }).toBe(true);
    Object.assign(corruption, { missingPath: asset.path, refusal, repaired: true });
  }
  const name = "preview-offline-reload-" + (engine === "chromium" ? "complete" : engine);
  const proof = await publishBrowserProof(artifact, {
    [name + ".json"]: JSON.stringify({ build: listing.build, engine, cachePolicy: "no-store",
      onlineController, offlineController: "/poc/sw.js", responses, controlsReadyMs, cacheReadyMs, width: 31, rotation: 1, corruption }, null, 2) + "\n",
    [name + ".png"]: screenshot,
  });
  console.log("Offline reload kept both controls interactive:", proof);
} catch (error) {
  const state = await browserDiagnostic?.().catch(error => ({ error: String(error) }));
  console.error("Offline preview diagnostics:", JSON.stringify({ state, requests: serverRequests.slice(-100) }));
  throw error;
} finally {
  await browser?.close();
  server.stop(true);
  if (scratch) await rm(scratch, { recursive: true, force: true });
}
