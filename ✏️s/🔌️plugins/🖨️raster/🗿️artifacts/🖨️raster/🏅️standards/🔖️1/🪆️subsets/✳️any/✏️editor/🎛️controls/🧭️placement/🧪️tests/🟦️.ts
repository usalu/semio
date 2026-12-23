/** 🧪️ The placement rows against the SVG transform each one stands for, rendered by Sharp. */
import { expect, test } from "bun:test";
import sharp from "sharp";

import { pinned, pivotPoint, proportional, skewedVertically, type Affine } from "../🟦️";
import fixture from "./🧫️fixtures/🔣️.json";

const { layer, previous, cases } = fixture;

async function rendered(transform: string): Promise<Buffer> {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="160" height="120"><g transform="${transform}"><rect x="${-layer.width / 2}" y="${-layer.height / 2}" width="${layer.width}" height="${layer.height}" fill="#fff"/></g></svg>`;
  return sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();
}

function solved(row: (typeof cases)[number]): Affine {
  const before = previous as unknown as Affine;
  const next = row.degrees === undefined ? (row.next as unknown as Affine) : skewedVertically(before, row.degrees)!;
  return pinned(before, row.keep ? proportional(before, next, row.field) : next, pivotPoint(row.pivot, layer.width, layer.height)!);
}

test("every row places the layer as recorded", () => {
  for (const row of cases) solved(row).forEach((value, at) => expect(value, row.name).toBeCloseTo(row.expected[at]!, 6));
});

test("every row is the SVG transform about its pivot, pixel for pixel", async () => {
  const [a, b, c, d, e, f] = previous as unknown as Affine;
  for (const row of cases) {
    const [x, y] = row.point as [number, number];
    const [px, py] = [a * x + c * y + e, b * x + d * y + f];
    const reference = await rendered(`translate(${px} ${py}) ${row.svg} translate(${-px} ${-py}) matrix(${a} ${b} ${c} ${d} ${e} ${f})`);
    const actual = await rendered(`matrix(${solved(row).join(" ")})`);
    const differing = reference.reduce((count, value, at) => count + (Math.abs(value - actual[at]!) > 8 ? 1 : 0), 0);
    expect(differing, row.name).toBe(0);
  }
});

test("a skew of a right angle and an unknown pivot are refused", () => {
  expect(skewedVertically(previous as unknown as Affine, 90)).toBeNull();
  expect(pivotPoint("middle", layer.width, layer.height)).toBeNull();
});
