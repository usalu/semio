/** 🧪️ The tile format fixture against an independent encoder: `sharp` cuts the tiles, `@noble/hashes` addresses them and
 * `node:zlib` produces the deflated form. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import sharp from "sharp";

import { EditJob, EncodeJob, ReadJob, TileError, unwrapBlob, type TileRect, type TiledImageRefV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import large from "./🧫️fixtures/🌅large.json";

test("files and reconstructs pixels above the editor pixel cap", async () => {
  expect(large.width * large.height).toBeGreaterThan(4_194_304);
  const image = sharp({ create: { width: large.width, height: large.height, channels: 4, background: { r: large.red, g: large.green, b: large.blue, alpha: large.alpha / 255 } } });
  const patches = await Promise.all(large.patches.map(async patch => ({
    input: await sharp({ create: { width: patch.width, height: patch.height, channels: 4, background: { r: patch.red, g: patch.green, b: patch.blue, alpha: 1 } } }).png().toBuffer(),
    left: patch.left,
    top: patch.top,
  })));
  const expected = await image.composite(patches).raw().toBuffer();
  const blobs = new Map<string, Uint8Array>();
  const job = new EncodeJob(large.width, large.height);
  while (!job.result) job.step(expected, blobs, 64);
  const output = new Uint8Array(expected.length);
  const read = new ReadJob(job.result, { x: 0, y: 0, width: large.width, height: large.height });
  while (!read.progress.done) read.step(output, blobs, 64);
  expect(Buffer.from(output).equals(expected)).toBe(true);
}, 120_000);

type Fill = TileRect & { color?: number[]; seed?: number };
type Picture = { width: number; height: number; background: number[]; fills: Fill[] };

const noise = (seed: number, length: number) => {
  let state = seed >>> 0;
  return Uint8Array.from({ length }, () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 24);
};
const samples = (fill: Fill) => (fill.seed === undefined ? Uint8Array.from({ length: fill.width * fill.height * 4 }, (_, at) => fill.color![at % 4]!) : noise(fill.seed, fill.width * fill.height * 4));
const write = (pixels: Buffer, width: number, rect: TileRect, bytes: Uint8Array) => {
  for (let row = 0; row < rect.height; row++) pixels.set(bytes.subarray(row * rect.width * 4, (row + 1) * rect.width * 4), ((rect.y + row) * width + rect.x) * 4);
};
const render = (picture: Picture) => {
  const pixels = Buffer.alloc(picture.width * picture.height * 4, Uint8Array.from(picture.background));
  for (const fill of picture.fills) write(pixels, picture.width, fill, samples(fill));
  return pixels;
};
const cut = (pixels: Buffer, width: number, height: number, rect: TileRect) => sharp(pixels, { raw: { width, height, channels: 4 }, limitInputPixels: false }).extract({ left: rect.x, top: rect.y, width: rect.width, height: rect.height }).raw().toBuffer();
const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const word = (value: number) => {
  const bytes = Buffer.alloc(4);
  bytes.writeUInt32LE(value);
  return bytes;
};

const oracle = async (pixels: Buffer, width: number, height: number) => {
  const blobs = new Set<string>();
  const file = (bytes: Buffer) => {
    const hash = blake3(bytes);
    blobs.add(hex(hash));
    return Buffer.concat([Buffer.from([2]), hash]);
  };
  const flat = (entry: Buffer) => entry[0] !== 2;
  const roots: Buffer[] = [];
  for (let top = 0; top < height; top += 2048)
    for (let left = 0; left < width; left += 2048) {
      const entries: Buffer[] = [];
      for (let y = top; y < Math.min(height, top + 2048); y += 128)
        for (let x = left; x < Math.min(width, left + 2048); x += 128) {
          const tile = await cut(pixels, width, height, { x, y, width: Math.min(128, width - x), height: Math.min(128, height - y) });
          const first = tile.subarray(0, 4);
          const single = tile.equals(Buffer.alloc(tile.length, first));
          entries.push(!single ? file(tile) : first.every(channel => channel === 0) ? Buffer.from([0]) : Buffer.concat([Buffer.from([1]), first]));
        }
      roots.push(flat(entries[0]!) && entries.every(entry => entry.equals(entries[0]!)) ? entries[0]! : file(Buffer.concat([Buffer.from("SMTN\x01", "latin1"), ...entries])));
    }
  const root = Buffer.concat([Buffer.from("SMTR\x01", "latin1"), word(width), word(height), Buffer.from([1]), ...roots]);
  return { root: hex(blake3(root)), blobs: blobs.size + 1 };
};

const encode = (pixels: Uint8Array, width: number, height: number, blobs: Map<string, Uint8Array>, units = Number.MAX_SAFE_INTEGER): TiledImageRefV1 => {
  const job = new EncodeJob(width, height);
  while (!job.result) job.step(pixels, blobs, units);
  expect(job.progress.completed).toBe(job.progress.total);
  return job.result;
};
const read = (base: TiledImageRefV1, rect: TileRect, blobs: Map<string, Uint8Array>, units = Number.MAX_SAFE_INTEGER) => {
  const job = new ReadJob(base, rect), output = new Uint8Array(rect.width * rect.height * 4);
  while (!job.progress.done) job.step(output, blobs, units);
  expect(job.progress.completed).toBe(job.progress.total);
  return Buffer.from(output);
};

for (const picture of fixture.images)
  test(`encodes and reads ${picture.name}`, async () => {
    const pixels = render(picture as Picture), blobs = new Map<string, Uint8Array>();
    const base = encode(pixels, picture.width, picture.height, blobs, 3);
    expect(base.root).toBe(picture.root);
    expect(blobs.size).toBe(picture.blobs);
    expect([...blobs.values()].reduce((sum, bytes) => sum + bytes.length, 0)).toBe(picture.blobBytes);
    expect(Math.max(...[...blobs.values()].map(bytes => bytes.length))).toBeLessThanOrEqual(65_536);
    expect(await oracle(pixels, picture.width, picture.height)).toEqual({ root: picture.root, blobs: picture.blobs });
    expect(read(base, { x: 0, y: 0, width: picture.width, height: picture.height }, blobs, 5).equals(pixels)).toBe(true);
  });

test("a random edit sequence ends every step at the root of the same pixels encoded fresh", async () => {
  const { width, height } = fixture.edits, pixels = render(fixture.edits as Picture), blobs = new Map<string, Uint8Array>();
  let base = encode(pixels, width, height, blobs);
  expect(base.root).toBe(fixture.edits.root);
  for (const step of fixture.edits.steps as (Fill & { root: string })[]) {
    const bytes = samples(step), before = blobs.size, job = new EditJob(base, step);
    while (!job.result) job.step(bytes, blobs, 1);
    expect(job.progress.completed).toBe(job.progress.total);
    write(pixels, width, step, bytes);
    base = job.result;
    expect(base.root).toBe(step.root);
    const span = (from: number, length: number, side: number) => Math.ceil((from + length) / side) - Math.floor(from / side);
    const written = (side: number) => span(step.x, step.width, side) * span(step.y, step.height, side);
    expect(blobs.size - before).toBeLessThanOrEqual(written(128) + written(2048) + 1);
    expect(encode(pixels, width, height, new Map()).root).toBe(step.root);
    expect((await oracle(pixels, width, height)).root).toBe(step.root);
    expect(read(base, step, blobs).equals(Buffer.from(bytes))).toBe(true);
  }
});

test("a step that lacks a blob can be repeated once the blob is there", () => {
  const pixels = render(fixture.edits as Picture), blobs = new Map<string, Uint8Array>();
  const base = encode(pixels, fixture.edits.width, fixture.edits.height, blobs);
  const rect = { x: 100, y: 100, width: 40, height: 40 }, bytes = noise(9, 40 * 40 * 4);
  const complete = new EditJob(base, rect);
  complete.step(bytes, new Map(blobs), Number.MAX_SAFE_INTEGER);
  const held = new Map<string, Uint8Array>(), job = new EditJob(base, rect);
  let fetched = 0;
  while (!job.result) {
    try {
      job.step(bytes, held, 1);
    } catch (error) {
      if (!(error instanceof TileError) || error.refusal !== "missing-blob") throw error;
      held.set(error.hash!, blobs.get(error.hash!)!);
      fetched++;
    }
  }
  expect(fetched).toBeGreaterThan(1);
  expect(job.result.root).toBe(complete.result!.root);
});

test("reads the deflated form and refuses bytes that do not match their address", () => {
  const tile = render({ width: 128, height: 128, background: fixture.deflated.background, fills: [fixture.deflated.fill] });
  const stored = Buffer.from(fixture.deflated.stored, "hex");
  expect(Buffer.from(unwrapBlob("deflate", stored, fixture.deflated.hash)).equals(tile)).toBe(true);
  expect(Buffer.from(unwrapBlob("raw", tile, fixture.deflated.hash)).equals(tile)).toBe(true);
  expect(() => unwrapBlob("raw", tile.subarray(4), fixture.deflated.hash)).toThrow("corrupt-blob");
  expect(() => unwrapBlob("raw", new Uint8Array(65_537), fixture.deflated.hash)).toThrow("corrupt-blob");
});

test("refuses a tree that is not canonical and requests outside the image", () => {
  const blobs = new Map<string, Uint8Array>();
  const file = (bytes: Buffer) => {
    const hash = hex(blake3(bytes));
    blobs.set(hash, bytes);
    return hash;
  };
  const node = file(Buffer.from("SMTN\x01\x00", "latin1"));
  const root = file(Buffer.concat([Buffer.from("SMTR\x01", "latin1"), word(8), word(8), Buffer.from([1, 2]), Buffer.from(node, "hex")]));
  const base = { width: 8, height: 8, root };
  expect(() => read(base, { x: 0, y: 0, width: 8, height: 8 }, blobs)).toThrow("malformed");
  expect(() => new ReadJob(base, { x: 1, y: 0, width: 8, height: 8 })).toThrow("region");
  expect(() => new EncodeJob(16_385, 1)).toThrow("extent");
  expect(() => new EncodeJob(16_384, 16_384)).toThrow("extent");
});

test("times one dab in a 4000 by 4000 image", () => {
  const side = 4000, pixels = noise(11, side * side * 4), blobs = new Map<string, Uint8Array>();
  let started = performance.now();
  let base = encode(pixels, side, side, blobs);
  const encodeMs = performance.now() - started;
  const bytes = samples({ x: 0, y: 0, width: 24, height: 24, color: [255, 0, 0, 255] });
  const dabs = 20;
  let longest = 0;
  started = performance.now();
  for (let dab = 0; dab < dabs; dab++) {
    const job = new EditJob(base, { x: 128 * (dab + 2) - 12, y: 128 * (dab + 3) - 12, width: 24, height: 24 });
    while (!job.result) {
      const before = performance.now();
      job.step(bytes, blobs, 1);
      longest = Math.max(longest, performance.now() - before);
    }
    base = job.result;
  }
  console.log(`TIMING tiles 4000x4000 encode_ms=${encodeMs.toFixed(0)} dab_mean_ms=${((performance.now() - started) / dabs).toFixed(2)} longest_step_ms=${longest.toFixed(2)}`);
}, 120_000);
