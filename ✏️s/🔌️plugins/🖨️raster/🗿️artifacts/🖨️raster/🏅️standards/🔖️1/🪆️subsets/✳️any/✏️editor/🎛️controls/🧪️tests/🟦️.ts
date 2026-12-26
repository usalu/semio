/** 📊️ The histogram fixture against [sharp](https://sharp.pixelplumbing.com) statistics of the same pixels. */
import { describe, expect, test } from "bun:test";
import Decimal from "decimal.js";
import sharp from "sharp";
import fixture from "./🧫️fixtures/🔣️.json";
import percentages from "./🧫️fixtures/percentage-edits.json";

const CHANNELS: Record<string, number[]> = { rgb: [0, 1, 2], red: [0], green: [1], blue: [2] };
const BLOCKS = "▁▂▃▄▅▆▇█";

test("the normalized adjustment fixture agrees with decimal arithmetic", () => {
  for (const { kind, path, value, expected } of percentages) {
    let result = null;
    if (typeof value === "number") {
      const number = new Decimal(value);
      if (!path.endsWith(".percent")) result = number.toNumber();
      else if (kind !== "gamma" && number.abs().lte(100)) result = number.div(100).toNumber();
    }
    expect(result).toBe(expected);
  }
});

describe("histograms", () => {
  for (const item of fixture.histograms) {
    test(item.name, async () => {
      const opaque = [] as number[];
      for (let at = 0; at < item.rgba.length; at += 4) if (item.rgba[at + 3] !== 0) opaque.push(...item.rgba.slice(at, at + 4));
      const stats = await sharp(Buffer.from(opaque), { raw: { width: opaque.length / 4, height: 1, channels: 4 } }).stats();
      const counted = CHANNELS[item.channel]!.map((channel) => stats.channels[channel]!);
      const bins = Object.entries(item.bins).map(([value, count]) => [Number(value), count] as const);
      const total = bins.reduce((sum, [, count]) => sum + count, 0);
      expect(total).toBe((opaque.length / 4) * counted.length);
      expect(bins.reduce((sum, [value, count]) => sum + value * count, 0) / total).toBeCloseTo(counted.reduce((sum, channel) => sum + channel.mean, 0) / counted.length, 6);
      expect(Math.min(...bins.map(([value]) => value))).toBe(Math.min(...counted.map((channel) => channel.min)));
      expect(Math.max(...bins.map(([value]) => value))).toBe(Math.max(...counted.map((channel) => channel.max)));
      const columns = [0, 0, 0, 0];
      for (const [value, count] of bins) columns[Math.floor(value / 64)]! += count;
      const peak = Math.max(...columns, 1);
      expect(columns.map((sum) => (sum === 0 ? " " : BLOCKS[Math.ceil((sum * 8) / peak) - 1])).join("")).toBe(item.sparkline);
    });
  }
});

describe("preview proxy", () => {
  const item = fixture.previewProxy;
  const raw = (width: number, height: number) => ({ raw: { width, height, channels: 4 as const } });
  const columns = Math.ceil(item.width / item.factor);
  const rows = Math.ceil(item.height / item.factor);

  test("samples the middle of every block", async () => {
    const source = Buffer.from(item.rgba);
    const samples: number[] = [];
    for (let row = 0; row < rows; row += 1)
      for (let column = 0; column < columns; column += 1) {
        const left = Math.min(column * item.factor + Math.floor(item.factor / 2), item.width - 1);
        const top = Math.min(row * item.factor + Math.floor(item.factor / 2), item.height - 1);
        samples.push(...(await sharp(source, raw(item.width, item.height)).extract({ left, top, width: 1, height: 1 }).raw().toBuffer()));
      }
    expect(samples).toEqual(item.proxy);
  });

  test("composes the filtered proxy back at full size", async () => {
    const inverted = await sharp(Buffer.from(item.proxy), raw(columns, rows)).negate({ alpha: false }).raw().toBuffer();
    expect([...inverted]).toEqual(item.inverted);
    const scaled = await sharp(inverted, raw(columns, rows)).resize(columns * item.factor, rows * item.factor, { kernel: "nearest" }).raw().toBuffer();
    const composed = await sharp(scaled, raw(columns * item.factor, rows * item.factor)).extract({ left: 0, top: 0, width: item.width, height: item.height }).raw().toBuffer();
    expect([...composed]).toEqual(item.composed);
    item.coverage.forEach((amount, pixel) => {
      const expected = item.rgba.slice(pixel * 4, pixel * 4 + 4).map((before, channel) => Math.round((composed[pixel * 4 + channel]! * amount + before * (255 - amount)) / 255));
      expect(item.clipped.slice(pixel * 4, pixel * 4 + 4)).toEqual(expected);
    });
  });
});
