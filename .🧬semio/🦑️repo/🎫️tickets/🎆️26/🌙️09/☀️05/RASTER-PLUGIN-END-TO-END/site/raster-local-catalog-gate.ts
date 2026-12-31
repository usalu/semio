/** 🗂️ Probes whether two kept local Raster documents survive a reload and retain exact pixels. */
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import type { Browser, Page } from "playwright";
import sharp from "sharp";
import { readDownload } from "../🔬️raster-check-driver.ts";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import catalogFixture from "./raster-local-catalog.json" with { type: "json" };
import { waitForDocumentOpening } from "./raster-opening-gate.ts";
import { PNG_EXPORT_EXECUTE_SELECTOR } from "./raster-export-control.ts";

const timeout = 60_000;
const surface = "[data-surface-id$=\":raster-composite\"]";
const { dimensions } = catalogFixture;
const [initial, replacement] = catalogFixture.cases;
assert.ok(initial && replacement, "The catalog fixture needs two drawings");
const cases = [initial, replacement] as const;

async function action(page: Page, name: RegExp): Promise<void> {
  const file = page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
  if (await file.getAttribute("aria-expanded") !== "true") await file.click({ timeout });
  await page.getByRole("menu").getByRole("menuitem", { name }).first().click({ timeout });
}

async function imported(page: Page, row: typeof cases[number]): Promise<void> {
  const image = await sharp({ create: { ...dimensions, channels: 4, background: { r: row.color[0]!, g: row.color[1]!, b: row.color[2]!, alpha: 1 } } }).png().toBuffer();
  const prior = await page.locator(surface).first().getAttribute("data-layers-json") ?? "[]";
  const chooser = page.waitForEvent("filechooser", { timeout });
  await action(page, /\bImport Image\b/u);
  await (await chooser).setFiles({ name: row.file, mimeType: "image/png", buffer: image });
  const handle = await page.waitForFunction(({ target, before }) => {
    const old = JSON.parse(before) as { imageKey?: string }[];
    const current = JSON.parse(document.querySelector(target)?.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[];
    return current.some(layer => layer.imageKey && !old.some(item => item.imageKey === layer.imageKey));
  }, { target: surface, before: prior }, { timeout, polling: 250 });
  await handle.dispose();
}

async function exportPixels(page: Page, row: typeof cases[number]): Promise<Buffer> {
  await page.evaluate(() => { (window as any).__h.nativeDownload = true; });
  const pending = page.waitForEvent("download", { timeout });
  await action(page, /\bExport PNG\b/u);
  const execute = page.locator(PNG_EXPORT_EXECUTE_SELECTOR).filter({ visible: true }).first();
  const needsExecute = await Promise.race([pending.then(() => false), execute.waitFor({ timeout }).then(() => true)]);
  if (needsExecute) await execute.click({ timeout });
  const file = await pending;
  try {
    const image = await sharp(await readDownload(file)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.deepEqual([image.info.width, image.info.height, image.info.channels], [...row.canvas, 4]);
    return image.data;
  } finally { await file.delete(); }
}

function expected(row: typeof cases[number]): Buffer {
  const width = row.canvas[0]!, height = row.canvas[1]!;
  const left = (width - dimensions.width) / 2, top = (height - dimensions.height) / 2;
  const bytes = Buffer.alloc(width * height * 4);
  for (let y = 0; y < dimensions.height; y++) for (let x = 0; x < dimensions.width; x++) {
    const at = ((top + y) * width + left + x) * 4;
    for (let channel = 0; channel < 4; channel++) bytes[at + channel] = row.color[channel]!;
  }
  return bytes;
}

/** 🏷️ Saves the current browser document and returns its named catalog identity. */
export async function keepAndName(page: Page, name: string): Promise<string> {
  const saved = page.locator("[data-notice-code=\"shell.documentTransfer.document-saved\"]").filter({ visible: true }).last();
  await saved.waitFor({ state: "hidden", timeout });
  await page.keyboard.press("ControlOrMeta+S");
  await saved.waitFor({ state: "visible", timeout });
  await action(page, /Recent Documents/u);
  const dialog = page.locator("[data-semio-documents]").filter({ visible: true }).last();
  await dialog.waitFor({ timeout });
  const current = dialog.locator("[data-document-open][aria-current=true]");
  await current.waitFor({ timeout });
  const id = await current.getAttribute("data-document-open");
  assert.ok(id, "A kept document must expose its exact identity");
  const row = current.locator("xpath=..");
  await row.getByRole("button", { name: /^Rename /u }).click();
  await dialog.getByRole("textbox", { name: "New name" }).fill(name);
  await dialog.getByRole("button", { name: "Rename", exact: true }).click();
  await dialog.locator("[data-document-open]").filter({ hasText: name }).waitFor({ timeout });
  await dialog.getByRole("button", { name: "Close", exact: true }).click();
  return id;
}

/** 🧾️ Opens a previously kept document and checks its exact contents after reload. */
export async function verifyRasterLocalCatalog(browser: Browser, origin: string): Promise<void> {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1400, height: 900 }, acceptDownloads: true });
  try {
    await context.route("**/*", route => new URL(route.request().url()).origin === origin ? route.continue() : route.abort());
    await context.addInitScript({ path: fileURLToPath(new URL("./acceptance-harness.js", import.meta.url)) });
    const page = await context.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    try {
      await page.goto(origin, { waitUntil: "commit" });
      await page.locator("html[data-semio-os-ready]").waitFor({ timeout });
      await dismissIntroduction(page);
      await waitForDocumentOpening(page, timeout);
      await page.evaluate(() => { (window as any).__rasterNativeChooser = true; });
      await page.locator(surface).first().waitFor({ state: "visible", timeout });
      const identities: string[] = [];
      for (const [index, row] of cases.entries()) {
        if (index) {
          await action(page, /^New(?:\b|\s)/u);
          const prompt = page.getByRole("alertdialog", { name: "Save this document first?" });
          if (await prompt.waitFor({ timeout: 1500 }).then(() => true, () => false)) {
            await prompt.getByRole("button", { name: "Save and continue", exact: true }).click();
            await prompt.waitFor({ state: "hidden", timeout });
          }
          await page.waitForFunction(target => JSON.parse(document.querySelector(target)?.getAttribute("data-layers-json") ?? "null")?.length === 0, surface, { timeout });
          await waitForDocumentOpening(page, timeout);
        }
        await imported(page, row);
        assert.ok((await exportPixels(page, row)).equals(expected(row)), row.name + " must export exact fixture pixels before saving");
        identities.push(await keepAndName(page, row.name));
        console.log("Kept", row.name, identities[index]);
      }
      assert.notEqual(identities[0], identities[1], "The documents must have different identities");
      await page.reload({ waitUntil: "commit" });
      await page.locator("html[data-semio-os-ready]").waitFor({ timeout });
      await page.locator(surface).first().waitFor({ state: "visible", timeout });
      await page.getByRole("button", { name: /^Rename Catalog Blue$/u }).waitFor({ timeout });
      await waitForDocumentOpening(page, timeout);
      await page.evaluate(() => { (window as any).__rasterNativeChooser = true; });
      await action(page, /Recent Documents/u);
      const dialog = page.locator("[data-semio-documents]").filter({ visible: true }).last();
      await dialog.waitFor({ timeout });
      for (const [index, row] of cases.entries()) {
        const entry = dialog.locator("[data-document-open]").filter({ hasText: row.name });
        await entry.waitFor({ timeout });
        assert.equal(await entry.getAttribute("data-document-open"), identities[index], row.name + " must retain its document identity");
      }
      await dialog.locator("[data-document-open]").filter({ hasText: cases[0].name }).click();
      await dialog.waitFor({ state: "hidden", timeout });
      const prompt = page.getByRole("alertdialog", { name: "Save this document first?" });
      if (await prompt.waitFor({ timeout: 5000 }).then(() => true, () => false)) {
        await page.evaluate(() => { (window as any).__h.nativeDownload = true; });
        const archive = page.waitForEvent("download", { timeout });
        await prompt.getByRole("button", { name: "Save and continue", exact: true }).click();
        const file = await archive;
        try {
          assert.match(file.suggestedFilename(), /[.]semio-archive$/u);
          assert.ok((await readDownload(file)).length > 0, "Blue archive must contain data before replacement");
        } finally { await file.delete(); }
        await prompt.waitFor({ state: "hidden", timeout });
        console.log("Saved Blue archive before opening Red");
      }
      await page.getByRole("button", { name: /^Rename Catalog Red$/u }).waitFor({ timeout });
      await waitForDocumentOpening(page, timeout);
      assert.ok((await exportPixels(page, cases[0])).equals(expected(cases[0])), "Reopening the older kept drawing must preserve every pixel");
      assert.deepEqual(errors, [], "The page must not report uncaught errors");
      console.log("Passed two kept document identities and exact older drawing pixels after reload");
    } catch (error) {
      console.log("Catalog probe failure witness", JSON.stringify(await page.evaluate(() => ({
        title: document.title,
        dialogs: [...document.querySelectorAll("[role=alertdialog],[data-semio-supersede]")].filter(node => node.getClientRects().length > 0).map(node => node.textContent?.trim().slice(0, 300)),
        log: (window as any).__h?.log?.slice(-10),
        documents: [...document.querySelectorAll("[data-semio-documents] [data-document-open]")].map(node => ({ id: node.getAttribute("data-document-open"), text: node.textContent?.trim().slice(0, 100), current: node.getAttribute("aria-current") })),
        names: [...document.querySelectorAll("[data-semio-document-name]")].map(node => node.textContent?.trim()),
        layers: document.querySelector("[data-surface-id$=\":raster-composite\"]")?.getAttribute("data-layers-json")?.slice(0, 600),
        notices: [...document.querySelectorAll("[data-notice-code]")].map(node => ({ code: node.getAttribute("data-notice-code"), text: node.textContent?.trim().slice(0, 120) })).slice(-10),
        covers: [...document.querySelectorAll("[data-semio-document-switch]")].map(node => ({ visible: node.getClientRects().length > 0, text: node.textContent?.trim().slice(0, 100) })),
      })).catch(() => undefined)));
      throw error;
    }
  } finally { await context.close(); }
}
