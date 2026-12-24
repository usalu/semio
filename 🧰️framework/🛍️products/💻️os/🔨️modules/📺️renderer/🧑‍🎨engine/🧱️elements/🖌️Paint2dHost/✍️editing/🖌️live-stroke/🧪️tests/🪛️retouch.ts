/** 🪛️ The retouch preview holds the released pixels: the shared Rust-validated strokes fed one point at a time. */
import { expect, test } from "bun:test";
import { BrushJob, brushReach, cloneSource, LiveRetouch, type Retouch, type Stroke } from "../../../../../../../../../../🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";
import fixture from "../../../../../../../../../../🔨️modules/🔲️pixels/🎛️adjust/🧪️tests/🧫️fixtures/🔣️.json";

const image = { width: fixture.image.width, height: fixture.image.height };
const original = Uint8Array.from(Buffer.from(fixture.image.pixels, "hex"));
const clear = Uint8Array.from(original);
for (let at = 0; at < clear.length; at += 4) if ((at >> 2) % image.width % 5 < 2) clear[at + 3] = (at >> 2) % image.width % 5 === 0 ? 0 : 90;

const largest = (a: Uint8Array, b: Uint8Array) => a.reduce((most, value, at) => Math.max(most, Math.abs(value - b[at]!)), 0);
const live = (retouch: Retouch, stroke: Stroke, pixels: Uint8Array) => {
  const preview = new LiveRetouch(retouch, stroke, image, pixels);
  for (const point of stroke.points) preview.extend(point as [number, number]);
  return preview;
};

for (const row of fixture.strokes) test(`the live ${row.name} holds the released pixels`, () => {
  const preview = live(row.retouch as Retouch, row.stroke as unknown as Stroke, original);
  expect(largest(preview.pixels, Uint8Array.from(Buffer.from(row.expected!, "hex")))).toBe(0);
  preview.reset();
  expect(largest(preview.pixels, original)).toBe(0);
  for (const point of row.stroke.points) preview.extend(point as [number, number]);
  expect(largest(preview.pixels, Uint8Array.from(Buffer.from(row.expected!, "hex")))).toBe(0);
});

test("a live clone onto and from partly transparent pixels holds the released pixels", () => {
  const row = fixture.strokes.find((item) => item.name === "clone")!, stroke = row.stroke as unknown as Stroke, offset = (row.retouch as unknown as { offset: [number, number] }).offset;
  const full = { x: 0, y: 0, ...image };
  const source = new Uint8Array(clear.length), from = cloneSource(full, offset);
  for (let y = 0; y < image.height; y++) for (let x = 0; x < image.width; x++) {
    const sx = from.x + x, sy = from.y + y;
    if (sx >= 0 && sy >= 0 && sx < image.width && sy < image.height) source.set(clear.subarray((sy * image.width + sx) * 4, (sy * image.width + sx) * 4 + 4), (y * image.width + x) * 4);
  }
  const job = new BrushJob(row.retouch as Exclude<Retouch, { kind: "smudge" }>, stroke, image, full, clear, source);
  while (!job.advance().done);
  const released = job.result();
  expect(brushReach(row.retouch as Retouch, stroke.size, image, full)).toEqual(full);
  expect(largest(live(row.retouch as Retouch, stroke, clear).pixels, released)).toBe(0);
  expect(released.some((value, at) => at % 4 === 3 && value < clear[at]!)).toBe(true);
});
