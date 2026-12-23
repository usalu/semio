/** 🧪️ The magic eraser against libvips: the colour match by thresholds, the erasure by a `dest-out` composite; connectivity by
 * an independent union-find. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { eraseSimilar, similarSelection } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const { width, height } = fixture;
const pixels = Uint8Array.from(fixture.pixels.flat());
const raw = { width, height, channels: 4 as const };

async function oracleMatch(seed: number, tolerance: number): Promise<boolean[]> {
  const match = new Array<boolean>(width * height).fill(true);
  for (let channel = 0; channel < 4; channel++) {
    const value = pixels[seed * 4 + channel]!, extracted = await sharp(pixels, { raw }).extractChannel(channel).raw().toBuffer();
    const plane = () => sharp(extracted, { raw: { width, height, channels: 1 } }).toColourspace("b-w");
    const low = value - tolerance, high = value + tolerance + 1;
    const atLeast = low > 0 ? await plane().threshold(low).raw().toBuffer() : null;
    const above = high < 256 ? await plane().threshold(high).raw().toBuffer() : null;
    match.forEach((keep, index) => { match[index] = keep && (!atLeast || atLeast[index] === 255) && (!above || above[index] === 0); });
  }
  return match;
}

function connected(match: readonly boolean[], seed: number): boolean[] {
  const parent = match.map((_, index) => index);
  const find = (index: number): number => parent[index] === index ? index : (parent[index] = find(parent[index]!));
  match.forEach((keep, index) => {
    if (!keep) return;
    if (index % width > 0 && match[index - 1]) parent[find(index)] = find(index - 1);
    if (index >= width && match[index - width]) parent[find(index)] = find(index - width);
  });
  return match.map((keep, index) => keep && find(index) === find(seed));
}

test("the magic eraser takes and erases the similar pixels of the shared cases, matching libvips", async () => {
  for (const item of fixture.cases) {
    const selection = "selection" in item ? Uint8Array.from(item.selection as number[]) : undefined;
    const coverage = await similarSelection({ width, height, pixels }, item.seed[0]!, item.seed[1]!, item.tolerance, item.contiguous, { selection });
    expect([...coverage]).toEqual(item.coverage);
    const erased = eraseSimilar({ width, height, pixels }, coverage, item.mask);
    expect([...erased.pixels]).toEqual(item.expected.flat());

    const seed = item.seed[1]! * width + item.seed[0]!;
    let match = await oracleMatch(seed, item.tolerance);
    if (selection) match = match.map((keep, index) => keep && selection[index] !== 0);
    if (item.contiguous) match = connected(match, seed);
    expect({ name: item.name, taken: [...coverage].map((value) => value > 0) }).toEqual({ name: item.name, taken: match });
    const stencil = Uint8Array.from([...coverage].flatMap((value) => [0, 0, 0, value]));
    const oracle = await sharp(pixels, { raw }).composite([{ input: Buffer.from(stencil), raw, blend: "dest-out" }]).raw().toBuffer();
    for (let index = 0; index < coverage.length; index++) expect(Math.abs(oracle[index * 4 + 3]! - erased.pixels[index * 4 + 3]!)).toBeLessThanOrEqual(1);
  }
});
