/** 🧪️ The tile cover against its fixture and against `sharp`, which finds the touched tiles by painting the rectangles. */
import { expect, test } from "bun:test";
import sharp from "sharp";

import { coverTiles, type CoverRect } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const rect = ([x, y, width, height]: number[]): CoverRect => ({ x: x!, y: y!, width: width!, height: height! });

const oracle = async (rects: CoverRect[], width: number, height: number): Promise<CoverRect[]> => {
  const painted = Buffer.alloc(width * height);
  for (const area of rects)
    for (let y = area.y; y < Math.min(height, area.y + area.height); y++)
      for (let x = area.x; x < Math.min(width, area.x + area.width); x++) painted[y * width + x] = 255;
  const found: CoverRect[] = [];
  for (let y = 0; y < height; y += 128)
    for (let x = 0; x < width; x += 128) {
      const tile = { x, y, width: Math.min(128, width - x), height: Math.min(128, height - y) };
      const stats = await sharp(await sharp(painted, { raw: { width, height, channels: 1 } }).extract({ left: x, top: y, width: tile.width, height: tile.height }).png().toBuffer()).stats();
      if (stats.channels[0]!.max > 0) found.push(tile);
    }
  return found;
};

for (const [at, item] of fixture.cases.entries())
  test(`covers case ${at}`, async () => {
    const rects = item.rects.map(rect), expected = item.tiles.map(rect);
    expect(coverTiles(rects, item.width, item.height)).toEqual(expected);
    expect(await oracle(rects, item.width, item.height)).toEqual(expected);
  });
