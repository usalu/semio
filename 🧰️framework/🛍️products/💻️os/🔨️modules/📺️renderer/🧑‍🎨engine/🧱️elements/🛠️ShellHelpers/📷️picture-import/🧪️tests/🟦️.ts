/** 🧪️ What an imported picture becomes: a bounded preview turned as its EXIF orientation says, checked with `sharp`, and a
 * kept original. `sharp` also stands in for the browser's decoder; `@noble/hashes` is the address oracle. */
import assert from "node:assert/strict";
import { test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import sharp from "sharp";

import { browserBlobStore } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { browserDocumentOriginals } from "../../🗄️document-originals/🟦️.ts";
import { mediaPortsV1, routeMediaFileV1 } from "../../🖼️media-clipboard/🧭️route/🟦️.ts";
import { PICTURE_INLINE_LOCAL, PICTURE_ORIGINAL_BYTES_ARG, PICTURE_PREVIEW, picturePortV1, readImportedFilesV1, type PictureCodecV1, type PicturePreviewBoundsV1 } from "../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";

const sharpCodec: PictureCodecV1 = async (file) => {
  const source = new Uint8Array(await file.arrayBuffer());
  const { data, info } = await sharp(source).rotate().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const raw = { raw: { width: info.width, height: info.height, channels: 4 as const } };
  return {
    width: info.width,
    height: info.height,
    opaque: (await sharp(data, raw).stats()).isOpaque,
    encode: async (width, height, mediaType, quality) => {
      const scaled = sharp(data, raw).resize(width, height, { fit: "fill" });
      return new Uint8Array(await (mediaType === "image/jpeg" ? scaled.jpeg({ quality: Math.round((quality ?? 0.85) * 100) }) : scaled.png()).toBuffer());
    },
    close: () => undefined,
  };
};

const gradient = (width: number, height: number, alpha: number | undefined) => {
  const channels = alpha === undefined ? 3 : 4;
  const data = new Uint8Array(width * height * channels);
  for (let y = 0, at = 0; y < height; y += 1)
    for (let x = 0; x < width; x += 1, at += channels) data.set(alpha === undefined ? [x & 255, y & 255, (x + y) & 255] : [x >> 3, y >> 3, 90, Math.round(alpha * 255)], at);
  return sharp(data, { raw: { width, height, channels } });
};

const pictureFile = async (row: (typeof fixture.pictures)[number]) => {
  const picture = gradient(row.stored[0]!, row.stored[1]!, row.alpha).withMetadata({ orientation: row.orientation });
  return new File([await (row.format === "jpeg" ? picture.jpeg({ quality: 92 }) : picture.png()).toBuffer()], row.name);
};

const nobody = { saved: async () => [], open: async () => [], claim: () => undefined };
const originalsOf = (double: IndexedDbDouble) => browserDocumentOriginals(() => browserBlobStore({ factory: double.factory }), nobody);
const ports = (double: IndexedDbDouble, lost: string[] = [], inline: PicturePreviewBoundsV1 = PICTURE_PREVIEW) => ({
  keeper: originalsOf(double).keeperFor(undefined),
  inline,
  codec: sharpCodec,
  other: async (file: File) => ({ name: file.name, contents: "data:application/octet-stream;base64," }),
  tooLarge: (file: File) => new Error(`too large ${file.name}`),
  notKept: (name: string) => void lost.push(name),
});
const control = () => ({ signal: new AbortController().signal, progress: () => undefined });
const decoded = (url: string) => Buffer.from(url.slice(url.indexOf(",") + 1), "base64");

test("the fixture states the bounds the module holds", () => {
  assert.deepEqual([PICTURE_PREVIEW, PICTURE_INLINE_LOCAL], [fixture.preview, fixture.inline]);
});

for (const row of fixture.pictures) {
  test(`${row.name} arrives as a bounded preview that names its kept original`, async () => {
    const file = await pictureFile(row);
    const double = new IndexedDbDouble();
    const [opened] = await readImportedFilesV1([file], fixture.originalBytes, ports(double), control());
    const original = new Uint8Array(await file.arrayBuffer());
    assert.deepEqual(opened!.args, { original: Buffer.from(blake3(original)).toString("hex"), width: row.size[0], height: row.size[1] });
    assert.ok(opened!.contents.length <= fixture.preview.characters);
    const preview = await sharp(decoded(opened!.contents)).metadata();
    assert.equal(preview.format, row.previewFormat);
    assert.deepEqual([preview.width, preview.height], row.preview);
    if (row.unchanged) assert.deepEqual(new Uint8Array(decoded(opened!.contents)), original);
    const kept = await originalsOf(double).portFor(undefined).open({ linkId: "link", hash: `blake3:${opened!.args!.original}` }, new AbortController().signal);
    assert.equal(kept.length, file.size);
  }, 300_000);
}

test("a noisy 12 megapixel photograph still fits the preview bound and keeps every byte", async () => {
  const noise = new Uint8Array(4000 * 3000 * 3);
  for (let at = 0, state = 1; at < noise.length; at += 1) noise[at] = (state = (Math.imul(state, 48271) >>> 0) % 2147483647) & 255;
  const file = new File([await sharp(noise, { raw: { width: 4000, height: 3000, channels: 3 } }).jpeg({ quality: 90 }).toBuffer()], "photo.jpg");
  assert.ok(file.size > 8 * 1024 * 1024 && file.size <= fixture.originalBytes, `${file.size}`);
  const [opened] = await readImportedFilesV1([file], fixture.originalBytes, ports(new IndexedDbDouble()), control());
  assert.ok(opened!.contents.length <= fixture.preview.characters);
  assert.deepEqual([opened!.args!.width, opened!.args!.height], [4000, 3000]);
}, 300_000);

test("a picture whose original cannot be kept arrives as its preview and is named", async () => {
  const file = await pictureFile(fixture.pictures[0]!);
  const double = new IndexedDbDouble();
  double.quota = 1024;
  const lost: string[] = [];
  const [opened] = await readImportedFilesV1([file], fixture.originalBytes, ports(double, lost), control());
  assert.equal(opened!.args, undefined);
  assert.equal((await sharp(decoded(opened!.contents)).metadata()).width, 1024);
  assert.deepEqual(lost, [file.name]);
}, 300_000);

test("a picture beyond the original bound is refused and other files pass through", async () => {
  const double = new IndexedDbDouble();
  await assert.rejects(readImportedFilesV1([await pictureFile(fixture.pictures[0]!)], 16, ports(double), control()), /too large/);
  const [opened] = await readImportedFilesV1([new File(["0 SECTION"], "plan.dxf")], 16, ports(double), control());
  assert.equal(opened!.args, undefined);
}, 300_000);

test("a command that declares picture originals takes pasted pictures beyond its file limit", () => {
  const command = { id: "importFile", args: [{ id: "clipboardMedia", schema: { options: [{ value: "image/jpeg" }, { value: "application/pdf" }] } }, { id: "clipboardMediaBytes", schema: { max: 8 } }, { id: PICTURE_ORIGINAL_BYTES_ARG, schema: { max: 64 } }] };
  assert.deepEqual(picturePortV1({ commands: [command], modes: [] } as never), { action: "importFile", maximumBytes: 64 });
  assert.equal(picturePortV1({ commands: [command], modes: [] } as never, "other"), undefined);
  const media = mediaPortsV1([command]);
  const route = (head: number[], size: number) => routeMediaFileV1(media, { declaredType: "application/pdf", size, head: Uint8Array.from(head) }).kind;
  assert.deepEqual([route([0xff, 0xd8, 0xff], 40), route([0xff, 0xd8, 0xff], 65), route([], 9)], ["import", "too-large", "too-large"]);
});


test("a document saved in the browser holds a small preview beside the working one kept with the original", async () => {
  const file = await pictureFile(fixture.pictures[0]!);
  const double = new IndexedDbDouble();
  const [opened] = await readImportedFilesV1([file], fixture.originalBytes, ports(double, [], PICTURE_INLINE_LOCAL), control());
  assert.ok(opened!.contents.length <= fixture.inline.characters);
  const inline = (await sharp(decoded(opened!.contents)).metadata()).width!;
  assert.ok(inline >= 128 && inline <= fixture.inline.side, `${inline}`);
  assert.deepEqual([opened!.args!.width, opened!.args!.height], [4000, 3000]);
  const working = await originalsOf(double).portFor(undefined).open({ linkId: "link", hash: `blake3:${opened!.args!.original}`, side: 1024 }, new AbortController().signal);
  assert.equal((await sharp(await working.read(0, working.length, new AbortController().signal)).metadata()).width, 1024);
}, 300_000);

test("without a kept original the document holds the working preview", async () => {
  const double = new IndexedDbDouble();
  double.quota = 1024;
  const [opened] = await readImportedFilesV1([await pictureFile(fixture.pictures[0]!)], fixture.originalBytes, ports(double, [], PICTURE_INLINE_LOCAL), control());
  assert.equal((await sharp(decoded(opened!.contents)).metadata()).width, 1024);
}, 300_000);
