import { chromium, type Page } from "playwright";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import catalogLaws from "./🧪️block2d-catalog-identity.json";
import { number, assertPlaced } from "./🧪️block2d-puzzle2d-oracle.ts";
import { savedDocumentReceipt } from "./🧪️browser-saved-document.ts";

const blockOrigin = new URL(process.argv[2] ?? "");
const puzzleOrigin = new URL(process.argv[3] ?? "");
for (const origin of [blockOrigin, puzzleOrigin]) assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
assert.notEqual(blockOrigin.origin, puzzleOrigin.origin);
const { owner: kindId, label } = catalogLaws.first;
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
type CatalogHandle = { id: string; catalogId: string; name: string; label: string; presentation: { color: string; defaultWireKind?: string } };
type Catalog = { id: string; nodeKinds: { id: string; label: string; presentation: { width: unknown; height: unknown } }[]; portKinds: CatalogHandle[] };
type CatalogFile = { name: string; bytes: Buffer; catalog: Catalog };

async function authoredCatalog(
  initial: { name: string; bytes: Buffer },
  spec: { owner: string; label: string; handleLabel: string; color: string },
): Promise<CatalogFile> {
  const authored = JSON.parse(initial.bytes.toString("utf8"));
  assert.ok(authored.handles.length);
  assert.ok(authored.handleKinds[0]?.id, "the Block definition includes an authored handle kind");
  Object.assign(authored.nodeKind, { id: spec.owner, name: spec.label, label: spec.label, description: "Cross-app mounted acceptance" });
  Object.assign(authored.handleKinds[0], { name: spec.handleLabel, label: spec.handleLabel, color: spec.color });
  authored.presentation = { ...authored.presentation, shape: "rectangle", width: { bits: "4052400000000000" }, height: { bits: "4044800000000000" } };
  authored.handles[0].radius.bits = "3fe0000000000000";
  const nameSelector = '[data-ui-node-key="block2d-play-inspector.name"] input';
  const name = page.locator(nameSelector);
  if (!await name.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).first().click();
  await name.waitFor({ timeout: 15000 });
  await pickFile(async () => {
    const transferImport = page.getByRole("button", { name: "Import", exact: true });
    if (await transferImport.isVisible()) await transferImport.click();
    else await command("Import Block File", "openImportSnapshot");
  }, { name: initial.name, bytes: Buffer.from(JSON.stringify(authored)) });
  await page.waitForFunction(({ selector, value }) =>
    Array.from(document.querySelectorAll<HTMLInputElement>(selector)).some(field => field.value === value),
  { selector: nameSelector, value: spec.label }, { timeout: 30000 });
  const result = await exportSnapshot(true);
  assert.match(result.name, /\.puzzle2d-catalog\.json$/u);
  const catalog: Catalog = JSON.parse(result.bytes.toString("utf8"));
  assert.equal(catalog.id, spec.owner);
  assert.equal(catalog.nodeKinds[0]?.label, spec.label);
  assert.equal(number(catalog.nodeKinds[0]?.presentation.width), 73);
  assert.equal(number(catalog.nodeKinds[0]?.presentation.height), 41);
  assert.equal(catalog.portKinds[0]?.catalogId, spec.owner);
  assert.equal(catalog.portKinds[0]?.id, authored.handleKinds[0].id);
  assert.equal(catalog.portKinds[0]?.label, spec.handleLabel);
  assert.equal(catalog.portKinds[0]?.presentation.color, spec.color);
  return { ...result, catalog };
}

function handleRowKey(owner: string, kind: string): string {
  const name = Buffer.from(owner, "utf8"), extent = Buffer.alloc(8);
  extent.writeBigUInt64LE(BigInt(name.length));
  const digest = createHash("sha256").update(Buffer.of(1)).update(extent).update(name).update(kind).digest("hex");
  return catalogLaws.section + "." + digest;
}

async function visibleHandle(catalog: Catalog) {
  const kind = catalog.portKinds[0]!;
  const handle = page.locator("[data-ui-node-key=" + JSON.stringify(handleRowKey(catalog.id, kind.id)) + "]");
  if (!await handle.isVisible()) {
    const section = page.locator("[data-ui-node-key=" + JSON.stringify(catalogLaws.section) + "]");
    if (!await section.isVisible()) await page.getByRole("button", { name: /^(Catalogue|Catalog)$/ }).first().click();
    await section.waitFor({ timeout: 30000 });
    if (await section.getAttribute("aria-expanded") === "false") await section.click({ timeout: 30000 });
  }
  await handle.waitFor({ timeout: 30000 });
  assert.equal(await handle.count(), 1);
  assert.equal(await handle.getAttribute("data-activatable"), null);
  assert.equal(await handle.locator('button[data-slot="tree-label"]').count(), 0);
  await handle.getByText(kind.label, { exact: true }).waitFor({ timeout: 30000 });
  return handle;
}

async function importCatalog(file: CatalogFile) {
  await pickFile(() => command("Import Puzzle 2D Catalog", "openImportCatalog"), file);
  await ready();
  await visibleHandle(file.catalog);
}

function assertOwnedHandles(board: any, catalogs: Catalog[]) {
  const owners = new Set(catalogs.map(catalog => catalog.id));
  const kind = catalogs[0]!.portKinds[0]!.id;
  const rows = board.meta?.kindCatalogs?.handles?.filter((row: any) => owners.has(row.catalogId) && row.id === kind);
  assert.equal(rows?.length, catalogs.length);
  for (const catalog of catalogs) {
    const expected = catalog.portKinds[0]!;
    const matches = rows.filter((row: any) => row.catalogId === catalog.id);
    assert.equal(matches.length, 1, "the Puzzle snapshot contains exactly one matching row per catalog");
    const [row] = matches;
    assert.equal(row.name, expected.name);
    assert.equal(row.label, expected.label);
    assert.equal(row.color, expected.presentation.color);
    assert.equal(row.defaultWireKind, expected.presentation.defaultWireKind);
  }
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
  const first = await authoredCatalog(initial, catalogLaws.first);
  const second = await authoredCatalog(initial, catalogLaws.second);
  const revision = await authoredCatalog(initial, { ...catalogLaws.first, ...catalogLaws.revision });
  const catalog = first.catalog;
  const shared = catalog.portKinds[0]!.id;
  assert.equal(second.catalog.portKinds[0]!.id, shared);
  assert.equal(revision.catalog.portKinds[0]!.id, shared);
  assert.notEqual(handleRowKey(catalog.id, shared), handleRowKey(second.catalog.id, shared));
  assert.equal(handleRowKey(catalog.id, shared), handleRowKey(revision.catalog.id, shared));

  assert.ok((await page.goto(puzzleOrigin.href))?.ok());
  const board = page.locator("[data-board-positions-json]:visible").first();
  await board.waitFor({ timeout: 45000 });
  await importCatalog(first);
  const row = page.getByText(label, { exact: true });
  const handle = await visibleHandle(catalog);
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
  await importCatalog(second);
  await visibleHandle(catalog);
  assertOwnedHandles(await snapshot(), [catalog, second.catalog]);
  await importCatalog(revision);
  await visibleHandle(second.catalog);
  assertOwnedHandles(await snapshot(), [revision.catalog, second.catalog]);
  await board.focus();
  await page.keyboard.press("ControlOrMeta+Z");
  await ready();
  await visibleHandle(catalog);
  assertOwnedHandles(await snapshot(), [catalog, second.catalog]);
  await board.focus();
  await page.keyboard.press("ControlOrMeta+Shift+Z");
  await ready();
  await visibleHandle(revision.catalog);
  const revised = await snapshot();
  assertOwnedHandles(revised, [revision.catalog, second.catalog]);
  assert.deepEqual(assertPlaced(kindId, catalog, revised), node, "revising a handle kind keeps the placed Block geometry");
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
  const offline = await snapshot();
  assert.deepEqual(assertPlaced(kindId, catalog, offline), node);
  assertOwnedHandles(offline, [revision.catalog, second.catalog]);
  const reopened = await savedDocumentReceipt(page, []);
  assert.equal(reopened.id, saved.id);
  assert.ok(reopened.revision >= saved.revision);
  assert.deepEqual(pageErrors, []);
  console.log(JSON.stringify({ stage: "block2d-puzzle2d-verified", kindId, handles: node.handles.length,
    document: reopened.id, revision: reopened.revision, offline: true, sharedHandleOwners: [catalog.id, second.catalog.id], diagnostics }));
} catch (error) {
  console.log(JSON.stringify({ stage: "failure", body: (await page.locator("body").innerText().catch(() => "")).slice(-5000), diagnostics, pageErrors }));
  throw error;
} finally {
  await context.close();
  await browser.close();
}
