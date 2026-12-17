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
  const original = await png();
  const panel = page.getByRole("tab", { name: "Artifact", exact: true }).or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
  const row = page.getByRole("treeitem").filter({ has: page.getByRole("button", { name: "Brighten", exact: true }), visible: true }).first();
  if (!(await row.isVisible())) await panel.click();
  await row.getByRole("button", { name: "Brighten", exact: true }).click();
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: 30_000 });
  await panel.click();
  await page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first().click();
  const brightness = page.locator('input[id$=".brightness.input"]:visible').first();
  await brightness.fill("1");
  await brightness.press("Tab");
  await page.getByRole("button", { name: "Inspection", exact: true, pressed: true }).click();
  const expected = Buffer.from(original.data);
  let visible = 0, changed = 0;
  for (let i = 0; i < expected.length; i += 4) {
    if (expected[i + 3]) { visible++; if (expected[i] !== 255 || expected[i + 1] !== 255 || expected[i + 2] !== 255) changed++; expected.fill(255, i, i + 3); }
  }
  assert(changed > 0);
  const adjusted = await png();
  assert.deepEqual(adjusted.info, original.info);
  assert.deepEqual(adjusted.data, expected, "Full brightness must produce white visible pixels and preserve alpha");
  await history("Undo");
  assert.deepEqual((await png()).data, original.data, "Undo must restore all pixels");
  await history("Redo");
  assert.deepEqual((await png()).data, expected, "Redo must restore all adjusted pixels");
  const example = page.getByRole("combobox", { name: "Example", exact: true });
  await example.press("ArrowDown");
  await page.getByRole("listbox").getByRole("option", { name: "No example", exact: true }).click({ force: true });
  await page.waitForFunction(() => ((layers) => layers.length === 1 && layers[0]?.name === "Background")(JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]')?.getAttribute("data-layers-json") ?? "[]")), null, { timeout: 90_000 });
  const input = Buffer.alloc(32 * 32 * 4);
  for (let y = 0; y < 32; y++) for (let x = 0; x < 32; x++) input.set(x < 16 ? [23, 120, 80, 255] : [194, 8, 120, 255], (y * 32 + x) * 4);
  const fixture = await sharp(input, { raw: { width: 32, height: 32, channels: 4 } }).png({ compressionLevel: 0 }).toBuffer();
  const importRow = page.locator('[id="action.importPng"]:visible').first();
  if (!(await importRow.isVisible())) {
    const transfer = page.getByText("Transfer", { exact: true }).filter({ visible: true }).first();
    if (await transfer.isVisible() && await transfer.evaluate(node => node.closest("[aria-expanded]")?.getAttribute("aria-expanded")) !== "true") await transfer.click();
    const group = page.getByText("Import", { exact: true }).filter({ visible: true }).first();
    if (!(await importRow.isVisible()) && await group.isVisible()) await group.click();
  }
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), (async () => {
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
  await page.getByRole("button", { name: "Invert Pixels", exact: true }).filter({ visible: true }).first().press("Enter");
  await page.getByRole("button", { name: "Inspection", exact: true, pressed: true }).click();
  const inverted = Buffer.from(centered);
  for (let y = 240; y < 272; y++) for (let x = 240; x < 272; x++) { const i = (y * 512 + x) * 4; inverted[i] = 255 - inverted[i]; inverted[i + 1] = 255 - inverted[i + 1]; inverted[i + 2] = 255 - inverted[i + 2]; }
  assert.deepEqual((await png()).data, inverted, "Invert must invert every fixture pixel and preserve alpha");
  await history("Undo");
  assert.deepEqual((await png()).data, centered, "Invert Undo must restore all pixels");
  await history("Redo");
  assert.deepEqual((await png()).data, inverted, "Invert Redo must restore all inverted pixels");
  console.log("Exact imported invert and Undo/Redo passed");
  await history("Undo");
  assert.deepEqual((await png()).data, centered);
  await page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first().click();
  const filter = page.getByRole("combobox", { name: "Filter", exact: true }).filter({ visible: true }).first();
  if (await filter.evaluate(node => node.tagName === "SELECT")) await filter.selectOption("blur");
  else { await filter.click(); await page.getByRole("option", { name: "Blur", exact: true }).click(); }
  const amount = page.getByRole("spinbutton", { name: "Filter Amount", exact: true }).filter({ visible: true }).first();
  await amount.fill("1");
  await amount.press("Tab");
  await page.getByRole("button", { name: "Apply Filter", exact: true }).filter({ visible: true }).first().press("Enter");
  await page.getByRole("button", { name: "Inspection", exact: true, pressed: true }).click();
  const blurred = Buffer.from(centered);
  for (let y = 0; y < 32; y++) for (let x = 0; x < 32; x++) for (let c = 0; c < 3; c++) {
    let sum = 0;
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) sum += source[(Math.max(0, Math.min(31, y + dy)) * 32 + Math.max(0, Math.min(31, x + dx))) * 4 + c];
    blurred[((240 + y) * 512 + 240 + x) * 4 + c] = Math.round(sum / 9);
  }
  assert(!blurred.equals(centered));
  assert.deepEqual((await png()).data, blurred, "Radius-one box blur must use clamped image edges and preserve opaque alpha");
  await history("Undo");
  assert.deepEqual((await png()).data, centered, "Blur Undo must restore all pixels");
  await history("Redo");
  assert.deepEqual((await png()).data, blurred, "Blur Redo must restore all blurred pixels");
  console.log("Exact radius-one box blur and Undo/Redo passed");
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ width: original.info.width, height: original.info.height, visible, changed, undo: "exact", redo: "exact" }));
} finally { await browser.close(); }
