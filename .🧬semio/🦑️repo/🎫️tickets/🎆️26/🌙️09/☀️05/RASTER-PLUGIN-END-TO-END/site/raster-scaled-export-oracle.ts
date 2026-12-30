import assert from "node:assert/strict";
import sharp from "sharp";
import fixture from "./raster-scaled-export-fixture.json";

/** 🧩 Creates the neutral four-quadrant RGBA source. */
export function sourcePixels(): Buffer {
  const [width, height] = fixture.source as [number, number];
  const pixels = Buffer.alloc(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const quadrant = (y >= height / 2 ? 2 : 0) + (x >= width / 2 ? 1 : 0);
    pixels.set(fixture.quadrants[quadrant]!, (y * width + x) * 4);
  }
  return pixels;
}

/** 🔍 Decodes the real download and checks size, transparency and distinct colors. */
export async function verifyScaledExport(bytes: Buffer, format: "png" | "jpeg"): Promise<void> {
  const image = sharp(bytes);
  const metadata = await image.metadata();
  assert.equal(metadata.format, format);
  assert.deepEqual([metadata.width, metadata.height], fixture.output);
  const {data, info} = await image.ensureAlpha().raw().toBuffer({resolveWithObject:true});
  const [width, height] = fixture.output as [number, number];
  assert.equal(info.channels, 4);
  const sw = fixture.source[0]! * width / fixture.document[0]!;
  const sh = fixture.source[1]! * height / fixture.document[1]!;
  const left = (width - sw) / 2, top = (height - sh) / 2;
  const pixel = (x: number, y: number) => data.subarray((y * width + x) * 4, (y * width + x) * 4 + 4);
  if (format === "png") for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const inside = x >= left && x < left + sw && y >= top && y < top + sh;
    const quadrant = (y >= top + sh / 2 ? 2 : 0) + (x >= left + sw / 2 ? 1 : 0);
    assert.equal(pixel(x,y)[3], inside ? fixture.quadrants[quadrant]![3] : 0, "PNG alpha");
  }
  const samples = [[8,8,-1], ...fixture.quadrants.map((_, q) => [left + sw * (q % 2 ? .75 : .25), top + sh * (q >= 2 ? .75 : .25), q])];
  for (const [x, y, quadrant] of samples as [number,number,number][]) {
    const original = quadrant < 0 ? [0,0,0,0] : fixture.quadrants[quadrant]!;
    const actual = pixel(x,y);
    if (format === "jpeg") assert.equal(actual[3], 255, "JPEG alpha");
    for (let c = 0; c < 3; c++) {
      if (format === "png" && original[3] === 0) continue;
      const expected = format === "png" ? original[c]! : Math.round((original[c]! * original[3]! + fixture.background[c]! * (255 - original[3]!)) / 255);
      assert.ok(Math.abs(actual[c]! - expected) <= (format === "png" ? 2 : fixture.jpegTolerance), format + " sample " + quadrant + " channel " + c + ": " + actual[c] + " versus " + expected);
    }
  }
}
