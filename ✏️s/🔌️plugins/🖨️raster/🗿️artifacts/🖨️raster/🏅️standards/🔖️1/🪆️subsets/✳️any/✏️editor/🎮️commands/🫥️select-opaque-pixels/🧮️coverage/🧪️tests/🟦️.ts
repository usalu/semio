/** 🧪️ Alpha to selection against the language-neutral fixture, and against the channels sharp extracts and multiplies. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import { opaqueCoverage, type OpaqueCase } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const rgba = (pixels: number[], width: number, height: number) => sharp(Buffer.from(pixels), { raw: { width, height, channels: 4 } });
const channel = async (image: sharp.Sharp, index: number): Promise<Buffer> => image.extractChannel(index).raw().toBuffer();

/** 🖼️ The mask placed over the layer's pixel grid by sharp: nearest scaling, then cut to the layer with black around it. */
const placed = async (row: OpaqueCase): Promise<Buffer> => {
  const mask = row.mask!;
  const [width, height] = [mask.width * mask.scale, mask.height * mask.scale];
  const scaled = await rgba(row.maskPixels!, mask.width, mask.height).resize(width, height, { kernel: "nearest" }).raw().toBuffer();
  const [left, top] = [(row.width - width) / 2 + mask.x, (row.height - height) / 2 + mask.y];
  const sheet = sharp({ create: { width: row.width, height: row.height, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 1 } } });
  const laid = await sheet.composite([{ input: scaled, raw: { width, height, channels: 4 }, left, top }]).raw().toBuffer();
  const grey = await channel(rgba([...laid], row.width, row.height), 0);
  return mask.invert ? Buffer.from(grey.map((value) => 255 - value)) : grey;
};

const library = async (row: OpaqueCase): Promise<number[]> => {
  if (row.target === "mask") {
    const grey = await channel(rgba(row.maskPixels!, row.width, row.height), 0);
    return [...grey].map((value) => (row.mask?.invert ? 255 - value : value));
  }
  const alpha = await channel(rgba(row.pixels!, row.width, row.height), 3);
  if (!row.mask) return [...alpha];
  const mask = await placed(row);
  return [...alpha].map((value, at) => Math.round((value * mask[at]!) / 255));
};

describe("select opaque pixels", () => {
  for (const row of fixture.cases as (OpaqueCase & { name: string; expected: number[] })[])
    test(row.name, async () => {
      expect(opaqueCoverage(row)).toEqual(row.expected);
      expect(row.expected).toEqual(await library(row));
    });
});
