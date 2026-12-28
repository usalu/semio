/** 🧪️ Documents with many photographs stay within the size the shell saves and opens again: saved through the shell's size
 * check into the browser data folder and requested again by a new page, over records held in memory. The archive is modelled, uncompressed, on what a layout
 * holds per picture: its link with the inline preview once in the snapshot, once in the edit that placed it and once in the
 * inverse a delete and its undo leave in the history. */
import assert from "node:assert/strict";
import { test } from "bun:test";
import sharp from "sharp";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";

import { browserFolderV1, type BrowserDocumentHeadV1, type BrowserDocumentRecordsV1 } from "../../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { archiveExcessV1, encodeSavableArchiveV1 } from "../../../💾️saved-state/📏️document-size/🟦️.ts";
import { PICTURE_INLINE_LOCAL, PICTURE_PREVIEW, picturePreviewV1, type PictureCodecV1, type PicturePreviewBoundsV1 } from "../../🟦️.ts";
import fixture from "../../🧫️fixtures/♻️reopen/🔣️.json";

const sharpCodec: PictureCodecV1 = async (file) => {
  const source = new Uint8Array(await file.arrayBuffer());
  const { data, info } = await sharp(source).raw().toBuffer({ resolveWithObject: true });
  const raw = { raw: { width: info.width, height: info.height, channels: info.channels } };
  return {
    width: info.width,
    height: info.height,
    opaque: true,
    encode: async (width, height, _type, quality) => new Uint8Array(await sharp(data, raw).resize(width, height, { fit: "fill" }).jpeg({ quality: Math.round((quality ?? 0.85) * 100) }).toBuffer()),
    close: () => undefined,
  };
};

const noisy = async () => {
  const noise = new Uint8Array(2000 * 1500 * 3);
  for (let at = 0, state = 1; at < noise.length; at += 1) noise[at] = (state = (Math.imul(state, 48271) >>> 0) % 2147483647) & 255;
  return new Blob([(await sharp(noise, { raw: { width: 2000, height: 1500, channels: 3 } }).jpeg({ quality: 90 }).toBuffer()) as Uint8Array<ArrayBuffer>]);
};
const previewOf = async (bounds: PicturePreviewBoundsV1) => (await picturePreviewV1(await noisy(), "image/jpeg", sharpCodec, new AbortController().signal, bounds)).dataUrl;

const archiveOf = (row: (typeof fixture.documents)[number], preview: string) => {
  const links = Array.from({ length: row.photographs }, (_, at) => ({ id: `link-${at}`, hash: `blake3:${at.toString(16).padStart(64, "0")}`, width: 4000, height: 3000, proxyDataUrl: preview, frame: "f".repeat(fixture.frameBytes) }));
  const story = "s".repeat(row.storyBytes);
  const text = new TextEncoder();
  return { parent_pack: text.encode(JSON.stringify({ links, story })), parent_spr: text.encode(JSON.stringify([...links, ...links, story])), members: [] };
};

const memory = (): BrowserDocumentRecordsV1 => {
  const heads = new Map<string, BrowserDocumentHeadV1>(), archives = new Map<string, Uint8Array>();
  return {
    head: async (key) => heads.get(key),
    heads: async () => [...heads.values()],
    archive: async (key) => archives.get(key),
    commit: async (head, archive) => void (heads.set(head.key, head), archives.set(head.key, archive)),
    remove: async () => undefined,
    removeIfUnchanged: async () => false,
    append: async () => undefined,
    events: async () => [],
  };
};
const page = (records: BrowserDocumentRecordsV1) => browserFolderV1({ records, locks: undefined, channel: { post: () => undefined, listen: () => () => undefined }, now: () => 0 });

test("every document of the fixture is saved and opens again with its pictures", async () => {
  const preview = await previewOf(PICTURE_INLINE_LOCAL);
  const records = memory();
  for (const row of fixture.documents) {
    const archive = archiveOf(row, preview);
    assert.equal(archiveExcessV1(archive), null, row.name);
    const url = `http://browser.invalid/?uri=${encodeURIComponent("folder:///@browser")}&documentId=${row.name}`;
    assert.equal((await page(records).request(url, { method: "PUT", body: encodeSavableArchiveV1(archive)!.slice().buffer }, "tab")).status, 200);
    const reopened = decodeDocumentArchiveBytes(new Uint8Array(await (await page(records).request(url, undefined, "next")).arrayBuffer()));
    assert.equal((JSON.parse(new TextDecoder().decode(reopened.parent_pack)) as { links: unknown[] }).links.length, row.photographs);
  }
}, 300_000);

test("compact previews fit the fixture budget for the same document whose working previews exceed it", async () => {
  const album = fixture.documents[2]!;
  const compact = await previewOf(PICTURE_INLINE_LOCAL);
  const working = await previewOf(PICTURE_PREVIEW);
  const budget = fixture.comparisonBudgetBytes;
  assert.ok(encodeSavableArchiveV1(archiveOf(album, compact), budget));
  const oversized = archiveOf(album, working);
  const excess = archiveExcessV1(oversized, budget);
  assert.equal(excess?.part, "document");
  assert.ok(excess.bytes > budget);
  assert.equal(encodeSavableArchiveV1(oversized, budget), null);
}, 300_000);
