/** 🧪️ The eyedropper window against its fixture and against `sharp`, which extracts the same window, flattens it over
 * black (premultiplying) and takes the channel means. */
import { expect, test } from "bun:test";
import sharp from "sharp";

import { windowAverage } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const images = fixture.images as Record<string, { width: number; height: number; pixels: number[] }>;

test("every window averages as the fixture states", () => {
  for (const { image, x, y, size, expected } of fixture.cases) {
    const { width, height, pixels } = images[image]!;
    expect(windowAverage(pixels, width, height, x, y, size)).toEqual(expected as [number, number, number, number] | null);
  }
});

test("sharp finds the same means", async () => {
  for (const { image, x, y, size, expected } of fixture.cases) {
    if (!expected || size === 1 || expected[3] === 0) continue;
    const { width, height, pixels } = images[image]!;
    const reach = Math.floor(size / 2), left = Math.max(0, Math.floor(x) - reach), top = Math.max(0, Math.floor(y) - reach);
    const area = { left, top, width: Math.min(width, Math.floor(x) + reach + 1) - left, height: Math.min(height, Math.floor(y) + reach + 1) - top };
    const window = await sharp(Buffer.from(pixels), { raw: { width, height, channels: 4 } }).extract(area).raw().toBuffer();
    const raw = { raw: { width: area.width, height: area.height, channels: 4 as const } };
    const alpha = (await sharp(window, raw).stats()).channels[3]!.mean;
    const flat = await sharp(window, raw).flatten({ background: "#000000" }).raw().toBuffer({ resolveWithObject: true });
    const means = (await sharp(flat.data, { raw: { width: area.width, height: area.height, channels: flat.info.channels } }).stats()).channels;
    expect(Math.abs(alpha - expected[3]!)).toBeLessThanOrEqual(0.5);
    for (let channel = 0; channel < 3; channel++) expect(Math.abs((means[channel]!.mean * 255) / alpha - expected[channel]!)).toBeLessThanOrEqual(2);
  }
});
