import { chromium, type Page } from "playwright";
import assert from "node:assert/strict";
import { number, assertPlaced } from "./🧪️block2d-puzzle2d-oracle.ts";
import { savedDocumentReceipt } from "./🧪️browser-saved-document.ts";

const blockOrigin = new URL(process.argv[2] ?? "");
const puzzleOrigin = new URL(process.argv[3] ?? "");
for (const origin of [blockOrigin, puzzleOrigin]) assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
assert.notEqual(blockOrigin.origin, puzzleOrigin.origin);
const kindId = "mounted-catalog-witness";
const label = "Mounted Catalog Witness";
const browser = await chromium.launch({ channel: process.argv[4] || "chrome", headless: true });
const context = await browser.newContext({ acceptDownloads: true, locale: "en-US", viewport: { width: 1440, height: 900 } });
let page = await context.newPage();
const diagnostics: string[] = [], pageErrors: string[] = [];
function observe(target: Page) {
  target.on("pageerror", error => pageErrors.push(error.message));
  target.on("console", message => { if (message.type() === "error") diagnostics.push(message.text()); });
}
observe(page);

async function ready() {
  await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45000 });
  await Promise.all(["[data-semio-document-switch]", "[data-semio-document-opening]"].map(selector => page.locator(selector).waitFor({ state: "hidden", timeout: 30000 })));
}
async function command(search: string, suffix: string) {
  await ready();
  await page.locator("[data-drawing-surface]:visible").first().focus();
  await page.keyboard.press("ControlOrMeta+P");
  const palette = page.getByRole("dialog").filter({ has: page.getByRole("combobox") }).last();
  await palette.getByRole("combobox").fill(search, { timeout: 15000 });
  await palette.locator(`[data-command-item-id="${suffix}"], [data-command-item-id$=".${suffix}"]`).click({ timeout: 15000 });
}
function executeButton() {
  return page.getByRole("button", { name: "Execute", exact: true });
}
async function download() {
  const button = executeButton();
  await button.waitFor({ timeout: 15000 });
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await button.click();
  const result = await pending, path = await result.path();
  assert.ok(path);
  return { name: result.suggestedFilename(), bytes: Buffer.from(await Bun.file(path).arrayBuffer()) };
}
async function exportSnapshot(catalog = false) {
  await ready();
  if (!await executeButton().isVisible()) await command("Export", "exportSnapshot");
  if (catalog) {
    await executeButton().waitFor({ timeout: 15000 });
    const select = page.locator("select:visible").filter({ has: page.locator('option[value="puzzle-catalog"]') });
    if (await select.count()) await select.first().selectOption("puzzle-catalog");
    else {
      await page.getByRole("combobox", { name: "Format", exact: true }).click({ timeout: 15000 });
      await page.getByRole("option", { name: "Puzzle 2D catalog", exact: true }).click();
    }
  }
  return download();
}
async function pickFile(open: () => Promise<void>, file: { name: string; bytes: Buffer }) {
  const pending = page.waitForEvent("filechooser", { timeout: 30000 });
  const blocked = page.getByText("The browser did not open the file chooser. Select “Try again” to pick a file.", { exact: true })
    .waitFor({ state: "visible", timeout: 8000 }).then(() => true, () => false);
  await open();
  const started = await Promise.race([pending.then(chooser => ({ chooser })), blocked.then(retry => ({ retry }))]);
  if ("retry" in started && started.retry) await page.getByRole("button", { name: "Try again", exact: true }).click();
  const chooser = "chooser" in started ? started.chooser : await pending;
  await chooser.setFiles({ name: file.name, mimeType: "application/json", buffer: file.bytes });
}
async function snapshot() {
  const file = await exportSnapshot();
  return JSON.parse(file.bytes.toString("utf8"));
}
async function documentLibrary() {
  await command("Documents", "documents.show");
  const panel = page.locator("[data-semio-document-library]");
  await panel.waitFor({ timeout: 30000 });
  return panel;
}
async function boardHas(id: string) {
  await page.waitForFunction(value => {
    const surfaces = document.querySelectorAll("[data-board-positions-json]");
    return Array.from(surfaces).some(surface => {
      const positions = JSON.parse(surface.getAttribute("data-board-positions-json") ?? "{}");
      return Object.hasOwn(positions, value);
    });
  }, id, { timeout: 30000 });
}

try {
  await page.goto(new URL("/block2d/?example=hexagonal-cut-concrete-forest-left", blockOrigin).href);
  await page.locator("[data-drawing-surface]:visible canvas").first().waitFor({ timeout: 45000 });
  const initial = await exportSnapshot();
  const authored = JSON.parse(initial.bytes.toString("utf8"));
  assert.ok(authored.handles.length);
  Object.assign(authored.nodeKind, { id: kindId, name: label, label, description: "Cross-app mounted acceptance" });
  authored.presentation = { ...authored.presentation, shape: "rectangle", width: { bits: "4052400000000000" }, height: { bits: "4044800000000000" } };
  authored.handles[0].radius.bits = "3fe0000000000000";
  await pickFile(async () => {
    const transferImport = page.getByRole("button", { name: "Import", exact: true });
    if (await transferImport.isVisible()) await transferImport.click();
    else await command("Import Block File", "openImportSnapshot");
  }, { name: initial.name, bytes: Buffer.from(JSON.stringify(authored)) });
  const exported = await exportSnapshot(true);
  assert.match(exported.name, /\.puzzle2d-catalog\.json$/);
  const catalog = JSON.parse(exported.bytes.toString("utf8"));
  assert.equal(catalog.id, kindId);
  assert.equal(catalog.nodeKinds[0].label, label);
  assert.equal(number(catalog.nodeKinds[0].presentation.width), 73);
  assert.equal(number(catalog.nodeKinds[0].presentation.height), 41);

  assert.ok((await page.goto(puzzleOrigin.href))?.ok());
  const board = page.locator("[data-board-positions-json]:visible").first();
  await board.waitFor({ timeout: 45000 });
  await pickFile(() => command("Import Puzzle 2D Catalog", "openImportCatalog"), exported);
  await ready();
  const row = page.getByText(label, { exact: true });
  if (!await row.count()) await page.getByRole("button", { name: /^(Catalogue|Catalog)$/ }).first().click();
  const handleKind = catalog.portKinds[0];
  assert.ok(handleKind?.id, "the exported Block catalog includes a handle kind");
  const handle = page.locator("[id=" + JSON.stringify("puzzle2d-play-kinds.handles." + handleKind.id) + "]");
  if (!await handle.isVisible()) await page.locator('[id="puzzle2d-play-kinds.handles"]').click({ timeout: 30000 });
  await handle.waitFor({ timeout: 30000 });
  assert.equal(await handle.getAttribute("data-activatable"), null);
  assert.equal(await handle.locator('button[data-slot="tree-label"]').count(), 0);
  const beforeHandle = await snapshot();
  await handle.click();
  await handle.press("Enter");
  await ready();
  assert.deepEqual((await snapshot()).nodes, beforeHandle.nodes, "an imported handle kind never places a node");
  const initialReceipt = await savedDocumentReceipt(page, []);
  await row.first().click({ timeout: 30000 });
  const placed = await snapshot();
  const node = assertPlaced(kindId, catalog, placed);
  assert.ok(typeof node.id === "string" && node.id.length > 0);
  await boardHas(node.id);
  const placementReceipt = await savedDocumentReceipt(page, [], initialReceipt);
  await board.focus();
  await page.keyboard.press("ControlOrMeta+Z");
  await ready();
  const undone = await snapshot();
  assert.equal(undone.nodes.filter((item: any) => item.nodeKind === kindId).length, 0);
  await board.focus();
  await page.keyboard.press("ControlOrMeta+Shift+Z");
  await ready();
  const redone = await snapshot();
  assert.deepEqual(assertPlaced(kindId, catalog, redone), node);
  const saved = await savedDocumentReceipt(page, [], placementReceipt);
  const documents = await documentLibrary();
  await documents.locator('[data-semio-action="create"]').click({ timeout: 15000 });
  await documents.waitFor({ state: "hidden", timeout: 30000 });
  await page.waitForFunction(id => localStorage.getItem("semio-local-documents:last") !== id, saved.id, { timeout: 30000 });
  const blank = await savedDocumentReceipt(page, []);
  assert.notEqual(blank.id, saved.id);
  await page.close();

  page = await context.newPage();
  observe(page);
  assert.ok((await page.goto(puzzleOrigin.href))?.ok());
  await ready();
  assert.equal((await savedDocumentReceipt(page, [])).id, blank.id);
  const persisted = await documentLibrary();
  await context.setOffline(true);
  await page.waitForFunction(() => !navigator.onLine);
  const savedRow = persisted.locator('[data-semio-document-id=' + JSON.stringify(saved.id) + ']');
  await savedRow.locator('[data-semio-action="open"]').click({ timeout: 15000 });
  await persisted.waitFor({ state: "hidden", timeout: 30000 });
  await ready();
  await boardHas(node.id);
  assert.deepEqual(assertPlaced(kindId, catalog, await snapshot()), node);
  const reopened = await savedDocumentReceipt(page, []);
  assert.equal(reopened.id, saved.id);
  assert.ok(reopened.revision >= saved.revision);
  assert.deepEqual(pageErrors, []);
  console.log(JSON.stringify({ stage: "block2d-puzzle2d-verified", kindId, handles: node.handles.length,
    document: reopened.id, revision: reopened.revision, offline: true, diagnostics }));
} catch (error) {
  console.log(JSON.stringify({ stage: "failure", body: (await page.locator("body").innerText().catch(() => "")).slice(-5000), diagnostics, pageErrors }));
  throw error;
} finally {
  await context.close();
  await browser.close();
}
