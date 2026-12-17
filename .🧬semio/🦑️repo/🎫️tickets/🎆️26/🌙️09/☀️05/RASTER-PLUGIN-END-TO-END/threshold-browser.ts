import assert from "node:assert/strict";
import { chromium } from "playwright";
import sharp from "sharp";
import { dismissIntroduction, seatLocale, unfoldActionsRail } from "@semio-tech/framework-os-dev/testing/program-matrix";

const browser = await chromium.launch({ headless: false, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"] });
try {
  const page = await (await browser.newContext({ viewport: { width: 1600, height: 1050 }, locale: "en-US", acceptDownloads: true })).newPage();
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto(process.argv[2], { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), null, { timeout: 180_000 });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0);
  await dismissIntroduction(page);
  await seatLocale(page, "en");
  const surface = page.locator('[data-surface-id$=":raster-composite"]').first();
  await surface.locator("canvas").first().waitFor({ state: "visible", timeout: 180_000 });
  await page.waitForFunction(() => Object.hasOwn(JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]')?.getAttribute("data-assets-json") ?? "{}"), "semio-emblem"), null, { timeout: 180_000 });
  await page.getByText(/^Image rendering failed:/).first().waitFor({ state: "hidden", timeout: 180_000 });
  async function png() {
    const command = page.getByRole("button", { name: "Command", exact: true });
    if (await command.isVisible()) {
      if (await command.getAttribute("aria-pressed") !== "true") await command.click();
    } else await unfoldActionsRail(page);
    const transfer = page.getByText("Transfer", { exact: true }).filter({ visible: true }).first();
    const direct = page.getByText("Export PNG", { exact: true }).and(page.locator(':is(button, [role="menuitem"]), :is(button, [role="menuitem"]) *')).filter({ visible: true }).last();
    const row = page.locator('[id="action.exportPng"]:visible').first();
    if (!(await row.isVisible()) && !(await direct.isVisible()) && await transfer.isVisible()) {
      if (await transfer.evaluate(node => node.closest("[aria-expanded]")?.getAttribute("aria-expanded")) !== "true") await transfer.click();
      const group = page.getByText("Export", { exact: true }).filter({ visible: true }).first();
      if (!(await row.isVisible()) && !(await direct.isVisible()) && await group.isVisible()) await group.click();
    }
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 90_000 }), (async () => {
      if (!(await row.isVisible())) await direct.click();
      else {
        const label = row.locator("button[data-slot=tree-label]").first();
        if (await label.count()) await label.press("Enter"); else await row.click();
      }
    })()]);
    const chunks: Buffer[] = [];
    for await (const chunk of await download.createReadStream()) chunks.push(Buffer.from(chunk));
    return sharp(Buffer.concat(chunks)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  }
  async function history(verb: "Undo" | "Redo") {
    const label = page.getByText(verb, { exact: true }).filter({ visible: true }).first();
    const group = page.getByText("History", { exact: true }).filter({ visible: true }).first();
    if (!(await label.isVisible()) && await group.isVisible()) await group.click();
    await label.waitFor({ timeout: 10_000 });
    await label.click();
  }
  const panel = page.getByRole("tab", { name: "Artifact", exact: true }).or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
  await png();
  const example = page.getByRole("combobox", { name: "Example", exact: true });
  await example.press("ArrowDown");
  await page.getByRole("listbox").getByRole("option", { name: "No example", exact: true }).click({ force: true });
  await page.waitForFunction(() => ((layers) => layers.length === 1 && layers[0]?.name === "Background")(JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]')?.getAttribute("data-layers-json") ?? "[]")), null, { timeout: 90_000 });
  const input = Buffer.alloc(32 * 32 * 4);
  for (let y = 0; y < 32; y++) for (let x = 0; x < 32; x++) input.set(x < 11 ? [23, 120, 80, 255] : x < 22 ? [194, 8, 120, 255] : [200, 200, 200, 255], (y * 32 + x) * 4);
  const fixture = await sharp(input, { raw: { width: 32, height: 32, channels: 4 } }).png({ compressionLevel: 0 }).toBuffer();
  const importRow = page.locator('[id="action.importPng"]:visible').first();
  const directImport = page.getByText("Import PNG", { exact: true }).and(page.locator(':is(button, [role="menuitem"]), :is(button, [role="menuitem"]) *')).filter({ visible: true }).last();
  if (!(await importRow.isVisible()) && !(await directImport.isVisible())) {
    const transfer = page.getByText("Transfer", { exact: true }).filter({ visible: true }).first();
    if (await transfer.isVisible() && await transfer.evaluate(node => node.closest("[aria-expanded]")?.getAttribute("aria-expanded")) !== "true") await transfer.click();
    const group = page.getByText("Import", { exact: true }).filter({ visible: true }).first();
    if (!(await importRow.isVisible()) && !(await directImport.isVisible()) && await group.isVisible()) await group.click();
  }
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), (async () => {
    if (!(await importRow.isVisible())) { await directImport.click(); return; }
    const staged = (await importRow.textContent())?.trim().endsWith("…");
    const label = importRow.locator("button[data-slot=tree-label]").first();
    await label.scrollIntoViewIfNeeded();
    const hit = await importRow.evaluate(element => {
      const box = (element.querySelector("button[data-slot=tree-label]") ?? element).getBoundingClientRect();
      return [0.16, 0.5, 0.85].map(share => ({ x: box.x + box.width * share, y: box.y + box.height / 2 })).find(point => element.contains(document.elementFromPoint(point.x, point.y)));
    });
    assert(hit, "Import PNG must be pointer-reachable");
    await page.mouse.click(hit.x, hit.y);
    if (staged) await page.locator('[data-slot="window-action-pane"] [id$=".action.importPng.execute"]:visible').first().locator("button[data-slot=tree-label]").first().press("Enter");
  })()]);
  await chooser.setFiles({ name: "fixture.png", mimeType: "image/png", buffer: fixture });
  await page.waitForFunction(() => JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]')?.getAttribute("data-layers-json") ?? "[]").some((layer: any) => layer.name === "Imported Image" && layer.imageKey), null, { timeout: 90_000 });
  const imported = page.getByRole("treeitem").filter({ has: page.getByRole("button", { name: "Imported Image", exact: true }), visible: true }).first();
  if (!(await imported.isVisible())) await panel.click();
  await imported.getByRole("button", { name: "Imported Image", exact: true }).click();
  await imported.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: 30_000 });
  await panel.click();
  const importedBefore = await png();
  const source = await sharp(fixture).ensureAlpha().raw().toBuffer();
  const centered = Buffer.alloc(importedBefore.data.length);
  for (let y = 0; y < 32; y++) source.copy(centered, ((240 + y) * 512 + 240) * 4, y * 128, (y + 1) * 128);
  assert.deepEqual(importedBefore.data, centered, "Import must match independently decoded fixture");
  await page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first().click();
  const filter = page.getByRole("combobox", { name: "Filter", exact: true }).filter({ visible: true }).first();
  if (await filter.evaluate(node => node.tagName === "SELECT")) await filter.selectOption("threshold");
  else { await filter.click(); await page.getByRole("option", { name: "Threshold", exact: true }).click(); }
  const amount = page.getByRole("spinbutton", { name: "Filter Amount", exact: true }).filter({ visible: true }).first();
  await amount.fill("128");
  await amount.press("Tab");
  await page.getByRole("button", { name: "Apply Filter", exact: true }).filter({ visible: true }).first().press("Enter");
  await page.getByRole("button", { name: "Inspection", exact: true, pressed: true }).click();
  const expected = Buffer.from(centered);
  for (let y = 0; y < 32; y++) for (let x = 0; x < 32; x++) {
    const sourceIndex = (y * 32 + x) * 4;
    const target = ((240 + y) * 512 + 240 + x) * 4;
    const luma = 0.2126 * source[sourceIndex] + 0.7152 * source[sourceIndex + 1] + 0.0722 * source[sourceIndex + 2];
    const value = luma >= 128 ? 255 : 0;
    expected[target] = value; expected[target + 1] = value; expected[target + 2] = value;
  }
  assert.notDeepEqual(expected, centered);
  assert.deepEqual((await png()).data, expected, "Threshold must apply 128 to every imported pixel and preserve alpha");
  await history("Undo");
  assert.deepEqual((await png()).data, centered, "Undo must restore all pixels");
  await history("Redo");
  assert.deepEqual((await png()).data, expected, "Redo must restore threshold pixels");
  assert.deepEqual(errors, []);
  console.log("THRESHOLD full-image alpha, Undo and Redo verified");
} finally { await browser.close(); }
