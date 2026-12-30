import { expect, test } from "bun:test";
import sharp from "sharp";
import law from "./🧫️row-encode.json";
import { RowEncodeJob, ReadJob } from "../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";

test("row encoding preserves dimensions, orientation and pixels", async () => {
  const pixels = Uint8Array.from(law.pixels);
  for (const orientation of law.orientations) {
    const blobs = new Map<string, Uint8Array>(), job = new RowEncodeJob(law.width, law.height, orientation, 8);
    let row = 0;
    while (!job.result) { while (row < law.height && job.wantsRow) job.accept(pixels.subarray(row * law.width * 4, ++row * law.width * 4)); job.step(blobs, 8); }
    const rotated = orientation === 1 ? Buffer.from(pixels) : await sharp(Buffer.from(pixels), { raw: { width: law.width, height: law.height, channels: 4 } }).withMetadata({ orientation }).tiff({ compression: "none" }).toBuffer().then(bytes => sharp(bytes).autoOrient().ensureAlpha().raw().toBuffer());
    const output = new Uint8Array(rotated.length), reader = new ReadJob(job.result, { x: 0, y: 0, width: job.result.width, height: job.result.height });
    while (!reader.progress.done) reader.step(output, blobs, 8);
    expect(Buffer.from(output).equals(rotated)).toBe(true);
    expect([job.result.width, job.result.height]).toEqual(orientation === 1 ? [law.width, law.height] : [law.height, law.width]);
  }
});
