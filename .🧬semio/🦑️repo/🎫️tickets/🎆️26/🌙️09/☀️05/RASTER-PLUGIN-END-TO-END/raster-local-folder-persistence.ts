/** 📁️ Explicit folder persistence across a same-context reload in the normal Raster React shell. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium, type Page } from "playwright";
import sharp from "sharp";
import { dismissIntroduction, seatLocale, unfoldActionsRail } from "@semio-tech/framework-os-dev/testing/program-matrix";

const address = process.argv[2];
assert(address, "Pass the managed Raster React address");
const url = new URL(address);
assert(["127.0.0.1", "localhost", "[::1]"].includes(url.hostname), "This probe only writes through a local preview");
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "folder-"));
const composite = '[data-surface-id$=":raster-composite"]';

async function ready(page: Page) {
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), null, { timeout: 180_000 });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0);
  await dismissIntroduction(page);
  await seatLocale(page, "en");
  await page.locator(composite).first().locator("canvas").first().waitFor({ state: "visible", timeout: 120_000 });
  await page.getByText(/^Canvas unavailable/).first().waitFor({ state: "hidden", timeout: 30_000 });
}

async function attachFolder(page: Page) {
  assert.equal(await page.locator("#s-folder-forget:visible").count(), 0, "A fresh context must not forget a prior folder");
  const group = page.locator("[id='ui.utilities.group.sync']");
  const entry = page.locator("[id='framework.sync.folder']");
  const input = page.locator("[id='framework.sync.folder.path']");
  if (!(await input.isVisible())) {
    if (!(await entry.isVisible())) {
      if (!(await group.isVisible())) await page.locator("#s-sync-status").press("Enter");
      await group.press("Enter");
    }
    await entry.press("Enter");
  }
  await input.fill(folder);
  await page.getByRole("button", { name: "Attach", exact: true }).click();
}

async function folderSnapshot() {
  const files: Array<[string, string]> = [];
  async function visit(directory: string, prefix: string): Promise<void> {
    for (const entry of await readdir(directory, { withFileTypes: true })) {
      const relative = prefix ? prefix + "/" + entry.name : entry.name;
      const full = join(directory, entry.name);
      if (entry.isDirectory()) await visit(full, relative);
      else if (entry.isFile()) files.push([relative, createHash("sha256").update(await readFile(full)).digest("hex")]);
    }
  }
  await visit(folder, "");
  files.sort((a, b) => a[0].localeCompare(b[0]));
  return JSON.stringify(files);
}

async function awaitFolderChange(before: string) {
  const end = Date.now() + 120_000;
  let previous = "", stable = 0;
  while (Date.now() < end) {
    const current = await folderSnapshot();
    if (current !== before && current !== "[]" && current === previous) {
      if (++stable >= 2) return current;
    } else stable = 0;
    previous = current;
    await new Promise(resolve => setTimeout(resolve, 1_000));
  }
  throw new Error("Folder did not show a stable changed file within 120 seconds");
}

async function exportPng(page: Page) {
  const row = page.locator('[id="action.exportPng"]:visible').first();
  const direct = page.getByRole("button", { name: "Export PNG", exact: true }).filter({ visible: true }).first();
  const ready = async () => await row.isVisible() || await direct.isVisible();
  if (!(await ready())) {
    const command = page.getByRole("button", { name: "Command", exact: true });
    if (await command.isVisible()) { if (await command.getAttribute("aria-pressed") !== "true") await command.click(); }
    else await unfoldActionsRail(page);
    const transfer = page.getByText("Transfer", { exact: true }).filter({ visible: true }).first();
    if (!(await ready()) && await transfer.isVisible()) await transfer.click();
    const exportGroup = page.getByText("Export", { exact: true }).filter({ visible: true }).first();
    if (!(await ready()) && await exportGroup.isVisible()) await exportGroup.click();
  }
  await direct.or(row).first().waitFor({ state: "visible", timeout: 30_000 });
  const directVisible = await direct.isVisible();
  const staged = !directVisible && (await row.textContent())?.trim().endsWith("…");
  const press = async (target: typeof row) => { const label = target.locator("button[data-slot=tree-label]").first(); if (await label.count()) await label.press("Enter"); else await target.click(); };
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 90_000 }), (async () => { if (directVisible) await direct.press("Enter"); else await press(row); if (staged) { const execute = page.locator('[data-slot="window-action-pane"] [id$=".action.exportPng.execute"]:visible').first(); await execute.waitFor({ timeout: 8_000 }); await press(execute); } })()]);
  const chunks: Buffer[] = []; for await (const chunk of await download.createReadStream()) chunks.push(Buffer.from(chunk));
  return sharp(Buffer.concat(chunks)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
}

async function backdropKey(page: Page) {
  return page.locator(composite).first().evaluate(element => {
    const layers = JSON.parse(element.getAttribute("data-layers-json") ?? "[]") as Array<{ id: string; imageKey?: string }>;
    return layers.find(layer => layer.id === "backdrop")?.imageKey ?? null;
  });
}

async function paint(page: Page, relative: { x: number; y: number }) {
  const command = page.getByRole("button", { name: "Command", exact: true });
  if (await command.isVisible() && await command.getAttribute("aria-pressed") === "true") await command.click();
  const artifact = page.getByRole("navigation").getByRole("button", { name: "Artifact", exact: true });
  if (await artifact.getAttribute("aria-pressed") !== "true") await artifact.click();
  const row = page.getByRole("treeitem", { name: /^Backdrop\b/ }).first();
  await row.waitFor({ timeout: 30_000 });
  if (await row.getAttribute("aria-selected") !== "true") await row.click();
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: 30_000 });
  const openArtifact = page.getByRole("button", { name: "Artifact", exact: true, pressed: true });
  if (await openArtifact.isVisible()) await openArtifact.press("Enter");
  const surface = page.locator(composite).first();
  const editor = surface.getByRole("application", { name: "Image editor", exact: true });
  const before = await backdropKey(page);
  assert(before, "The selected Backdrop must have source pixels");
  await editor.focus(); await page.keyboard.press("b");
  await surface.and(page.locator('[data-scene-utility="paintBrush"]')).waitFor({ timeout: 30_000 });
  const box = await surface.locator("canvas").first().boundingBox(); assert(box);
  const x = box.x + box.width * relative.x, y = box.y + box.height * relative.y;
  assert(await editor.evaluate((element, point) => element.contains(document.elementFromPoint(point.x, point.y)), { x, y }), "The image editor must receive the stroke");
  await page.mouse.move(x - 6, y); await page.mouse.down(); await page.mouse.move(x + 6, y + 6, { steps: 6 }); await page.mouse.up();
  const result = await page.waitForFunction(({ selector, before }) => {
    const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as Array<{ id: string; imageKey?: string }>;
    const next = layers.find(layer => layer.id === "backdrop")?.imageKey; return next && next !== before ? next : false;
  }, { selector: composite, before }, { timeout: 90_000 });
  const key = await result.jsonValue(); await result.dispose(); return key;
}

const browser = await chromium.launch({ headless: process.env.RASTER_BROWSER_HEADED !== "1", args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"] });
try {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1050 }, locale: "en-US", acceptDownloads: true });
  const page = await context.newPage();
  const errors: string[] = []; page.on("pageerror", error => errors.push(error.message));
  const response = await page.goto(address, { waitUntil: "domcontentloaded" }); assert(response?.ok()); await ready(page);
  await page.waitForFunction(selector => Object.hasOwn(JSON.parse(document.querySelector(selector)?.getAttribute("data-assets-json") ?? "{}"), "semio-emblem"), composite, { timeout: 120_000 });
  await attachFolder(page); const attached = await awaitFolderChange("[]");
  const before = await exportPng(page); const key = await paint(page, { x: 0.53, y: 0.48 }); const edited = await exportPng(page);
  assert.deepEqual(edited.info, before.info); assert(!edited.data.equals(before.data), "The first stroke must change exported pixels");
  const saved = await awaitFolderChange(attached); console.log("[FOLDER] edited bytes saved", { folder, files: JSON.parse(saved).length, key });
  await page.reload({ waitUntil: "domcontentloaded" }); await ready(page);
  await page.waitForFunction(({ selector, key }) => Boolean(document.querySelector('[data-semio-folder-reconnect="offered"] #s-folder-reconnect')) || (JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as Array<{id:string;imageKey?:string}>).some(layer => layer.id === "backdrop" && layer.imageKey === key), { selector: composite, key }, { timeout: 120_000 });
  const reconnect = page.locator('[data-semio-folder-reconnect="offered"] #s-folder-reconnect');
  if (await reconnect.isVisible()) { await reconnect.click(); await reconnect.waitFor({ state: "hidden", timeout: 90_000 }); console.log("[FOLDER] explicitly reconnected"); }
  await page.waitForFunction(({ selector, key }) => (JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as Array<{id:string;imageKey?:string}>).some(layer => layer.id === "backdrop" && layer.imageKey === key), { selector: composite, key }, { timeout: 120_000 });
  const reopened = await exportPng(page); assert.deepEqual(reopened.info, edited.info); assert.deepEqual(reopened.data, edited.data, "Reload must restore exact edited pixels");
  const newKey = await paint(page, { x: 0.56, y: 0.52 }); const next = await exportPng(page); assert(!next.data.equals(edited.data), "The reloaded document must remain editable");
  await awaitFolderChange(saved); assert.notEqual(newKey, key); assert.deepEqual(errors, []); console.log("[FOLDER] reload, exact pixels and further edit passed", { folder });
} catch (error) {
  for (const context of browser.contexts()) for (const page of context.pages()) { console.error("[FOLDER] failure", (await page.locator("body").ariaSnapshot().catch(() => "unavailable")).slice(0, 12000)); await page.screenshot({path:join(generated,"folder-failure.png"),fullPage:true}).catch(() => undefined); }
  throw error;
} finally { await browser.close(); }
