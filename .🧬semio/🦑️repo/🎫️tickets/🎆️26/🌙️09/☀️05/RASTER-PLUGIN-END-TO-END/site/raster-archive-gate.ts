import assert from "node:assert/strict";
import type { Browser, Page } from "playwright";
import sharp from "sharp";
import { artifactLayer, composite, readDownload, stroke, waitForCanvasColor, waitForImportedAsset } from "../🔬️raster-check-driver.ts";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { emptyExample } from "./raster-release-browser.ts";
import { PNG_EXPORT_EXECUTE_SELECTOR } from "./raster-export-control.ts";
import { waitForDocumentOpening } from "./raster-opening-gate.ts";

const timeout = 180_000;

export async function boot(page: Page, origin: string) {
  const response = await page.goto(origin, { waitUntil: "commit", timeout });
  assert.ok(response?.ok(), "Raster entry response failed");
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { timeout });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0);
  await dismissIntroduction(page);
  await page.locator(composite).first().locator("canvas").first().waitFor({ state: "visible", timeout });
}

export async function menu(page: Page, group: string, label: string) {
  await page.locator("[role=menubar] button").filter({ hasText: new RegExp("^" + group + "$") }).first().click();
  const item = page.getByRole("menu").getByRole("menuitem", { name: new RegExp("^\\d?\\s*" + label.replace(/[.*+?^${}()|[\]\\]/g, "\\$&") + "(?:…|\\b)") }).first();
  await item.click({ timeout: 15_000 });
}

export async function download(page: Page, label: string, staged = false) {
  const pending = page.waitForEvent("download", { timeout });
  await menu(page, "File", label);
  if (staged) {
    const execute = page.locator(PNG_EXPORT_EXECUTE_SELECTOR).filter({ visible: true }).first();
    const needsExecute = await Promise.race([pending.then(() => false), execute.waitFor({ timeout: 15_000 }).then(() => true)]);
    if (needsExecute) await execute.click();
  }
  const file = await pending;
  return { name: file.suggestedFilename(), bytes: await readDownload(file) };
}

export async function pixels(page: Page) {
  const file = await download(page, "Export PNG", true);
  const panel = page.getByRole("button", { name: "Command", exact: true }).filter({ visible: true }).first();
  if (await panel.getAttribute("aria-pressed") === "true") await panel.click();
  assert.match(file.name, /\.png$/i);
  const image = sharp(file.bytes);
  assert.equal((await image.metadata()).format, "png");
  return image.ensureAlpha().raw().toBuffer({ resolveWithObject: true });
}

export async function choose(page: Page, label: string, file: { name: string; mimeType: string; buffer: Buffer }) {
  const pending = page.waitForEvent("filechooser", { timeout });
  await menu(page, "File", label);
  await (await pending).setFiles(file);
}

async function importedLayer(page: Page) {
  const layer = await page.waitForFunction(selector => {
    const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { id: string; name: string; imageKey?: string }[];
    const imported = layers.filter(row => row.name === "Imported Image" && row.id && row.imageKey);
    return imported.length === 1 ? imported[0] : false;
  }, composite, { timeout });
  const result = await layer.jsonValue();
  await layer.dispose();
  assert.ok(result && result.imageKey);
  return { id: result.id, imageKey: result.imageKey };
}

function equalPixels(actual: Awaited<ReturnType<typeof pixels>>, expected: Awaited<ReturnType<typeof pixels>>, message: string) {
  assert.equal(actual.info.width, expected.info.width, message);
  assert.equal(actual.info.height, expected.info.height, message);
  assert.equal(actual.info.channels, 4, message);
  assert.ok(actual.data.equals(expected.data), message);
}

async function layerThumbnail(page: Page, layerId: string, previous?: string) {
  const layer = page.locator(`[role="treeitem"][data-ui-node-key=${JSON.stringify(layerId)}]`);
  const { row } = await artifactLayer(page, layer, "Artifact", timeout);
  const selector = 'img[data-icon-kind="image"][src^="data:image/png;base64,"]'
    + (previous ? `:not([src=${JSON.stringify(previous)}])` : "");
  const image = row.locator(selector);
  await image.waitFor({ timeout });
  const url = await image.getAttribute("src");
  assert.ok(url?.startsWith("data:image/png;base64,") && url.length <= 512, "The row carries a bounded PNG thumbnail");
  const { data, info } = await sharp(Buffer.from(url.slice(url.indexOf(",") + 1), "base64"))
    .ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([info.width, info.height, info.channels], [16, 16, 4], "The layer thumbnail has the expected sampling extent");
  return { url, data };
}

/** 🗃️ Exercises the actual browser archive download and file picker in isolated storage. */
export async function verifyRasterArchive(browser: Browser, origin: string, verifyThumbnails = false): Promise<void> {
  const source = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
  const restored = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
  const errors: string[] = [];
  try {
    const page = await source.newPage();
    page.on("pageerror", error => errors.push(error.message));
    await boot(page, origin);
    await emptyExample(page);
    const raw = Buffer.alloc(128 * 128 * 4);
    for (let y = 0; y < 128; y++) for (let x = 0; x < 128; x++) {
      const i = (y * 128 + x) * 4;
      const marker = x >= 88 && x < 112 && y >= 88 && y < 112;
      raw[i] = marker ? 246 : (x * 7 + y * 3) & 255; raw[i + 1] = marker ? 31 : x ^ y; raw[i + 2] = marker ? 187 : (x * y) >> 6; raw[i + 3] = 255;
    }
    const image = await sharp(raw, { raw: { width: 128, height: 128, channels: 4 } }).png().toBuffer();
    await choose(page, "Import Image", { name: "archive-fixture.png", mimeType: "image/png", buffer: image });
    const original = await importedLayer(page);
    const before = await pixels(page);
    const originalThumbnail = verifyThumbnails ? await layerThumbnail(page, original.id) : undefined;
    await stroke(page, page.locator(composite).first(), { x: 0.48, y: 0.48 }, original.imageKey);
    const saved = await pixels(page);
    assert.ok(!saved.data.equals(before.data), "The saved document must contain the first stroke");
    const savedThumbnail = originalThumbnail ? await layerThumbnail(page, original.id, originalThumbnail.url) : undefined;
    if (originalThumbnail && savedThumbnail) {
      assert.ok(!savedThumbnail.data.equals(originalThumbnail.data), "The thumbnail must show the stroke before archive export");
    }
    const archive = await download(page, "Export Document");
    assert.match(archive.name, /\.semio-archive$/i);
    assert.ok(archive.bytes.length > 0);
    await source.close();

    const reopened = await restored.newPage();
    reopened.on("pageerror", error => errors.push(error.message));
    await boot(reopened, origin);
    await choose(reopened, "Import Document", { name: archive.name, mimeType: "application/octet-stream", buffer: archive.bytes });
    const replace = reopened.getByRole("button", { name: "Continue without saving", exact: true }).filter({ visible: true }).first();
    if (await replace.waitFor({ timeout: 5000 }).then(() => true, () => false)) await replace.click();
    const restoredLayer = await importedLayer(reopened);
    assert.deepEqual(await reopened.locator('[data-notice-code="shell.documentTransfer.import-failed"], [data-notice-code="shell.documentTransfer.import-unreadable"]').allTextContents(), []);
    equalPixels(await pixels(reopened), saved, "Reopened archive must reproduce every saved pixel");
    await waitForDocumentOpening(reopened, timeout);
    const hydratedThumbnail = savedThumbnail ? await layerThumbnail(reopened, restoredLayer.id) : undefined;
    if (hydratedThumbnail && savedThumbnail) {
      assert.deepEqual(hydratedThumbnail.data, savedThumbnail.data, "Archive hydration restores the exact thumbnail pixels");
    }
    const surface = reopened.locator(composite).first();
    const marker = await waitForCanvasColor(surface, [246, 31, 187]);
    console.log(`Archive stroke marker ${marker.x.toFixed(3)}, ${marker.y.toFixed(3)}`);
    const nextKey = await stroke(reopened, surface, marker, restoredLayer.imageKey);
    const painted = await pixels(reopened);
    assert.ok(!painted.data.equals(saved.data), "The reopened layer must accept a new stroke");
    const paintedThumbnail = hydratedThumbnail ? await layerThumbnail(reopened, restoredLayer.id, hydratedThumbnail.url) : undefined;
    if (paintedThumbnail && hydratedThumbnail) {
      assert.ok(!paintedThumbnail.data.equals(hydratedThumbnail.data), "The hydrated layer thumbnail updates after a stroke");
    }
    await menu(reopened, "Edit", "Undo");
    const undoKey = await waitForImportedAsset(reopened, nextKey, true);
    equalPixels(await pixels(reopened), saved, "Undo after reopen must restore every saved pixel");
    const undoneThumbnail = paintedThumbnail ? await layerThumbnail(reopened, restoredLayer.id, paintedThumbnail.url) : undefined;
    if (undoneThumbnail && savedThumbnail) assert.deepEqual(undoneThumbnail.data, savedThumbnail.data, "Undo restores the saved thumbnail pixels");
    await menu(reopened, "Edit", "Redo");
    await waitForImportedAsset(reopened, undoKey, true);
    equalPixels(await pixels(reopened), painted, "Redo after reopen must restore every edited pixel");
    if (undoneThumbnail && paintedThumbnail) {
      const redone = await layerThumbnail(reopened, restoredLayer.id, undoneThumbnail.url);
      assert.deepEqual(redone.data, paintedThumbnail.data, "Redo restores the edited thumbnail pixels");
    }
    assert.deepEqual(errors, []);
  } finally {
    await source.close().catch(() => undefined);
    await restored.close().catch(() => undefined);
  }
}
