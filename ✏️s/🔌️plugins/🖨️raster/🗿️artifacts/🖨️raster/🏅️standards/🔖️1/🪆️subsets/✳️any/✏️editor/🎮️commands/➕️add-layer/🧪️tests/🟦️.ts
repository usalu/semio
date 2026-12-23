/** 🧪️ Sharp confirms that a new pixel layer of the recorded size, centred on the origin, covers the whole canvas. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./🧫️fixtures/🔣️.json";

const { canvas } = fixture;

async function uncovered(width: number, height: number): Promise<number> {
  const left = -width / 2 - canvas.x;
  const top = -height / 2 - canvas.y;
  const layer = await sharp({ create: { width, height, channels: 3, background: "#ffffff" } })
    .extract({ left: Math.max(0, -left), top: Math.max(0, -top), width: Math.min(width, canvas.width), height: Math.min(height, canvas.height) })
    .png()
    .toBuffer();
  const data = await sharp({ create: { width: canvas.width, height: canvas.height, channels: 3, background: "#000000" } })
    .composite([{ input: layer, left: Math.max(0, left), top: Math.max(0, top) }])
    .raw()
    .toBuffer();
  return data.filter((sample) => sample === 0).length;
}

test("the recorded pixel size covers the canvas and the old fixed size does not", async () => {
  const pixel = fixture.cases.find((row) => row.kind === "pixel")!.expected!;
  expect(await uncovered(pixel.width, pixel.height)).toBe(0);
  expect(await uncovered(512, 512)).toBeGreaterThan(0);
});
