/** 🧪️ The shared reference fixture: thousands of images in several canonical lines, all of them sent to the dev route before an
 * archive names them, and a line that cannot be read stops the write. `@noble/hashes` addresses every blob and digests the
 * lines. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import { IndexedDbDouble } from "../../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { EncodeJob } from "../../../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import { referenceLineRoots } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🔗️stored-link/🟦️.ts";
import { imageReferenceLines, type ImageReference } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🖼️image-reference/🟦️.ts";
import fixture from "../../../../🔄️sync/🫧️blob-transfer/🧪️tests/🧫️fixtures/🖼️references/🔣️.json";
import { folderImageLines, noteArchiveImages, noteFolderImages, writeFolderImages, type FolderImagePorts } from "../🟦️.ts";

Object.assign(globalThis, { indexedDB: globalThis.indexedDB ?? new IndexedDbDouble().factory });

const hex = (bytes: Uint8Array): string => Buffer.from(bytes).toString("hex");
const blobs = new Map<string, Uint8Array>();
const references: ImageReference[] = Array.from({ length: fixture.images }, (_, at) => {
  const job = new EncodeJob(1, 1);
  job.step(Uint8Array.of(at & 255, at >> 8, 7, 255), blobs, Number.MAX_SAFE_INTEGER);
  return job.result!;
});
const lines = imageReferenceLines(references);

function ports(): FolderImagePorts & { readonly written: string[] } {
  const written: string[] = [];
  return {
    written,
    load: async (hash) => blobs.get(hash),
    request: async (url, init) => {
      const hash = new URL(url, "http://route.test").searchParams.get("hash")!;
      expect(hex(blake3(init.body as Uint8Array))).toBe(hash);
      written.push(hash);
      return new Response(null, { status: 200 });
    },
  };
}

test("thousands of images are named by several canonical lines and read back whole", () => {
  expect([blobs.size, lines.length]).toEqual([fixture.images, fixture.lines]);
  expect(hex(blake3(new TextEncoder().encode(lines.join("\n"))))).toBe(fixture.digest);
  expect(referenceLineRoots(lines)!.map((link) => link.hash)).toEqual(references.map((reference) => reference.root).sort());
});

test("a line naming a byte file walks its tree beside the images", () => {
  const named = referenceLineRoots([fixture.mixed.line])!;
  expect(named.length).toBe(fixture.mixed.line.split(",").length);
  expect(named.filter((link) => "holds" in link).map((link) => link.hash)).toEqual(fixture.mixed.images.map((image) => image.root));
  expect(named.length).toBeGreaterThan(fixture.mixed.images.length);
});

test("every image the lines name reaches the route before the archive", async () => {
  const route = ports(), document = {};
  noteArchiveImages(document, lines);
  await writeFolderImages(document, new AbortController().signal, route);
  expect(new Set(route.written).size).toBe(fixture.images);
});

test("a line that cannot be read stops the write and is never read as no images", async () => {
  for (const row of fixture.broken) {
    const broken = "joined" in row ? [lines.join(",")] : row.lines!;
    expect([row.name, referenceLineRoots(broken)]).toEqual([row.name, null]);
    const route = ports(), document = {};
    noteArchiveImages(document, [...lines.slice(0, 1), ...broken]);
    await expect(writeFolderImages(document, new AbortController().signal, route)).rejects.toThrow("blob.references-unreadable");
    expect(route.written).toEqual([]);
  }
});

test("a cancelled last response leaves its image reference pending for retry", async () => {
  const reference = imageReferenceLines(references.slice(-1));
  const document = {};
  noteFolderImages(document, reference);
  const control = new AbortController();
  const reason = new Error("cancel image transfer while accepting the final response");
  const route = ports();
  await expect(writeFolderImages(document, control.signal, {
    load: route.load,
    request: async (url, init) => {
      const response = await route.request(url, init);
      control.abort(reason);
      return response;
    },
  })).rejects.toBe(reason);
  expect(folderImageLines(document)).toEqual(reference);
  const retry = ports();
  await writeFolderImages(document, new AbortController().signal, retry);
  expect(retry.written).toEqual(route.written);
  expect(folderImageLines(document)).toEqual([]);
});
