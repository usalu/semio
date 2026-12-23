/** 🧪️ Merge plans against the language-neutral fixture, and the merged appearance against sharp's compositor. */
import { describe, expect, test } from "bun:test";
import sharp, { type Blend } from "sharp";
import { mergeSet, type MergeNode } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import appearance from "./🧫️fixtures/🎨️appearance.json";

describe("merge any selected set", () => {
  for (const row of fixture.planned) test(row.name, () => expect(mergeSet(row.layers as MergeNode[], row.selection)).toEqual(row.expected));
  for (const row of fixture.refused) test(row.name, () => expect(() => mergeSet(row.layers as MergeNode[], row.selection)).toThrow(row.code));
});

type Painted = MergeNode & { rgba?: number[]; children?: Painted[] };
const size = appearance.size;
const raw = { width: size, height: size, channels: 4 as const };
const empty = () => sharp({ create: { ...raw, background: { r: 0, g: 0, b: 0, alpha: 0 } } });

const faded = (pixels: Buffer, opacity: number): Buffer => Buffer.from(pixels.map((value, at) => (at % 4 === 3 ? Math.round(value * opacity) : value)));

/** 🖼️ Composites one sibling list with sharp; a group is isolated and then faded. */
const library = async (layers: Painted[]): Promise<Buffer> => {
  const inputs: { input: Buffer; raw: typeof raw; blend: Blend }[] = [];
  for (const layer of layers) {
    if (layer.hidden) continue;
    const pixels = layer.children ? await library(layer.children) : Buffer.from(layer.rgba!);
    inputs.push({ input: faded(pixels, layer.opacity ?? 1), raw, blend: layer.blend === "multiply" || layer.blend === "screen" ? layer.blend : "over" });
  }
  return empty().composite(inputs).raw().toBuffer();
};

const without = (layers: Painted[], removed: string[]): Painted[] =>
  layers.filter((layer) => !removed.includes(layer.id)).map((layer) => (layer.children ? { ...layer, children: without(layer.children, removed) } : layer));

const pruned = (layers: Painted[], removed: string[], skipped: string[]): Painted[] =>
  layers.filter((layer) => !skipped.includes(layer.id)).map((layer) => (layer.children && !removed.includes(layer.id) ? { ...layer, children: pruned(layer.children, removed, skipped) } : layer));

const merge = async (layers: Painted[], selection: string[]) => {
  const set = mergeSet(layers, selection);
  const rgba = [...(await library(pruned(layers, set.removed, set.skipped)))];
  const after = without(layers, set.removed);
  after.splice(set.insert, 0, { id: "merged", rgba, blend: set.blend });
  return { set, after };
};

const worstPremultiplied = (left: Buffer, right: Buffer): number => {
  let worst = 0;
  for (let at = 0; at < left.length; at += 4) {
    worst = Math.max(worst, Math.abs(left[at + 3]! - right[at + 3]!));
    for (let c = 0; c < 3; c++) worst = Math.max(worst, Math.abs(left[at + c]! * left[at + 3]! - right[at + c]! * right[at + 3]!) / 255);
  }
  return worst;
};

type Source = { rgba: number[]; mode: string };

/** 🧮️ Source-over with a separable blend mode as https://www.w3.org/TR/compositing-1/ states it, which sharp only matches on opaque pixels. */
const standard = (layers: Source[]): number[] => {
  const out = new Array<number>(size * size * 4).fill(0);
  for (const layer of layers)
    for (let at = 0; at < out.length; at += 4) {
      const front = layer.rgba[at + 3]! / 255;
      if (front === 0) continue;
      const back = out[at + 3]!;
      const alpha = front + back * (1 - front);
      for (let c = 0; c < 3; c++) {
        const f = layer.rgba[at + c]! / 255;
        const b = out[at + c]!;
        const mixed = layer.mode === "multiply" ? b * f : layer.mode === "screen" ? b + f - b * f : f;
        out[at + c] = (front * ((1 - back) * f + back * mixed) + (1 - front) * back * b) / alpha;
      }
      out[at + 3] = alpha;
    }
  return out;
};
const bytes = (image: number[]): Buffer => Buffer.from(image.map((value) => Math.round(value * 255)));

describe("merged appearance", () => {
  for (const row of appearance.cases.filter((row) => mergeSet(row.layers as Painted[], row.selection).notes.length === 0)) {
    const layers = row.layers as Painted[];
    test(row.name, async () => {
      const { after } = await merge(layers, row.selection);
      expect(worstPremultiplied(await library(after), await library(layers))).toBeLessThanOrEqual(3);
    });
  }
  for (const mode of ["multiply", "screen"] as const)
    test(`translucent ${mode} layers merge into one ${mode} layer as the W3C formula composites them`, () => {
      const rows = appearance.cases[0]!.layers.map((layer) => layer.rgba!);
      const stack = [{ rgba: rows[0]!, mode: "normal" }, { rgba: rows[1]!, mode }, { rgba: rows[2]!, mode }];
      const merged = bytes(standard(stack.slice(1)));
      const before = bytes(standard(stack));
      const after = bytes(standard([stack[0]!, { rgba: [...merged], mode }]));
      expect(worstPremultiplied(after, before)).toBeLessThanOrEqual(2);
    });
  test("layers between end up below the merged layer", async () => {
    const layers = appearance.cases[0]!.layers as Painted[];
    const { after } = await merge(layers, appearance.cases[0]!.selection);
    expect(after.map((layer) => layer.id)).toEqual(["b", "merged"]);
    const expected = await library([layers[1]!, layers[0]!, layers[2]!]);
    expect(worstPremultiplied(await library(after), expected)).toBeLessThanOrEqual(3);
  });
  test("a split group equals its two halves composited apart", async () => {
    const layers = appearance.cases[3]!.layers as Painted[];
    const { after } = await merge(layers, appearance.cases[3]!.selection);
    const [a, group, b] = layers as [Painted, Painted, Painted];
    const expected = await library([a, { ...group, children: [group.children![0]!] }, { ...group, id: "g2", children: [group.children![1]!] }, b]);
    expect(worstPremultiplied(await library(after), expected)).toBeLessThanOrEqual(3);
  });
});
