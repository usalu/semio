import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import fixture from "./raster-canvas-orientation.json" with { type: "json" };
import { waitForNewRasterDocumentV1 } from "./raster-opening-gate.ts";

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = {
  exportPixels(page: Page): Promise<Pixels>;
  menu(page: Page, group: string, label: string): Promise<unknown>;
  waitForImport(page: Page, existing: string[]): Promise<void>;
};

const surface = '[data-surface-id$=":raster-composite"]';
const limit = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

/** 🎨 Converts a neutral palette-indexed grid to exact RGBA8 bytes. */
export function canvasOrientationPixelsV1(rows: readonly (readonly number[])[]) {
  const width = rows[0]?.length ?? 0;
  assert.ok(width > 0 && rows.every(row => row.length === width), "The canvas fixture must have a rectangular extent");
  const rgba = rows.flatMap(row => row.flatMap(index => {
    const color = fixture.palette[index];
    assert.ok(color, "Each pixel must refer to a palette entry");
    return color;
  }));
  return { data: Buffer.from(rgba), info: { width, height: rows.length, channels: 4 as const } };
}

/** 🪞️ Verifies all whole-canvas orientation controls against exact independent pixel grids. */
export async function verifyRasterCanvasOrientationV1(page: Page, gate: Gate): Promise<void> {
  const canvas = page.locator(surface).filter({ visible: true }).first();
  const layerJson = async () => await canvas.getAttribute("data-layers-json") ?? "[]";
  const layerIdentity = async () => (JSON.parse(await layerJson()) as { id: string; imageKey?: string }[])
    .map(layer => ({ id: layer.id, imageKey: layer.imageKey }));
  const importPng = async (name: string, rows: number[][]) => {
    const previous = (await layerIdentity()).flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
    const { data, info } = canvasOrientationPixelsV1(rows);
    const png = await sharp(data, { raw: info }).png().toBuffer();
    const file = page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
    if (await file.getAttribute("aria-expanded") !== "true") await file.click();
    const [chooser] = await Promise.all([
      page.waitForEvent("filechooser", { timeout: limit }),
      page.getByRole("menu").getByRole("menuitem", { name: /Import Image/u }).click(),
    ]);
    await chooser.setFiles({ name, mimeType: "image/png", buffer: png });
    await gate.waitForImport(page, previous);
  };
  if ((await layerIdentity()).length > 0) {
    await gate.menu(page, "File", "New");
    await waitForNewRasterDocumentV1(page, "en-US", limit);
  }
  assert.deepEqual(await layerIdentity(), []);
  await importPng("canvas-orientation-base.png", fixture.base);
  await importPng("canvas-orientation-overlay.png", fixture.top);
  const owners = await layerIdentity();
  assert.equal(owners.length, 2);
  assert.equal(new Set(owners.map(layer => layer.id)).size, 2);
  assert.equal(new Set(owners.map(layer => layer.imageKey)).size, 2);

  const check = async (rows: number[][]) => {
    const expected = canvasOrientationPixelsV1(rows);
    const actual = await gate.exportPixels(page);
    assert.deepEqual([actual.info.width, actual.info.height, actual.info.channels], [expected.info.width, expected.info.height, 4]);
    assert.ok(actual.data.equals(expected.data), "The complete oriented export must match the independent pixel grid");
    assert.deepEqual(await layerIdentity(), owners, "Orientation must preserve both editable layer and image identities");
  };
  await check(fixture.combined);

  const apply = async (label: string) => {
    const command = page.getByRole("treeitem", { name: label, exact: true }).filter({ visible: true }).first();
    if (!(await command.isVisible())) {
      const image = page.getByRole("tab", { name: "Image", exact: true })
        .or(page.getByRole("button", { name: "Image", exact: true })).filter({ visible: true }).first();
      await image.press("Enter");
    }
    await command.waitFor({ timeout: limit });
    await command.press("Enter");
  };
  const publish = async (action: () => Promise<unknown>) => {
    const previous = await layerJson();
    await action();
    const change = await page.waitForFunction(({ surface, previous }) => {
      return [...document.querySelectorAll(surface)].some(node => node.getClientRects().length > 0 && node.getAttribute("data-layers-json") !== previous);
    }, { surface, previous }, { timeout: limit });
    await change.dispose();
  };
  for (const { label, pixels } of fixture.cases) {
    await publish(() => apply(label));
    await check(pixels);
    await publish(() => gate.menu(page, "Edit", "Undo"));
    await check(fixture.combined);
  }
  await publish(() => gate.menu(page, "Edit", "Redo"));
  await check(fixture.cases.at(-1)!.pixels);
}
