import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import fixture from "../sparse-thumbnail.json" with { type: "json" };
import { choose } from "./raster-archive-gate.ts";

type Gate = { emptyExample(page: Page): Promise<void>; waitForImport(page: Page, existing: string[]): Promise<void> };
type Layer = { id: string; imageKey?: string };

const surface = '[data-surface-id$=":raster-composite"]';
const prefix = "data:image/png;base64,";
const timeout = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

/** 🖼️ Verifies the actual layer-row icons with an independent PNG decoder. */
export async function verifyRasterSparseThumbnailV1(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const stack = async (): Promise<Layer[]> => JSON.parse(await page.locator(surface).first().getAttribute("data-layers-json") ?? "[]");
  const artifact = page.getByRole("tab", { name: "Artifact", exact: true })
    .or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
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
    const layer = page.locator(`[role="treeitem"][id$=${JSON.stringify(added[0]!.id)}]`).filter({ visible: true });
    if (!(await layer.isVisible())) await artifact.press("Enter");
    await layer.waitFor({ timeout });
    const thumbnail = layer.locator('img[data-icon-kind="image"]');
    await thumbnail.waitFor({ timeout });
    const url = await thumbnail.getAttribute("src");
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
    assert.deepEqual(cells, row.cells, id);
  }
}
