/** 🧪️ Runs release fixtures through the editor browser codec in installed Chromium. */
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import sharp from "sharp";
import fixture from "./raster-byte-limit-resize.json" with { type: "json" };
import orientationFixture from "./raster-browser-webp-orientation.json" with { type: "json" };
import { makeRasterByteLimitPngV1 } from "./raster-byte-limit-resize-gate.ts";

const codecSource = new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📷️picture-import/🟦️.ts", import.meta.url);
const limitSource = new URL("../📐️picture-limit/🟦️.ts", codecSource);
const lawSource = new URL("../📐️picture-limit/🧪️tests/🔣️.json", codecSource);
const { browserExtent } = await Bun.file(fileURLToPath(lawSource)).json() as { browserExtent: Array<{
  format: "png" | "jpeg" | "webp"; width: number; height: number; orientation: number; bounded: boolean;
}> };
async function browserModule(path: URL): Promise<string> {
  const built = await Bun.build({
    entrypoints: [fileURLToPath(path)],
    target: "browser",
    format: "esm",
    plugins: [{
      name: "isolate-picture-bounds-policy",
      setup(build) {
        build.onResolve({ filter: /🎚️grant\/🟦️\.ts$/u }, () => ({ path: "/unused-memory-policy.js", external: true }));
      },
    }],
  });
  assert.ok(built.success);
  return built.outputs[0]!.text();
}
const [codec, pictureLimit] = await Promise.all([browserModule(codecSource), browserModule(limitSource)]);
const extentFiles = new Map<string, { bytes: Buffer; type: string }>();
for (const [index, row] of browserExtent.entries()) {
  const bytes = await sharp({ create: { width: row.width, height: row.height, channels: 3, background: "#436a83" } })
    .withMetadata({ orientation: row.orientation }).toFormat(row.format).toBuffer();
  extentFiles.set(`/extent-${index}.${row.format}`, { bytes, type: `image/${row.format}` });
}
const png = await makeRasterByteLimitPngV1();
extentFiles.set("/broken.png", { bytes: png.subarray(0, 33), type: "image/png" });
const source = Uint8Array.from(orientationFixture.pixels.flat());
const frames = new Map<number, Buffer>();
for (const orientation of orientationFixture.orientations) {
  frames.set(orientation, await sharp(source, { raw: { width: orientationFixture.width, height: orientationFixture.height, channels: 4 } }).withMetadata({ orientation }).webp({ lossless: true }).toBuffer());
}
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const pathname = new URL(request.url).pathname;
    const frame = frames.get(Number(/^\/orientation-([1-8])\.webp$/u.exec(pathname)?.[1]));
    if (frame) return new Response(new Uint8Array(frame), { headers: { "content-type": "image/webp" } });
    const extentFile = extentFiles.get(pathname);
    if (extentFile) return new Response(new Uint8Array(extentFile.bytes), { headers: { "content-type": extentFile.type } });
    switch (pathname) {
      case "/fixture.png": return new Response(new Uint8Array(png), { headers: { "content-type": "image/png" } });
      case "/codec.js": return new Response(codec, { headers: { "content-type": "text/javascript" } });
      case "/limit.js": return new Response(pictureLimit, { headers: { "content-type": "text/javascript" } });
      case "/unused-memory-policy.js": return new Response(
        'export const GUEST_MEMORY_GRANT_V1 = {}; export function guestMemoryGrantBytesV1(){ throw Error("The extent probe takes an explicit budget"); }',
        { headers: { "content-type": "text/javascript" } },
      );
      default: return new Response("<!doctype html><title>Raster resize fixture</title>", { headers: { "content-type": "text/html" } });
    }
  },
});
try {
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage();
    await page.goto(server.url.toString());
    const measured = await page.evaluate(async ({ fileBytes, outputSide }) => {
      const moduleUrl = new URL("/codec.js", location.href).href;
      const { browserPictureCodec } = await import(moduleUrl);
      const context = OffscreenCanvasRenderingContext2D.prototype;
      const readAlpha = context.getImageData;
      let readbacks = 0;
      context.getImageData = function (...args) {
        readbacks++;
        return readAlpha.apply(this, args);
      };
      const file = await (await fetch("/fixture.png")).blob();
      if (file.size !== fileBytes) throw new Error("The browser received the wrong file size");
      const image = await browserPictureCodec(file);
      try {
        return {
          source: [image.width, image.height],
          output: Array.from(await image.encode(outputSide, outputSide, "image/png")),
          readbacks,
        };
      } finally { image.close(); }
    }, { fileBytes: fixture.fileBytes, outputSide: fixture.outputSide });
    assert.deepEqual(measured.source, [fixture.inputSide, fixture.inputSide]);
    assert.equal(measured.readbacks, 0);
    assert.ok(measured.output.length < fixture.maximumBytes);
    const { data, info } = await sharp(Uint8Array.from(measured.output)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.deepEqual([info.width, info.height, info.channels], [fixture.outputSide, fixture.outputSide, 4]);
    assert.deepEqual(data, Buffer.alloc(data.length, Buffer.from(fixture.rgba)));
    console.log(`Chromium decoded ${fixture.fileBytes} PNG bytes and preserved every pixel of the ${info.width} × ${info.height} resize with no pixel readback.`);
    const mismatches: number[] = [];
    for (const [orientation, frame] of frames) {
      const expected = await sharp(frame).autoOrient().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      const { source, png } = await page.evaluate(async (orientation) => {
        const { browserPictureCodec } = await import(new URL("/codec.js", location.href).href);
        const file = await (await fetch(`/orientation-${orientation}.webp`)).blob();
        const image = await browserPictureCodec(file);
        try {
          return { source: [image.width, image.height], png: Array.from(await image.encode(image.width, image.height, "image/png")) };
        } finally { image.close(); }
      }, orientation);
      const measured = await sharp(Uint8Array.from(png)).ensureAlpha().raw().toBuffer();
      if (source[0] !== expected.info.width || source[1] !== expected.info.height || !measured.equals(expected.data)) mismatches.push(orientation);
    }
    assert.deepEqual(mismatches, [], "WebP orientation must agree with Sharp at every pixel");
    console.log(`Chromium WebP orientation matched Sharp for all ${frames.size} source orientations.`);
    for (const [index, row] of browserExtent.entries()) {
      const path = `/extent-${index}.${row.format}`;
      const expected = (await sharp(extentFiles.get(path)!.bytes).metadata()).autoOrient;
      const result = await page.evaluate(async (path) => {
        const { oversizedPictureV1 } = await import(new URL("/limit.js", location.href).href);
        const { browserPictureCodec } = await import(new URL("/codec.js", location.href).href);
        const blob = await (await fetch(path)).blob();
        const file = new File([blob], path.slice(1), { type: blob.type });
        const original = window.createImageBitmap;
        const decoded: { width: number; height: number; probe: boolean }[] = [];
        window.createImageBitmap = (async (input: Blob, options?: ImageBitmapOptions) => {
          const image = await original.call(window, input, options);
          decoded.push({ width: image.width, height: image.height, probe: options?.resizeWidth !== undefined });
          return image;
        }) as typeof createImageBitmap;
        try {
          const offer = await oversizedPictureV1(file, { maximumPixels: 10_000, maximumBytes: file.size }, browserPictureCodec);
          return { width: offer?.width, height: offer?.height, decoded };
        } finally { window.createImageBitmap = original; }
      }, path);
      assert.deepEqual([result.width, result.height], [expected.width, expected.height], path);
      assert.equal(result.decoded.length, 1, path);
      const first = result.decoded[0]!;
      assert.equal(first.probe, row.bounded, path);
      if (row.bounded) assert.ok(Math.max(first.width, first.height) <= 128, path);
    }
    console.log(`Chromium resize offers matched Sharp for all ${browserExtent.length} extent probes, including the ambiguous fallback.`);
    const brokenOffered = await page.evaluate(async () => {
      const { oversizedPictureV1 } = await import(new URL("/limit.js", location.href).href);
      const { browserPictureCodec } = await import(new URL("/codec.js", location.href).href);
      const blob = await (await fetch("/broken.png")).blob();
      const file = new File([blob], "broken.png", { type: blob.type });
      return Boolean(await oversizedPictureV1(file, { maximumPixels: 1, maximumBytes: file.size }, browserPictureCodec));
    });
    assert.equal(brokenOffered, false, "A PNG header without image data must not produce an offer");
    const shared = await page.evaluate(async () => {
      const { browserPictureCodec, readImportedFilesV1, PICTURE_INLINE_LOCAL } = await import(new URL("/codec.js", location.href).href);
      const blob = await (await fetch("/extent-0.png")).blob();
      const file = new File([blob], "upright.png", { type: blob.type });
      const original = window.createImageBitmap.bind(window);
      let decoded = 0, closed = 0, working: number[] = [];
      window.createImageBitmap = (async (input: Blob, options?: ImageBitmapOptions) => {
        const image = await original(input, options);
        const close = image.close.bind(image);
        decoded++;
        image.close = () => { closed++; close(); };
        return image;
      }) as typeof createImageBitmap;
      try {
        const [opened] = await readImportedFilesV1([file], file.size, {
          codec: browserPictureCodec, inline: PICTURE_INLINE_LOCAL,
          keeper: { keep: async (_file: File, _type: string, options: { preview: Uint8Array }) => {
            if (closed !== 1) throw Error("The shared bitmap was still acquired at storage admission");
            working = Array.from(options.preview);
            return "original";
          } },
          other: () => { throw Error("The PNG was not recognized"); },
          tooLarge: () => new Error("The PNG was unexpectedly refused"),
          notKept: () => { throw Error("The original was unexpectedly unavailable"); },
        }, { signal: new AbortController().signal, progress: () => {} });
        return { decoded, closed, working, inline: opened.contents, original: opened.args };
      } finally { window.createImageBitmap = original; }
    });
    assert.deepEqual([shared.decoded, shared.closed], [1, 1]);
    assert.deepEqual(shared.original, { original: "original", width: 400, height: 800 });
    assert.deepEqual((await sharp(Uint8Array.from(shared.working)).metadata()).autoOrient, { width: 400, height: 800 });
    const compact = await sharp(Buffer.from(shared.inline.split(",")[1]!, "base64")).metadata();
    assert.deepEqual([compact.width, compact.height], [128, 256]);
    console.log("Chromium produced both document preview sizes from one bitmap closed before archival.");



  } finally { await browser.close(); }
} finally { await server.stop(true); }
