/** 🌐️ Compares pending preview sizes to independently oriented source images. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { chromium, webkit } from "playwright";
import sharp from "sharp";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🧪️tests/bitmap-sizing.json" with { type: "json" };
import metadataScan from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🧪️tests/webp-metadata-io.json" with { type: "json" };

const bundle = await readFile(process.argv[2], "utf8");
const noisyWebp = {
  id: "metadata-webp", format: "webp", width: metadataScan.ordinaryWidth, height: metadataScan.ordinaryHeight,
  orientation: metadataScan.orientation, preview: [metadataScan.ordinaryHeight, metadataScan.ordinaryWidth],
  upright: [metadataScan.ordinaryHeight, metadataScan.ordinaryWidth], meter: true,
};

const webpCases = [noisyWebp, ...metadataScan.browserCases];

function withWebpMetadataPages(raw) {
  let exif = 12;
  while (exif + 8 <= raw.length && raw.toString("ascii", exif, exif + 4) !== "EXIF") {
    const length = raw.readUInt32LE(exif + 4);
    exif += 8 + length + (length & 1);
  }
  assert.equal(raw.toString("ascii", exif, exif + 4), "EXIF");
  const metadata = Buffer.alloc(metadataScan.shortRunChunks * 8);
  for (let at = 0; at < metadata.length; at += 8) metadata.write("JUNK", at, "ascii");
  const result = Buffer.concat([raw.subarray(0, exif), metadata, raw.subarray(exif)]);
  result.writeUInt32LE(result.length - 8, 4);
  return result;
}

const specimens = await Promise.all([...fixture.cases, ...webpCases].map(async entry => {
  const { width, height } = entry;
  const colours = [[212,32,55],[14,140,165],[30,55,195],[218,168,28]];
  const source = Buffer.alloc(width * height * 3);
  for (let y=0;y<height;y++) for (let x=0;x<width;x++) source.set(colours[Number(x>=width/2)+2*Number(y>=height/2)], (y*width+x)*3);
  const encoded = await sharp(source, { raw: { width, height, channels: 3 } }).withMetadata({ orientation: entry.orientation })
    .toFormat(entry.format, entry.format === "webp" ? { lossless: true } : {}).toBuffer();
  const image = entry.meter ? withWebpMetadataPages(encoded) : encoded;
  const upright = await sharp(image).autoOrient().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([upright.info.width, upright.info.height], entry.upright, entry.id);
  const reference = await sharp(upright.data, { raw: upright.info }).resize(1024, 1024, { fit: "inside", withoutEnlargement: true }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const { width: previewWidth, height: previewHeight } = reference.info;
  assert.deepEqual([previewWidth, previewHeight], entry.preview, entry.id);
  const points = [[0.25,0.25],[0.75,0.25],[0.25,0.75],[0.75,0.75]].map(([x,y]) => [Math.floor(x*previewWidth),Math.floor(y*previewHeight)]);
  const coloursExpected = points.map(([x,y]) => {
    const start = (y*previewWidth+x)*4;
    return Array.from(reference.data.subarray(start,start+4));
  });
  return { ...entry, bytes: image.toString("base64"), points, coloursExpected };
}));

for (const engine of [chromium, webkit]) {
  test(`${engine.name()} preserves the full bounded preview and upright extent`, { timeout: 25000 }, async context => {
    const browser = await engine.launch({ timeout: 12000, ...(engine === chromium ? { channel: "chrome" } : {}) });
    try {
      const page = await browser.newPage();
      const actual = await page.evaluate(async ({ bundle, specimens }) => {
        const url = URL.createObjectURL(new Blob([bundle], { type: "text/javascript" }));
        const { decodePendingPictureV1, browserPictureCodec } = await import(url);
        URL.revokeObjectURL(url);
        const sizes = [];
        for (const { id, format, bytes, points, meter } of specimens) {
          const source = new Blob([Uint8Array.from(atob(bytes), value => value.charCodeAt(0))], { type: "image/" + format });
          const reads = [];
          if (meter) {
            const slice = source.slice.bind(source);
            source.slice = (start, end, type) => {
              const chunk = slice(start, end, type);
              const read = chunk.arrayBuffer.bind(chunk);
              chunk.arrayBuffer = () => { reads.push([start, end]); return read(); };
              return chunk;
            };
          }
          const decoded = await decodePendingPictureV1(source, () => true);
          if (!decoded) { sizes.push({ id, unavailable: true }); continue; }
          const canvas = new OffscreenCanvas(decoded.image.width, decoded.image.height);
          const context = canvas.getContext("2d");
          context.drawImage(decoded.image, 0, 0);
          const colours = points.map(([x,y]) => Array.from(context.getImageData(x,y,1,1).data));
          const previewReads = reads.slice();
          let imported;
          if (format === "webp") {
            const image = await browserPictureCodec(source);
            const [width, height] = [decoded.image.width, decoded.image.height];
            const png = await image.encode(width, height, "image/png", 1);
            const encoded = await createImageBitmap(new Blob([png], { type: "image/png" }));
            context.clearRect(0, 0, width, height);
            context.drawImage(encoded, 0, 0);
            imported = {
              upright: [image.width, image.height],
              colours: points.map(([x,y]) => Array.from(context.getImageData(x,y,1,1).data)),
            };
            image.close();
            encoded.close();
          }
          sizes.push({ id, preview: [decoded.image.width, decoded.image.height], upright: [decoded.width, decoded.height], colours, reads: previewReads, imported });
          decoded.image.close();
        }
        return sizes;
      }, { bundle, specimens });
      context.diagnostic(JSON.stringify(actual));
      assert.deepEqual(actual.map(({ colours, reads, imported, ...sizes }) => sizes), specimens.map(({ id, preview, upright }) => ({ id, preview, upright })));
      for (const [index, measured] of actual.entries()) {
        const { coloursExpected, meter } = specimens[index];
        if (meter) {
          assert.deepEqual(measured.reads[0], [0, metadataScan.prefixBytes]);
          assert(measured.reads.length < 12, "WebP metadata reads must be batched");
          assert(measured.reads.every(([start, end]) => end - start <= metadataScan.pageBytes));
        }
        if (measured.imported) {
          assert.deepEqual(measured.imported.upright, measured.upright, measured.id);
          assert.deepEqual(measured.imported.colours, measured.colours, measured.id);
        }
        assert(measured.colours.every((rgba, point) => rgba.every((value, channel) => Math.abs(value-coloursExpected[point][channel]) <= 8)), measured.id);
      }
    } finally { await browser.close(); }
  });
}
