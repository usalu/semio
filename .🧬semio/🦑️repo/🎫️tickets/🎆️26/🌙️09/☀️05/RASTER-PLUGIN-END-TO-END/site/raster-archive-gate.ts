import assert from "node:assert/strict";
import type { Browser, Page } from "playwright";
import sharp from "sharp";
import { composite, readDownload, stroke, waitForImportedAsset } from "../🔬️raster-check-driver.ts";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";

const timeout = 180_000;

async function boot(page: Page, origin: string) {
  const response = await page.goto(origin, { waitUntil: "commit", timeout });
  assert.ok(response?.ok(), "Raster entry response failed");
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { timeout });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0);
  await dismissIntroduction(page);
  await page.locator(composite).first().locator("canvas").first().waitFor({ state: "visible", timeout });
}

async function menu(page: Page, group: string, label: string) {
  await page.locator("[role=menubar] button").filter({ hasText: new RegExp("^" + group + "$") }).first().click();
  const item = page.locator("[role=menu] [role^=menuitem]").filter({ hasText: new RegExp("^\\d?" + label + "…?$") }).first();
  await item.click({ timeout: 15_000 });
}

async function download(page: Page, label: string, staged = false) {
  const pending = page.waitForEvent("download", { timeout });
  await menu(page, "File", label);
  if (staged) {
    const execute = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first();
    const needsExecute = await Promise.race([pending.then(() => false), execute.waitFor({ timeout: 15_000 }).then(() => true)]);
    if (needsExecute) await execute.click();
  }
  const file = await pending;
  return { name: file.suggestedFilename(), bytes: await readDownload(file) };
}

async function pixels(page: Page) {
  const file = await download(page, "Export PNG", true);
  assert.match(file.name, /\.png$/i);
  const image = sharp(file.bytes);
  assert.equal((await image.metadata()).format, "png");
  return image.ensureAlpha().raw().toBuffer({ resolveWithObject: true });
}

async function choose(page: Page, label: string, file: { name: string; mimeType: string; buffer: Buffer }) {
  const pending = page.waitForEvent("filechooser", { timeout });
  await menu(page, "File", label);
  await (await pending).setFiles(file);
}

async function importedKey(page: Page) {
  const layer = await page.waitForFunction(selector => {
    const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { name: string; imageKey?: string }[];
    return layers.find(row => row.name === "Imported Image")?.imageKey ?? false;
  }, composite, { timeout });
  const key = await layer.jsonValue();
  await layer.dispose();
  assert.ok(key);
  return key;
}

function equalPixels(actual: Awaited<ReturnType<typeof pixels>>, expected: Awaited<ReturnType<typeof pixels>>, message: string) {
  assert.equal(actual.info.width, expected.info.width, message);
  assert.equal(actual.info.height, expected.info.height, message);
  assert.equal(actual.info.channels, 4, message);
  assert.ok(actual.data.equals(expected.data), message);
}

/** 🗃️ Exercises the actual browser archive download and file picker in isolated storage. */
export async function verifyRasterArchive(browser: Browser, origin: string): Promise<void> {
  const source = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
  const restored = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
  const errors: string[] = [];
  try {
    const page = await source.newPage();
    page.on("pageerror", error => errors.push(error.message));
    await boot(page, origin);
    const picker = page.getByRole("combobox", { name: "Example", exact: true }).filter({ visible: true }).first();
    await picker.press("ArrowDown");
    await page.getByRole("listbox").getByRole("option", { name: "No example", exact: true }).click();
    await page.waitForFunction(selector => {
      const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { name: string }[];
      return layers.length === 1 && layers[0]?.name === "Background";
    }, composite, { timeout });
    const raw = Buffer.alloc(128 * 128 * 4);
    for (let y = 0; y < 128; y++) for (let x = 0; x < 128; x++) {
      const i = (y * 128 + x) * 4;
      raw[i] = (x * 7 + y * 3) & 255; raw[i + 1] = x ^ y; raw[i + 2] = (x * y) >> 6; raw[i + 3] = 255;
    }
    const image = await sharp(raw, { raw: { width: 128, height: 128, channels: 4 } }).png().toBuffer();
    await choose(page, "Import Image", { name: "archive-fixture.png", mimeType: "image/png", buffer: image });
    const originalKey = await importedKey(page);
    const before = await pixels(page);
    await stroke(page, page.locator(composite).first(), { x: 0.48, y: 0.48 }, originalKey);
    const saved = await pixels(page);
    assert.ok(!saved.data.equals(before.data), "The saved document must contain the first stroke");
    const archive = await download(page, "Export Document");
    assert.match(archive.name, /\.semio-archive$/i);
    assert.ok(archive.bytes.length > 0);
    await source.close();

    const reopened = await restored.newPage();
    reopened.on("pageerror", error => errors.push(error.message));
    await boot(reopened, origin);
    await choose(reopened, "Import Document", { name: archive.name, mimeType: "application/octet-stream", buffer: archive.bytes });
    await reopened.locator('[data-notice-code="shell.documentTransfer.imported"]').waitFor({ state: "attached", timeout });
    const reopenedKey = await importedKey(reopened);
    equalPixels(await pixels(reopened), saved, "Reopened archive must reproduce every saved pixel");
    const nextKey = await stroke(reopened, reopened.locator(composite).first(), { x: 0.58, y: 0.58 }, reopenedKey);
    const painted = await pixels(reopened);
    assert.ok(!painted.data.equals(saved.data), "The reopened layer must accept a new stroke");
    await menu(reopened, "Edit", "Undo");
    const undoKey = await waitForImportedAsset(reopened, nextKey, true);
    equalPixels(await pixels(reopened), saved, "Undo after reopen must restore every saved pixel");
    await menu(reopened, "Edit", "Redo");
    await waitForImportedAsset(reopened, undoKey, true);
    equalPixels(await pixels(reopened), painted, "Redo after reopen must restore every edited pixel");
    assert.deepEqual(errors, []);
  } finally {
    await source.close().catch(() => undefined);
    await restored.close().catch(() => undefined);
  }
}
