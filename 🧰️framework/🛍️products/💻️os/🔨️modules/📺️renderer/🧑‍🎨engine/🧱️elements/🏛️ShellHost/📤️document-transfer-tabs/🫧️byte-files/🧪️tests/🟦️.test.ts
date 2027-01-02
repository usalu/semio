import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import fixture from "./🔣️.json";
import { BYTE_CONTENT_TREE } from "../../../../../../../🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import { openPortableArchiveBlobV1, stagePortableArchiveBlobV1 } from "../../../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts";
import { byteFileUrl } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { decodeArchiveByteFileReferencesV1 } from "../../📦️archive-byte-references/🟦️.ts";
import { archiveByteFileRootsV1, restoreArchiveByteFilesV1 } from "../🟦️.ts";

const row = fixture.attachment, other = fixture.differentAttachment;
const ref = { root: row.root, byteSize: row.byteSize };
const bytes = new TextEncoder().encode(row.text);
const signal = () => new AbortController().signal;

test("the archive accepts only the closed typed receipt from its own snapshot", () => {
  const name = byteFileUrl(ref)!.slice("semio-blob:".length);
  expect(decodeArchiveByteFileReferencesV1({ version: 1, references: [name] })).toEqual([ref]);
  expect(decodeArchiveByteFileReferencesV1({ version: 1, references: [] })).toEqual([]);
  for (const invalid of [{ version: 1, references: [name, name] }, { version: 1, references: [byteFileUrl(ref)] }, { version: 1, references: [name, 1] }, { version: 1, error: "invalid-reference" }, { version: 1, references: [name], extra: true }, { version: 2, references: [name] }]) expect(() => decodeArchiveByteFileReferencesV1(invalid)).toThrow();
});

test("canonical portable archive verifies independent hash and rejects unauthorized content", async () => {
  expect(Buffer.from(blake3(bytes)).toString("hex")).toBe(ref.root);
  expect(Buffer.from(blake3(new TextEncoder().encode(other.text))).toString("hex")).toBe(other.root);
  const roots = archiveByteFileRootsV1([ref]);
  const packed = await stagePortableArchiveBlobV1(new Uint8Array([1]), roots, BYTE_CONTENT_TREE, async () => bytes, { signal: signal() });
  const opened = await openPortableArchiveBlobV1(packed, { signal: signal() });
  expect(opened.archive).toEqual(new Uint8Array([1]));
  let releases = 0, pins = 0;
  const store = { pin: async () => { pins++; }, get: async () => undefined, acknowledge: async () => { releases++; return { released: 0, retained: 0 }; } };
  await expect(restoreArchiveByteFilesV1(store, "holder", signal(), port => opened.restore([], BYTE_CONTENT_TREE, port, signal()))).rejects.toThrow();
  expect(pins).toBe(0); expect(releases).toBe(1);
  await expect(stagePortableArchiveBlobV1(new Uint8Array([1]), roots, BYTE_CONTENT_TREE, async () => new TextEncoder().encode(other.text), { signal: signal() })).rejects.toThrow();
  await expect(stagePortableArchiveBlobV1(new Uint8Array([1]), roots, BYTE_CONTENT_TREE, async () => undefined, { signal: signal() })).rejects.toThrow();
  const aborted = new AbortController(); aborted.abort();
  await expect(openPortableArchiveBlobV1(packed, { signal: aborted.signal })).rejects.toThrow();
});
