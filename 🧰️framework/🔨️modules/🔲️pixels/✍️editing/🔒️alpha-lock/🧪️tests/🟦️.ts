/** 🧪️ The transparency lock against libvips: paint composited over, then the original alpha put back. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { lockAlpha } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const { width, height } = fixture;
const before = Uint8Array.from(fixture.before.flat());
const raw = { width, height, channels: 4 as const };

test("a locked edit keeps every alpha, matching a libvips composite under the old alpha", async () => {
  for (const item of fixture.cases) {
    const painted = Uint8Array.from(Array.from({ length: width * height }, () => item.color).flat());
    expect([...lockAlpha(before, painted)]).toEqual(item.expected.flat());
    const color = await sharp(before, { raw }).composite([{ input: Buffer.from(painted), raw, blend: "over" }]).removeAlpha().raw().toBuffer();
    const alpha = await sharp(before, { raw }).extractChannel(3).raw().toBuffer();
    const oracle = await sharp(color, { raw: { width, height, channels: 3 } }).joinChannel(alpha, { raw: { width, height, channels: 1 } }).raw().toBuffer();
    for (let at = 0; at < before.length; at += 4) {
      expect(oracle[at + 3]).toBe(before[at + 3]!);
      if (before[at + 3] === 0) continue;
      for (let channel = 0; channel < 3; channel++) expect(Math.abs(oracle[at + channel]! - item.expected.flat()[at + channel]!)).toBeLessThanOrEqual(1);
    }
  }
});

test("a result that would erase a pixel keeps it", () => {
  expect([...lockAlpha(before, Uint8Array.from(fixture.erasing.after.flat()))]).toEqual(fixture.erasing.expected.flat());
});
