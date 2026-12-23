/** 🧪️ The shared content fixtures against `@noble/hashes`, Ajv and sharp. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import Ajv from "ajv";
import sharp from "sharp";

import { awaitContent, contentChunkCount, ContentFault, CONTENT_CHUNK_BYTES, CONTENT_UNREFERENCED_GRACE_MS, ingestContent, memoryContentStore, parseContentReference, referencedContent, transferContent, type ContentReference, type ContentSource } from "../🟦️.ts";
import { probeContentImage } from "../📏️probe/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

const noise = (seed: number, length: number) => {
  let state = seed >>> 0;
  return Uint8Array.from({ length }, () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) >>> 24);
};
const oracle = (bytes: Uint8Array) => Buffer.from(blake3(bytes)).toString("hex");
const faultOf = (run: () => unknown) => {
  try {
    run();
    return null;
  } catch (error) {
    return (error as ContentFault).code;
  }
};

test("references are admitted like the schema admits them", () => {
  const valid = new Ajv({ strict: false }).compile(schema);
  for (const row of fixture.references) {
    expect(faultOf(() => parseContentReference(row.value)), row.name).toBe(row.fault as never);
    expect(valid(row.value), row.name).toBe(row.fault === null);
  }
});

test("a file travels in verified chunks and resumes where it stopped", async () => {
  expect(fixture.chunkBytes).toBe(CONTENT_CHUNK_BYTES);
  for (const file of fixture.files) {
    const bytes = noise(file.seed, file.reference.byteSize), author = memoryContentStore(), peer = memoryContentStore(), arrived: string[] = [];
    peer.subscribe(digest => arrived.push(digest));
    const reference = await ingestContent(author, bytes, file.reference.mediaType as ContentReference["mediaType"]);
    expect(reference, file.name).toEqual(file.reference as ContentReference);
    expect(reference.digest).toBe(oracle(bytes));
    expect(contentChunkCount(reference.byteSize)).toBe(file.chunks.length);
    let allowed = 1;
    const interrupted: ContentSource = { getChunk: async (wanted, ordinal) => (allowed-- > 0 ? author.getChunk(wanted, ordinal) : undefined) };
    const first = await transferContent(interrupted, peer, reference);
    expect(first.state).toBe(file.chunks.length > 1 ? "waiting" : "complete");
    expect((await peer.missing(reference)).length).toBe(file.chunks.length - 1);
    if (file.chunks.length > 1) expect(await peer.read(reference)).toBeUndefined();
    expect((await transferContent(author, peer, reference)).state).toBe("complete");
    for (const [ordinal, digest] of file.chunks.entries()) expect((await peer.getChunk(reference, ordinal))!.digest).toBe(digest);
    expect(oracle((await peer.read(reference))!)).toBe(reference.digest);
    expect(arrived).toEqual([reference.digest]);
  }
});

test("damaged chunks and damaged files are refused and asked for again", async () => {
  const bytes = noise(9, CONTENT_CHUNK_BYTES + 7), author = memoryContentStore(), peer = memoryContentStore();
  const reference = await ingestContent(author, bytes, "image/png"), chunk = (await author.getChunk(reference, 1))!;
  await expect(peer.putChunk(reference, 1, { bytes: chunk.bytes.map(byte => byte ^ 1), digest: chunk.digest })).rejects.toThrow("content.damaged");
  const wrong = { ...reference, digest: "0".repeat(64) };
  await peer.putChunk(wrong, 0, (await author.getChunk(reference, 0))!);
  await expect(peer.putChunk(wrong, 1, chunk)).rejects.toThrow("content.damaged");
  expect(await peer.missing(wrong)).toEqual([0, 1]);
});

test("content nobody has yet is asked for again with growing pauses until cancelled", async () => {
  const author = memoryContentStore(), peer = memoryContentStore(), pauses: number[] = [];
  const reference = await ingestContent(author, noise(5, 10), "font/ttf"), abort = new AbortController();
  const source: ContentSource = { getChunk: async (wanted, ordinal) => (pauses.length < 8 ? undefined : author.getChunk(wanted, ordinal)) };
  await awaitContent(source, peer, reference, { pause: async milliseconds => void pauses.push(milliseconds) });
  expect(pauses).toEqual([500, 1000, 2000, 4000, 8000, 16000, 30000, 30000]);
  await expect(awaitContent({ getChunk: async () => undefined }, memoryContentStore(), reference, { signal: abort.signal, pause: async () => abort.abort() })).rejects.toThrow();
});

test("content stays while a document or an undo step names it and goes after the grace period", async () => {
  let clock = 0;
  const store = memoryContentStore(() => clock);
  const first = await ingestContent(store, noise(1, 10), "image/png"), second = await ingestContent(store, noise(2, 10), "image/png");
  const history = [{ forward: { asset: { content: second } }, inverse: { asset: { content: first } } }];
  await store.keep("document-a", referencedContent(history));
  await store.keep("document-b", [first]);
  clock += CONTENT_UNREFERENCED_GRACE_MS;
  expect(await store.collect()).toEqual([]);
  await store.keep("document-a", []);
  expect(await store.collect()).toEqual([]);
  clock += CONTENT_UNREFERENCED_GRACE_MS;
  expect(await store.collect()).toEqual([second.digest]);
  expect(await store.read(first)).toBeDefined();
});

test("image headers give the size sharp gives", async () => {
  for (const row of fixture.images) {
    const bytes = Uint8Array.from(Buffer.from(row.base64, "base64"));
    if (row.fault) {
      expect(faultOf(() => probeContentImage(bytes)), row.name).toBe(row.fault as never);
      continue;
    }
    expect(probeContentImage(bytes), row.name).toEqual(row.size as never);
    const meta = await sharp(bytes).metadata(), turned = (meta.orientation ?? 1) >= 5;
    expect([turned ? meta.height : meta.width, turned ? meta.width : meta.height], row.name).toEqual([row.size!.width, row.size!.height]);
  }
});
