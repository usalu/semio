/** 🧪️ Exposure, vibrance and cube tables: the shared fixture, libvips for the two matrix and gain cases and the three.js
 * loader for the file format. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { LUTCubeLoader } from "three/examples/jsm/loaders/LUTCubeLoader.js";
import { applyEffect, lookupCube, parseCube, type Effect } from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const rect = { x: 0, y: 0, width: 16, height: 1 };
const rgb = Uint8Array.from(fixture.input.filter((_, i) => i % 4 !== 3));
const raw = { raw: { width: 16, height: 1, channels: 3 as const } };

test("effects and cube lookups match the shared fixture", () => {
  for (const { effect, expected } of fixture.effects) expect([...applyEffect(effect as Effect, rect, Uint8Array.from(fixture.input))]).toEqual(expected);
  for (const cube of fixture.lookups) {
    const parsed = parseCube(cube.text);
    expect([...parsed.table]).toEqual(cube.table);
    for (const { color, expected } of cube.samples) expect(lookupCube(parsed, color as [number, number, number])).toEqual(expected);
  }
  for (const text of fixture.refused) expect(() => parseCube(text)).toThrow();
});

test("one stop of exposure is libvips scaling by 2^(1/2.2)", async () => {
  const oracle = await sharp(rgb, raw).linear(2 ** (1 / 2.2), 0).raw().toBuffer();
  const ours = applyEffect({ kind: "exposure", exposure: 100, offset: 0, gamma: 100 }, rect, Uint8Array.from(fixture.input));
  for (let p = 0; p < 16; p++) for (let c = 0; c < 3; c++) expect(Math.abs(ours[p * 4 + c]! - oracle[p * 3 + c]!)).toBeLessThanOrEqual(1);
});

test("no saturation is the Rec. 709 luma matrix of libvips", async () => {
  const row: [number, number, number] = [0.2126, 0.7152, 0.0722];
  const oracle = await sharp(rgb, raw).recomb([row, row, row]).raw().toBuffer();
  const ours = applyEffect({ kind: "vibrance", vibrance: 0, saturation: -100 }, rect, Uint8Array.from(fixture.input));
  for (let p = 0; p < 16; p++) for (let c = 0; c < 3; c++) expect(Math.abs(ours[p * 4 + c]! - oracle[p * 3 + c]!)).toBeLessThanOrEqual(1);
});

test("the table order and values agree with the three.js loader", () => {
  for (const cube of fixture.lookups) {
    const oracle = new LUTCubeLoader().parse(cube.text);
    const data = oracle.texture3D.image.data as Uint8Array | Float32Array;
    const scale = data instanceof Float32Array ? 255 : 1;
    expect(oracle.size).toBe(cube.size);
    cube.table.forEach((value, i) => expect(Math.abs(value - data[Math.floor(i / 3) * 4 + (i % 3)]! * scale)).toBeLessThanOrEqual(1));
  }
});
