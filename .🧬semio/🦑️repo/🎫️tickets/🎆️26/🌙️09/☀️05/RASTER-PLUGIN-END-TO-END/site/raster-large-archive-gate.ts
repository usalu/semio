import assert from "node:assert/strict";
import type { Browser, Page } from "playwright";
import sharp from "sharp";
import { composite } from "../🔬️raster-check-driver.ts";
import { boot, choose, download, menu, pixels } from "./raster-archive-gate.ts";
import { emptyExample, waitForImport } from "./raster-release-browser.ts";
import { waitForDocumentOpening } from "./raster-opening-gate.ts";
import { largeArchivePicturesV1 } from "./raster-large-archive-fixture.ts";
import fixture from "./raster-large-archive.fixture.json" with { type: "json" };

const timeout = 180_000;
type Layer = { id: string; name?: string; imageKey?: string; width?: number; height?: number; visible?: boolean };
const layers = async (page: Page): Promise<Layer[]> => JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]");
const keys = async (page: Page): Promise<string[]> => (await layers(page)).flatMap(layer => layer.imageKey ? [layer.imageKey] : []);

/** 🗃️ Checks refusal and editable archive custody across isolated browser storage. */
export async function verifyRasterLargeArchive(browser: Browser, origin: string): Promise<void> {
  const source = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
  const restored = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
  const errors: string[] = [];
  try {
    const pictures = await largeArchivePicturesV1();
    assert.ok(pictures.every(picture => picture.png.length < fixture.chooserLimit));
    assert.ok(pictures.reduce((sum, picture) => sum + Buffer.byteLength(picture.png.toString("base64")), 0) > fixture.jsonLimit + 1024 * 1024);
    const page = await source.newPage(); page.on("pageerror", error => errors.push(error.message));
    await boot(page, origin); await emptyExample(page);
    const imported: Layer[] = [];
    for (const picture of pictures) {
      const previous = await keys(page);
      await choose(page, "Import Image", { name: picture.name, mimeType: "image/png", buffer: picture.png });
      await waitForImport(page, previous);
      const added = (await layers(page)).filter(layer => layer.imageKey && !previous.includes(layer.imageKey));
      assert.equal(added.length, 1, `${picture.name} must add an editable layer`); imported.push(added[0]!);
    }
    const originalLayers = (await layers(page)).filter(layer => layer.imageKey);
    assert.equal(originalLayers.length, pictures.length);
    assert.ok(originalLayers.every(layer => layer.width === fixture.width && layer.height === fixture.height));
    assert.equal(new Set(imported.map(layer => layer.id)).size, pictures.length);
    const before = await pixels(page);
    assert.equal(before.info.channels, 4);
    assert.ok(before.info.width <= fixture.width && before.info.height <= fixture.height);
    const oracle = (rgba: Buffer) => sharp(rgba, { raw: { width: fixture.width, height: fixture.height, channels: 4 } }).extract({ left: Math.floor((fixture.width - before.info.width) / 2), top: Math.floor((fixture.height - before.info.height) / 2), width: before.info.width, height: before.info.height }).raw().toBuffer();
    const reference = await oracle(pictures.at(-1)!.rgba);
    assert.ok(before.data.equals(reference), "The visible opaque top layer must match the independent source oracle");
    const downloads: string[] = []; const count = (file: import("playwright").Download) => { downloads.push(file.suggestedFilename()); }; page.on("download", count);
    await menu(page, "File", "Export JSON");
    const execute = page.locator('button[id*=".exportjson-"]').filter({ visible: true }).first();
    if (await execute.waitFor({ timeout: 5000 }).then(() => true, () => false)) await execute.click();
    const guidance = page.locator('[role="alert"], [role="status"], [data-notice-code]').filter({ hasText: /Export Document/u }).first();
    await guidance.waitFor({ state: "visible", timeout });
    assert.match((await guidance.textContent()) ?? "", /This JSON document is too large to import again\..*Export Document/u);
    assert.deepEqual(downloads, [], "Oversize JSON must not download");
    const archive = await download(page, "Export Document");
    assert.match(archive.name, /\.semio-archive$/iu); assert.ok(archive.bytes.length > 0);
    assert.deepEqual(downloads, [archive.name], "Only the requested document archive may download"); page.off("download", count);
    await source.close();
    const reopened = await restored.newPage(); reopened.on("pageerror", error => errors.push(error.message));
    await boot(reopened, origin);
    await choose(reopened, "Import Document", { name: archive.name, mimeType: "application/octet-stream", buffer: archive.bytes });
    const replace = reopened.getByRole("button", { name: "Continue without saving", exact: true }).filter({ visible: true }).first();
    if (await replace.waitFor({ timeout: 5000 }).then(() => true, () => false)) await replace.click();
    const witness = await reopened.waitForFunction(({ selector, count }) => (JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[]).filter(layer => layer.imageKey).length === count, { selector: composite, count: pictures.length }, { timeout });
    await witness.dispose(); await waitForDocumentOpening(reopened, timeout);
    const recovered = (await layers(reopened)).filter(layer => layer.imageKey);
    assert.deepEqual(recovered.map(({ id, name, width, height }) => ({ id, name, width, height })), originalLayers.map(({ id, name, width, height }) => ({ id, name, width, height })));
    const after = await pixels(reopened);
    assert.deepEqual([after.info.width, after.info.height, after.info.channels], [before.info.width, before.info.height, before.info.channels]);
    assert.ok(after.data.equals(reference), "Reopened document must preserve the independently known visible pixels");
    const upper = imported.at(-1)!;
    const artifact = reopened.getByRole("tab", { name: "Artifact", exact: true }).or(reopened.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
    const row = reopened.locator(`[role="treeitem"][id$=${JSON.stringify(upper.id)}]`).filter({ visible: true });
    if (!(await row.first().isVisible())) await artifact.press("Enter");
    await row.first().waitFor({ timeout }); assert.equal(await row.count(), 1);
    await row.first().press("Enter"); await row.first().and(reopened.getByRole("treeitem", { selected: true })).waitFor({ timeout });
    const inspection = reopened.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first();
    if (await inspection.getAttribute("aria-pressed") !== "true") await inspection.click();
    const toggle = reopened.locator('[id$=".visible.input"]:visible').first(); await toggle.waitFor({ timeout });
    assert.equal(await toggle.getAttribute("aria-pressed"), "true"); await toggle.focus(); await reopened.keyboard.press("Space");
    const hidden = await reopened.waitForFunction(({ selector, id }) => (JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as Layer[]).some(layer => layer.id === id && layer.visible === false), { selector: composite, id: upper.id }, { timeout, polling: 250 }); await hidden.dispose();
    const below = await pixels(reopened), lowerReference = await oracle(pictures.at(-2)!.rgba);
    assert.ok(!reference.equals(lowerReference));
    assert.ok(below.data.equals(lowerReference), "Hiding the restored upper layer must reveal the independent lower image");
    assert.deepEqual(errors, []);
  } finally { await source.close().catch(() => undefined); await restored.close().catch(() => undefined); }
}
