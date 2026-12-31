/** 🧪️ The shared thumbnail fixture against the TypeScript twin, with sharp decoding every URL and resizing the same images itself. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import { sampleThumbnailV1, THUMBNAIL_SIDE, thumbnailDataUrlV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const sourceOf = (entry: (typeof fixture.cases)[number]) => ({
  rgba: Uint8Array.from(entry.rows.flatMap((row) => [...row].flatMap((letter) => entry.colors[parseInt(letter, 36)]!))),
  width: entry.rows[0]!.length,
  height: entry.rows.length,
});

const decoded = async (url: string) => {
  const { data, info } = await sharp(Buffer.from(url.slice(url.indexOf(",") + 1), "base64")).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  expect([info.width, info.height, info.channels]).toEqual([THUMBNAIL_SIDE, THUMBNAIL_SIDE, 4]);
  return [...data];
};

const visible = (pixels: number[]) => pixels.map((value, at) => (pixels[at | 3] === 0 ? 0 : value));

describe("row thumbnail", () => {
  test.each(fixture.cases)("$name: renders the shared URL, which fits one UiText", async (entry) => {
    const { rgba, width, height } = sourceOf(entry);
    const cells = sampleThumbnailV1(rgba, width, height)!;
    const url = thumbnailDataUrlV1(cells);
    expect(url).toBe(entry.url);
    expect(new TextEncoder().encode(url).length).toBeLessThanOrEqual(512);
    if (entry.exact) expect(visible(await decoded(url))).toEqual(cells.flat());
    else expect(new Set((await decoded(url)).join(",").match(/(\d+,){3}\d+/g)).size).toBeLessThanOrEqual(16);
  });

  test.each(fixture.cases.filter((entry) => entry.exact && !entry.name.startsWith("a checkerboard")))("$name: matches sharp's own resize", async (entry) => {
    const { rgba, width, height } = sourceOf(entry);
    const resized = await sharp(rgba, { raw: { width, height, channels: 4 } })
      .resize(THUMBNAIL_SIDE, THUMBNAIL_SIDE, { fit: "contain", kernel: "nearest", background: { r: 0, g: 0, b: 0, alpha: 0 } })
      .raw()
      .toBuffer();
    expect(visible(await decoded(entry.url))).toEqual(visible([...resized]));
  });

  test("the average of a checkerboard is sharp's mean of the image", async () => {
    const entry = fixture.cases.find((candidate) => candidate.name.startsWith("a checkerboard"))!;
    const { rgba, width, height } = sourceOf(entry);
    const { channels } = await sharp(rgba, { raw: { width, height, channels: 4 } }).stats();
    expect((await decoded(entry.url)).slice(0, 4)).toEqual(channels.map((channel) => Math.round(channel.mean)));
  });

  test("quantizes a many-colored image close to the original", async () => {
    const entry = fixture.cases.at(-1)!;
    const { rgba } = sourceOf(entry);
    const pixels = await decoded(entry.url);
    const error = pixels.reduce((sum, value, at) => sum + Math.abs(value - rgba[at]!), 0) / pixels.length;
    expect(error).toBeLessThan(32);
  });

  test("preserves occupancy through a many-color palette", async () => {
    const { visibleCells, alpha, multipliers, background } = fixture.occupancy;
    const cells = Array.from({ length: THUMBNAIL_SIDE ** 2 }, (_, i) => i < visibleCells
      ? [i * multipliers[0]!, i * multipliers[1]!, i * multipliers[2]!, alpha] as const
      : background as [number, number, number, number]);
    const pixels = await decoded(thumbnailDataUrlV1(cells));
    expect(cells.every((cell, i) => (pixels[i * 4 + 3]! !== 0) === (cell[3] !== 0))).toBe(true);
  });

  test("refuses an empty or short image", () => {
    expect(sampleThumbnailV1(new Uint8Array(3), 1, 1)).toBeUndefined();
    expect(sampleThumbnailV1(new Uint8Array(), 0, 4)).toBeUndefined();
  });
});
