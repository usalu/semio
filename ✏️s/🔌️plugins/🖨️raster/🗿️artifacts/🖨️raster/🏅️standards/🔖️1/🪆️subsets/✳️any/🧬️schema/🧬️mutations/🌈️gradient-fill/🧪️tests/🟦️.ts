/** 🌈️ `gradient-fill` cases against the TypeScript kernel twin, the leaf schema and `sharp` (libvips and librsvg). */
import { expect, test } from "bun:test";
import sharp from "sharp";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import { pixelCases } from "../../🖌️pixels/🧪️tests/🧮️cases/🟦️.ts";
import { runRasterKernel } from "../../🖌️pixels/🧮️kernel-job/🟦️.ts";

const { width, height, applied, row, pixels, worst, selected, onlySelected, schemaAccepts, undoRestoresThrough } = pixelCases(fixture);
const stops = (opacity: number) => `<stop offset="0" stop-color="#000" stop-opacity="${opacity}"/><stop offset="1" stop-color="#fff" stop-opacity="${opacity}"/>`;
const svg = (gradient: string) => sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><defs>${gradient}</defs><rect width="${width}" height="${height}" fill="url(#g)"/></svg>`));
const linear = (opacity = 1) => svg(`<linearGradient id="g" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="${width}" y2="0">${stops(opacity)}</linearGradient>`);

test("every case is what the kernel twin draws", () => {
  for (const { name } of applied) {
    const { source, expected, mutation, target } = row(name);
    const intent = { kind: target === "mask" ? "maskGradient" as const : "effect" as const, effect: { kind: "gradient" as const, ...mutation.gradient } };
    expect(runRasterKernel(intent, width, height, source, selected(name)), name).toEqual(expected);
  }
});

test("linear and radial gradients are the librsvg ramps within 2", async () => {
  expect(worst(row("linear").expected, await pixels(linear()))).toBeLessThanOrEqual(2);
  const radial = svg(`<radialGradient id="g" gradientUnits="userSpaceOnUse" cx="4" cy="2" r="4">${stops(1)}</radialGradient>`);
  expect(worst(row("radial").expected, await pixels(radial))).toBeLessThanOrEqual(2);
});

test("a translucent gradient is the librsvg composite inside the selection and nothing outside", async () => {
  const { source, expected } = row("translucent-selected");
  const ramp = await linear(128 / 255).png().toBuffer();
  const theirs = await pixels(sharp(source, { raw: { width, height, channels: 4 } }).composite([{ input: ramp }]));
  expect(worst(expected, onlySelected("translucent-selected", theirs))).toBeLessThanOrEqual(2);
});

test("a mask gradient writes the librsvg grey ramp into coverage within 2", async () => {
  const theirs = await pixels(linear());
  expect(worst(row("mask").expected.filter((_, index) => index % 4 === 3), theirs.filter((_, index) => index % 4 === 0))).toBeLessThanOrEqual(2);
});

test("the leaf schema accepts every case and refuses a foreign target", () => {
  const validate = schemaAccepts(schema);
  expect(validate({ ...row("linear").mutation, target: "selection" })).toBe(false);
});

test("undo writes back one rectangle and restores the image", undoRestoresThrough);
