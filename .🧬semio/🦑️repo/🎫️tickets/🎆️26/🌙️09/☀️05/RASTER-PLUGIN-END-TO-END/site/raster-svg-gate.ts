/** 🖼️ Packed SVG chooser and native-drop acceptance. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import type { Page, Route } from "playwright";
import sharp from "sharp";
import fixture from "./raster-svg-fixture.json" with { type: "json" };

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = { emptyExample(page: Page): Promise<void>; exportPixels(page: Page): Promise<Pixels>; waitForImport(page: Page, existing: string[]): Promise<void> };
const composite = '[data-surface-id$=":raster-composite"]';
const layerCount = async (page: Page) => (JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as unknown[]).length;
const keys = async (page: Page) => (JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[]).flatMap(row => row.imageKey ? [row.imageKey] : []);

async function choose(page: Page, source: string) {
  const file = page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
  if (await file.getAttribute("aria-expanded") !== "true") await file.click();
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 180_000 }), page.getByRole("menu").getByRole("menuitem", { name: /Import Image/u }).click()]);
  await chooser.setFiles({ name: fixture.name, mimeType: fixture.mime, buffer: Buffer.from(source) });
}

async function drop(page: Page, source: string) {
  const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));
  await mkdir(generated, { recursive: true });
  const scratch = await mkdtemp(join(generated, "svg-drop-"));
  const session = await page.context().newCDPSession(page);
  try {
    const path = join(scratch, fixture.name); await writeFile(path, source);
    const scene = page.locator(composite).first();
    const window = scene.locator('xpath=ancestor::*[@data-slot="window"][1]');
    const box = await scene.locator("canvas").first().boundingBox(); assert.ok(box);
    const x = box.x + box.width / 2, y = box.y + box.height / 2;
    const data = { items: [], files: [path], dragOperationsMask: 1 };
    await session.send("Input.dispatchDragEvent", { type: "dragEnter", x, y, data });
    await session.send("Input.dispatchDragEvent", { type: "dragOver", x, y, data });
    await window.and(page.locator("[data-file-drop-target]")).waitFor({ timeout: 60_000 });
    await session.send("Input.dispatchDragEvent", { type: "drop", x, y, data });
    await window.and(page.locator("[data-file-drop-target]")).waitFor({ state: "hidden", timeout: 60_000 });
  } finally { await session.detach(); await rm(scratch, { recursive: true, force: true }); }
}

/** 🎟️ Compares both real file routes with Sharp and rejects an external reference without network. */
export async function verifyRasterSvgPage(page: Page, gate: Gate): Promise<void> {
  for (const route of ["chooser", "drop"] as const) {
    const source = route === "chooser" ? fixture.gradient : fixture.supported;
    const raster = await sharp(Buffer.from(source)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.deepEqual([raster.info.width, raster.info.height, raster.info.channels], [fixture.width, fixture.height, 4]);
    if (route === "chooser") {
      assert.ok(raster.data[0] > raster.data[2], "Gradient starts red");
      const last = (fixture.width - 1) * 4;
      assert.ok(raster.data[last + 2] > raster.data[last], "Gradient ends blue");
    }
    await gate.emptyExample(page); const prior = await keys(page);
    if (route === "chooser") await choose(page, source); else await drop(page, source);
    await gate.waitForImport(page, prior); const actual = await gate.exportPixels(page);
    assert.equal(actual.info.channels, 4); const expected = Buffer.alloc(actual.data.length);
    const left = (actual.info.width - fixture.width) / 2, top = (actual.info.height - fixture.height) / 2;
    assert.ok(Number.isInteger(left) && Number.isInteger(top));
    for (let y = 0; y < fixture.height; y++) raster.data.copy(expected, ((top + y) * actual.info.width + left) * 4, y * fixture.width * 4, (y + 1) * fixture.width * 4);
    assert.ok(actual.data.equals(expected), `${route} SVG pixels differ from Sharp`);
  }
  const before = await keys(page), count = await layerCount(page), pixels = await gate.exportPixels(page); let requests = 0;
  const block = async (route: Route) => { requests++; await route.abort(); };
  await page.route(`${fixture.origin}/**`, block);
  try {
    await choose(page, fixture.external);
    await page.locator('[data-notice-code="shell.documentTransfer.import-svg-unsupported"]').first().waitFor({ timeout: 60_000 });
    assert.deepEqual(await keys(page), before, "Refused SVG must not change the layers");
    assert.equal(await layerCount(page), count, "Refused SVG must preserve the layer count");
    const after = await gate.exportPixels(page); assert.deepEqual(after.info, pixels.info);
    assert.ok(after.data.equals(pixels.data), "Refused SVG must preserve the image");
    assert.equal(requests, 0, "External SVG references must never be fetched");
  } finally { await page.unroute(`${fixture.origin}/**`, block); }
}
