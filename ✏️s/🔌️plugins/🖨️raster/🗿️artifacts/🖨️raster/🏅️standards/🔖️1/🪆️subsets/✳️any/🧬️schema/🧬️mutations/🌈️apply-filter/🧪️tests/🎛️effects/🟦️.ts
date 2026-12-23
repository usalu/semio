/** 🎛️ The destructive effect filters against the TypeScript kernel twin, the leaf schema and `sharp`. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import { pixelCases } from "../../../🖌️pixels/🧪️tests/🧮️cases/🟦️.ts";
import { effectFromParams, runRasterKernel } from "../../../🖌️pixels/🧮️kernel-job/🟦️.ts";
import { parseApplyFilter } from "../../../🟦️.ts";

const { width, height, raw, applied, row, pixels, worst, selected, onlySelected, schemaAccepts, undoRestoresThrough } = pixelCases(fixture);

/** 🔮️ `name` and its selected twin against what `sharp` computes of the same source. */
const judged = async (name: string, theirs: (source: Uint8Array) => sharp.Sharp, tolerance = 0) => {
  for (const variant of [name, `${name}-selected`]) {
    const { source, expected } = row(variant);
    expect(worst(expected, onlySelected(variant, await pixels(theirs(source)))), variant).toBeLessThanOrEqual(tolerance);
  }
};

test("every case is what the kernel twin filters, and the parser admits it", () => {
  for (const { name, mutation } of applied) {
    const { source, expected } = row(name);
    expect(parseApplyFilter(mutation).filter).toBe(mutation.filter);
    expect(runRasterKernel({ kind: "effect", effect: effectFromParams(mutation.filter, mutation.params) }, width, height, source, selected(name)), name).toEqual(expected);
  }
});

test("levels is sharp linear", () => judged("levels", (source) => sharp(source, raw).linear([1.25, 1.25, 1.25, 1], [0, 0, 0, 0]), 1));
test("an inverting curve is sharp negate", () => judged("curves", (source) => sharp(source, raw).negate({ alpha: false })));
test("a third of a hue turn is sharp channel recombination", () => judged("hue-saturation", (source) => sharp(source, raw).recomb([[0, 0, 1], [1, 0, 0], [0, 1, 0]])));
test("an equal balance of all tonal ranges is sharp offset", () => judged("color-balance", (source) => sharp(source, raw).linear([1, 1, 1, 1], [20, 0, -20, 0])));
test("threshold on greys is sharp threshold", () => judged("threshold", (source) => sharp(source, raw).removeAlpha().threshold(100, { greyscale: false })));
test("two level posterize is sharp threshold per channel", () => judged("posterize", (source) => sharp(source, raw).removeAlpha().threshold(128, { greyscale: false })));

test("monochrome noise stays within its amount of the source by sharp difference", async () => {
  const { source, expected } = row("noise");
  const difference = await pixels(sharp(expected, raw).removeAlpha().composite([{ input: await sharp(source, raw).removeAlpha().raw().toBuffer(), raw: { width, height, channels: 3 }, blend: "difference" }]));
  const moves = difference.filter((_, index) => index % 4 !== 3);
  expect(Math.max(...moves)).toBeGreaterThan(0);
  expect(Math.max(...moves)).toBeLessThanOrEqual(12);
  const selectedRow = row("noise-selected");
  expect(selectedRow.expected).toEqual(onlySelected("noise-selected", expected));
});

test("the leaf schema accepts every case", () => { schemaAccepts(schema); });

test("undo writes back one rectangle and restores the image", undoRestoresThrough);
