import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { crc32 } from "node:zlib";
import type { Page } from "playwright";
import sharp from "sharp";
import fixture from "./raster-byte-limit-resize.json" with { type: "json" };

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = {
  emptyExample(page: Page): Promise<void>;
  exportPixels(page: Page): Promise<Pixels>;
  imageKeys(page: Page): Promise<string[]>;
  waitForImport(page: Page, existing: string[]): Promise<void>;
};

const bootLimit = 180_000;

/** 🧱️ Builds a small PNG whose valid ancillary chunk makes its encoded file exceed the chooser byte ceiling. */
export async function makeRasterByteLimitPngV1(): Promise<Buffer> {
  const [r, g, b] = fixture.rgba;
  const png = await sharp({ create: { width: fixture.inputSide, height: fixture.inputSide, channels: 3, background: { r: r!, g: g!, b: b! } } }).png().toBuffer();
  const afterHeader = 8 + 12 + png.readUInt32BE(8);
  const bytes = Buffer.alloc(fixture.fileBytes);
  const dataLength = bytes.length - png.length - 12;
  png.copy(bytes, 0, 0, afterHeader);
  bytes.writeUInt32BE(dataLength, afterHeader);
  bytes.write("raSt", afterHeader + 4, "ascii");
  const checksumAt = afterHeader + 8 + dataLength;
  bytes.writeUInt32BE(crc32(bytes.subarray(afterHeader + 4, checksumAt)), checksumAt);
  png.copy(bytes, checksumAt + 4, afterHeader);
  return bytes;
}

/** 🖼️ Verifies the resize offer through the native picker and compares every exported pixel. */
export async function verifyRasterByteLimitResizeChooser(page: Page, gate: Gate): Promise<void> {
  const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));
  await mkdir(generated, { recursive: true });
  const held = await mkdtemp(join(generated, "resize-"));
  try {
    const file = join(held, fixture.name);
    await writeFile(file, await makeRasterByteLimitPngV1());
    await gate.emptyExample(page);
    const previous = await gate.imageKeys(page);
    const menu = page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
    if (await menu.getAttribute("aria-expanded") !== "true") await menu.click();
    const [chooser] = await Promise.all([
      page.waitForEvent("filechooser", { timeout: bootLimit }),
      page.getByRole("menu").getByRole("menuitem", { name: /Import Image/u }).click(),
    ]);
    await chooser.setFiles(file);
    const notice = page.locator('[data-notice-code="shell.documentTransfer.picture-too-large"]').first();
    await notice.waitFor({ state: "visible", timeout: bootLimit });
    assert.match(String(await notice.textContent()), /64 × 64 pixels/u);
    assert.deepEqual(await gate.imageKeys(page), previous);
    const side = fixture.outputSide;
    await notice.getByRole("button", { name: `Import at ${side} × ${side}`, exact: true }).click();
    await gate.waitForImport(page, previous);
    assert.equal((await gate.imageKeys(page)).length, previous.length + 1);
    const actual = await gate.exportPixels(page);
    assert.deepEqual([actual.info.width, actual.info.height, actual.info.channels], [512, 512, 4]);
    const expected = Buffer.alloc(actual.data.length);
    const start = (512 - side) / 2;
    for (let y = start; y < start + side; y++) {
      expected.fill(Buffer.from(fixture.rgba), (y * 512 + start) * 4, (y * 512 + start + side) * 4);
    }
    assert.ok(actual.data.equals(expected), "The scaled layer must occupy exactly the offered extent and preserve its pixels");
  } finally { await rm(held, { recursive: true, force: true }); }
}
