import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { deflateSync } from "node:zlib";
import type { Page } from "playwright";
import sharp from "sharp";
import rawPsd from "../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/rgb8-raw-layers.json" with { type: "json" };
import packBitsPsb from "../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/psb-rgb8-rle.json" with { type: "json" };

type PixelExport = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = {
  emptyExample(page: Page): Promise<void>;
  exportPixels(page: Page): Promise<PixelExport>;
  waitForImport(page: Page, existing: string[]): Promise<void>;
  menu(page: Page, group: string, label: string): Promise<unknown>;
};

const composite = '[data-surface-id$=":raster-composite"]';
const limit = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);
const canvas = { width: 512, height: 512, channels: 4 } as const;

const fixtures = {
  psd: { name: "rgb8-raw-layers", extension: "psd", compression: 0, pixels: rawPsd },
  psb: { name: "psb-rgb8-rle", extension: "psb", compression: 1, pixels: packBitsPsb },
  zip: { name: "rgb8-zip", extension: "psd", compression: 2, pixels: rawPsd },
  prediction: { name: "rgb8-zip-prediction", extension: "psb", compression: 3, pixels: rawPsd },
} as const;

/** 🧬️ Builds the neutral RGB8 ZIP fixtures with the host's independent zlib encoder. */
export function rasterPsdZipFixtureV1(kind: "zip" | "prediction"): Buffer {
  const { pixels: { width, height, composite: planes }, extension, compression } = fixtures[kind];
  const version = extension === "psd" ? 1 : 2;
  const header = Buffer.alloc(version === 1 ? 40 : 44);
  header.write("8BPS", 0);
  header.writeUInt16BE(version, 4);
  header.writeUInt16BE(planes.length, 12);
  header.writeUInt32BE(height, 14);
  header.writeUInt32BE(width, 18);
  header.writeUInt16BE(8, 22);
  header.writeUInt16BE(3, 24);
  header.writeUInt16BE(compression, header.length - 2);
  const bytes = planes.map(plane => Buffer.from(plane, "hex"));
  if (compression === 3) {
    for (const plane of bytes) {
      for (let y = 0; y < height; y++) {
        const start = y * width;
        for (let x = width - 1; x > 0; x--) {
          plane[start + x] = (plane[start + x]! - plane[start + x - 1]!) & 255;
        }
      }
    }
  }
  return Buffer.concat([header, deflateSync(Buffer.concat(bytes))]);
}

/** 🧻️ Produces a composite-only input while preserving the original PSD or PSB encoding. */
export async function rasterPsdFlatFixtureV1(format: "psd" | "psb"): Promise<Buffer> {
  const { name, extension, compression } = fixtures[format];
  const file = await readFile(new URL("../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/" + name + "." + extension, import.meta.url));
  let section = 26;
  for (let index = 0; index < 2; index++) section += 4 + file.readUInt32BE(section);
  const bytes = extension === "psd" ? 4 : 8;
  const length = extension === "psd" ? file.readUInt32BE(section) : Number(file.readBigUInt64BE(section));
  const merged = section + bytes + length;
  assert.equal(file.readUInt16BE(merged), compression);
  return Buffer.concat([file.subarray(0, section), Buffer.alloc(bytes), file.subarray(merged)]);
}

export async function rasterPsdFixturePixelsV1(format: keyof typeof fixtures = "psd") {
  const { width, height, composite: stored } = fixtures[format].pixels;
  const [red, green, blue] = stored.map(channel => Buffer.from(channel, "hex"));
  assert.ok(red && green && blue && stored.length === 3);
  assert.deepEqual([red.length, green.length, blue.length], [width * height, width * height, width * height]);
  const image = Buffer.alloc(width * height * 4, 255);
  for (let i = 0; i < width * height; i++) {
    image[i * 4] = red[i]!;
    image[i * 4 + 1] = green[i]!;
    image[i * 4 + 2] = blue[i]!;
  }
  return sharp(Buffer.alloc(canvas.width * canvas.height * canvas.channels), { raw: canvas })
    .composite([{ input: image, raw: { width, height, channels: 4 }, gravity: "centre" }]).raw().toBuffer();
}

/** 🥞️ Drives the ordinary browser file chooser for the advertised Photoshop format. */
export async function chooseRasterPsdV1(page: Page, name: string, bytes: Buffer, extension: "psd" | "psb"): Promise<void> {
  const file = page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
  if (await file.getAttribute("aria-expanded") !== "true") await file.click();
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser", { timeout: limit }),
    page.getByRole("menu").getByRole("menuitem", { name: /Import Image/u }).click(),
  ]);
  const accept = (await chooser.element().getAttribute("accept") ?? "").split(",").map(value => value.trim());
  assert.ok(accept.includes("." + extension), "The ordinary picker must advertise " + extension.toUpperCase());
  await chooser.setFiles({ name, mimeType: "application/octet-stream", buffer: bytes });
}

/** 🥞️ Checks the explicitly flattened PSD import through the native picker and exact history. */
export async function verifyRasterPsdFlattenedV1(page: Page, gate: Gate, format: keyof typeof fixtures = "psd"): Promise<void> {
  const { name, extension } = fixtures[format];
  const filename = name + "." + extension;
  const data = format === "zip" || format === "prediction"
    ? rasterPsdZipFixtureV1(format)
    : await rasterPsdFlatFixtureV1(format);
  const reference = await rasterPsdFixturePixelsV1(format);
  await gate.emptyExample(page);
  const surface = page.locator(composite).first();
  const keys = async () => (JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[])
    .flatMap(row => row.imageKey ? [row.imageKey] : []);
  const checkPixels = async (expected: Buffer) => {
    const actual = await gate.exportPixels(page);
    assert.deepEqual([actual.info.width, actual.info.height, actual.info.channels], [canvas.width, canvas.height, canvas.channels]);
    assert.deepEqual(actual.data, expected);
  };
  const previous = await keys();
  const before = await gate.exportPixels(page);
  await chooseRasterPsdV1(page, filename, data, extension);
  await gate.waitForImport(page, previous);
  const imported = await keys();
  assert.equal(imported.length, previous.length + 1);
  await checkPixels(reference);

  await chooseRasterPsdV1(page, "truncated-" + filename, data.subarray(0, -1), extension);
  await page.locator('[data-notice-code="raster.import.psd-invalid"]').waitFor({ timeout: limit });
  assert.deepEqual(await keys(), imported);
  await checkPixels(reference);

  await gate.menu(page, "Edit", "Undo");
  const restored = await page.waitForFunction(({ selector, keys }) => {
    const rows = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "null") as { imageKey?: string }[] | null;
    const found = rows?.flatMap(row => row.imageKey ? [row.imageKey] : []);
    return found?.length === keys.length && found.every((value, index) => keys[index] === value);
  }, { selector: composite, keys: previous }, { timeout: limit });
  await restored.dispose();
  await checkPixels(before.data);
  await gate.menu(page, "Edit", "Redo");
  await gate.waitForImport(page, previous);
  assert.deepEqual(await keys(), imported);
  await checkPixels(reference);
}
