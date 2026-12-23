/** 🧪️ The live preview composited over the layer equals the released stroke, with `sharp` as the compositor. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { paintStroke } from "../../../../../../../../../../🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import { LiveStroke, type LiveStrokeSpec } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import "./🪛️retouch.ts";
import "./🪛️stacks.ts";

const { width, height, clearColumns } = fixture.image;
const layer = Uint8Array.from({ length: width * height * 4 }, (_, at) => {
  const x = (at >> 2) % width, y = Math.floor((at >> 2) / width), channel = at % 4;
  if (x < clearColumns) return 0;
  return channel === 0 ? x * 5 : channel === 1 ? y * 7 : channel === 2 ? 255 - x * 3 : 255;
});
const checker = (w: number, h: number) => Uint8Array.from({ length: w * h * 4 }, (_, at) => at % 4 === 3 ? 255 : ((((at >> 2) % w) % 16 < 8) === (Math.floor((at >> 2) / w) % 16 < 8) ? 204 : 255));

async function over(below: Uint8Array | Uint8ClampedArray, above: Uint8Array | Uint8ClampedArray, w: number, h: number): Promise<Buffer> {
  const raw = { width: w, height: h, channels: 4 as const };
  return sharp(Buffer.from(below), { raw }).composite([{ input: Buffer.from(above), raw }]).raw().toBuffer();
}

function preview(spec: LiveStrokeSpec, path: readonly (readonly number[])[]): Uint8ClampedArray {
  const image = new Uint8ClampedArray(spec.width * spec.height * 4), stroke = new LiveStroke(spec, image);
  for (const point of path) stroke.extend([point[0]!, point[1]!]);
  return image;
}

const worst = (a: Uint8Array | Buffer, b: Uint8Array | Buffer) => a.reduce((most, value, at) => Math.max(most, Math.abs(value - b[at]!)), 0);
const path = fixture.path as [number, number][];

for (const row of fixture.cases) test(`the preview of a ${row.name} equals the released stroke`, async () => {
  const s = fixture.selection;
  const selection = "selected" in row ? Uint8Array.from({ length: width * height }, (_, at) => {
    const x = at % width, y = Math.floor(at / width);
    return x >= s.x && x < s.x + s.width && y >= s.y && y < s.y + s.height ? s.coverage : 0;
  }) : undefined;
  const erase = row.tool === "eraser", color = [...row.color, 255] as [number, number, number, number];
  const released = (await paintStroke({ width, height, pixels: layer }, path, { size: row.size, hardness: row.hardness, opacity: row.opacity, color, erase }, { selection })).pixels;
  const live = preview({ width, height, size: row.size, hardness: row.hardness, opacity: row.opacity, selection, ink: erase ? { kind: "checker" } : { kind: "color", color: [color[0], color[1], color[2]] } }, path);
  const paper = checker(width, height);
  const shown = erase ? await over(await over(paper, layer, width, height), live, width, height) : await over(layer, live, width, height);
  const expected = erase ? await over(paper, released, width, height) : Buffer.from(released);
  expect(worst(shown, expected)).toBeLessThanOrEqual(1);
  expect(worst(shown, erase ? await over(paper, layer, width, height) : Buffer.from(layer))).toBeGreaterThan(20);
});

test("appending a point changes only its own segment, however long the path is", () => {
  const spec: LiveStrokeSpec = { width: 512, height: 512, size: 20, hardness: 0.5, opacity: 1, ink: { kind: "color", color: [0, 0, 0] } };
  const stroke = new LiveStroke(spec, new Uint8ClampedArray(512 * 512 * 4));
  for (let index = 0; index < 400; index++) stroke.extend([20 + (index % 200) * 2, 20 + index]);
  expect(stroke.takeChanged()).not.toBeNull();
  stroke.extend([480, 40]);
  const changed = stroke.takeChanged()!;
  expect(changed.x).toBeGreaterThanOrEqual(408);
  expect(changed.y).toBeGreaterThanOrEqual(30);
  expect(changed.y + changed.height).toBeLessThanOrEqual(430);
  expect(stroke.takeChanged()).toBeNull();
});
