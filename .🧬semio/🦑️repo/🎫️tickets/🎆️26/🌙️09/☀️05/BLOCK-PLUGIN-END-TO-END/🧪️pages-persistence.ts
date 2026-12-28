import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import fixture from "./🔣️block2d-edit-history.json" with { type: "json" };

if (process.argv[2] === "--help") {
  console.log("Usage: bun 🧪️pages-persistence.ts <loopback-release-origin> [chromium-channel]");
  process.exit(0);
}
const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const example = new URL("/block2d/", origin);
example.searchParams.set("example", fixture.example);
const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  const page = await context.newPage();
  const errors: string[] = [];
  const diagnostics: string[] = [];
  let stage = "initial";
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", event => {
    if (event.type() === "warning" || event.type() === "error") diagnostics.push(event.text());
  });
  const board = page.locator('[data-surface-id="window:block2d-board"][data-drawing-surface]:visible').first();
  const byKey = (key: string) => page.locator(`[role="treeitem"][data-ui-node-key="${key}"]`);
  const storage = page.getByRole("region", { name: "Documents in this browser" });
  const action = (name: string) => storage.locator(`[data-semio-browser-document-action="${name}"]`);
  const saved = page.locator('[data-semio-browser-documents="saved"]');
  const catalog = page.getByRole("dialog", { name: "Documents on this device" });
  const openRows = page.locator("[data-document-open]:visible, [data-semio-browser-document]:visible");
  const currentRow = openRows.and(page.locator('[aria-current="true"]'));
  const documentId = async (row: typeof currentRow) => await row.getAttribute("data-document-open") ?? await row.getAttribute("data-semio-browser-document");
  const ready = async () => {
    await board.locator("canvas").first().waitFor({ timeout: 45_000 });
    await Promise.all(["[data-semio-document-switch]", "[data-semio-browser-document-opening]"].map(selector => page.locator(selector).waitFor({ state: "hidden", timeout: 45_000 })));
  };
  const showSaved = async () => {
    const list = action("list");
    await list.waitFor({ timeout: 15_000 });
    if (!await catalog.isVisible() && await list.getAttribute("aria-expanded") !== "true") await list.click();
    await openRows.first().waitFor({ timeout: 15_000 });
  };
  const kindRow = async (key: string) => {
    const row = byKey(key);
    if (!await row.count()) {
      const artifact = page.getByRole("button", { name: /^(Artifact|Document)$/ }).first();
      await artifact.click({ timeout: 10_000 });
    }
    await row.waitFor({ state: "attached", timeout: 20_000 });
  };
  const requireCurrent = async (id: string) => {
    await showSaved();
    const held = currentRow.and(page.locator(`[data-document-open=${JSON.stringify(id)}], [data-semio-browser-document=${JSON.stringify(id)}]`));
    await held.waitFor({ timeout: 25_000 });
    if (await catalog.isVisible()) await catalog.getByRole("button", { name: "Close", exact: true }).click();
  };
  const captureStored = async (label: string, documentId: string) => {
    const directory = process.env.SEMIO_BROWSER_DIAGNOSTICS;
    if (!directory) return;
    const copies = await page.evaluate(async (documentId) => {
      if (!(await indexedDB.databases()).some(database => database.name === "semio-browser-documents")) return [];
      const use = <T>(request: IDBRequest<T>): Promise<T> => new Promise((resolve, reject) => {
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      const database = await use(indexedDB.open("semio-browser-documents", 1));
      try {
        const heads = await use(database.transaction("heads", "readonly").objectStore("heads").getAll()) as { key: string; documentId: string }[];
        return await Promise.all(heads.filter(head => head.documentId === documentId).map(async head => {
          const archive = await use(database.transaction("archives", "readonly").objectStore("archives").get(head.key)) as Uint8Array | undefined;
          return { key: head.key, bytes: archive ? Array.from(archive) : [] };
        }));
      } finally {
        database.close();
      }
    }, documentId);
    await mkdir(directory, { recursive: true });
    await writeFile(join(directory, `${label}.json`), JSON.stringify(copies.map(({ key, bytes }) => ({ key, bytes: bytes.length }))));
    for (const [index, { bytes }] of copies.entries()) await writeFile(join(directory, `${label}-${index}.semio`), Uint8Array.from(bytes));
  };
  const captureBackup = async (label: string) => {
    const directory = process.env.SEMIO_BROWSER_DIAGNOSTICS;
    if (!directory) return;
    await mkdir(directory, { recursive: true });
    const file = page.waitForEvent("download", { timeout: 15_000 });
    await action("backup").click();
    await (await file).saveAs(join(directory, `${label}.semio`));
  };
  const addKind = async () => {
    await board.focus();
    await page.keyboard.press("ControlOrMeta+P");
    const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
    await dialog.getByRole("combobox").fill("Add Handle Kind");
    await dialog.locator('[data-command-item-id$=".addHandleKind"]').click({ timeout: 10_000 });
    await byKey(fixture.createdRowKey).waitFor({ state: "attached", timeout: 15_000 });
  };
  try {
    assert.ok((await page.goto(example.href))?.ok());
    await ready();
    await kindRow(fixture.originalRowKey);
    assert.equal(await byKey(fixture.createdRowKey).count(), 0);
    stage = "edit";
    await addKind();
    await saved.waitFor({ timeout: 30_000 });
    await captureBackup("before-switch");
    await showSaved();
    await currentRow.waitFor({ timeout: 15_000 });
    const firstId = await documentId(currentRow);
    assert.ok(firstId);
    await captureStored("before-new", firstId);
    if (await catalog.isVisible()) await catalog.getByRole("button", { name: "Close", exact: true }).click();
    stage = "new";
    await action("new").click();
    await byKey(fixture.createdRowKey).waitFor({ state: "detached", timeout: 30_000 });
    await ready();
    await showSaved();
    await captureStored("after-new", firstId);
    stage = "reopen";
    const first = openRows.and(page.locator(`[data-document-open=${JSON.stringify(firstId)}], [data-semio-browser-document=${JSON.stringify(firstId)}]`));
    const inlineOpen = first.locator('[data-semio-browser-document-action="open"]');
    await (await inlineOpen.count() ? inlineOpen : first).click();
    await catalog.waitFor({ state: "hidden", timeout: 30_000 });
    await requireCurrent(firstId);
    await ready();
    await saved.waitFor({ timeout: 30_000 });
    await captureBackup("after-reopen");
    await captureStored("after-reopen", firstId);
    await kindRow(fixture.createdRowKey);
    await saved.waitFor({ timeout: 30_000 });
    stage = "new-navigation";
    assert.ok((await page.goto(origin.href))?.ok());
    assert.ok((await page.goto(new URL("/block2d/", origin).href))?.ok());
    await ready();
    await requireCurrent(firstId);
    await kindRow(fixture.createdRowKey);
    stage = "reload";
    assert.ok((await page.reload())?.ok());
    await ready();
    await requireCurrent(firstId);
    await kindRow(fixture.createdRowKey);
    await showSaved();
    assert.equal(await currentRow.count(), 1);
    assert.equal(await documentId(currentRow), firstId);
    assert.deepEqual(errors, []);
    if (process.env.SEMIO_EXPECT_NO_UNDECLARED_CAMERA === "1") assert.deepEqual(diagnostics.filter(message => message.includes("setCamera") && (message.includes("undeclared-action") || message.includes("owner-mismatch"))), []);
    console.log("Block 2D: the added handle kind survived a document switch, reopening, and page reload");
  } catch (error) {
    const visibleText = await page.locator("body").innerText({ timeout: 2_000 }).catch(() => "");
    const available = await page.locator("[data-tree-window-key], [data-ui-node-key], [data-document-open]").evaluateAll(nodes => nodes.slice(0, 80).map(node => node.getAttribute("data-tree-window-key") ?? node.getAttribute("data-ui-node-key") ?? node.getAttribute("data-document-open")));
    const buttons = await page.getByRole("button", { name: /^(Artifact|Document)$/ }).evaluateAll(nodes => nodes.map(node => ({ text: node.textContent, expanded: node.getAttribute("aria-expanded"), controls: node.getAttribute("aria-controls"), slot: node.getAttribute("data-slot") })));
    if (process.env.SEMIO_BROWSER_DIAGNOSTICS) {
      await mkdir(process.env.SEMIO_BROWSER_DIAGNOSTICS, { recursive: true });
      await page.screenshot({ path: join(process.env.SEMIO_BROWSER_DIAGNOSTICS, "document-reopen.png") }).catch(() => {});
    }
    console.error(JSON.stringify({ stage, url: page.url(), errors, diagnostics: diagnostics.slice(-12), available, buttons, visibleText: visibleText.trim().slice(0, 2500) }));
    throw error;
  } finally { await context.close(); }
} finally { await browser.close(); }
