import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { chromium, expect } from "@playwright/test";
import { publishBrowserProof } from "./browser-proof.mjs";
import { startPreviewLifecycleServerV1 } from "./preview-lifecycle-server.mjs";
import { witnessFailedPreviewUpdateV1 } from "./preview-lifecycle-witness.mjs";

const [, , mode, root, a, b, failedSelector, recovery] = process.argv;
assert.equal(mode, "--lifecycle");
assert(root && a && b && failedSelector, "Provide the Pages root, both staged artifacts and the application failure selector.");
const dirs = { A: resolve(a), B: resolve(b) };
const index = async (side) => {
  const dir = dirs[side];
  const listing = JSON.parse(await readFile(join(dir, "🔣️site.json"), "utf8"));
  assert.equal(listing.components.length, 0);
  assert(/^[a-f0-9]{16}$/.test(listing.build));
  assert(Array.isArray(listing.previewStartup));
  return { dir, build: listing.build, identity: listing.trialIdentity,
    closure: listing.previewStartup.map(row => "/poc/" + row.path) };
};
const [A, B] = await Promise.all([index("A"), index("B")]);
assert.notEqual(A.build, B.build);
const server = await startPreviewLifecycleServerV1({ root: resolve(root), artifacts: dirs });
const prefix = "procedural-site@%2Fpoc%2F";
const ready = async (page, stage) => {
  await expect.poll(() => page.evaluate(async (cacheName) => {
    const url = new URL("/poc/__current", location.href).href;
    return (await caches.match(url, { cacheName }))?.text() ?? null;
  }, prefix + "-meta"), { timeout: 35000 }).toBe(stage.build);
  await expect(page.locator("html")).toHaveAttribute("data-preview-offline", "ready", { timeout: 35000 });
  await expect(page.locator("html")).toHaveAttribute("data-preview-offline-build", stage.build);
  return { outcome: "complete", cacheName: prefix + ":" + stage.build };
};
let browser;
try {
  browser = await chromium.launch({ args: ["--disable-gpu"] });
  const context = await browser.newContext({ locale: "de-DE", viewport: { width: 390, height: 844 } });
  const page = await context.newPage();
  const url = server.origin + "/poc/?locale=de";
  await page.goto(server.origin);
  await page.evaluate(async () => { await navigator.serviceWorker.register("/sw.js", { scope: "/" }); });
  await expect.poll(() => page.evaluate(() => {
    const worker = navigator.serviceWorker.controller;
    return worker && new URL(worker.scriptURL).pathname;
  })).toBe("/sw.js");
  let next;
  const adapter = {
    prepareA: ({ page, stage }) => ready(page, stage),
    async warmB({ stage }) {
      next = await context.newPage();
      await next.goto(url);
      await expect(next.locator('meta[name="semio-trial-identity"]')).toHaveAttribute("content", stage.identity);
      await expect(next.locator(failedSelector)).toBeAttached({ timeout: 35000 });
      return { outcome: "failed" };
    },
  };
  if (recovery === "--online-retry") {
    adapter.retryB = async ({ stage }) => {
      const state = next.locator("html");
      await expect.poll(() => state.getAttribute("data-preview-offline"), { timeout: 35000 }).toMatch(/^(failed|ready)$/);
      if (await state.getAttribute("data-preview-offline") === "failed") {
        await context.setOffline(true);
        await context.setOffline(false);
      }
      return ready(next, stage);
    };
  }
  const result = await witnessFailedPreviewUpdateV1({ server, context, page, stages: { A, B }, adapter });
  let reload;
  if (process.argv.includes("--observe-pinned-reload")) {
    assert.equal(result.recovery, "verified");
    const width = page.getByRole("slider", { name: "Breite", exact: true });
    const identity = page.locator('meta[name="semio-trial-identity"]');
    await expect(width).toHaveValue("31");
    await expect(identity).toHaveAttribute("content", A.identity);
    const oldCachePresent = await page.evaluate(async (cacheName) => {
      const url = new URL("/poc/index.html", location.href).href;
      return Boolean(await caches.match(url, { cacheName }));
    }, prefix + ":" + A.build);
    assert(oldCachePresent, "The live A client must retain its complete cache after B succeeds.");

    const responses = [];
    page.on("response", response => {
      const url = new URL(response.url());
      if (!url.pathname.startsWith("/poc/") || !["document", "script", "stylesheet"].includes(response.request().resourceType())) return;
      responses.push(response.body().then(bytes => ({ response, url, bytes }), error => ({ error })));
    });
    await context.setOffline(true);
    const navigation = await page.reload({ waitUntil: "load" });
    assert(navigation?.fromServiceWorker());
    const loadedIdentity = await identity.getAttribute("content");
    const loaded = [A, B].find(stage => stage.identity === loadedIdentity);
    assert(loaded, "The worker must return a known complete package.");
    await expect(width).toHaveValue("30");
    await width.press("ArrowRight");
    await expect(width).toHaveValue("31");
    await expect(page.locator("html")).toHaveAttribute("data-preview-offline-build", loaded.build, { timeout: 35000 });
    const paths = [];
    for (const { response, url, bytes, error } of await Promise.all(responses)) {
      if (error) throw error;
      assert(response.fromServiceWorker());
      const path = decodeURIComponent(url.pathname).slice("/poc/".length) || "index.html";
      assert(loaded.closure.includes("/poc/" + path));
      assert(bytes.equals(await readFile(join(loaded.dir, path))));
      paths.push(path);
    }
    assert(paths.includes("index.html") && paths.some(path => path.endsWith(".js")) && paths.some(path => path.endsWith(".css")));
    reload = { liveBefore: A.build, selectedAfter: loaded.build, oldCachePresent, paths };
  }
  const name = reload ? "preview-offline-update-observation" : "preview-offline-update";
  const proof = await publishBrowserProof(A.dir, {
    [name + ".json"]: JSON.stringify({ builds: { A: A.build, B: B.build }, reload, ...result }, null, 2) + "\n",
    [name + ".png"]: await page.screenshot({ fullPage: true }),
  });
  console.log("The failed preview update kept the complete build and active edits:", proof);
} finally {
  await browser?.close();
  await server.close();
}
