/** 🧪️ The shared kernel-job cases against the TypeScript twin and against `sharp` (libvips and librsvg). */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { effectFromParams, runRasterKernel, type RasterKernelIntent } from "../🟦️.ts";
import fixture from "./🔣️.json";

const { width, height } = fixture;
const raw = { raw: { width, height, channels: 4 as const } };
const row = (name: string) => {
  const found = fixture.cases.find((entry) => entry.name === name)!;
  return { source: Uint8Array.from(found.source), expected: Uint8Array.from(found.expected), selection: found.selection ? Uint8Array.from(found.selection) : undefined, intent: found.intent as unknown as RasterKernelIntent };
};
const worst = (a: Uint8Array, b: Uint8Array) => a.reduce((most, value, index) => Math.max(most, Math.abs(value - b[index]!)), 0);

test("every case runs to its stated bytes without touching its source", () => {
  for (const { name } of fixture.cases) {
    const { source, expected, selection, intent } = row(name), before = source.slice();
    expect(runRasterKernel(intent, width, height, source, selection)).toEqual(expected);
    expect(source).toEqual(before);
  }
});

test("levels without gamma is sharp linear within 1", async () => {
  const { source, expected } = row("levels-linear");
  const theirs = new Uint8Array(await sharp(source, raw).linear([1.25, 1.25, 1.25, 1], [0, 0, 0, 0]).raw().toBuffer());
  expect(worst(expected, theirs)).toBeLessThanOrEqual(1);
});

test("threshold on greys is sharp threshold, and only inside the selection", async () => {
  const { source, expected } = row("threshold-greys");
  const theirs = new Uint8Array(await sharp(source, raw).removeAlpha().threshold(100, { greyscale: false }).ensureAlpha().raw().toBuffer());
  expect(expected).toEqual(theirs);
  const selected = row("threshold-selected");
  expect(selected.expected).toEqual(selected.source.map((value, index) => (selected.selection![index >> 2] ? theirs[index]! : value)));
});

test("a mask gradient writes the librsvg grey ramp into alpha within 2", async () => {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><defs><linearGradient id="g" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="${width}" y2="0"><stop offset="0" stop-color="#000"/><stop offset="1" stop-color="#fff"/></linearGradient></defs><rect width="${width}" height="${height}" fill="url(#g)"/></svg>`;
  const theirs = new Uint8Array(await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer());
  const { expected } = row("mask-gradient");
  expect(worst(expected.filter((_, index) => index % 4 === 3), theirs.filter((_, index) => index % 4 === 0))).toBeLessThanOrEqual(2);
});

test("a covering clone is sharp extract and composite", async () => {
  const { source, expected } = row("clone-covering");
  const region = await sharp(source, raw).extract({ left: 2, top: 0, width: width - 2, height: height - 1 }).raw().toBuffer();
  const moved = new Uint8Array(await sharp(source, raw).composite([{ input: region, raw: { width: width - 2, height: height - 1, channels: 4 }, left: 0, top: 1 }]).raw().toBuffer());
  expect(expected).toEqual(moved);
});

test("filter parameters fill defaults and refuse what a kind does not take", () => {
  expect(effectFromParams("threshold", {})).toEqual({ kind: "threshold", level: 128 });
  expect(() => effectFromParams("threshold", { level: 256 })).toThrow();
  expect(() => effectFromParams("noise", { grain: 1 })).toThrow();
  expect(() => effectFromParams("sepia", {})).toThrow();
});
