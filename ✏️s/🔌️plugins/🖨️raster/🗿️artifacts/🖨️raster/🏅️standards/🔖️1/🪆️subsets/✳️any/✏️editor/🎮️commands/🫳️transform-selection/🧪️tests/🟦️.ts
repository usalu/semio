/** 🧪️ The neutral selection-transform rows: Sharp's flip, turn, resize and composite against the resample kernel the job
 * drives, and the command schema that admits them. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import sharp from "sharp";

import { bounds, compose, dropFloating, TransformJob, type ResampleFilterV1, type TransformControlsV1 } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🔁️resample/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

type Region = { x: number; y: number; width: number; height: number };
type Row = { name: string; region: Region; filter: string; controls: TransformControlsV1 };

const { width, height } = fixture;
const picture = () => {
  const pixels = Buffer.alloc(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) pixels.set([x * 30, y * 30, (x + y) * 10, 255], (y * width + x) * 4);
  return pixels;
};
const covered = (region: Region, x: number, y: number) => x >= region.x && y >= region.y && x < region.x + region.width && y < region.y + region.height;

/** 🪞️ Sharp's answer: the lifted region, transformed by Sharp, composited by Sharp over the holed picture. */
const oracle = async ({ region, controls }: Row) => {
  const source = picture();
  const raw = { width: region.width, height: region.height, channels: 4 as const };
  let lifted = sharp(await sharp(source, { raw: { width, height, channels: 4 } }).extract({ left: region.x, top: region.y, width: region.width, height: region.height }).raw().toBuffer(), { raw });
  if (controls.flipHorizontal) lifted = lifted.flop();
  if (controls.flipVertical) lifted = lifted.flip();
  if (controls.rotationDegrees) lifted = lifted.rotate(controls.rotationDegrees);
  if (controls.scaleX !== 1) lifted = lifted.resize(region.width * controls.scaleX, region.height * controls.scaleY, { kernel: "nearest" });
  const moved = await lifted.raw().toBuffer({ resolveWithObject: true });
  const x = region.x + controls.translateX;
  const y = region.y + controls.translateY;
  const left = Math.min(0, x), top = Math.min(0, y);
  const whole = { x: left, y: top, width: Math.max(width, x + moved.info.width) - left, height: Math.max(height, y + moved.info.height) - top };
  const holed = Buffer.from(source);
  for (let row = 0; row < height; row++) for (let column = 0; column < width; column++) if (covered(region, column, row)) holed.fill(0, (row * width + column) * 4, (row * width + column) * 4 + 4);
  const pixels = await sharp({ create: { width: whole.width, height: whole.height, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } })
    .composite([
      { input: holed, raw: { width, height, channels: 4 }, left: -left, top: -top },
      { input: moved.data, raw: { width: moved.info.width, height: moved.info.height, channels: 4 }, left: x - left, top: y - top },
    ])
    .raw()
    .toBuffer();
  return { whole, pixels };
};

/** 🫳️ The same lift, transform and drop through the resample kernel. */
const kernel = ({ region, controls, filter }: Row) => {
  const source = picture();
  const [a, b, c, d, e, f] = compose(controls);
  const destination = bounds([a, b, c, d, a * region.x + c * region.y + e, b * region.x + d * region.y + f], region.width, region.height);
  const union = (first: Region, second: Region) => {
    const x = Math.min(first.x, second.x), y = Math.min(first.y, second.y);
    return { x, y, width: Math.max(first.x + first.width, second.x + second.width) - x, height: Math.max(first.y + first.height, second.y + second.height) - y };
  };
  const window = union(region, destination);
  const whole = union({ x: 0, y: 0, width, height }, window);
  const crop = (rect: Region, channels: number, at: (x: number, y: number, channel: number) => number) => {
    const out = new Uint8Array(rect.width * rect.height * channels);
    for (let y = 0; y < rect.height; y++) for (let x = 0; x < rect.width; x++) for (let channel = 0; channel < channels; channel++) out[(y * rect.width + x) * channels + channel] = at(x + rect.x, y + rect.y, channel);
    return out;
  };
  const inside = (x: number, y: number) => x >= 0 && y >= 0 && x < width && y < height;
  const pixel = (x: number, y: number, channel: number) => (inside(x, y) ? source[(y * width + x) * 4 + channel]! : 0);
  const coverage = (x: number, y: number) => (covered(region, x, y) ? 255 : 0);
  const kind = filter === "lanczos" ? "lanczos3" : filter;
  const job = new TransformJob([width, height], [a, b, c, d, e, f], kind as ResampleFilterV1, "pixels", window);
  const read = job.sourceRect;
  const floating = new Uint8Array(window.width * window.height * 4);
  job.step(read ? crop(read, 4, pixel) : new Uint8Array(0), read ? crop(read, 1, coverage) : new Uint8Array(0), floating, window.width * window.height);
  dropFloating(crop(window, 4, pixel), crop(window, 1, coverage), floating);
  const pixels = crop(whole, 4, pixel);
  for (let y = 0; y < window.height; y++) pixels.set(floating.subarray(y * window.width * 4, (y + 1) * window.width * 4), ((window.y - whole.y + y) * whole.width + window.x - whole.x) * 4);
  return { whole, pixels: Buffer.from(pixels) };
};

test("the command schema admits every row and refuses an unknown filter", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  for (const row of fixture.cases) expect(validate({ layerId: "ink", target: "pixels", controls: row.controls, filter: row.filter })).toBe(true);
  expect(validate({ layerId: "ink", target: "pixels", controls: {}, filter: "cubic" })).toBe(false);
});

/** 🎯️ The selection coverage after the same transform, as the job samples it. */
const movedCoverage = ({ region, controls, filter }: Row, window: Region) => {
  const coverage = new Uint8Array(width * height);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) if (covered(region, x, y)) coverage[y * width + x] = 255;
  const job = new TransformJob([width, height], compose(controls), (filter === "lanczos" ? "lanczos3" : filter) as ResampleFilterV1, "mask", window);
  const read = job.sourceRect!;
  const source = new Uint8Array(read.width * read.height);
  for (let y = 0; y < read.height; y++) source.set(coverage.subarray((read.y + y) * width + read.x, (read.y + y) * width + read.x + read.width), y * read.width);
  const moved = new Uint8Array(window.width * window.height);
  job.step(source, undefined, moved, window.width * window.height);
  return moved;
};

test("the moved selection covers exactly what Sharp's transform of the lifted region covers", async () => {
  for (const row of fixture.cases as Row[]) {
    const { region, controls } = row;
    let shape = sharp(Buffer.alloc(region.width * region.height, 255), { raw: { width: region.width, height: region.height, channels: 1 } });
    if (controls.rotationDegrees) shape = shape.rotate(controls.rotationDegrees);
    if (controls.scaleX !== 1) shape = shape.resize(region.width * controls.scaleX, region.height * controls.scaleY, { kernel: "nearest" });
    const { info } = await shape.raw().toBuffer({ resolveWithObject: true });
    const window = { x: region.x + controls.translateX, y: region.y + controls.translateY, width: info.width, height: info.height };
    expect([...movedCoverage(row, window)]).toEqual(Array(info.width * info.height).fill(255));
  }
});

for (const row of fixture.cases as Row[])
  test(`the selection transform matches Sharp: ${row.name}`, async () => {
    const expected = await oracle(row);
    const actual = kernel(row);
    expect(actual.whole).toEqual(expected.whole);
    expect(actual.pixels.equals(expected.pixels)).toBe(true);
  });
