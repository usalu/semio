import { test } from "bun:test";
import { expect } from "@playwright/test";
import { chromium, webkit } from "playwright";
import { durableBrowserDocumentRevision } from "./💾️checkpoint.ts";

const address = process.env.REWRITING_RELEASE_URL;
const smoke = address ? test : test.skip;
const fixture = process.env.REWRITING_QUOTA_FIXTURE === "1" ? test : test.skip;
const launch = () => process.env.PLAYWRIGHT_RELEASE_ENGINE === "webkit" ? webkit.launch() : chromium.launch(process.env.PLAYWRIGHT_BROWSER_CHANNEL ? { channel: process.env.PLAYWRIGHT_BROWSER_CHANNEL } : {});

/** 🧪️ Refuses only head writes for one document, after its checkpoint was queued in the same transaction. */
function installQuotaFault(): void {
  const state = { enabled: false, id: "", hits: 0 };
  Object.assign(globalThis, { __rewritingQuota: state });
  const put = IDBObjectStore.prototype.put;
  IDBObjectStore.prototype.put = function (value: unknown, key?: IDBValidKey): IDBRequest<IDBValidKey> {
    if (state.enabled && this.transaction.db.name === "semio-local-documents" && this.name === "heads" && Array.isArray(key) && key.length === 1 && key[0] === state.id) {
      state.hits++;
      throw new DOMException("Injected document quota refusal", "QuotaExceededError");
    }
    return key === undefined ? put.call(this, value) : put.call(this, value, key);
  };
}

fixture("the targeted quota fault aborts a previously queued checkpoint", async () => {
  const browser = await launch();
  const context = await browser.newContext();
  try {
    const page = await context.newPage();
    await page.route("https://quota-fixture.invalid/**", route => route.fulfill({ contentType: "text/html", body: "<!doctype html>" }));
    await page.goto("https://quota-fixture.invalid/");
    const [worker] = await Promise.all([
      page.waitForEvent("worker"),
      page.evaluate(() => { Object.assign(globalThis, { __quotaFixtureWorker: new Worker(URL.createObjectURL(new Blob(["self.onmessage = () => {}"], { type: "text/javascript" }))) }); }),
    ]);
    await worker.evaluate(installQuotaFault);
    const result = await worker.evaluate(async () => {
      const state = (globalThis as typeof globalThis & { __rewritingQuota: { enabled: boolean; id: string; hits: number } }).__rewritingQuota;
      const db = await new Promise<IDBDatabase>((resolve, reject) => {
        const request = indexedDB.open("semio-local-documents", 1);
        request.onupgradeneeded = () => { request.result.createObjectStore("heads"); request.result.createObjectStore("checkpoints"); };
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      const write = (revision: number) => new Promise<void>((resolve, reject) => {
        const tx = db.transaction(["heads", "checkpoints"], "readwrite");
        tx.oncomplete = () => resolve();
        tx.onabort = () => reject(tx.error ?? new DOMException("aborted", "AbortError"));
        try { tx.objectStore("checkpoints").put(revision, ["fixture", revision]); tx.objectStore("heads").put(revision, ["fixture"]); }
        catch (error) { tx.abort(); reject(error); }
      });
      await write(1);
      state.id = "fixture"; state.enabled = true;
      const failure = await write(2).then(() => "none", error => (error as Error).name);
      const read = db.transaction(["heads", "checkpoints"], "readonly");
      const head = read.objectStore("heads").get(["fixture"]), checkpoint = read.objectStore("checkpoints").get(["fixture", 2]);
      await new Promise<void>((resolve, reject) => { read.oncomplete = () => resolve(); read.onabort = () => reject(read.error); });
      const answer = { failure, hits: state.hits, head: head.result, checkpoint: checkpoint.result ?? null };
      db.close();
      return answer;
    });
    expect(result).toEqual({ failure: "QuotaExceededError", hits: 1, head: 1, checkpoint: null });
  } finally { await context.close(); await browser.close(); }
}, 60_000);

smoke("a quota failure blocks import after a failed retry and preserves the unsaved backup", async () => {
  const browser = await launch();
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true });
  const imported = await browser.newContext({ locale: "en-US" });
  try {
    await context.addInitScript(() => { Object.defineProperty(window, "showSaveFilePicker", { value: undefined, configurable: true }); });
    await imported.addInitScript(() => { Object.defineProperty(window, "showOpenFilePicker", { value: undefined, configurable: true }); });
    const page = await context.newPage();
    await page.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(page.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    const before = await page.evaluate(durableBrowserDocumentRevision);
    await page.getByRole("button", { name: "Apply to graph", exact: true }).click();
    await expect(page.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect.poll(() => page.evaluate(durableBrowserDocumentRevision), { timeout: 120_000 }).toBeGreaterThan(before);
    await expect(page.locator('[data-semio-save-state="saved"]')).toBeVisible({ timeout: 120_000 });
    const saved = await page.evaluate(durableBrowserDocumentRevision);
    const id = await page.evaluate(() => localStorage.getItem("semio-local-documents:last"));
    if (!id) throw new Error("No active browser document");
    const workers = page.workers();
    expect(workers.length).toBeGreaterThan(0);
    for (const worker of workers) {
      await worker.evaluate(installQuotaFault);
      await worker.evaluate(documentId => {
        const state = (globalThis as typeof globalThis & { __rewritingQuota: { enabled: boolean; id: string } }).__rewritingQuota;
        state.id = documentId; state.enabled = true;
      }, id);
    }
    await page.getByRole("button", { name: "Add rule node", exact: true }).first().click();
    const added = page.getByRole("button", { name: /^n: any kind, node/ }).first();
    await expect(added).toBeVisible({ timeout: 120_000 });
    const failure = page.locator('[data-semio-save-state="browser-quota"]');
    await expect(failure).toBeVisible({ timeout: 120_000 });
    await expect(failure).toContainText("Not saved: the browser storage is full. Save the drawing to a file.");
    const hits = await Promise.all(workers.map(worker => worker.evaluate(() => (globalThis as typeof globalThis & { __rewritingQuota: { hits: number } }).__rewritingQuota.hits)));
    expect(hits.reduce((sum, count) => sum + count, 0)).toBeGreaterThan(0);
    expect(await page.evaluate(durableBrowserDocumentRevision)).toBe(saved);
    await expect(page.locator('[data-semio-save-state="saved"]')).toHaveCount(0);
    const [download] = await Promise.all([page.waitForEvent("download"), failure.getByRole("button", { name: "Save as file", exact: true }).click()]);
    const chunks: Buffer[] = [];
    for await (const chunk of await download.createReadStream()) chunks.push(Buffer.from(chunk));
    const bytes = Buffer.concat(chunks);
    expect(bytes.length).toBeGreaterThan(0);
    const archive = { name: download.suggestedFilename(), mimeType: "application/octet-stream", buffer: bytes };
    expect(await page.evaluate(durableBrowserDocumentRevision)).toBe(saved);

    const chooseArchive = async () => {
      await page.getByRole("menuitem", { name: "File", exact: true }).click();
      const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Document…", exact: true }).click()]);
      await chooser.setFiles(archive);
    };
    const guard = page.getByRole("alertdialog", { name: "Unsaved changes", exact: true });
    const retry = guard.getByRole("button", { name: "Try again", exact: true });
    const saving = guard.locator('[aria-busy="true"]');
    const retryFailure = guard.getByRole("alert").filter({ hasText: "Saving did not succeed." });
    await chooseArchive();
    await expect(retry).toBeVisible({ timeout: 120_000 });
    await retry.click();
    await expect(saving).toBeVisible();
    const cancel = guard.getByRole("button", { name: "Cancel", exact: true });
    await expect(cancel).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(cancel).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(guard).toHaveCount(0);
    await expect(added).toBeVisible();
    expect(await page.evaluate(durableBrowserDocumentRevision)).toBe(saved);

    await chooseArchive();
    await expect(retry).toBeVisible({ timeout: 120_000 });
    await expect(retryFailure).toHaveCount(0);
    await retry.click();
    await expect(saving).toBeVisible();
    await expect(retryFailure).toBeVisible({ timeout: 120_000 });
    await expect(guard.getByRole("button", { name: "Discard and continue", exact: true })).toHaveCount(0);
    await guard.getByRole("button", { name: "Stay here", exact: true }).click();
    await expect(guard).toHaveCount(0);
    await expect(added).toBeVisible();
    await expect(failure).toBeVisible();
    expect(await page.evaluate(() => localStorage.getItem("semio-local-documents:last"))).toBe(id);
    expect(await page.evaluate(durableBrowserDocumentRevision)).toBe(saved);
    await page.close();
    const reopened = await context.newPage();
    await reopened.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(reopened.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(reopened.getByRole("button", { name: /^n: any kind, node/ })).toHaveCount(0);
    await reopened.getByRole("menuitem", { name: "File", exact: true }).click();
    await reopened.getByRole("menuitem", { name: "Documents in this browser…", exact: true }).click();
    const rows = reopened.locator("[data-semio-document-library] li[data-semio-document-id]");
    await expect(rows).toHaveCount(1, { timeout: 120_000 });
    await expect(rows.first()).toHaveAttribute("data-semio-document-id", id);
    const copy = await imported.newPage();
    await copy.goto(address!, { waitUntil: "domcontentloaded" });
    await expect(copy.getByText("Finished after 1 step.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await copy.getByRole("menuitem", { name: "File", exact: true }).click();
    const [chooser] = await Promise.all([copy.waitForEvent("filechooser"), copy.getByRole("menuitem", { name: "Open file…", exact: true }).click()]);
    await chooser.setFiles(archive);
    await expect(copy.getByText("Finished after 0 steps.", { exact: true })).toBeVisible({ timeout: 120_000 });
    await expect(copy.getByRole("button", { name: /^n: any kind, node/ }).first()).toBeVisible({ timeout: 120_000 });
  } finally { await imported.close(); await context.close(); await browser.close(); }
}, 600_000);
