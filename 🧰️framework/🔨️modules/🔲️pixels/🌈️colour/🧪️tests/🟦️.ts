/** 🧪️ The colour fixture against `sharp` (libvips with lcms) and `pngjs` as independent implementations. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import { PNG } from "pngjs";
import sharp from "sharp";

import { ColourRefusal, reduce16, transformFor } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";

const fixture: {
  converted: { name: string; file: string; decoded: number[]; rgba: number[]; tolerance: number }[];
  unchanged: { name: string; file: string }[];
  refused: { name: string; file: string; code: string }[];
  deep: { name: string; file: string; rgba: number[] }[];
} = await Bun.file(new URL("./🧫️fixtures/🔣️.json", import.meta.url)).json();
const bytes = (base64: string) => new Uint8Array(Buffer.from(base64, "base64"));
const worst = (a: ArrayLike<number>, b: ArrayLike<number>) => Array.from(a).reduce((far, v, i) => Math.max(far, Math.abs(v - b[i]!)), 0);

test("converted pixels stay within the tolerance of libvips", async () => {
  for (const { name, file, decoded, rgba, tolerance } of fixture.converted) {
    const live = await sharp(bytes(file)).ensureAlpha().toColourspace("srgb").raw().toBuffer();
    expect([...live], name).toEqual(rgba);
    const transform = transformFor(bytes(file));
    expect(transform, name).not.toBeNull();
    const pixels = Uint8Array.from(decoded);
    transform!(pixels);
    expect(pixels.length, name).toBe(rgba.length);
    expect(worst(pixels, rgba), name).toBeLessThanOrEqual(tolerance);
    expect(worst(decoded, rgba), name).toBeGreaterThan(tolerance);
  }
});

test("sRGB and unprofiled files are left alone", () => {
  for (const { name, file } of fixture.unchanged) expect(transformFor(bytes(file)), name).toBeNull();
});

test("other profile kinds are refused with a schema code", () => {
  const validate = new Ajv().compile(schema);
  for (const { name, file, code } of fixture.refused) {
    expect(validate(code)).toBe(true);
    expect(() => transformFor(bytes(file)), name).toThrow(new ColourRefusal(code as never));
  }
});

test("16-bit samples round to the nearest byte like pngjs", () => {
  for (let value = 0; value <= 65535; value++) if (reduce16(value) !== Math.floor((value * 255) / 65535 + 0.5)) throw new Error(`${value}`);
  for (const { name, file, rgba } of fixture.deep.filter((row) => row.name.startsWith("png"))) {
    expect([...PNG.sync.read(Buffer.from(bytes(file))).data], name).toEqual(rgba);
  }
});

test("16-bit TIFF samples reduce to the fixture pixels", async () => {
  for (const { name, file, rgba } of fixture.deep.filter((row) => row.name.startsWith("tiff"))) {
    const channels = name.includes("rgba") ? 4 : name.includes("rgb") ? 3 : 1;
    const { data, info } = await sharp(bytes(file)).raw({ depth: "ushort" }).toColourspace(channels === 1 ? "grey16" : "rgb16").toBuffer({ resolveWithObject: true });
    const samples = new Uint16Array(data.buffer, data.byteOffset, info.width * info.height * info.channels);
    const reduced = Array.from({ length: info.width * info.height }, (_, at) => {
      const pixel = Array.from({ length: info.channels }, (_, c) => reduce16(samples[at * info.channels + c]!));
      return channels === 1 ? [pixel[0]!, pixel[0]!, pixel[0]!, 255] : [pixel[0]!, pixel[1]!, pixel[2]!, channels === 4 ? pixel[3]! : 255];
    }).flat();
    expect(reduced, name).toEqual(rgba);
  }
});
