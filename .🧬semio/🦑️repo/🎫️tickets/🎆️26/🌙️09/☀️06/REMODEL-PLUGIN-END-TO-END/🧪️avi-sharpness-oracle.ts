import sharp from "sharp";
import { probeAviMjpeg } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🎞️avi-mjpeg/🟦️.ts";

sharp.concurrency(1);
const video = await probeAviMjpeg(Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/🧪️tests/🧫️fixtures/🎬️.avi"), new AbortController().signal);
if (!video || video.frames.length !== 45) throw Error("Exact AVI fixture did not produce 45 frames");
const scores: number[] = [];
for (const frame of video.frames) {
  const blob = video.source.slice(frame.offset, frame.offset + frame.size);
  const recompressed = await sharp(Buffer.from(await blob.arrayBuffer())).resize(320, 288).jpeg({ quality: 90 }).toBuffer();
  const { data, info } = await sharp(recompressed).toColourspace("b-w").raw().toBuffer({ resolveWithObject: true });
  const { width, height, channels } = info;
  if (width !== 320 || height !== 288 || channels !== 1) throw Error("Unexpected sharp raster dimensions");
  let energy = 0;
  for (let y = 1; y < height - 1; y++) for (let x = 1; x < width - 1; x++) {
    const center = y * width + x;
    const dx = 3 * (data[center - width + 1]! - data[center - width - 1]! + data[center + width + 1]! - data[center + width - 1]!) + 10 * (data[center + 1]! - data[center - 1]!);
    const dy = 3 * (data[center + width - 1]! - data[center - width - 1]! + data[center + width + 1]! - data[center - width + 1]!) + 10 * (data[center + width]! - data[center - width]!);
    energy += dx * dx + dy * dy;
  }
  scores.push(energy / ((width - 2) * (height - 2)));
}
for (const threshold of [0, 0.3]) {
  const rolling: number[] = [], refused: { index: number; relative: number }[] = [];
  let minimum = Infinity;
  for (const [index, score] of scores.entries()) {
    if (rolling.length >= 3) {
      const median = [...rolling].sort((a, b) => a - b)[Math.floor(rolling.length / 2)]!;
      const relative = score / median;
      minimum = Math.min(minimum, relative);
      if (score < threshold * median) {
        refused.push({ index, relative });
        continue;
      }
    }
    if (rolling.length === 15) rolling.shift();
    rolling.push(score);
  }
  console.log(JSON.stringify({ threshold, frames: scores.length, refused, minimum }));
}
