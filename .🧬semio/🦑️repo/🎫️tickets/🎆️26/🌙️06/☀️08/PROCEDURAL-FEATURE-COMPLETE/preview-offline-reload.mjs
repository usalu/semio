import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve, join, relative, sep } from "node:path";
import { chromium, expect } from "@playwright/test";
import { publishBrowserProof } from "./browser-proof.mjs";

const root = resolve(process.argv[2]);
const installed = join(root, "poc");
const listing = JSON.parse(await readFile(join(installed, "🔣️site.json"), "utf8"));
assert.equal(listing.build, "092ea801f1906400");
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, async fetch(request) {
  const pathname = decodeURIComponent(new URL(request.url).pathname);
  const file = resolve(root, "." + (pathname.endsWith("/") ? pathname + "index.html" : pathname));
  const local = relative(root, file);
  if (local === ".." || local.startsWith(".." + sep)) return new Response("Forbidden", { status: 403 });
  const body = Bun.file(file);
  return await body.exists() ? new Response(body, { headers: { "Cache-Control": "no-store" } }) : new Response("Not found", { status: 404 });
} });
let browser;
try {
  browser = await chromium.launch({ args: ["--disable-gpu"] });
  const context = await browser.newContext({ locale: "de-DE", viewport: { width: 390, height: 844 } });
  const page = await context.newPage();
  const observed = [];
  page.on("response", response => { const url = new URL(response.url()); if (url.pathname.startsWith("/poc/") && (response.request().resourceType() === "document" || /\.(?:js|css)$/.test(url.pathname))) observed.push(response); });
  await page.goto(server.url.href);
  await page.evaluate(async () => { await navigator.serviceWorker.register("/sw.js", { scope: "/" }); await navigator.serviceWorker.ready; if (!navigator.serviceWorker.controller) await new Promise(resolve => navigator.serviceWorker.addEventListener("controllerchange", resolve, { once: true })); });
  assert.equal(new URL(await page.evaluate(() => navigator.serviceWorker.controller.scriptURL)).pathname, "/sw.js");
  const navigation = await page.goto(new URL("/poc/?locale=de", server.url).href);
  assert.equal(navigation.status(), 200);
  await expect(page.locator('meta[name="semio-trial-identity"]')).toHaveAttribute("content", listing.trialIdentity);
  const width = page.getByRole("slider", { name: "Breite", exact: true });
  await expect(width).toHaveValue("30");
  await width.press("ArrowRight");
  await expect(width).toHaveValue("31");
  const responses = [];
  for (const response of observed) {
    const pathname = decodeURIComponent(new URL(response.url()).pathname);
    const local = pathname === "/poc/" ? "index.html" : pathname.slice("/poc/".length);
    const expected = await readFile(join(installed, local)), actual = await response.body();
    assert(actual.equals(expected), pathname + " differs from installed bytes");
    responses.push({ path: pathname, status: response.status(), serviceWorker: response.fromServiceWorker(), bytes: actual.length, cacheControl: response.headers()["cache-control"] ?? null });
  }
  assert(responses.some(row => row.path === "/poc/"));
  assert(responses.some(row => row.path.endsWith(".js")) && responses.some(row => row.path.endsWith(".css")));
  const before = await page.evaluate(async () => ({ controller: navigator.serviceWorker.controller?.scriptURL ?? null, registrations: (await navigator.serviceWorker.getRegistrations()).map(r => ({ scope: r.scope, active: r.active?.scriptURL ?? null })), caches: await caches.keys(), url: location.href }));
  assert.equal(new URL(before.controller).pathname, "/sw.js");
  await context.setOffline(true);
  let reload;
  try { const response = await page.reload({ waitUntil: "load", timeout: 15000 }); reload = { outcome: "loaded", status: response?.status() ?? null, serviceWorker: response?.fromServiceWorker() ?? null }; }
  catch (error) { reload = { outcome: "failed", error: String(error) }; }
  let after;
  try { after = await page.evaluate(async () => ({ url: location.href, controller: navigator.serviceWorker?.controller?.scriptURL ?? null, title: document.title, text: document.body?.innerText?.slice(0, 1000) ?? "" })); } catch (error) { after = { error: String(error) }; }
  if (reload.outcome === "loaded") { const control = page.getByRole("slider", { name: "Breite", exact: true }); reload.sliderVisible = await control.isVisible(); if (reload.sliderVisible) { reload.sliderValue = await control.inputValue(); await control.press("ArrowRight"); reload.valueAfterEdit = await control.inputValue(); } }
  const proof = await publishBrowserProof(installed, { "preview-offline-reload.json": JSON.stringify({ build: listing.build, cachePolicy: "no-store", responses, before, reload, after }, null, 2) + "\n" });
  console.log("Same-tab offline reload:", proof, JSON.stringify({ before, reload, after }));
} finally { await browser?.close(); server.stop(true); }
