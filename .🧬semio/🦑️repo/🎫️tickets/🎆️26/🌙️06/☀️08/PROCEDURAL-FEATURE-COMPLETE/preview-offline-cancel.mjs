import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { chromium, expect } from "@playwright/test";
import { publishBrowserProof } from "./browser-proof.mjs";
import { startPreviewLifecycleServerV1 } from "./preview-lifecycle-server.mjs";

const [, , mode, root, artifactPath, cancelLabel, retryLabel, cancelledState] = process.argv;
assert.equal(mode, "--cancel");
assert(root && artifactPath && cancelLabel && retryLabel && cancelledState);
const artifact = resolve(artifactPath);
const listing = JSON.parse(await readFile(join(artifact, "🔣️site.json"), "utf8"));
const font = listing.previewStartup.find(row => row.path.endsWith(".woff2") && !row.path.endsWith("pQlAw6oA.woff2"));
assert(font, "The preview needs a background font to interrupt.");
const pausedPath = "/poc/" + font.path;
const server = await startPreviewLifecycleServerV1({ root: resolve(root), artifacts: { A: artifact, B: artifact } });
server.select("A");

let browser;
try {
  browser = await chromium.launch({ args: ["--disable-gpu"] });
  const context = await browser.newContext({ locale: "de-DE", viewport: { width: 390, height: 844 } });
  const page = await context.newPage();
  const controller = () => page.evaluate(() => {
    const current = navigator.serviceWorker.controller;
    return current && new URL(current.scriptURL).pathname;
  });
  const selectedBuild = () => page.evaluate(async () => {
    const key = new URL("/poc/__current", location.href).href;
    return (await caches.match(key, { cacheName: "procedural-site@%2Fpoc%2F-meta" }))?.text() ?? null;
  });
  await page.goto(server.origin);
  await page.evaluate(async () => { await navigator.serviceWorker.register("/sw.js", { scope: "/" }); });
  await expect.poll(controller).toBe("/sw.js");
  const fonts = [];
  page.on("request", request => {
    if (request.resourceType() === "font") fonts.push(decodeURIComponent(new URL(request.url()).pathname));
  });
  server.setFault({ build: "A", path: pausedPath, kind: "delay", timeoutMs: 20000 });
  await page.goto(server.origin + "/poc/?locale=de", { waitUntil: "domcontentloaded" });
  await expect(page.locator('meta[name="semio-trial-identity"]')).toHaveAttribute("content", listing.trialIdentity);
  const width = page.getByRole("slider", { name: "Breite", exact: true });
  await expect(width).toHaveValue("30");
  await width.press("ArrowRight");
  await expect(width).toHaveValue("31");
  await expect.poll(() => server.hits().some(hit => hit.path === pausedPath && hit.fault === "delay" && hit.status === null)).toBe(true);
  assert(!fonts.includes(pausedPath), "The paused transfer must come from the background worker.");
  const cancel = page.getByRole("button", { name: cancelLabel, exact: true });
  await expect(cancel).toBeVisible();
  await cancel.click();
  const state = page.locator("html");
  await expect(state).toHaveAttribute("data-preview-offline", cancelledState);
  server.clearFault("A", pausedPath);
  server.releaseDelayed();
  await expect.poll(() => server.hits().some(hit => hit.path === pausedPath && hit.fault === "delay" && hit.status === 200)).toBe(true);
  await expect(state).toHaveAttribute("data-preview-offline", cancelledState);
  assert.equal(await selectedBuild(), null);
  await expect(width).toHaveValue("31");
  assert.equal(await controller(), "/sw.js");

  await page.getByRole("button", { name: retryLabel, exact: true }).click();
  await expect(state).toHaveAttribute("data-preview-offline", "ready", { timeout: 35000 });
  await expect(state).toHaveAttribute("data-preview-offline-build", listing.build);
  assert.equal(await selectedBuild(), listing.build);
  await expect(width).toHaveValue("31");
  assert.equal(await controller(), "/sw.js");
  const proof = await publishBrowserProof(artifact, {
    "preview-offline-cancellation.json": JSON.stringify({ build: listing.build, pausedPath, cancelledState,
      retainedWidth: 31, delayed: server.hits().filter(hit => hit.path === pausedPath) }, null, 2) + "\n",
    "preview-offline-cancellation.png": await page.screenshot({ fullPage: true }),
  });
  console.log("Cancelled and retried preview caching during an active edit:", proof);
} finally {
  await browser?.close();
  await server.close();
}
