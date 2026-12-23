/** 🖌️ `retouch-stroke` cases against the TypeScript kernel twin, the leaf schema and `sharp`. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import { pixelCases } from "../../🖌️pixels/🧪️tests/🧮️cases/🟦️.ts";
import { runRasterKernel, type RasterKernelIntent } from "../../🖌️pixels/🧮️kernel-job/🟦️.ts";

const { width, height, raw, applied, row, pixels, worst, selected, onlySelected, schemaAccepts, undoRestoresThrough } = pixelCases(fixture);

/** ✂️ `source` with its `width × height` window at `(left, top)` composited at `(atLeft, atTop)`. */
const moved = async (source: Uint8Array, left: number, top: number, windowWidth: number, windowHeight: number, atLeft: number, atTop: number) => {
  const input = await sharp(source, raw).extract({ left, top, width: windowWidth, height: windowHeight }).raw().toBuffer();
  return pixels(sharp(source, raw).composite([{ input, raw: { width: windowWidth, height: windowHeight, channels: 4 }, left: atLeft, top: atTop }]));
};
const linear = (source: Uint8Array, slope: number, offset: number) => pixels(sharp(source, raw).linear([slope, slope, slope, 1], [offset, offset, offset, 0]));

test("every case is what the kernel twin paints, without touching its source", () => {
  for (const { name } of applied) {
    const { source, expected, mutation } = row(name), before = source.slice();
    const { kind, offset, range } = mutation.retouch;
    const retouch = kind === "clone" || kind === "heal" ? { kind, offset } : kind === "smudge" ? { kind } : { kind, range };
    expect(runRasterKernel({ kind: "retouch", retouch, stroke: mutation.stroke } as RasterKernelIntent, width, height, source, selected(name)), name).toEqual(expected);
    expect(source).toEqual(before);
  }
});

test("a covering clone is sharp extract and composite, clipped by the selection", async () => {
  expect(row("clone").expected).toEqual(await moved(row("clone").source, 2, 0, width - 2, height - 1, 0, 1));
  const theirs = await moved(row("clone-selected").source, 2, 1, width - 2, height - 1, 0, 0);
  expect(row("clone-selected").expected).toEqual(onlySelected("clone-selected", theirs));
});

test("healing a flat half carries the sampled texture at the destination's mean tone", async () => {
  const { source, expected } = row("heal");
  const half = width / 2;
  const [left, right] = await Promise.all([0, half].map((from) => sharp(source, raw).extract({ left: from, top: 0, width: half, height }).raw().toBuffer()));
  const means = async (buffer: Buffer) => (await sharp(buffer, { raw: { width: half, height, channels: 4 } }).stats()).channels.slice(0, 3).map((channel) => channel.mean);
  const [sampled, destination] = await Promise.all([means(left!), means(right!)]);
  const shifts = destination.map((mean, channel) => Math.round(mean - sampled[channel]!));
  const toned = await sharp(left!, { raw: { width: half, height, channels: 4 } }).linear([1, 1, 1, 1], [...shifts, 0]).raw().toBuffer();
  const theirs = await pixels(sharp(source, raw).composite([{ input: toned, raw: { width: half, height, channels: 4 }, left: half, top: 0 }]));
  expect(worst(expected, theirs)).toBeLessThanOrEqual(1);
});

test("a full strength one dab smudge is sharp edge extension and extract", async () => {
  const { source, expected } = row("smudge");
  const extended = await sharp(source, raw).extend({ left: 4, extendWith: "copy" }).raw().toBuffer();
  const theirs = await pixels(sharp(extended, { raw: { width: width + 4, height, channels: 4 } }).extract({ left: 0, top: 0, width, height }));
  expect(expected).toEqual(theirs);
});

test("dodge and burn at strength 128 are sharp linear within 1, clipped by the selection", async () => {
  const keep = 127 / 255;
  expect(worst(row("dodge").expected, await linear(row("dodge").source, keep, 128))).toBeLessThanOrEqual(1);
  const burned = await linear(row("burn-selected").source, keep, 0);
  expect(worst(row("burn-selected").expected, onlySelected("burn-selected", burned))).toBeLessThanOrEqual(1);
});

test("the leaf schema accepts every case and refuses a mask target", () => {
  const validate = schemaAccepts(schema);
  expect(validate({ ...row("dodge").mutation, target: "mask" })).toBe(false);
});

test("undo writes back one rectangle and restores the image", undoRestoresThrough);
