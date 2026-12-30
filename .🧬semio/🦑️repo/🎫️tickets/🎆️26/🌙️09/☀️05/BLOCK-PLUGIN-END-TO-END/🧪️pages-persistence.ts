import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium, firefox, webkit } from "playwright";
import fixture from "./🔣️block2d-edit-history.json" with { type: "json" };

if (process.argv[2] === "--help") {
  console.log("Usage: bun 🧪️pages-persistence.ts <loopback-release-origin> [browser-channel]");
  process.exit(0);
}
const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const example = new URL("/block2d/", origin);
example.searchParams.set("example", fixture.example);
const channel = process.argv[3];
const browser = channel === "webkit" ? await webkit.launch() : channel === "firefox" ? await firefox.launch() : await chromium.launch({ channel });
try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  const page = await context.newPage();
  const errors: string[] = [];
  const diagnostics: string[] = [];
  let stage = "initial";
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", event => { if (event.type() === "warning" || event.type() === "error") diagnostics.push(event.text()); });
  const board = page.locator('[data-surface-id="window:block2d-board"][data-drawing-surface]:visible').first();
  const byKey = (key: string) => page.locator(`[role="treeitem"][data-ui-node-key="${key}"]`);
  const saved = page.locator('[data-semio-save-state="saved"]');
  const library = page.locator('[data-semio-document-library]');
  const current = library.locator('[data-semio-action="open"][aria-current="true"]');
  const ready = async () => {
    await board.locator("canvas").first().waitFor({ timeout: 45_000 });
    await Promise.all(["[data-semio-document-switch]", "[data-semio-document-opening]"].map(selector => page.locator(selector).waitFor({ state: "hidden", timeout: 45_000 })));
  };
  const command = async (label: string, id: string) => {
    await board.focus();
    await page.keyboard.press("ControlOrMeta+P");
    const palette = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
    await palette.getByRole("combobox").fill(label);
    await palette.locator(`[data-command-item-id="${id}"]`).click({ timeout: 15_000 });
  };
  const showLibrary = async () => {
    await command("Documents", "documents.show");
    await library.waitFor({ timeout: 30_000 });
    await library.locator('[data-semio-document-id]').first().waitFor({ timeout: 30_000 });
  };
  const currentId = async () => {
    await current.waitFor({ timeout: 25_000 });
    const value = await current.locator('xpath=ancestor::*[@data-semio-document-id][1]').getAttribute("data-semio-document-id");
    assert.ok(value);
    return value;
  };
  const closeLibrary = async () => {
    const close = library.locator('[data-semio-focus="close"]');
    if (await close.count()) await close.click();
    else await current.click();
    await library.waitFor({ state: "hidden", timeout: 30_000 });
    await ready();
  };
  const kindRow = async (key: string) => {
    const row = byKey(key);
    if (!await row.count()) await page.getByRole("button", { name: /^(Artifact|Document)$/ }).first().click({ timeout: 10_000 });
    await row.waitFor({ state: "attached", timeout: 20_000 });
  };
  const head = async (id: string) => page.evaluate(async (id) => {
    const request = indexedDB.open("semio-local-documents");
    const db = await new Promise<IDBDatabase>((resolve, reject) => { request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
    try {
      const tx = db.transaction(["heads", "catalogue"], "readonly");
      const get = <T>(store: string): Promise<T | undefined> => new Promise((resolve, reject) => {
        const query = tx.objectStore(store).get([id]);
        query.onsuccess = () => resolve(query.result as T | undefined);
        query.onerror = () => reject(query.error);
      });
      const [stored, entry] = await Promise.all([get<{ revision: number; bytes: number }>("heads"), get<{ id: string }>("catalogue")]);
      return { stored, entry };
    } finally { db.close(); }
  }, id);
  const storedAfter = async (id: string, minimum: number) => {
    const deadline = Date.now() + 30_000;
    let value = await head(id);
    while ((!value.entry || !value.stored || value.stored.revision <= minimum) && Date.now() < deadline) {
      await page.waitForTimeout(200);
      value = await head(id);
    }
    assert.ok(value.entry, "the document is present in the browser catalogue");
    assert.ok(value.stored && value.stored.revision > minimum, `the edited head must advance past ${minimum}: ${JSON.stringify(value)}`);
    if (process.env.SEMIO_BROWSER_DIAGNOSTICS) {
      await mkdir(process.env.SEMIO_BROWSER_DIAGNOSTICS, { recursive: true });
      await writeFile(join(process.env.SEMIO_BROWSER_DIAGNOSTICS, "document-head.json"), JSON.stringify(value));
    }
    return value.stored.revision;
  };
  try {
    assert.ok((await page.goto(example.href))?.ok());
    await ready();
    await kindRow(fixture.originalRowKey);
    assert.equal(await byKey(fixture.createdRowKey).count(), 0);
    await saved.waitFor({ timeout: 30_000 });
    await showLibrary();
    const firstId = await currentId();
    const initialHead = await head(firstId);
    const initialRevision = initialHead.stored?.revision ?? 0;
    await closeLibrary();
    const offline = process.env.SEMIO_PERSISTENCE_EDIT_OFFLINE === "1";
    stage = offline ? "offline edit" : "edit";
    if (offline) await context.setOffline(true);
    let editedRevision: number;
    try {
      if (offline) await page.waitForFunction(() => !navigator.onLine);
      await board.focus();
      await page.keyboard.press("ControlOrMeta+P");
      const palette = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
      await palette.getByRole("combobox").fill("Add Handle Kind");
      await palette.locator('[data-command-item-id$=".addHandleKind"]').click({ timeout: 10_000 });
      await byKey(fixture.createdRowKey).waitFor({ state: "attached", timeout: 15_000 });
      editedRevision = await storedAfter(firstId, initialRevision);
      await saved.waitFor({ timeout: 30_000 });
      if (offline) console.log("Block 2D accepted the edit and advanced its IndexedDB revision while offline");
    } finally {
      if (offline) await context.setOffline(false);
    }
    stage = "new";
    await showLibrary();
    await library.locator('[data-semio-action="create"]').click();
    await library.waitFor({ state: "hidden", timeout: 30_000 });
    await byKey(fixture.createdRowKey).waitFor({ state: "detached", timeout: 30_000 });
    await ready();
    stage = offline ? "offline reopen" : "reopen";
    await showLibrary();
    if (offline) await context.setOffline(true);
    try {
      if (offline) await page.waitForFunction(() => !navigator.onLine);
      const first = library.locator(`[data-semio-document-id=${JSON.stringify(firstId)}]`);
      await first.locator('[data-semio-action="open"]').click();
      const reopening = await page.waitForFunction(() => {
        const library = document.querySelector<HTMLElement>("[data-semio-document-library]");
        if (!library || library.getClientRects().length === 0 || getComputedStyle(library).visibility === "hidden") return { closed: true };
        const failure = Array.from(library.querySelectorAll('[role="alert"]')).find(node => node.getClientRects().length > 0);
        return failure === undefined ? null : { closed: false, message: (failure.querySelector("p") ?? failure).textContent?.trim() };
      }, undefined, { timeout: 30_000 });
      const reopened = await reopening.jsonValue();
      assert.ok(reopened?.closed, reopened?.message || "The browser document library refused to reopen the stored archive");
      await ready();
      await kindRow(fixture.createdRowKey);
      await saved.waitFor({ timeout: 30_000 });
      assert.equal(await page.evaluate(() => localStorage.getItem("semio-local-documents:last")), firstId);
      const reopenedHead = (await head(firstId)).stored;
      assert.ok(reopenedHead && reopenedHead.revision >= editedRevision, "The reopened document must preserve the committed edit revision");
      if (offline) console.log("Block 2D reopened the original saved document while offline");
    } finally {
      if (offline) await context.setOffline(false);
    }
    stage = "reload";
    assert.ok((await page.reload())?.ok());
    await ready();
    await kindRow(fixture.createdRowKey);
    await saved.waitFor({ timeout: 30_000 });
    await showLibrary();
    assert.equal(await currentId(), firstId);
    assert.deepEqual(errors, []);
    if (process.env.SEMIO_EXPECT_NO_UNDECLARED_CAMERA === "1") assert.deepEqual(diagnostics.filter(message => message.includes("setCamera") && (message.includes("undeclared-action") || message.includes("owner-mismatch"))), []);
    console.log("Block 2D: the stored edit survived a new document, reopening, and page reload");
  } catch (error) {
    const visibleText = await page.locator("body").innerText({ timeout: 2_000 }).catch(() => "");
    const states = await page.locator("[data-semio-save-state]").evaluateAll(nodes => nodes.map(node => node.getAttribute("data-semio-save-state")));
    if (process.env.SEMIO_BROWSER_DIAGNOSTICS) {
      await mkdir(process.env.SEMIO_BROWSER_DIAGNOSTICS, { recursive: true });
      await page.screenshot({ path: join(process.env.SEMIO_BROWSER_DIAGNOSTICS, "document-reopen.png") }).catch(() => {});
    }
    console.error(JSON.stringify({ stage, url: page.url(), states, errors, diagnostics: diagnostics.slice(-12), visibleText: visibleText.trim().slice(0, 2500) }));
    throw error;
  } finally { await context.close(); }
} finally { await browser.close(); }
