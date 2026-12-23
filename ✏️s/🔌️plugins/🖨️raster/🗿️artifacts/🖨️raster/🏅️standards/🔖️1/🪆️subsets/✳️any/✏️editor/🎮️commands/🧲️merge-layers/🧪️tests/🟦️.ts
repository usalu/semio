/** 🧪️ Merge admission vectors against the TypeScript twin, and the pixel vector against sharp's compositor. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import { mergeRange, type MergeNode } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import fidelity from "./🧫️fixtures/🎲️fidelity.json";

const parse = (outline: string): MergeNode[] => {
  const stack: MergeNode[][] = [[]];
  for (const [token, mark, id, open] of outline.matchAll(/([!~]?)([^\s[\]!~]+)(\[?)|\]/gu)) {
    if (token === "]") stack.pop();
    else {
      const layer: MergeNode = { id: id!, locked: mark === "!", blendsPlainly: mark !== "~", ...(open ? { children: [] } : {}) };
      stack.at(-1)!.push(layer);
      if (open) stack.push(layer.children!);
    }
  }
  return stack[0]!;
};

const size = fixture.pixels.size;
const raw = { width: size, height: size, channels: 4 as const };
const over = async (layers: number[][]): Promise<number[]> => {
  const composite = layers.map((rgba) => ({ input: Buffer.from(rgba), raw }));
  const image = await sharp({ create: { ...raw, background: { r: 0, g: 0, b: 0, alpha: 0 } } }).composite(composite).raw().toBuffer();
  return [...image];
};

describe("merge selected layers", () => {
  for (const row of fixture.admitted)
    test(row.name, () => expect(mergeRange(parse(row.outline), row.selection)).toEqual({ ...("parent" in row ? { parent: row.parent! } : {}), start: row.start, count: row.count }));
  for (const row of fixture.refused) test(row.name, () => expect(() => mergeRange(parse(row.outline), row.selection)).toThrow(row.code));
  test("the merged pixels keep the composite view", async () => {
    const { layers, selection, merged, composite } = fixture.pixels;
    const range = mergeRange(parse(layers.map((layer) => layer.id).join(" ")), selection);
    const selected = layers.slice(range.start, range.start + range.count);
    expect(await over(selected.map((layer) => layer.rgba))).toEqual(merged);
    const replaced = [...layers.slice(0, range.start).map((layer) => layer.rgba), merged, ...layers.slice(range.start + range.count).map((layer) => layer.rgba)];
    expect(await over(replaced)).toEqual(composite);
    expect(await over(layers.map((layer) => layer.rgba))).toEqual(composite);
  });
});

type Layer = (typeof fidelity.cases)[number]["layers"][number];

/** 🎲️ The layers of one case as canvas-sized RGBA with mask and opacity applied to alpha, from the shared xorshift stream. */
const painter = () => {
  let state = fidelity.seed >>> 0;
  const next = (): number => {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    state >>>= 0;
    return (state >>> 8) & 255;
  };
  return (row: Layer, opaque: boolean): Float64Array => {
    const pixels = Array.from({ length: row.width * row.height * 4 }, next);
    const coverage = row.mask ? Array.from({ length: row.width * row.height }, next) : undefined;
    const canvas = new Float64Array(fidelity.size * fidelity.size * 4);
    for (let y = 0; y < row.height; y++)
      for (let x = 0; x < row.width; x++) {
        const at = y * row.width + x;
        const to = ((y + row.top) * fidelity.size + x + row.left) * 4;
        for (let c = 0; c < 3; c++) canvas[to + c] = pixels[at * 4 + c]! / 255;
        canvas[to + 3] = ((opaque ? 255 : pixels[at * 4 + 3]!) / 255) * row.opacity * (coverage ? coverage[at]! / 255 : 1);
      }
    return canvas;
  };
};

const blend = (layers: Float64Array[]): Float64Array => {
  const out = new Float64Array(fidelity.size * fidelity.size * 4);
  for (const layer of layers)
    for (let at = 0; at < out.length; at += 4) {
      const front = layer[at + 3]!;
      if (front === 0) continue;
      const back = out[at + 3]!;
      const alpha = front + back * (1 - front);
      for (let c = 0; c < 3; c++) out[at + c] = (front * layer[at + c]! + (1 - front) * back * out[at + c]!) / alpha;
      out[at + 3] = alpha;
    }
  return out;
};
const bytes = (image: Float64Array): Uint8Array => Uint8Array.from(image, (value) => Math.round(Math.min(Math.max(value, 0), 1) * 255));
const floats = (image: Uint8Array): Float64Array => Float64Array.from(image, (value) => value / 255);
const sheet = { width: fidelity.size, height: fidelity.size, channels: 4 as const };
const library = async (layers: Float64Array[]): Promise<Uint8Array> =>
  sharp({ create: { ...sheet, background: { r: 0, g: 0, b: 0, alpha: 0 } } })
    .composite(layers.map((layer) => ({ input: Buffer.from(bytes(layer)), raw: sheet })))
    .raw()
    .toBuffer();
const worst = (left: Uint8Array, right: Uint8Array) => {
  const found = { straight: 0, alpha: 0, premultiplied: 0 };
  for (let at = 0; at < left.length; at += 4) {
    found.alpha = Math.max(found.alpha, Math.abs(left[at + 3]! - right[at + 3]!));
    for (let c = 0; c < 3; c++) {
      found.straight = Math.max(found.straight, Math.abs(left[at + c]! - right[at + c]!));
      found.premultiplied = Math.max(found.premultiplied, Math.abs(left[at + c]! * left[at + 3]! - right[at + c]! * right[at + 3]!) / 255);
    }
  }
  return found;
};

describe("merge fidelity over random pixels, opacities and masks", () => {
  const paint = painter();
  for (const row of fidelity.cases) {
    const layers = row.layers.map((layer, index) => paint(layer, row.backdrop === "opaque" && index === 0));
    test(row.name, async () => {
      const start = row.layers.findIndex((layer) => layer.id === row.selection[0]);
      const end = start + row.selection.length;
      const merged = floats(bytes(blend(layers.slice(start, end))));
      const replaced = [...layers.slice(0, start), merged, ...layers.slice(end)];
      const difference = worst(bytes(blend(layers)), bytes(blend(replaced)));
      for (const [measure, bound] of Object.entries(row.maximum)) expect(difference[measure as keyof typeof difference]).toBeLessThanOrEqual(bound);
      const independent = worst(await library(layers), bytes(blend(layers)));
      expect(independent.alpha).toBeLessThanOrEqual(2);
      expect(independent.premultiplied).toBeLessThanOrEqual(3);
    });
  }
});
