import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import fixture from "../sparse-thumbnail.json" with { type: "json" };
import { choose } from "./raster-archive-gate.ts";
import { artifactLayer } from "../🔬️raster-check-driver.ts";

type Gate = { emptyExample(page: Page): Promise<void>; waitForImport(page: Page, existing: string[]): Promise<void> };
type Layer = { id: string; imageKey?: string };

const surface = '[data-surface-id$=":raster-composite"]';
const prefix = "data:image/png;base64,";
const timeout = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

/** 🖼️ Verifies the actual layer-row icons with an independent PNG decoder. */
export async function verifyRasterSparseThumbnailV1(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const stack = async (): Promise<Layer[]> => JSON.parse(await page.locator(surface).first().getAttribute("data-layers-json") ?? "[]");
  const readThumbnail = async (layerId: string) => {
    const layer = page.locator(`[role="treeitem"][data-ui-node-key=${JSON.stringify(layerId)}]`);
    const { row: mounted } = await artifactLayer(page, layer, "Artifact", timeout);
    const thumbnail = mounted.locator('img[data-icon-kind="image"]');
    await thumbnail.waitFor({ timeout });
    return thumbnail.getAttribute("src");
  };
  const requireThumbnail = async (url: string | null | undefined, expected: (typeof fixture.cases)[number]) => {
    assert.ok(url?.startsWith(prefix), "The exact row must carry its RGBA thumbnail");
    const png = Buffer.from(url.slice(prefix.length), "base64");
    const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.deepEqual([info.width, info.height, info.channels], [fixture.side, fixture.side, 4]);
    const cells = [];
    for (let at = 0; at < data.length; at += 4) {
      if (data[at + 3] !== 0) cells.push({
        x: at / 4 % fixture.side,
        y: Math.floor(at / (4 * fixture.side)),
        rgba: Array.from(data.subarray(at, at + 4)),
      });
    }
    assert.deepEqual(cells, expected.cells, expected.id);
  };
  const imported: { layerId: string; expected: (typeof fixture.cases)[number] }[] = [];
  const ids = ["top-left-single", "bottom-right-single", "transparent-colour-is-empty"];
  for (const id of ids) {
    const row = fixture.cases.find(entry => entry.id === id);
    assert.ok(row);
    const before = (await stack()).flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
    const rgba = Buffer.alloc(row.width * row.height * 4);
    for (const { x, y, rgba: pixel } of row.pixels ?? []) rgba.set(pixel, (y * row.width + x) * 4);
    const buffer = await sharp(rgba, { raw: { width: row.width, height: row.height, channels: 4 } }).png().toBuffer();
    await choose(page, "Import Image", { name: id + ".png", mimeType: "image/png", buffer });
    await gate.waitForImport(page, before);
    const added = (await stack()).filter(layer => layer.imageKey && !before.includes(layer.imageKey));
    assert.equal(added.length, 1, "One fixture thumbnail layer must be imported");
    const layerId = added[0]!.id;
    await requireThumbnail(await readThumbnail(layerId), row);
    imported.push({ layerId, expected: row });
  }
  const witness = await page.waitForFunction(({ layerIds, prefix }) => {
    const rows = [...document.querySelectorAll('[role="treeitem"][data-ui-node-key]')].filter(row => row.getClientRects().length);
    const sources = layerIds.map(id => {
      const match = rows.filter(row => row.getAttribute("data-ui-node-key") === id);
      const image = match.length === 1 ? match[0]!.querySelector('img[data-icon-kind="image"]') : null;
      return image?.getClientRects().length && getComputedStyle(image).visibility === "visible" ? image.getAttribute("src") : undefined;
    });
    return sources.every(source => source?.startsWith(prefix)) ? sources : false;
  }, { layerIds: imported.map(entry => entry.layerId), prefix }, { timeout });
  const sources = await witness.jsonValue();
  await witness.dispose();
  assert.ok(Array.isArray(sources), "All exact visible rows must retain their thumbnails together");
  for (const [index, entry] of imported.entries()) await requireThumbnail(sources[index], entry.expected);
}
