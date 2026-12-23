/** ⏱️ Paint host costs that need no browser: 1500 × 1500 pixels, 20 layers. Run `bun <this file>` before and after a change. */
import sharp from "sharp";

const root = "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost";
const host = await import(`${root}/🟦️.tsx`);
const editing = await import(`${root}/✍️editing/🟦️.ts`);
const images = await import(`${root}/🖼️images/🟦️.ts`);

const SIDE = 1500, LAYERS = 20, PIXELS = SIDE * SIDE;

async function measure(label: string, run: () => unknown, repeat = 5): Promise<void> {
  const times: number[] = [];
  for (let index = 0; index < repeat; index++) {
    const start = performance.now();
    await run();
    times.push(performance.now() - start);
  }
  times.sort((a, b) => a - b);
  console.log(`${label}: median ${times[repeat >> 1]!.toFixed(2)} ms of ${repeat}`);
}

const assets: Record<string, { digest: string; mime: string; data: string }> = {};
for (let layer = 0; layer < LAYERS; layer++) {
  const raw = Buffer.alloc(PIXELS * 4);
  for (let index = 0; index < PIXELS; index++) {
    const x = index % SIDE, y = (index / SIDE) | 0, noise = (Math.imul(index ^ (layer << 24), 2654435761) >>> 29);
    raw[index * 4] = (x + layer * 9 + noise) & 255; raw[index * 4 + 1] = (y + noise) & 255; raw[index * 4 + 2] = ((x + y) >> 2) & 255; raw[index * 4 + 3] = 255;
  }
  const png = await sharp(raw, { raw: { width: SIDE, height: SIDE, channels: 4 } }).png({ compressionLevel: 6 }).toBuffer();
  assets[`layer-${layer}`] = { digest: `digest-${layer}`, mime: "image/png", data: png.toString("base64") };
}
const assetsJson = JSON.stringify(assets);
const documentJson = JSON.stringify({ layers: Object.keys(assets).map((key) => ({ kind: "pixel", id: key, imageKey: key, visible: true })) });
console.log(`assets JSON: ${assetsJson.length} characters, ${LAYERS} layers of ${SIDE} x ${SIDE}`);

const nativeParse = JSON.parse;
let parsedCharacters = 0, parses = 0;
JSON.parse = ((text: string, reviver?: Parameters<typeof nativeParse>[1]) => {
  if (text.length > 100_000) { parses++; parsedCharacters += text.length; }
  return nativeParse(text, reviver);
}) as typeof nativeParse;

const calls = { upload: 0, bytes: 0, share: 0, release: 0 };
const sink = {
  uploadRasterImageKey: (_: string, bytes: Uint8Array) => { calls.upload++; calls.bytes += bytes.byteLength; },
  shareRasterImageKey: () => { calls.share++; return true; },
  releaseRasterImageKey: () => { calls.release++; },
  holdsRasterImageKey: () => true,
};
const ledger = new images.Paint2dImageLedger(host.base64ToBytes);
ledger.sync(sink, assets);
console.log(`first sync: ${calls.upload} uploads, ${calls.bytes} bytes`);
const changed = { ...assets, "layer-3": { ...assets["layer-3"]!, digest: "digest-3b" } };
calls.upload = 0; calls.bytes = 0;
ledger.sync(sink, changed);
console.log(`sync after one layer changed: ${calls.upload} uploads, ${calls.bytes} bytes`);

parses = 0; parsedCharacters = 0;
const nextAssetsJson = JSON.stringify(changed);
host.paint2dPaintWitnessDom(documentJson, nextAssetsJson);
images.parsePaint2dAssets?.(nextAssetsJson);
console.log(`parses of one new assets string by witness and sync: ${images.parsePaint2dAssets ? parses : "2 (parser not exported)"}, ${parsedCharacters} characters`);
JSON.parse = nativeParse;

await measure("JSON.parse of the assets string", () => nativeParse(assetsJson));
await measure("base64ToBytes, one layer", () => host.base64ToBytes(assets["layer-0"]!.data));
await measure("base64ToBytes, 20 layers", () => { for (const asset of Object.values(assets)) host.base64ToBytes(asset.data); }, 3);

const nativeTimeout = globalThis.setTimeout;
let turns = 0;
globalThis.setTimeout = ((handler: () => void, delay?: number) => { turns++; return nativeTimeout(handler, delay); }) as typeof setTimeout;
const spans = Array.from({ length: SIDE }, (_, row) => ({ start: row * SIDE + 10, length: SIDE - 20, coverage: 255 }));
let mask = new Uint8Array(0);
turns = 0;
await measure("restoreSelection", async () => { mask = await editing.restoreSelection(spans, PIXELS); });
console.log(`restoreSelection: ${turns / 5} timer turns per run`);
turns = 0;
await measure("selectionSpans", () => editing.selectionSpans(mask));
console.log(`selectionSpans: ${turns / 5} timer turns per run`);

if (editing.paintSelectionOverlay) {
  turns = 0;
  const image = new Uint8ClampedArray(PIXELS * 4), alpha = new Uint8ClampedArray(PIXELS * 4);
  await measure("selection overlay pixels", () => editing.paintSelectionOverlay(mask, SIDE, image, alpha));
  console.log(`selection overlay: ${turns / 5} timer turns per run`);
} else {
  turns = 0;
  await measure("selection overlay pixels (loop as written in the component)", async () => {
    const w = SIDE, image = { data: new Uint8ClampedArray(PIXELS * 4) }, alpha = { data: new Uint8ClampedArray(PIXELS * 4) };
    for (let from = 0; from < mask.length; from += 32768) {
      for (let i = from; i < Math.min(from + 32768, mask.length); i++) {
        if (!mask[i]) continue;
        alpha.data[i * 4 + 3] = mask[i]!;
        const edge = i % w === 0 || i % w === w - 1 || i < w || i >= mask.length - w || !mask[i - 1] || !mask[i + 1] || !mask[i - w] || !mask[i + w];
        image.data.set(edge ? [255, 255, 255, 220] : [40, 120, 220, Math.round(mask[i]! * 0.2)], i * 4);
      }
      await new Promise<void>((resolve) => setTimeout(resolve, 0));
    }
  });
  console.log(`selection overlay: ${turns / 5} timer turns per run`);
}
globalThis.setTimeout = nativeTimeout;

console.log(`eyedropper readback: ${editing.paintSelectionOverlay ? 4 : PIXELS * 4} bytes through getImageData (by construction)`);
process.exit(0);
