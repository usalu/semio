/** 🕰️ Exercises the release wait against Playwright and a synthetic delayed shell prompt. */
import assert from "node:assert/strict";
import { chromium } from "playwright";
import type { Page } from "playwright";
import replacementCase from "./raster-replacement.json" with { type: "json" };
import { installRasterWriteRefusal } from "./raster-write-refusal-fixture.ts";
import { currentRasterDocumentIdV1, waitForDocumentOpening, waitForNewRasterDocumentV1 } from "./raster-opening-gate.ts";

/** 🆕️ Waits for File New to publish an empty composite and finish opening. */
async function baseline(page: Page, locale: string, timeout: number): Promise<void> {
  const name = locale.startsWith("de") ? "Ohne Speichern fortfahren" : "Continue without saving";
  const discard = page.getByRole("alertdialog").getByRole("button", { name, exact: true });
  if (await discard.waitFor({ timeout: 5000 }).then(() => true, () => false)) await discard.click();
  const empty = page.locator('[data-surface-id$=":raster-composite"][data-layers-json="[]"]').filter({ visible: true });
  await empty.waitFor({ timeout });
  await waitForDocumentOpening(page, timeout);
}

const browser = await chromium.launch({ args: ["--js-flags=--max-old-space-size=96", "--disable-gpu"] });
try {
  const page = await browser.newPage();
  for (const [locale, label, delay, wait] of [
    ["de", "Ohne Speichern fortfahren", 5250, baseline],
    ["de", "Ohne Speichern fortfahren", 5250, waitForNewRasterDocumentV1],
    ["en", null, 0, waitForNewRasterDocumentV1],
  ] as const) {
    await page.setContent('<main data-surface-id="test:raster-composite" data-layers-json="[{}]">Old document</main>');
    await page.evaluate(({ label, delay }) => {
      const current = document.querySelector("main")!;
      const settle = () => {
        current.setAttribute("data-layers-json", "[]");
        current.textContent = "Empty document";
        const cover = document.createElement("aside");
        cover.dataset.semioDocumentSwitch = "";
        cover.textContent = "Opening";
        document.body.append(cover);
        setTimeout(() => cover.remove(), 100);
      };
      setTimeout(() => {
        if (label === null) return settle();
        const dialog = document.createElement("section");
        dialog.setAttribute("role", "alertdialog");
        const button = document.createElement("button");
        button.textContent = label;
        button.onclick = () => { dialog.remove(); settle(); };
        dialog.append(button);
        document.body.append(dialog);
      }, delay);
    }, { label, delay });
    if (wait === baseline) {
      await assert.rejects(() => wait(page, locale, 1200), /Timeout/);
      assert.equal(await page.getByRole("alertdialog").count(), 1);
      console.log("The previous wait missed the delayed prompt");
      continue;
    }
    assert.equal(await wait(page, locale, 7500), label !== null);
    assert.equal(await page.locator("main").textContent(), "Empty document");
    assert.equal(await page.getByRole("alertdialog").count(), 0);
    assert.equal(await page.locator("[data-semio-document-switch]").count(), 0);
    console.log(`File New waited for settlement in ${locale} (prompt delay: ${label === null ? "no prompt" : delay})`);
  }

  await page.setContent(
    '<section data-slot="window" data-active="false"><div data-slot="window-dead-line-scroll" data-surface-document-id="previous"><main class="composite">Previous Raster</main></div></section>' +
    '<section data-slot="window" data-active="true" hidden><div data-slot="window-dead-line-scroll" data-surface-document-id="current"><main class="composite">Current Raster</main></div></section>',
  );
  const target = { selector: "main.composite", previous: "previous" };
  assert.equal(await page.evaluate(currentRasterDocumentIdV1, target), null);
  await page.locator('[data-slot="window"][data-active="true"]').evaluate(node => node.removeAttribute("hidden"));
  const identity = await page.waitForFunction(currentRasterDocumentIdV1, target, { timeout: 5000 });
  assert.equal(await identity.jsonValue(), "current");
  await identity.dispose();
  console.log("File New read the document identity from the visible active Raster scroll surface");

  const url = "https://raster-write-fixture.invalid/";
  await page.route(url, route => route.fulfill({ contentType: "text/html", body: "<main>IndexedDB storage witness</main>" }));
  await page.goto(url);
  const targetDatabase = replacementCase.storageRefusal.database;
  await page.evaluate(installRasterWriteRefusal, targetDatabase);
  const receipt = await page.evaluate(async databaseName => {
    const open = (name: string) => new Promise<IDBDatabase>((resolve, reject) => {
      const request = indexedDB.open(name, 1);
      request.onupgradeneeded = () => { request.result.createObjectStore("test"); };
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    const completes = (transaction: IDBTransaction) => new Promise<void>((resolve, reject) => {
      transaction.oncomplete = () => resolve();
      transaction.onabort = () => reject(transaction.error);
    });
    const target = await open(databaseName);
    const unrelated = await open("fixture-asset-cache");
    try {
      await completes(target.transaction("test"));
      const otherWrite = unrelated.transaction("test", "readwrite");
      otherWrite.objectStore("test").put("asset", "key");
      await completes(otherWrite);
      let refusal: string | null = null;
      try { target.transaction("test", "readwrite"); }
      catch (error) { if (error instanceof DOMException) refusal = error.name; }
      Reflect.get(window, "__rasterRestoreDocumentWrites")?.();
      const restored = target.transaction("test", "readwrite");
      restored.objectStore("test").put("document", "key");
      await completes(restored);
      const readback = await new Promise<unknown>((resolve, reject) => {
        const request = target.transaction("test").objectStore("test").get("key");
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      return { refusal, denied: document.documentElement.dataset.rasterDeniedWrites, readback };
    } finally { target.close(); unrelated.close(); }
  }, targetDatabase);
  assert.deepEqual(receipt, { refusal: "QuotaExceededError", denied: "1", readback: "document" });
  console.log("Only the document database write was refused and its original writer was restored");

  await page.evaluate(() => {
    const changes: string[] = [];
    Reflect.set(window, "__rasterNetworkChanges", changes);
    window.addEventListener("offline", () => changes.push("offline"));
    window.addEventListener("online", () => changes.push("online"));
  });
  const network = page.context();
  try {
    await network.setOffline(true);
    await (await page.waitForFunction(() => !navigator.onLine && Reflect.get(window, "__rasterNetworkChanges").includes("offline"))).dispose();
  } finally { await network.setOffline(false); }
  await (await page.waitForFunction(() => navigator.onLine && Reflect.get(window, "__rasterNetworkChanges").includes("online"))).dispose();
  assert.deepEqual(await page.evaluate(() => Reflect.get(window, "__rasterNetworkChanges")), ["offline", "online"]);
  console.log("Chromium delivered the real offline and online transitions to the editor page");
} finally { await browser.close(); }
