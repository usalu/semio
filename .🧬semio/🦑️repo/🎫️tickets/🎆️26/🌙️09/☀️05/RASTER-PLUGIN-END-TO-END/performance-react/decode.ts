/** ⏱️ Exact decode of one layer image as the retouch preview calls it: correctness against `sharp` and time. */
import sharp from "sharp";
const { decodeImageSource } = await import("../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🟦️.ts");

for (const side of [16, 1500]) {
  const raw = Buffer.from(Uint8Array.from({ length: side * side * 4 }, (_, at) => at % 4 === 3 ? ((at >> 2) % side < 4 ? 0 : 255) : ((at >> 2) * (at % 4 + 1)) & 255));
  const data = (await sharp(raw, { raw: { width: side, height: side, channels: 4 } }).png().toBuffer()).toString("base64");
  const start = performance.now();
  try {
    const image = await decodeImageSource({ mime: "image/png", data, maxSourceBytes: data.length, maxBytes: data.length, maxPixels: 16777216, maxChunks: 65536 }, { workBudget: 262144, workGrant: { maximumItems: 262144, maximumCopyBytes: 536870912, maximumCapacityBytes: 536870912, maximumReleaseBytes: 0, maximumDepth: 1 } });
    console.log(`${side}: ${(performance.now() - start).toFixed(1)} ms, exact ${Buffer.from(image.pixels).equals(raw)}`);
  } catch (error) {
    console.log(`${side}: ${String(error)}`);
  }
}
process.exit(0);
