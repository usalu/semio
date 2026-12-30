import { expect, test } from "bun:test";
import sharp from "sharp";
import { decontaminate } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

test("decontaminated pixels match the shared fixture", () => {
  for (const c of fixture.cases) expect([...decontaminate(Uint8Array.from(c.pixels), c.width, c.height, Uint8Array.from(c.coverage), c.radius)]).toEqual(c.expected);
});

test("the foreground mean agrees with libvips convolutions over the fully selected pixels", async () => {
  const c = fixture.cases[0]!;
  const side = 2 * c.radius + 1;
  const raw = { raw: { width: c.width + 2 * c.radius, height: c.height + 2 * c.radius, channels: 1 as const } };
  const mean = async (plane: number[]) => {
    const padded = await sharp(Uint8Array.from(plane), { raw: { width: c.width, height: c.height, channels: 1 } }).extend({ top: c.radius, bottom: c.radius, left: c.radius, right: c.radius, background: { r: 0, g: 0, b: 0 } }).toColourspace("b-w").raw().toBuffer();
    const blurred = await sharp(padded, raw).convolve({ width: side, height: side, kernel: new Array(side * side).fill(1) }).toColourspace("b-w").raw().toBuffer();
    return Uint8Array.from(plane, (_, at) => blurred[(Math.floor(at / c.width) + c.radius) * (c.width + 2 * c.radius) + (at % c.width) + c.radius]!);
  };
  const selected = c.coverage.map((value) => (value === 255 ? 255 : 0));
  const weight = await mean(selected);
  const out = decontaminate(Uint8Array.from(c.pixels), c.width, c.height, Uint8Array.from(c.coverage), c.radius);
  for (let channel = 0; channel < 3; channel++) {
    const colour = await mean(selected.map((value, at) => (value ? c.pixels[at * 4 + channel]! : 0)));
    c.coverage.forEach((own, at) => {
      if (own === 0 || own === 255 || weight[at]! < 64) return;
      const foreground = (colour[at]! * 255) / weight[at]!;
      expect(Math.abs(out[at * 4 + channel]! - (c.pixels[at * 4 + channel]! * own + foreground * (255 - own)) / 255)).toBeLessThanOrEqual(5);
    });
  }
});
