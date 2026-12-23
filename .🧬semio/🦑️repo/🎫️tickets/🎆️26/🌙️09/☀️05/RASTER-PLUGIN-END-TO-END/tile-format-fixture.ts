/** Writes the tile format fixture: `bun tile-format-fixture.ts`. The roots come from the implementation; the fixture test
 * recomputes them with `@noble/hashes` and `sharp`. */
import { writeFileSync } from "node:fs";
import { deflateRawSync } from "node:zlib";
import { blake3 } from "@noble/hashes/blake3.js";

import { EditJob, EncodeJob, type TileRect } from "../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";

type Fill = TileRect & ({ color: number[] } | { seed: number });
type Picture = { name: string; width: number; height: number; background: number[]; fills: Fill[] };

const noise = (seed: number, length: number) => {
  let state = seed >>> 0;
  return Uint8Array.from({ length }, () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 24);
};
const samples = (fill: Fill) => ("seed" in fill ? noise(fill.seed, fill.width * fill.height * 4) : Uint8Array.from({ length: fill.width * fill.height * 4 }, (_, at) => fill.color[at % 4]!));
const render = (picture: Picture) => {
  const pixels = new Uint8Array(picture.width * picture.height * 4);
  for (let at = 0; at < pixels.length; at += 4) pixels.set(picture.background, at);
  for (const fill of picture.fills) {
    const bytes = samples(fill);
    for (let row = 0; row < fill.height; row++) pixels.set(bytes.subarray(row * fill.width * 4, (row + 1) * fill.width * 4), ((fill.y + row) * picture.width + fill.x) * 4);
  }
  return pixels;
};
const encode = (picture: Picture, blobs: Map<string, Uint8Array>) => {
  const job = new EncodeJob(picture.width, picture.height);
  job.step(render(picture), blobs, Number.MAX_SAFE_INTEGER);
  return job.result!;
};

const clear = [0, 0, 0, 0], ink = [20, 40, 60, 255];
const pictures: Picture[] = [
  { name: "one pixel", width: 1, height: 1, background: ink, fills: [] },
  { name: "one transparent pixel", width: 1, height: 1, background: clear, fills: [] },
  { name: "fully transparent", width: 4096, height: 4096, background: clear, fills: [] },
  { name: "transparent with colour is uniform, not empty", width: 200, height: 150, background: [9, 9, 9, 0], fills: [] },
  { name: "uniform over two blocks", width: 2049, height: 130, background: ink, fills: [] },
  { name: "odd sides", width: 127, height: 129, background: ink, fills: [{ x: 3, y: 100, width: 11, height: 29, seed: 1 }] },
  { name: "one row", width: 300, height: 1, background: clear, fills: [{ x: 128, y: 0, width: 5, height: 1, color: ink }] },
  { name: "incompressible full tile", width: 128, height: 128, background: clear, fills: [{ x: 0, y: 0, width: 128, height: 128, seed: 2 }] },
  { name: "sparse over three blocks", width: 4200, height: 260, background: clear, fills: [{ x: 4150, y: 200, width: 50, height: 60, seed: 3 }, { x: 0, y: 0, width: 128, height: 128, color: ink }] },
];
const images = pictures.map(picture => {
  const blobs = new Map<string, Uint8Array>();
  const root = encode(picture, blobs).root;
  return { ...picture, root, blobs: blobs.size, blobBytes: [...blobs.values()].reduce((sum, bytes) => sum + bytes.length, 0) };
});

let state = 77;
const random = (bound: number) => ((state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 8) % bound;
const start: Picture = { name: "edited", width: 2200, height: 300, background: clear, fills: [{ x: 90, y: 90, width: 200, height: 100, seed: 4 }] };
const blobs = new Map<string, Uint8Array>();
let base = encode(start, blobs);
const initial = base.root;
const steps = Array.from({ length: 24 }, (_, index) => {
  const width = index === 5 ? 2200 : 1 + random(index % 6 === 0 ? 700 : 60), height = index === 5 ? 300 : 1 + random(index % 6 === 0 ? 250 : 60);
  const rect = { x: random(2200 - width + 1), y: random(300 - height + 1), width, height };
  const fill: Fill = index % 3 === 0 ? { ...rect, seed: 100 + index } : { ...rect, color: index === 5 || index % 7 === 0 ? clear : [random(256), random(256), random(256), 255] };
  const job = new EditJob(base, rect);
  job.step(samples(fill), blobs, Number.MAX_SAFE_INTEGER);
  base = job.result!;
  return { ...fill, root: base.root };
});

const tile = render({ name: "compressible", width: 128, height: 128, background: ink, fills: [{ x: 0, y: 0, width: 7, height: 7, seed: 5 }] });
const deflated = { fill: { x: 0, y: 0, width: 7, height: 7, seed: 5 }, background: ink, stored: Buffer.from(deflateRawSync(tile)).toString("hex"), hash: Buffer.from(blake3(tile)).toString("hex") };

writeFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🧱️tiles/🧪️tests/🧫️fixtures/🔣️.json", import.meta.url), `${JSON.stringify({ schema: "semio.pixels.tiles-fixture/v1", noise: "state = seed; per byte state = (state * 1664525 + 1013904223) mod 2^32, byte = state >> 24", images, edits: { ...start, root: initial, steps }, deflated }, null, 1)}\n`);
